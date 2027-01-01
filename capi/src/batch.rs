//! Table calls. Element errors are successful calls with a separate error result.
use super::{Buffer, Detail, View};
use crate::boundary::{Failure, report, run};
use ricemath_spectral_est::Error;
use ricemath_spectral_est::batch::{
    FirstFailure, drw_covariance_batch, drw_power_batch, drw_structure_function_batch,
};
use ricemath_spectral_est::drw::DampedRandomWalk;

request! {
pub struct DrwBatchArgs {
    pub x: View<f64>,
    pub std_dev: f64,
    pub tau: f64,
    pub out: Buffer<f64>,
    pub first: Buffer<usize>,
    pub error: Buffer<Detail>,
}
}

type Batch = fn(&[f64], DampedRandomWalk<f64>, &mut [f64]) -> Result<FirstFailure, Error>;

unsafe fn apply(a: DrwBatchArgs, detail: *mut Detail, batch: Batch) -> i32 {
    let regions = [
        a.x.region("x"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.first.regions("first")[0],
        a.first.regions("first")[1],
        a.error.regions("error")[0],
        a.error.regions("error")[1],
    ];
    let operation = || {
        if a.error.len != 1 {
            return Err(Failure::new(2, "error", "length must be one"));
        }
        let walk = DampedRandomWalk {
            std_dev: a.std_dev,
            tau: a.tau,
        };
        // SAFETY: run checked the input region before the operation.
        let x = unsafe { a.x.slice() };
        // SAFETY: run checked the output staging region and its aliases.
        let out = unsafe { a.out.slice() };
        let first = batch(x, walk, out)?;
        // SAFETY: run checked the first-index staging region and its aliases.
        unsafe { a.first.set(first.map_or(usize::MAX, |(index, _)| index)) }?;
        let result = first.map_or(Ok(()), |(_, error)| Err(error.into()));
        // SAFETY: error has one element and run checked its staging region and aliases.
        unsafe { report(a.error.staging, result) };
        Ok(())
    };
    // SAFETY: run validates all regions before the operation.
    unsafe { run(detail, regions, operation) }
}

c_export! {
pub unsafe extern "C" fn rm_spectralest_drw_covariance_batch(a: DrwBatchArgs, detail: *mut Detail) -> i32 {
    // SAFETY: apply validates all regions before it uses the pointers.
    unsafe { apply(a, detail, drw_covariance_batch) }
}
}
c_export! {
pub unsafe extern "C" fn rm_spectralest_drw_structure_function_batch(a: DrwBatchArgs, detail: *mut Detail) -> i32 {
    // SAFETY: apply validates all regions before it uses the pointers.
    unsafe { apply(a, detail, drw_structure_function_batch) }
}
}
c_export! {
pub unsafe extern "C" fn rm_spectralest_drw_power_batch(a: DrwBatchArgs, detail: *mut Detail) -> i32 {
    // SAFETY: apply validates all regions before it uses the pointers.
    unsafe { apply(a, detail, drw_power_batch) }
}
}

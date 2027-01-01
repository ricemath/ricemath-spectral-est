//! Batch exports keep the scalar bits and report element failures separately.
use ricemath_spectral_est::drw::{
    DampedRandomWalk, drw_covariance, drw_power, drw_structure_function,
};
use ricemath_spectral_est_capi::{
    Buffer, Detail, DrwBatchArgs, View, rm_spectralest_drw_covariance_batch,
    rm_spectralest_drw_power_batch, rm_spectralest_drw_structure_function_batch,
};

type Plain = fn(f64, DampedRandomWalk<f64>) -> Result<f64, ricemath_spectral_est::Error>;
type Export = unsafe extern "C" fn(DrwBatchArgs, *mut Detail) -> i32;

#[cfg(test)]
fn buffer<T>(out: &mut [T], staging: &mut [T]) -> Buffer<T> {
    Buffer {
        data: out.as_mut_ptr(),
        len: out.len(),
        staging: staging.as_mut_ptr(),
    }
}

#[cfg(test)]
fn detail() -> Detail {
    Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    }
}

#[cfg(test)]
fn invoke(export: Export, x: &[f64], out: &mut [f64]) -> (i32, usize, Detail) {
    let mut staging = vec![0.0; out.len()];
    let (mut first, mut first_stage) = ([0], [0]);
    let (mut error, mut error_stage) = ([detail()], [detail()]);
    let args = DrwBatchArgs {
        x: View {
            data: x.as_ptr(),
            len: x.len(),
        },
        std_dev: 1.5,
        tau: 7.0,
        out: buffer(out, &mut staging),
        first: buffer(&mut first, &mut first_stage),
        error: buffer(&mut error, &mut error_stage),
    };
    // SAFETY: All buffers are initialized, disjoint and live for the call.
    let status = unsafe { export(args, core::ptr::null_mut()) };
    (status, first[0], error[0])
}

#[test]
fn exports_match_scalar_bits_and_isolate_errors() {
    let cases: [(Plain, Export); 3] = [
        (drw_covariance, rm_spectralest_drw_covariance_batch),
        (
            drw_structure_function,
            rm_spectralest_drw_structure_function_batch,
        ),
        (drw_power, rm_spectralest_drw_power_batch),
    ];
    let walk = DampedRandomWalk {
        std_dev: 1.5,
        tau: 7.0,
    };
    for (plain, export) in cases {
        for n in [0, 1, 63, 64, 65, 200] {
            for bad in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-1.0)] {
                let mut x = vec![0.25; n];
                if let Some(value) = bad {
                    if let Some(slot) = x.get_mut(n / 2) {
                        *slot = value;
                    }
                }
                let mut out = vec![0.0; n];
                let (status, first, error) = invoke(export, &x, &mut out);
                assert_eq!(status, 0);
                let mut expected = usize::MAX;
                for (i, (&value, &got)) in x.iter().zip(&out).enumerate() {
                    match plain(value, walk) {
                        Ok(want) => assert_eq!(got.to_bits(), want.to_bits()),
                        Err(_) => {
                            assert!(got.is_nan());
                            expected = expected.min(i);
                        }
                    }
                }
                assert_eq!(first, expected);
                assert_eq!(error.kind, i32::from(expected != usize::MAX));
            }
        }
        for len in [1, 3] {
            let mut out = vec![42.0; len];
            assert_eq!(invoke(export, &[0.0, 1.0], &mut out).0, 2);
            assert!(out.iter().all(|&v| v.to_bits() == 42.0f64.to_bits()));
        }
    }
}

//! C exports for light-curve statistics and the damped random walk.
//! Each result goes to a caller buffer; see `docs/c-api.md` for the layout of each buffer.
use crate::boundary::{Buffer, Detail, Failure, View, choice, run};
use ricemath_spectral_est::drw::{
    DampedRandomWalk, bending_power_law, broken_power_law, drw_covariance, drw_covariance_u,
    drw_fit_mean, drw_log_likelihood, drw_power, drw_power_u, drw_simulate, drw_structure_function,
    drw_structure_function_u,
};
use ricemath_spectral_est::lightcurve::{
    Interpolate, StructureEstimator, correlation_interval, discrete_correlation, excess_variance,
    interpolated_cross_correlation, structure_function,
};

/// Copy `values` into a staged result buffer of exactly that length.
pub(crate) fn put<T: Copy>(out: &mut [T], values: &[T], size: &'static str) -> Result<(), Failure> {
    if out.len() != values.len() {
        return Err(Failure::new(2, "out", size));
    }
    out.copy_from_slice(values);
    Ok(())
}

// The regions of the views and buffers of one request, in the order of the request.
macro_rules! lc_regions {
    ($a:ident; [$($v:ident),*]; [$($b:ident),*]) => {
        [
            $($a.$v.region(stringify!($v)),)*
            $($a.$b.regions(stringify!($b))[0], $a.$b.regions(stringify!($b))[1],)*
        ]
    };
}

macro_rules! precision_lc {
    ($real:ty, $ExcessVarianceArgs:ident, $StructureFunctionArgs:ident, $InterpolatedCorrelationArgs:ident, $DiscreteCorrelationArgs:ident, $CorrelationIntervalArgs:ident, $DrwModelArgs:ident, $DrwModelUArgs:ident, $PowerLawArgs:ident, $DrwWalkArgs:ident, $DrwLikelihoodArgs:ident, $DrwFitMeanArgs:ident, $DrwSimulateArgs:ident, $rm_spectralest_excess_variance:ident, $rm_spectralest_structure_function:ident, $rm_spectralest_interpolated_cross_correlation:ident, $rm_spectralest_discrete_correlation:ident, $rm_spectralest_correlation_interval:ident, $rm_spectralest_drw_covariance:ident, $rm_spectralest_drw_structure_function:ident, $rm_spectralest_drw_power:ident, $rm_spectralest_drw_covariance_u:ident, $rm_spectralest_drw_structure_function_u:ident, $rm_spectralest_drw_power_u:ident, $rm_spectralest_bending_power_law:ident, $rm_spectralest_broken_power_law:ident, $rm_spectralest_drw_from_driving_amplitude:ident, $rm_spectralest_drw_from_sf_infinity:ident, $rm_spectralest_drw_log_likelihood:ident, $rm_spectralest_drw_fit_mean:ident, $rm_spectralest_drw_simulate:ident) => {

request! {
pub struct $ExcessVarianceArgs {
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_excess_variance(a: $ExcessVarianceArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [y, std_dev]; [out]);
    let operation = || {
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (y, std_dev, out) = unsafe { (a.y.slice(), a.std_dev.slice(), a.out.slice()) };
        let v = excess_variance::<$real>(y, std_dev)?;
        let none = <$real>::NAN;
        put(
            out,
            &[
                v.mean,
                v.variance,
                v.noise_variance,
                v.excess_variance,
                v.normalized,
                v.normalized_std_err,
                v.fractional_variability.unwrap_or(none),
                v.fractional_variability_std_err.unwrap_or(none),
            ],
            "out must hold 8 values",
        )
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $StructureFunctionArgs {
    pub t: View<$real>,
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub lag_edges: View<$real>,
    pub estimator: u32,
    pub squared: Buffer<$real>,
    pub pairs: Buffer<u64>,
    pub work: Buffer<f64>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_structure_function(a: $StructureFunctionArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [t, y, std_dev, lag_edges]; [squared, pairs, work]);
    let operation = || {
        let estimator = choice(
            a.estimator,
            &[StructureEstimator::RootMeanSquare, StructureEstimator::MeanAbsolute],
            "estimator",
        )?;
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (t, y, s, e, q, p, w) = unsafe {
            (
                a.t.slice(),
                a.y.slice(),
                a.std_dev.slice(),
                a.lag_edges.slice(),
                a.squared.slice(),
                a.pairs.slice(),
                a.work.slice(),
            )
        };
        structure_function::<$real>(t, y, s, e, estimator, q, p, w)?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $InterpolatedCorrelationArgs {
    pub t_a: View<$real>,
    pub a: View<$real>,
    pub t_b: View<$real>,
    pub b: View<$real>,
    pub lags: View<$real>,
    pub mode: u32,
    pub min_pairs: usize,
    pub correlation: Buffer<$real>,
    pub pairs: Buffer<usize>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_interpolated_cross_correlation(a: $InterpolatedCorrelationArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [t_a, a, t_b, b, lags]; [correlation, pairs]);
    let operation = || {
        let mode = choice(
            a.mode,
            &[Interpolate::First, Interpolate::Second, Interpolate::Both],
            "mode",
        )?;
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (ta, x, tb, y, lags, c, p) = unsafe {
            (
                a.t_a.slice(),
                a.a.slice(),
                a.t_b.slice(),
                a.b.slice(),
                a.lags.slice(),
                a.correlation.slice(),
                a.pairs.slice(),
            )
        };
        interpolated_cross_correlation::<$real>(ta, x, tb, y, lags, mode, a.min_pairs, c, p)?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DiscreteCorrelationArgs {
    pub t_a: View<$real>,
    pub a: View<$real>,
    pub std_dev_a: View<$real>,
    pub t_b: View<$real>,
    pub b: View<$real>,
    pub std_dev_b: View<$real>,
    pub lag_edges: View<$real>,
    pub correlation: Buffer<$real>,
    pub std_err: Buffer<$real>,
    pub pairs: Buffer<u64>,
    pub work: Buffer<f64>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_discrete_correlation(a: $DiscreteCorrelationArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges]; [correlation, std_err, pairs, work]);
    let operation = || {
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (ta, x, sa, tb, y, sb, e, c, se, p, w) = unsafe {
            (
                a.t_a.slice(),
                a.a.slice(),
                a.std_dev_a.slice(),
                a.t_b.slice(),
                a.b.slice(),
                a.std_dev_b.slice(),
                a.lag_edges.slice(),
                a.correlation.slice(),
                a.std_err.slice(),
                a.pairs.slice(),
                a.work.slice(),
            )
        };
        discrete_correlation::<$real>(ta, x, sa, tb, y, sb, e, c, se, p, w)?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $CorrelationIntervalArgs {
    pub r: $real,
    pub pairs: usize,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_correlation_interval(a: $CorrelationIntervalArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let v = correlation_interval::<$real>(a.r, a.pairs)?;
        put(out, &[v.lower_error, v.upper_error], "out must hold 2 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DrwModelArgs {
    pub x: $real,
    pub std_dev: $real,
    pub tau: $real,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_covariance(a: $DrwModelArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let v = drw_covariance::<$real>(a.x, DampedRandomWalk { std_dev: a.std_dev, tau: a.tau })?;
        put(out, &[v], "out must hold 1 value")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_structure_function(a: $DrwModelArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let v = drw_structure_function::<$real>(a.x, DampedRandomWalk { std_dev: a.std_dev, tau: a.tau })?;
        put(out, &[v], "out must hold 1 value")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_power(a: $DrwModelArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let v = drw_power::<$real>(a.x, DampedRandomWalk { std_dev: a.std_dev, tau: a.tau })?;
        put(out, &[v], "out must hold 1 value")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DrwModelUArgs {
    pub x: $real,
    pub std_dev: $real,
    pub tau: $real,
    pub std_dev_u: $real,
    pub tau_u: $real,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_covariance_u(a: $DrwModelUArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let walk = DampedRandomWalk { std_dev: a.std_dev, tau: a.tau };
        let (v, u) = drw_covariance_u::<$real>(a.x, walk, a.std_dev_u, a.tau_u)?;
        put(out, &[v, u], "out must hold 2 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_structure_function_u(a: $DrwModelUArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let walk = DampedRandomWalk { std_dev: a.std_dev, tau: a.tau };
        let (v, u) = drw_structure_function_u::<$real>(a.x, walk, a.std_dev_u, a.tau_u)?;
        put(out, &[v, u], "out must hold 2 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_power_u(a: $DrwModelUArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let walk = DampedRandomWalk { std_dev: a.std_dev, tau: a.tau };
        let (v, u) = drw_power_u::<$real>(a.x, walk, a.std_dev_u, a.tau_u)?;
        put(out, &[v, u], "out must hold 2 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $PowerLawArgs {
    pub frequency: $real,
    pub amplitude: $real,
    pub knee_frequency: $real,
    pub slope_low: $real,
    pub slope_high: $real,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_bending_power_law(a: $PowerLawArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let v = bending_power_law::<$real>(a.frequency, a.amplitude, a.knee_frequency, a.slope_low, a.slope_high)?;
        put(out, &[v], "out must hold 1 value")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_broken_power_law(a: $PowerLawArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let v = broken_power_law::<$real>(a.frequency, a.amplitude, a.knee_frequency, a.slope_low, a.slope_high)?;
        put(out, &[v], "out must hold 1 value")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DrwWalkArgs {
    pub amplitude: $real,
    pub tau: $real,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_from_driving_amplitude(a: $DrwWalkArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let w = DampedRandomWalk::<$real>::from_driving_amplitude(a.amplitude, a.tau)?;
        put(out, &[w.std_dev, w.tau], "out must hold 2 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_from_sf_infinity(a: $DrwWalkArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; []; [out]);
    let operation = || {
        // SAFETY: run checked this region and all its aliases before the operation.
        let out = unsafe { a.out.slice() };
        let w = DampedRandomWalk::<$real>::from_sf_infinity(a.amplitude, a.tau)?;
        put(out, &[w.std_dev, w.tau], "out must hold 2 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DrwLikelihoodArgs {
    pub t: View<$real>,
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub mean: $real,
    pub walk_std_dev: $real,
    pub tau: $real,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_log_likelihood(a: $DrwLikelihoodArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [t, y, std_dev]; [out]);
    let operation = || {
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (t, y, s, out) = unsafe { (a.t.slice(), a.y.slice(), a.std_dev.slice(), a.out.slice()) };
        let walk = DampedRandomWalk { std_dev: a.walk_std_dev, tau: a.tau };
        let v = drw_log_likelihood::<$real>(t, y, s, a.mean, walk)?;
        put(out, &[v], "out must hold 1 value")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DrwFitMeanArgs {
    pub t: View<$real>,
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub walk_std_dev: $real,
    pub tau: $real,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_fit_mean(a: $DrwFitMeanArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [t, y, std_dev]; [out]);
    let operation = || {
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (t, y, s, out) = unsafe { (a.t.slice(), a.y.slice(), a.std_dev.slice(), a.out.slice()) };
        let walk = DampedRandomWalk { std_dev: a.walk_std_dev, tau: a.tau };
        let v = drw_fit_mean::<$real>(t, y, s, walk)?;
        put(out, &[v.mean, v.std_err, v.log_likelihood], "out must hold 3 values")
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DrwSimulateArgs {
    pub t: View<$real>,
    pub std_dev: View<$real>,
    pub mean: $real,
    pub walk_std_dev: $real,
    pub tau: $real,
    pub seed: u64,
    pub out: Buffer<$real>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_drw_simulate(a: $DrwSimulateArgs, detail: *mut Detail) -> i32 {
    let regions = lc_regions!(a; [t, std_dev]; [out]);
    let operation = || {
        // SAFETY: run checked these regions and all their aliases before the operation.
        let (t, s, out) = unsafe { (a.t.slice(), a.std_dev.slice(), a.out.slice()) };
        let walk = DampedRandomWalk { std_dev: a.walk_std_dev, tau: a.tau };
        drw_simulate::<$real>(t, s, a.mean, walk, a.seed, out)?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

    };
}
precision_lc!(
    f64,
    ExcessVarianceArgs,
    StructureFunctionArgs,
    InterpolatedCorrelationArgs,
    DiscreteCorrelationArgs,
    CorrelationIntervalArgs,
    DrwModelArgs,
    DrwModelUArgs,
    PowerLawArgs,
    DrwWalkArgs,
    DrwLikelihoodArgs,
    DrwFitMeanArgs,
    DrwSimulateArgs,
    rm_spectralest_excess_variance,
    rm_spectralest_structure_function,
    rm_spectralest_interpolated_cross_correlation,
    rm_spectralest_discrete_correlation,
    rm_spectralest_correlation_interval,
    rm_spectralest_drw_covariance,
    rm_spectralest_drw_structure_function,
    rm_spectralest_drw_power,
    rm_spectralest_drw_covariance_u,
    rm_spectralest_drw_structure_function_u,
    rm_spectralest_drw_power_u,
    rm_spectralest_bending_power_law,
    rm_spectralest_broken_power_law,
    rm_spectralest_drw_from_driving_amplitude,
    rm_spectralest_drw_from_sf_infinity,
    rm_spectralest_drw_log_likelihood,
    rm_spectralest_drw_fit_mean,
    rm_spectralest_drw_simulate
);
precision_lc!(
    f32,
    ExcessVarianceArgsF32,
    StructureFunctionArgsF32,
    InterpolatedCorrelationArgsF32,
    DiscreteCorrelationArgsF32,
    CorrelationIntervalArgsF32,
    DrwModelArgsF32,
    DrwModelUArgsF32,
    PowerLawArgsF32,
    DrwWalkArgsF32,
    DrwLikelihoodArgsF32,
    DrwFitMeanArgsF32,
    DrwSimulateArgsF32,
    rm_spectralest_excess_variance_f32,
    rm_spectralest_structure_function_f32,
    rm_spectralest_interpolated_cross_correlation_f32,
    rm_spectralest_discrete_correlation_f32,
    rm_spectralest_correlation_interval_f32,
    rm_spectralest_drw_covariance_f32,
    rm_spectralest_drw_structure_function_f32,
    rm_spectralest_drw_power_f32,
    rm_spectralest_drw_covariance_u_f32,
    rm_spectralest_drw_structure_function_u_f32,
    rm_spectralest_drw_power_u_f32,
    rm_spectralest_bending_power_law_f32,
    rm_spectralest_broken_power_law_f32,
    rm_spectralest_drw_from_driving_amplitude_f32,
    rm_spectralest_drw_from_sf_infinity_f32,
    rm_spectralest_drw_log_likelihood_f32,
    rm_spectralest_drw_fit_mean_f32,
    rm_spectralest_drw_simulate_f32
);

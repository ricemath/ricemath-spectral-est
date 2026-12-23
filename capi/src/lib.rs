//! C exports with caller-owned transactional outputs.
//! See `docs/c-api.md` for pointer rules and units.
mod boundary;
mod stream;
pub use boundary::{Buffer, Detail, View};
use boundary::{choice, run};
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, LombScargle, LombScargleUncertainty,
    MultitaperUncertainty, Polar, Scaling, Symmetry, Tapers, Weighting, WelchOptions,
    WelchUncertainty, analytic_signal, analytic_signal_u, coherent_gain, cosine_window, dpss,
    false_alarm_probability, fast_scratch_len, istft, kaiser, lomb_scargle, lomb_scargle_fast,
    lomb_scargle_u, multitaper, multitaper_adaptive, multitaper_f_test, multitaper_u, naff,
    noise_bandwidth, polar, stft, stft_u, tone_frequency, tone_frequency_u, welch, welch_u,
};

/// Frequency and standard uncertainty, in cycles per sample.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ToneResult<T> {
    /// Estimated frequency.
    pub frequency: T,
    /// Standard uncertainty.
    pub std_dev: T,
}

/// Arguments for `rm_spectralest_cosine_window`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CosineWindowArgs {
    /// The `window` argument. Slice lengths count elements.
    pub window: u32,
    /// The `symmetry` argument. Slice lengths count elements.
    pub symmetry: u32,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f64>,
}
/// Call Rust `cosine_window` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_cosine_window;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_cosine_window(
    a: CosineWindowArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.out.regions("out")[0], a.out.regions("out")[1]];
    let operation = || {
        cosine_window::<f64>(
            choice(
                a.window,
                &[
                    CosineWindow::Rectangular,
                    CosineWindow::Hann,
                    CosineWindow::Hamming,
                    CosineWindow::Blackman,
                    CosineWindow::BlackmanHarris,
                    CosineWindow::FlatTop,
                ],
                "window",
            )?,
            choice(
                a.symmetry,
                &[Symmetry::Symmetric, Symmetry::Periodic],
                "symmetry",
            )?,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_polar`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PolarArgs {
    /// The `value` argument. Slice lengths count elements.
    pub value: Complex<f64>,
    /// The `variance` argument. Slice lengths count elements.
    pub variance: ComplexVariance<f64>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<Polar<f64>>,
}
/// Call Rust `polar` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_polar;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_polar(a: PolarArgs, detail: *mut Detail) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = polar::<f64>(a.value, a.variance)?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_kaiser`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct KaiserArgs {
    /// The `beta` argument. Slice lengths count elements.
    pub beta: f64,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f64>,
}
/// Call Rust `kaiser` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_kaiser;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_kaiser(a: KaiserArgs, detail: *mut Detail) -> i32 {
    let regions = [a.out.regions("out")[0], a.out.regions("out")[1]];
    let operation = || {
        kaiser::<f64>(
            a.beta,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_coherent_gain`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CoherentGainArgs {
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f64>,
}
/// Call Rust `coherent_gain` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_coherent_gain;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_coherent_gain(
    a: CoherentGainArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = coherent_gain::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_noise_bandwidth`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NoiseBandwidthArgs {
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f64>,
}
/// Call Rust `noise_bandwidth` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_noise_bandwidth;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_noise_bandwidth(
    a: NoiseBandwidthArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = noise_bandwidth::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_dpss`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DpssArgs {
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f64,
    /// The `count` argument. Slice lengths count elements.
    pub count: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f64>,
    /// The `ratios` argument. Slice lengths count elements.
    pub ratios: Buffer<f64>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<f64>,
}
/// Call Rust `dpss` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_dpss;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_dpss(a: DpssArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.ratios.regions("ratios")[0],
        a.ratios.regions("ratios")[1],
        a.work.regions("work")[0],
        a.work.regions("work")[1],
    ];
    let operation = || {
        dpss::<f64>(
            a.half_bandwidth,
            a.count,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.ratios.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_welch`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WelchArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f64,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `overlap` argument. Slice lengths count elements.
    pub overlap: usize,
    /// The `detrend` argument. Slice lengths count elements.
    pub detrend: u32,
    /// The `scaling` argument. Slice lengths count elements.
    pub scaling: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `welch` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch(a: WelchArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        welch::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_welch_u`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WelchUArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f64,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `overlap` argument. Slice lengths count elements.
    pub overlap: usize,
    /// The `detrend` argument. Slice lengths count elements.
    pub detrend: u32,
    /// The `scaling` argument. Slice lengths count elements.
    pub scaling: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `uncertainty_std_dev` argument. Slice lengths count elements.
    pub uncertainty_std_dev: Buffer<f64>,
    /// The `bias` argument. Slice lengths count elements.
    pub bias: Buffer<f64>,
    /// The `degrees_of_freedom` argument. Slice lengths count elements.
    pub degrees_of_freedom: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `welch_u` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_u;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_u(a: WelchUArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.window.region("window"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[0],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[1],
        a.bias.regions("bias")[0],
        a.bias.regions("bias")[1],
        a.degrees_of_freedom.regions("degrees_of_freedom")[0],
        a.degrees_of_freedom.regions("degrees_of_freedom")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        welch_u::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            WelchUncertainty { std_dev:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.uncertainty_std_dev.slice() }, bias:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.bias.slice() }, degrees_of_freedom:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.degrees_of_freedom.slice() } },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_stft`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StftArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `hop` argument. Slice lengths count elements.
    pub hop: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f64>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f64>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `stft` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_stft;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_stft(a: StftArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = stft::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            a.hop,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_istft`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct IstftArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f64>>,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `hop` argument. Slice lengths count elements.
    pub hop: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f64>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `istft` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_istft;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_istft(a: IstftArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = istft::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            a.hop,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_analytic_signal`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AnalyticSignalArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f64>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f64>>,
}
/// Call Rust `analytic_signal` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_analytic_signal;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_analytic_signal(
    a: AnalyticSignalArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        analytic_signal::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_stft_u`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StftUArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f64>,
    /// The `hop` argument. Slice lengths count elements.
    pub hop: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f64>>,
    /// The `variance` argument. Slice lengths count elements.
    pub variance: Buffer<ComplexVariance<f64>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f64>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `stft_u` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_stft_u;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_stft_u(a: StftUArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.variance.regions("variance")[0],
        a.variance.regions("variance")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = stft_u::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            a.hop,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.variance.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_analytic_signal_u`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AnalyticSignalUArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f64>>,
    /// The `variance` argument. Slice lengths count elements.
    pub variance: Buffer<ComplexVariance<f64>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f64>>,
}
/// Call Rust `analytic_signal_u` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_analytic_signal_u;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_analytic_signal_u(
    a: AnalyticSignalUArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.variance.regions("variance")[0],
        a.variance.regions("variance")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        analytic_signal_u::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.variance.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f64,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f64,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper(a: MultitaperArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_adaptive`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperAdaptiveArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f64,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f64,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper_adaptive` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_adaptive;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_adaptive(
    a: MultitaperAdaptiveArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper_adaptive::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_f_test`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperFTestArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f64,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f64,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `f` argument. Slice lengths count elements.
    pub f: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper_f_test` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_f_test;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_f_test(
    a: MultitaperFTestArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.f.regions("f")[0],
        a.f.regions("f")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper_f_test::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.f.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_u`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperUArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f64,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f64,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `weighting` argument. Slice lengths count elements.
    pub weighting: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `uncertainty_std_dev` argument. Slice lengths count elements.
    pub uncertainty_std_dev: Buffer<f64>,
    /// The `bias` argument. Slice lengths count elements.
    pub bias: Buffer<f64>,
    /// The `degrees_of_freedom` argument. Slice lengths count elements.
    pub degrees_of_freedom: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper_u` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_u;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_u(
    a: MultitaperUArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[0],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[1],
        a.bias.regions("bias")[0],
        a.bias.regions("bias")[1],
        a.degrees_of_freedom.regions("degrees_of_freedom")[0],
        a.degrees_of_freedom.regions("degrees_of_freedom")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper_u::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            choice(
                a.weighting,
                &[Weighting::Equal, Weighting::Adaptive],
                "weighting",
            )?,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            MultitaperUncertainty { std_dev:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.uncertainty_std_dev.slice() }, bias:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.bias.slice() }, degrees_of_freedom:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.degrees_of_freedom.slice() } },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_lomb_scargle`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LombScargleArgs {
    /// The `t` argument. Slice lengths count elements.
    pub t: View<f64>,
    /// The `y` argument. Slice lengths count elements.
    pub y: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `frequencies` argument. Slice lengths count elements.
    pub frequencies: View<f64>,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
}
/// Call Rust `lomb_scargle` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_lomb_scargle;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_lomb_scargle(
    a: LombScargleArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.t.region("t"),
        a.y.region("y"),
        a.std_dev.region("std_dev"),
        a.frequencies.region("frequencies"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
    ];
    let operation = || {
        lomb_scargle::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.t.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.frequencies.slice() },
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_fast_scratch_len`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FastScratchLenArgs {
    /// The `count` argument. Slice lengths count elements.
    pub count: usize,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `fast_scratch_len` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_fast_scratch_len;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_fast_scratch_len(
    a: FastScratchLenArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = fast_scratch_len(
            a.count,
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_lomb_scargle_fast`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LombScargleFastArgs {
    /// The `t` argument. Slice lengths count elements.
    pub t: View<f64>,
    /// The `y` argument. Slice lengths count elements.
    pub y: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `frequencies` argument. Slice lengths count elements.
    pub frequencies: View<f64>,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `lomb_scargle_fast` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_lomb_scargle_fast;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_lomb_scargle_fast(
    a: LombScargleFastArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.t.region("t"),
        a.y.region("y"),
        a.std_dev.region("std_dev"),
        a.frequencies.region("frequencies"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        lomb_scargle_fast::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.t.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.frequencies.slice() },
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_lomb_scargle_u`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LombScargleUArgs {
    /// The `t` argument. Slice lengths count elements.
    pub t: View<f64>,
    /// The `y` argument. Slice lengths count elements.
    pub y: View<f64>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f64>,
    /// The `frequencies` argument. Slice lengths count elements.
    pub frequencies: View<f64>,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f64>,
    /// The `uncertainty_std_dev` argument. Slice lengths count elements.
    pub uncertainty_std_dev: Buffer<f64>,
    /// The `bias` argument. Slice lengths count elements.
    pub bias: Buffer<f64>,
}
/// Call Rust `lomb_scargle_u` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_lomb_scargle_u;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_lomb_scargle_u(
    a: LombScargleUArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.t.region("t"),
        a.y.region("y"),
        a.std_dev.region("std_dev"),
        a.frequencies.region("frequencies"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[0],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[1],
        a.bias.regions("bias")[0],
        a.bias.regions("bias")[1],
    ];
    let operation = || {
        lomb_scargle_u::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.t.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.frequencies.slice() },
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            LombScargleUncertainty { std_dev:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.uncertainty_std_dev.slice() }, bias:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.bias.slice() } },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_false_alarm_probability`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FalseAlarmProbabilityArgs {
    /// The `power` argument. Slice lengths count elements.
    pub power: f64,
    /// The `samples` argument. Slice lengths count elements.
    pub samples: usize,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f64>,
}
/// Call Rust `false_alarm_probability` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_false_alarm_probability;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_false_alarm_probability(
    a: FalseAlarmProbabilityArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = false_alarm_probability::<f64>(
            a.power,
            a.samples,
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_tone_frequency`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ToneFrequencyArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f64>>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<Complex<f64>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f64>,
}
/// Call Rust `tone_frequency` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_tone_frequency;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_tone_frequency(
    a: ToneFrequencyArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.work.regions("work")[0],
        a.work.regions("work")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = tone_frequency::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_tone_frequency_u`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ToneFrequencyUArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f64>>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<Complex<f64>>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<Complex<f64>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<ToneResult<f64>>,
}
/// Call Rust `tone_frequency_u` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_tone_frequency_u;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_tone_frequency_u(
    a: ToneFrequencyUArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.work.regions("work")[0],
        a.work.regions("work")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let (frequency, std_dev) = tone_frequency_u::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(ToneResult { frequency, std_dev }) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_naff`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NaffArgs {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f64>>,
    /// The `count` argument. Slice lengths count elements.
    pub count: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f64>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<Complex<f64>>,
}
/// Call Rust `naff` with f64 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_naff;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_naff(a: NaffArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.work.regions("work")[0],
        a.work.regions("work")[1],
    ];
    let operation = || {
        naff::<f64>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.count,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_cosine_window_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CosineWindowArgsF32 {
    /// The `window` argument. Slice lengths count elements.
    pub window: u32,
    /// The `symmetry` argument. Slice lengths count elements.
    pub symmetry: u32,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f32>,
}
/// Call Rust `cosine_window` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_cosine_window_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_cosine_window_f32(
    a: CosineWindowArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.out.regions("out")[0], a.out.regions("out")[1]];
    let operation = || {
        cosine_window::<f32>(
            choice(
                a.window,
                &[
                    CosineWindow::Rectangular,
                    CosineWindow::Hann,
                    CosineWindow::Hamming,
                    CosineWindow::Blackman,
                    CosineWindow::BlackmanHarris,
                    CosineWindow::FlatTop,
                ],
                "window",
            )?,
            choice(
                a.symmetry,
                &[Symmetry::Symmetric, Symmetry::Periodic],
                "symmetry",
            )?,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_polar_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PolarArgsF32 {
    /// The `value` argument. Slice lengths count elements.
    pub value: Complex<f32>,
    /// The `variance` argument. Slice lengths count elements.
    pub variance: ComplexVariance<f32>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<Polar<f32>>,
}
/// Call Rust `polar` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_polar_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_polar_f32(a: PolarArgsF32, detail: *mut Detail) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = polar::<f32>(a.value, a.variance)?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_kaiser_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct KaiserArgsF32 {
    /// The `beta` argument. Slice lengths count elements.
    pub beta: f32,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f32>,
}
/// Call Rust `kaiser` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_kaiser_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_kaiser_f32(a: KaiserArgsF32, detail: *mut Detail) -> i32 {
    let regions = [a.out.regions("out")[0], a.out.regions("out")[1]];
    let operation = || {
        kaiser::<f32>(
            a.beta,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_coherent_gain_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CoherentGainArgsF32 {
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f32>,
}
/// Call Rust `coherent_gain` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_coherent_gain_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_coherent_gain_f32(
    a: CoherentGainArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = coherent_gain::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_noise_bandwidth_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NoiseBandwidthArgsF32 {
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f32>,
}
/// Call Rust `noise_bandwidth` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_noise_bandwidth_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_noise_bandwidth_f32(
    a: NoiseBandwidthArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = noise_bandwidth::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_dpss_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DpssArgsF32 {
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f32,
    /// The `count` argument. Slice lengths count elements.
    pub count: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f32>,
    /// The `ratios` argument. Slice lengths count elements.
    pub ratios: Buffer<f32>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<f64>,
}
/// Call Rust `dpss` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_dpss_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_dpss_f32(a: DpssArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.ratios.regions("ratios")[0],
        a.ratios.regions("ratios")[1],
        a.work.regions("work")[0],
        a.work.regions("work")[1],
    ];
    let operation = || {
        dpss::<f32>(
            a.half_bandwidth,
            a.count,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.ratios.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_welch_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WelchArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f32,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `overlap` argument. Slice lengths count elements.
    pub overlap: usize,
    /// The `detrend` argument. Slice lengths count elements.
    pub detrend: u32,
    /// The `scaling` argument. Slice lengths count elements.
    pub scaling: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f32>,
}
/// Call Rust `welch` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_f32(a: WelchArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        welch::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_welch_u_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WelchUArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f32,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `overlap` argument. Slice lengths count elements.
    pub overlap: usize,
    /// The `detrend` argument. Slice lengths count elements.
    pub detrend: u32,
    /// The `scaling` argument. Slice lengths count elements.
    pub scaling: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `uncertainty_std_dev` argument. Slice lengths count elements.
    pub uncertainty_std_dev: Buffer<f32>,
    /// The `bias` argument. Slice lengths count elements.
    pub bias: Buffer<f32>,
    /// The `degrees_of_freedom` argument. Slice lengths count elements.
    pub degrees_of_freedom: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f32>,
}
/// Call Rust `welch_u` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_u_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_u_f32(a: WelchUArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.window.region("window"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[0],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[1],
        a.bias.regions("bias")[0],
        a.bias.regions("bias")[1],
        a.degrees_of_freedom.regions("degrees_of_freedom")[0],
        a.degrees_of_freedom.regions("degrees_of_freedom")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        welch_u::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            WelchUncertainty { std_dev:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.uncertainty_std_dev.slice() }, bias:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.bias.slice() }, degrees_of_freedom:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.degrees_of_freedom.slice() } },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_stft_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StftArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `hop` argument. Slice lengths count elements.
    pub hop: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f32>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f32>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `stft` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_stft_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_stft_f32(a: StftArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = stft::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            a.hop,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_istft_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct IstftArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f32>>,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `hop` argument. Slice lengths count elements.
    pub hop: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f32>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `istft` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_istft_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_istft_f32(a: IstftArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = istft::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            a.hop,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_analytic_signal_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AnalyticSignalArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f32>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f32>>,
}
/// Call Rust `analytic_signal` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_analytic_signal_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_analytic_signal_f32(
    a: AnalyticSignalArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        analytic_signal::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_stft_u_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StftUArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `window` argument. Slice lengths count elements.
    pub window: View<f32>,
    /// The `hop` argument. Slice lengths count elements.
    pub hop: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f32>>,
    /// The `variance` argument. Slice lengths count elements.
    pub variance: Buffer<ComplexVariance<f32>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f32>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `stft_u` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_stft_u_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_stft_u_f32(a: StftUArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.variance.regions("variance")[0],
        a.variance.regions("variance")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = stft_u::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            a.hop,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.variance.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_analytic_signal_u_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AnalyticSignalUArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<Complex<f32>>,
    /// The `variance` argument. Slice lengths count elements.
    pub variance: Buffer<ComplexVariance<f32>>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<Complex<f32>>,
}
/// Call Rust `analytic_signal_u` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_analytic_signal_u_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_analytic_signal_u_f32(
    a: AnalyticSignalUArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.variance.regions("variance")[0],
        a.variance.regions("variance")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        analytic_signal_u::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.variance.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f32,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f32,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_f32(
    a: MultitaperArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_adaptive_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperAdaptiveArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f32,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f32,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper_adaptive` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_adaptive_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_adaptive_f32(
    a: MultitaperAdaptiveArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper_adaptive::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_f_test_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperFTestArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f32,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f32,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `f` argument. Slice lengths count elements.
    pub f: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper_f_test` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_f_test_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_f_test_f32(
    a: MultitaperFTestArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.f.regions("f")[0],
        a.f.regions("f")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper_f_test::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.f.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_multitaper_u_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MultitaperUArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `rate` argument. Slice lengths count elements.
    pub rate: f32,
    /// The `half_bandwidth` argument. Slice lengths count elements.
    pub half_bandwidth: f32,
    /// The `taper_count` argument. Slice lengths count elements.
    pub taper_count: usize,
    /// The `weighting` argument. Slice lengths count elements.
    pub weighting: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `uncertainty_std_dev` argument. Slice lengths count elements.
    pub uncertainty_std_dev: Buffer<f32>,
    /// The `bias` argument. Slice lengths count elements.
    pub bias: Buffer<f32>,
    /// The `degrees_of_freedom` argument. Slice lengths count elements.
    pub degrees_of_freedom: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `multitaper_u` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_multitaper_u_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_multitaper_u_f32(
    a: MultitaperUArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[0],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[1],
        a.bias.regions("bias")[0],
        a.bias.regions("bias")[1],
        a.degrees_of_freedom.regions("degrees_of_freedom")[0],
        a.degrees_of_freedom.regions("degrees_of_freedom")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper_u::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            a.rate,
            Tapers {
                half_bandwidth: a.half_bandwidth,
                count: a.taper_count,
            },
            choice(
                a.weighting,
                &[Weighting::Equal, Weighting::Adaptive],
                "weighting",
            )?,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            MultitaperUncertainty { std_dev:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.uncertainty_std_dev.slice() }, bias:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.bias.slice() }, degrees_of_freedom:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.degrees_of_freedom.slice() } },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_lomb_scargle_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LombScargleArgsF32 {
    /// The `t` argument. Slice lengths count elements.
    pub t: View<f32>,
    /// The `y` argument. Slice lengths count elements.
    pub y: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `frequencies` argument. Slice lengths count elements.
    pub frequencies: View<f32>,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
}
/// Call Rust `lomb_scargle` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_lomb_scargle_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_lomb_scargle_f32(
    a: LombScargleArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.t.region("t"),
        a.y.region("y"),
        a.std_dev.region("std_dev"),
        a.frequencies.region("frequencies"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
    ];
    let operation = || {
        lomb_scargle::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.t.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.frequencies.slice() },
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_fast_scratch_len_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FastScratchLenArgsF32 {
    /// The `count` argument. Slice lengths count elements.
    pub count: usize,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<usize>,
}
/// Call Rust `fast_scratch_len` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_fast_scratch_len_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_fast_scratch_len_f32(
    a: FastScratchLenArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = fast_scratch_len(
            a.count,
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_lomb_scargle_fast_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LombScargleFastArgsF32 {
    /// The `t` argument. Slice lengths count elements.
    pub t: View<f32>,
    /// The `y` argument. Slice lengths count elements.
    pub y: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `frequencies` argument. Slice lengths count elements.
    pub frequencies: View<f32>,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `scratch` argument. Slice lengths count elements.
    pub scratch: Buffer<f64>,
}
/// Call Rust `lomb_scargle_fast` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_lomb_scargle_fast_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_lomb_scargle_fast_f32(
    a: LombScargleFastArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.t.region("t"),
        a.y.region("y"),
        a.std_dev.region("std_dev"),
        a.frequencies.region("frequencies"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        lomb_scargle_fast::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.t.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.frequencies.slice() },
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.scratch.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_lomb_scargle_u_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LombScargleUArgsF32 {
    /// The `t` argument. Slice lengths count elements.
    pub t: View<f32>,
    /// The `y` argument. Slice lengths count elements.
    pub y: View<f32>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<f32>,
    /// The `frequencies` argument. Slice lengths count elements.
    pub frequencies: View<f32>,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `power` argument. Slice lengths count elements.
    pub power: Buffer<f32>,
    /// The `uncertainty_std_dev` argument. Slice lengths count elements.
    pub uncertainty_std_dev: Buffer<f32>,
    /// The `bias` argument. Slice lengths count elements.
    pub bias: Buffer<f32>,
}
/// Call Rust `lomb_scargle_u` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_lomb_scargle_u_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_lomb_scargle_u_f32(
    a: LombScargleUArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.t.region("t"),
        a.y.region("y"),
        a.std_dev.region("std_dev"),
        a.frequencies.region("frequencies"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[0],
        a.uncertainty_std_dev.regions("uncertainty_std_dev")[1],
        a.bias.regions("bias")[0],
        a.bias.regions("bias")[1],
    ];
    let operation = || {
        lomb_scargle_u::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.t.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.frequencies.slice() },
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.power.slice() },
            LombScargleUncertainty { std_dev:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.uncertainty_std_dev.slice() }, bias:
// SAFETY: run checked this region and all its aliases before the operation.
unsafe { a.bias.slice() } },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_false_alarm_probability_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FalseAlarmProbabilityArgsF32 {
    /// The `power` argument. Slice lengths count elements.
    pub power: f32,
    /// The `samples` argument. Slice lengths count elements.
    pub samples: usize,
    /// The `terms` argument. Slice lengths count elements.
    pub terms: usize,
    /// The `fit_mean` argument. Slice lengths count elements.
    pub fit_mean: u32,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f32>,
}
/// Call Rust `false_alarm_probability` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_false_alarm_probability_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_false_alarm_probability_f32(
    a: FalseAlarmProbabilityArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = false_alarm_probability::<f32>(
            a.power,
            a.samples,
            LombScargle {
                terms: a.terms,
                fit_mean: choice(a.fit_mean, &[false, true], "fit_mean")?,
            },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_tone_frequency_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ToneFrequencyArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f32>>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<Complex<f32>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<f32>,
}
/// Call Rust `tone_frequency` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_tone_frequency_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_tone_frequency_f32(
    a: ToneFrequencyArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.work.regions("work")[0],
        a.work.regions("work")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = tone_frequency::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_tone_frequency_u_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ToneFrequencyUArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f32>>,
    /// The `std_dev` argument. Slice lengths count elements.
    pub std_dev: View<Complex<f32>>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<Complex<f32>>,
    /// The `result` argument. Slice lengths count elements.
    pub result: Buffer<ToneResult<f32>>,
}
/// Call Rust `tone_frequency_u` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_tone_frequency_u_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_tone_frequency_u_f32(
    a: ToneFrequencyUArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.x.region("x"),
        a.std_dev.region("std_dev"),
        a.work.regions("work")[0],
        a.work.regions("work")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let (frequency, std_dev) = tone_frequency_u::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.std_dev.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(ToneResult { frequency, std_dev }) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Arguments for `rm_spectralest_naff_f32`. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NaffArgsF32 {
    /// The `x` argument. Slice lengths count elements.
    pub x: View<Complex<f32>>,
    /// The `count` argument. Slice lengths count elements.
    pub count: usize,
    /// The `out` argument. Slice lengths count elements.
    pub out: Buffer<f32>,
    /// The `work` argument. Slice lengths count elements.
    pub work: Buffer<Complex<f32>>,
}
/// Call Rust `naff` with f32 values. Commit outputs only on success.
///
/// # Errors
/// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
/// # Safety
/// All nonempty arrays must be valid, aligned, and initialized. Writable arrays and
/// staging arrays must be disjoint from every other array and from `detail`.
/// `detail` may be null; otherwise it must be valid for one writable `Detail`.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_naff_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_naff_f32(a: NaffArgsF32, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.work.regions("work")[0],
        a.work.regions("work")[1],
    ];
    let operation = || {
        naff::<f32>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.count,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.work.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}

/// Caller-owned Welch stream. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WelchStreamArgs {
    /// The `rate` argument.
    pub rate: f64,
    /// The `overlap` argument.
    pub overlap: usize,
    /// The `detrend` argument.
    pub detrend: u32,
    /// The `scaling` argument.
    pub scaling: u32,
    /// The `window` argument.
    pub window: View<f64>,
    /// The `x` argument.
    pub x: View<f64>,
    /// The `archive` argument.
    pub archive: Buffer<f64>,
    /// The `used` argument.
    pub used: Buffer<usize>,
    /// The `result` argument.
    pub result: Buffer<usize>,
    /// The `power` argument.
    pub power: Buffer<f64>,
    /// The `scratch` argument.
    pub scratch: Buffer<f64>,
}
/// Call `Welch::new` with caller-owned sample history.
/// # Errors
/// Returns the standard C status. On error data buffers stay unchanged.
/// # Safety
/// The nonempty arrays must be valid and initialized. All writable arrays and
/// staging must be separate from every other array and from optional detail.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_new;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_new(a: WelchStreamArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.window.region("window"),
        a.x.region("x"),
        a.archive.regions("archive")[0],
        a.archive.regions("archive")[1],
        a.used.regions("used")[0],
        a.used.regions("used")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        stream::apply(
            stream::Mode::New,
            &mut stream::Stream {
                rate: a.rate,
                options: WelchOptions {
                    overlap: a.overlap,
                    detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                    scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
                },
                // SAFETY: run validates every region before this operation.
                window: unsafe { a.window.slice() },
                // SAFETY: run validates every region before this operation.
                x: unsafe { a.x.slice() },
                // SAFETY: run validates every region before this operation.
                archive: unsafe { a.archive.slice() },
                // SAFETY: run validates every region before this operation.
                used: unsafe { a.used.slice() },
                // SAFETY: run validates every region before this operation.
                result: unsafe { a.result.slice() },
                // SAFETY: run validates every region before this operation.
                power: unsafe { a.power.slice() },
                // SAFETY: run validates every region before this operation.
                scratch: unsafe { a.scratch.slice() },
            },
        )
    };
    // SAFETY: run validates regions and contains any unexpected unwind.
    unsafe { run(detail, regions, operation) }
}
/// Call `Welch::push` with caller-owned sample history.
/// # Errors
/// Returns the standard C status. On error data buffers stay unchanged.
/// # Safety
/// The nonempty arrays must be valid and initialized. All writable arrays and
/// staging must be separate from every other array and from optional detail.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_push;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_push(a: WelchStreamArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.window.region("window"),
        a.x.region("x"),
        a.archive.regions("archive")[0],
        a.archive.regions("archive")[1],
        a.used.regions("used")[0],
        a.used.regions("used")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        stream::apply(
            stream::Mode::Push,
            &mut stream::Stream {
                rate: a.rate,
                options: WelchOptions {
                    overlap: a.overlap,
                    detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                    scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
                },
                // SAFETY: run validates every region before this operation.
                window: unsafe { a.window.slice() },
                // SAFETY: run validates every region before this operation.
                x: unsafe { a.x.slice() },
                // SAFETY: run validates every region before this operation.
                archive: unsafe { a.archive.slice() },
                // SAFETY: run validates every region before this operation.
                used: unsafe { a.used.slice() },
                // SAFETY: run validates every region before this operation.
                result: unsafe { a.result.slice() },
                // SAFETY: run validates every region before this operation.
                power: unsafe { a.power.slice() },
                // SAFETY: run validates every region before this operation.
                scratch: unsafe { a.scratch.slice() },
            },
        )
    };
    // SAFETY: run validates regions and contains any unexpected unwind.
    unsafe { run(detail, regions, operation) }
}
/// Call `Welch::finish` with caller-owned sample history.
/// # Errors
/// Returns the standard C status. On error data buffers stay unchanged.
/// # Safety
/// The nonempty arrays must be valid and initialized. All writable arrays and
/// staging must be separate from every other array and from optional detail.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_finish;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_finish(
    a: WelchStreamArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.x.region("x"),
        a.archive.regions("archive")[0],
        a.archive.regions("archive")[1],
        a.used.regions("used")[0],
        a.used.regions("used")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        stream::apply(
            stream::Mode::Finish,
            &mut stream::Stream {
                rate: a.rate,
                options: WelchOptions {
                    overlap: a.overlap,
                    detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                    scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
                },
                // SAFETY: run validates every region before this operation.
                window: unsafe { a.window.slice() },
                // SAFETY: run validates every region before this operation.
                x: unsafe { a.x.slice() },
                // SAFETY: run validates every region before this operation.
                archive: unsafe { a.archive.slice() },
                // SAFETY: run validates every region before this operation.
                used: unsafe { a.used.slice() },
                // SAFETY: run validates every region before this operation.
                result: unsafe { a.result.slice() },
                // SAFETY: run validates every region before this operation.
                power: unsafe { a.power.slice() },
                // SAFETY: run validates every region before this operation.
                scratch: unsafe { a.scratch.slice() },
            },
        )
    };
    // SAFETY: run validates regions and contains any unexpected unwind.
    unsafe { run(detail, regions, operation) }
}

/// Caller-owned Welch stream. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WelchStreamArgsF32 {
    /// The `rate` argument.
    pub rate: f32,
    /// The `overlap` argument.
    pub overlap: usize,
    /// The `detrend` argument.
    pub detrend: u32,
    /// The `scaling` argument.
    pub scaling: u32,
    /// The `window` argument.
    pub window: View<f32>,
    /// The `x` argument.
    pub x: View<f32>,
    /// The `archive` argument.
    pub archive: Buffer<f32>,
    /// The `used` argument.
    pub used: Buffer<usize>,
    /// The `result` argument.
    pub result: Buffer<usize>,
    /// The `power` argument.
    pub power: Buffer<f32>,
    /// The `scratch` argument.
    pub scratch: Buffer<f32>,
}
/// Call `Welch::new` with caller-owned sample history.
/// # Errors
/// Returns the standard C status. On error data buffers stay unchanged.
/// # Safety
/// The nonempty arrays must be valid and initialized. All writable arrays and
/// staging must be separate from every other array and from optional detail.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_new_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_new_f32(
    a: WelchStreamArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.x.region("x"),
        a.archive.regions("archive")[0],
        a.archive.regions("archive")[1],
        a.used.regions("used")[0],
        a.used.regions("used")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        stream::apply(
            stream::Mode::New,
            &mut stream::Stream {
                rate: a.rate,
                options: WelchOptions {
                    overlap: a.overlap,
                    detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                    scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
                },
                // SAFETY: run validates every region before this operation.
                window: unsafe { a.window.slice() },
                // SAFETY: run validates every region before this operation.
                x: unsafe { a.x.slice() },
                // SAFETY: run validates every region before this operation.
                archive: unsafe { a.archive.slice() },
                // SAFETY: run validates every region before this operation.
                used: unsafe { a.used.slice() },
                // SAFETY: run validates every region before this operation.
                result: unsafe { a.result.slice() },
                // SAFETY: run validates every region before this operation.
                power: unsafe { a.power.slice() },
                // SAFETY: run validates every region before this operation.
                scratch: unsafe { a.scratch.slice() },
            },
        )
    };
    // SAFETY: run validates regions and contains any unexpected unwind.
    unsafe { run(detail, regions, operation) }
}
/// Call `Welch::push` with caller-owned sample history.
/// # Errors
/// Returns the standard C status. On error data buffers stay unchanged.
/// # Safety
/// The nonempty arrays must be valid and initialized. All writable arrays and
/// staging must be separate from every other array and from optional detail.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_push_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_push_f32(
    a: WelchStreamArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.x.region("x"),
        a.archive.regions("archive")[0],
        a.archive.regions("archive")[1],
        a.used.regions("used")[0],
        a.used.regions("used")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        stream::apply(
            stream::Mode::Push,
            &mut stream::Stream {
                rate: a.rate,
                options: WelchOptions {
                    overlap: a.overlap,
                    detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                    scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
                },
                // SAFETY: run validates every region before this operation.
                window: unsafe { a.window.slice() },
                // SAFETY: run validates every region before this operation.
                x: unsafe { a.x.slice() },
                // SAFETY: run validates every region before this operation.
                archive: unsafe { a.archive.slice() },
                // SAFETY: run validates every region before this operation.
                used: unsafe { a.used.slice() },
                // SAFETY: run validates every region before this operation.
                result: unsafe { a.result.slice() },
                // SAFETY: run validates every region before this operation.
                power: unsafe { a.power.slice() },
                // SAFETY: run validates every region before this operation.
                scratch: unsafe { a.scratch.slice() },
            },
        )
    };
    // SAFETY: run validates regions and contains any unexpected unwind.
    unsafe { run(detail, regions, operation) }
}
/// Call `Welch::finish` with caller-owned sample history.
/// # Errors
/// Returns the standard C status. On error data buffers stay unchanged.
/// # Safety
/// The nonempty arrays must be valid and initialized. All writable arrays and
/// staging must be separate from every other array and from optional detail.
/// # Examples
/// ```
/// let _export = ricemath_spectral_est_capi::rm_spectralest_welch_finish_f32;
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralest_welch_finish_f32(
    a: WelchStreamArgsF32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.x.region("x"),
        a.archive.regions("archive")[0],
        a.archive.regions("archive")[1],
        a.used.regions("used")[0],
        a.used.regions("used")[1],
        a.result.regions("result")[0],
        a.result.regions("result")[1],
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        stream::apply(
            stream::Mode::Finish,
            &mut stream::Stream {
                rate: a.rate,
                options: WelchOptions {
                    overlap: a.overlap,
                    detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                    scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
                },
                // SAFETY: run validates every region before this operation.
                window: unsafe { a.window.slice() },
                // SAFETY: run validates every region before this operation.
                x: unsafe { a.x.slice() },
                // SAFETY: run validates every region before this operation.
                archive: unsafe { a.archive.slice() },
                // SAFETY: run validates every region before this operation.
                used: unsafe { a.used.slice() },
                // SAFETY: run validates every region before this operation.
                result: unsafe { a.result.slice() },
                // SAFETY: run validates every region before this operation.
                power: unsafe { a.power.slice() },
                // SAFETY: run validates every region before this operation.
                scratch: unsafe { a.scratch.slice() },
            },
        )
    };
    // SAFETY: run validates regions and contains any unexpected unwind.
    unsafe { run(detail, regions, operation) }
}

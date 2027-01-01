//! C exports with caller-owned transactional outputs.
//! See `docs/c-api.md` for pointer rules and units.
mod boundary;
mod number;
mod number_forms;
pub use number::Ratio;
pub use number_forms::*;
mod stream;
pub use boundary::{Buffer, Detail, View};
use boundary::{choice, run};
use ricemath_spectral_est::cross::{
    coherence, cross_spectrum, cross_spectrum_scratch_len, periodogram, transfer_h1, transfer_h2,
};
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

// Keep request layout and field documentation consistent across all exports.
macro_rules! request {
    (pub struct $name:ident { $(pub $field:ident: $kind:ty,)* }) => {
        #[doc = concat!("C request `", stringify!($name), "`. See the C API reference.")]
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct $name {
            $(
                #[doc = concat!("The `", stringify!($field), "` argument. Slice lengths count elements.")]
                pub $field: $kind,
            )*
        }
    };
}

// Each precision uses the same validation and call path.
macro_rules! c_export {
    (pub unsafe extern "C" fn $name:ident($a:ident: $args:ty, $detail:ident: *mut Detail $(,)?) -> i32 $body:block) => {
        #[doc = concat!("Call `", stringify!($name), "`. Commit outputs only on success.")]
        /// # Errors
        /// Returns 1 for input, 2 for length, 3 for overflow, 4 for null, or 5 for internal errors.
        /// # Safety
        /// Nonempty arrays must be valid, aligned and initialized. Writable arrays and
        /// staging must be disjoint from all other arrays and optional `detail`.
        /// # Examples
        /// ```
        #[doc = concat!("let _export = ricemath_spectral_est_capi::", stringify!($name), ";")]
        /// ```
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($a: $args, $detail: *mut Detail) -> i32 $body
    };
}

mod batch;
pub use batch::*;

// The light-curve and damped-random-walk exports use the two macros above.
mod lightcurve;
pub use lightcurve::*;
macro_rules! precision {
    ($real:ty, $CosineWindowArgs:ident, $PolarArgs:ident, $KaiserArgs:ident, $CoherentGainArgs:ident, $NoiseBandwidthArgs:ident, $DpssArgs:ident, $WelchArgs:ident, $WelchUArgs:ident, $StftArgs:ident, $IstftArgs:ident, $AnalyticSignalArgs:ident, $StftUArgs:ident, $AnalyticSignalUArgs:ident, $MultitaperArgs:ident, $MultitaperAdaptiveArgs:ident, $MultitaperFTestArgs:ident, $MultitaperUArgs:ident, $LombScargleArgs:ident, $FastScratchLenArgs:ident, $LombScargleFastArgs:ident, $LombScargleUArgs:ident, $FalseAlarmProbabilityArgs:ident, $ToneFrequencyArgs:ident, $ToneFrequencyUArgs:ident, $NaffArgs:ident, $WelchStreamArgs:ident, $PeriodogramArgs:ident, $CrossArgs:ident, $CoherenceArgs:ident, $CrossScratchLenArgs:ident, $rm_spectralest_cosine_window:ident, $rm_spectralest_polar:ident, $rm_spectralest_kaiser:ident, $rm_spectralest_coherent_gain:ident, $rm_spectralest_noise_bandwidth:ident, $rm_spectralest_dpss:ident, $rm_spectralest_welch:ident, $rm_spectralest_welch_u:ident, $rm_spectralest_stft:ident, $rm_spectralest_istft:ident, $rm_spectralest_analytic_signal:ident, $rm_spectralest_stft_u:ident, $rm_spectralest_analytic_signal_u:ident, $rm_spectralest_multitaper:ident, $rm_spectralest_multitaper_adaptive:ident, $rm_spectralest_multitaper_f_test:ident, $rm_spectralest_multitaper_u:ident, $rm_spectralest_lomb_scargle:ident, $rm_spectralest_fast_scratch_len:ident, $rm_spectralest_lomb_scargle_fast:ident, $rm_spectralest_lomb_scargle_u:ident, $rm_spectralest_false_alarm_probability:ident, $rm_spectralest_tone_frequency:ident, $rm_spectralest_tone_frequency_u:ident, $rm_spectralest_naff:ident, $rm_spectralest_welch_new:ident, $rm_spectralest_welch_push:ident, $rm_spectralest_welch_finish:ident, $rm_spectralest_periodogram:ident, $rm_spectralest_cross_spectrum:ident, $rm_spectralest_coherence:ident, $rm_spectralest_transfer_h1:ident, $rm_spectralest_transfer_h2:ident, $rm_spectralest_cross_spectrum_scratch_len:ident) => {
request! {
pub struct $CosineWindowArgs {
    pub window: u32,
    pub symmetry: u32,
    pub out: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_cosine_window(
    a: $CosineWindowArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.out.regions("out")[0], a.out.regions("out")[1]];
    let operation = || {
        cosine_window::<$real>(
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
}

request! {
pub struct $PolarArgs {
    pub value: Complex<$real>,
    pub variance: ComplexVariance<$real>,
    pub result: Buffer<Polar<$real>>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_polar(a: $PolarArgs, detail: *mut Detail) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = polar::<$real>(a.value, a.variance)?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $KaiserArgs {
    pub beta: $real,
    pub out: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_kaiser(a: $KaiserArgs, detail: *mut Detail) -> i32 {
    let regions = [a.out.regions("out")[0], a.out.regions("out")[1]];
    let operation = || {
        kaiser::<$real>(
            a.beta,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.out.slice() },
        )?;
        Ok(())
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $CoherentGainArgs {
    pub window: View<$real>,
    pub result: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_coherent_gain(
    a: $CoherentGainArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = coherent_gain::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $NoiseBandwidthArgs {
    pub window: View<$real>,
    pub result: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_noise_bandwidth(
    a: $NoiseBandwidthArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        a.window.region("window"),
        a.result.regions("result")[0],
        a.result.regions("result")[1],
    ];
    let operation = || {
        let value = noise_bandwidth::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
        )?;

        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

request! {
pub struct $DpssArgs {
    pub half_bandwidth: $real,
    pub count: usize,
    pub out: Buffer<$real>,
    pub ratios: Buffer<$real>,
    pub work: Buffer<f64>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_dpss(a: $DpssArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.ratios.regions("ratios")[0],
        a.ratios.regions("ratios")[1],
        a.work.regions("work")[0],
        a.work.regions("work")[1],
    ];
    let operation = || {
        dpss::<$real>(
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
}

request! {
pub struct $WelchArgs {
    pub x: View<$real>,
    pub rate: $real,
    pub window: View<$real>,
    pub overlap: usize,
    pub detrend: u32,
    pub scaling: u32,
    pub power: Buffer<$real>,
    pub scratch: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_welch(a: $WelchArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.window.region("window"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        welch::<$real>(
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
}

request! {
pub struct $WelchUArgs {
    pub x: View<$real>,
    pub std_dev: View<$real>,
    pub rate: $real,
    pub window: View<$real>,
    pub overlap: usize,
    pub detrend: u32,
    pub scaling: u32,
    pub power: Buffer<$real>,
    pub uncertainty_std_dev: Buffer<$real>,
    pub bias: Buffer<$real>,
    pub degrees_of_freedom: Buffer<$real>,
    pub scratch: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_welch_u(a: $WelchUArgs, detail: *mut Detail) -> i32 {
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
        welch_u::<$real>(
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
}

request! {
pub struct $StftArgs {
    pub x: View<$real>,
    pub window: View<$real>,
    pub hop: usize,
    pub out: Buffer<Complex<$real>>,
    pub scratch: Buffer<Complex<$real>>,
    pub result: Buffer<usize>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_stft(a: $StftArgs, detail: *mut Detail) -> i32 {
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
        let value = stft::<$real>(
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
}

request! {
pub struct $IstftArgs {
    pub x: View<Complex<$real>>,
    pub window: View<$real>,
    pub hop: usize,
    pub out: Buffer<$real>,
    pub scratch: Buffer<Complex<$real>>,
    pub result: Buffer<usize>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_istft(a: $IstftArgs, detail: *mut Detail) -> i32 {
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
        let value = istft::<$real>(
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
}

request! {
pub struct $AnalyticSignalArgs {
    pub x: View<$real>,
    pub out: Buffer<Complex<$real>>,
    pub scratch: Buffer<Complex<$real>>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_analytic_signal(
    a: $AnalyticSignalArgs,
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
        analytic_signal::<$real>(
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
}

request! {
pub struct $StftUArgs {
    pub x: View<$real>,
    pub std_dev: View<$real>,
    pub window: View<$real>,
    pub hop: usize,
    pub out: Buffer<Complex<$real>>,
    pub variance: Buffer<ComplexVariance<$real>>,
    pub scratch: Buffer<Complex<$real>>,
    pub result: Buffer<usize>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_stft_u(a: $StftUArgs, detail: *mut Detail) -> i32 {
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
        let value = stft_u::<$real>(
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
}

request! {
pub struct $AnalyticSignalUArgs {
    pub x: View<$real>,
    pub std_dev: View<$real>,
    pub out: Buffer<Complex<$real>>,
    pub variance: Buffer<ComplexVariance<$real>>,
    pub scratch: Buffer<Complex<$real>>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_analytic_signal_u(
    a: $AnalyticSignalUArgs,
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
        analytic_signal_u::<$real>(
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
}

request! {
pub struct $MultitaperArgs {
    pub x: View<$real>,
    pub rate: $real,
    pub half_bandwidth: $real,
    pub taper_count: usize,
    pub power: Buffer<$real>,
    pub scratch: Buffer<f64>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_multitaper(a: $MultitaperArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.power.regions("power")[0],
        a.power.regions("power")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
    ];
    let operation = || {
        multitaper::<$real>(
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
}

request! {
pub struct $MultitaperAdaptiveArgs {
    pub x: View<$real>,
    pub rate: $real,
    pub half_bandwidth: $real,
    pub taper_count: usize,
    pub power: Buffer<$real>,
    pub scratch: Buffer<f64>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_multitaper_adaptive(
    a: $MultitaperAdaptiveArgs,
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
        multitaper_adaptive::<$real>(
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
}

request! {
pub struct $MultitaperFTestArgs {
    pub x: View<$real>,
    pub rate: $real,
    pub half_bandwidth: $real,
    pub taper_count: usize,
    pub f: Buffer<$real>,
    pub scratch: Buffer<f64>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_multitaper_f_test(
    a: $MultitaperFTestArgs,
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
        multitaper_f_test::<$real>(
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
}

request! {
pub struct $MultitaperUArgs {
    pub x: View<$real>,
    pub std_dev: View<$real>,
    pub rate: $real,
    pub half_bandwidth: $real,
    pub taper_count: usize,
    pub weighting: u32,
    pub power: Buffer<$real>,
    pub uncertainty_std_dev: Buffer<$real>,
    pub bias: Buffer<$real>,
    pub degrees_of_freedom: Buffer<$real>,
    pub scratch: Buffer<f64>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_multitaper_u(
    a: $MultitaperUArgs,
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
        multitaper_u::<$real>(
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
}

request! {
pub struct $LombScargleArgs {
    pub t: View<$real>,
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub frequencies: View<$real>,
    pub terms: usize,
    pub fit_mean: u32,
    pub power: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_lomb_scargle(
    a: $LombScargleArgs,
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
        lomb_scargle::<$real>(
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
}

request! {
pub struct $FastScratchLenArgs {
    pub count: usize,
    pub terms: usize,
    pub fit_mean: u32,
    pub result: Buffer<usize>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_fast_scratch_len(
    a: $FastScratchLenArgs,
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
}

request! {
pub struct $LombScargleFastArgs {
    pub t: View<$real>,
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub frequencies: View<$real>,
    pub terms: usize,
    pub fit_mean: u32,
    pub power: Buffer<$real>,
    pub scratch: Buffer<f64>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_lomb_scargle_fast(
    a: $LombScargleFastArgs,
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
        lomb_scargle_fast::<$real>(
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
}

request! {
pub struct $LombScargleUArgs {
    pub t: View<$real>,
    pub y: View<$real>,
    pub std_dev: View<$real>,
    pub frequencies: View<$real>,
    pub terms: usize,
    pub fit_mean: u32,
    pub power: Buffer<$real>,
    pub uncertainty_std_dev: Buffer<$real>,
    pub bias: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_lomb_scargle_u(
    a: $LombScargleUArgs,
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
        lomb_scargle_u::<$real>(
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
}

request! {
pub struct $FalseAlarmProbabilityArgs {
    pub power: $real,
    pub samples: usize,
    pub terms: usize,
    pub fit_mean: u32,
    pub result: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_false_alarm_probability(
    a: $FalseAlarmProbabilityArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = false_alarm_probability::<$real>(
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
}

request! {
pub struct $ToneFrequencyArgs {
    pub x: View<Complex<$real>>,
    pub work: Buffer<Complex<$real>>,
    pub result: Buffer<$real>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_tone_frequency(
    a: $ToneFrequencyArgs,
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
        let value = tone_frequency::<$real>(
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
}

request! {
pub struct $ToneFrequencyUArgs {
    pub x: View<Complex<$real>>,
    pub std_dev: View<Complex<$real>>,
    pub work: Buffer<Complex<$real>>,
    pub result: Buffer<ToneResult<$real>>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_tone_frequency_u(
    a: $ToneFrequencyUArgs,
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
        let (frequency, std_dev) = tone_frequency_u::<$real>(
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
}

request! {
pub struct $NaffArgs {
    pub x: View<Complex<$real>>,
    pub count: usize,
    pub out: Buffer<$real>,
    pub work: Buffer<Complex<$real>>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_naff(a: $NaffArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.work.regions("work")[0],
        a.work.regions("work")[1],
    ];
    let operation = || {
        naff::<$real>(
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
}

request! {
pub struct $WelchStreamArgs {
    pub rate: $real,
    pub overlap: usize,
    pub detrend: u32,
    pub scaling: u32,
    pub window: View<$real>,
    pub x: View<$real>,
    pub archive: Buffer<$real>,
    pub used: Buffer<usize>,
    pub result: Buffer<usize>,
    pub power: Buffer<$real>,
    pub scratch: Buffer<$real>,
}
}
impl $WelchStreamArgs {
    unsafe fn call(self, mode: stream::Mode, detail: *mut Detail) -> i32 {
        let a = self;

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
            mode,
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
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_welch_new(a: $WelchStreamArgs, detail: *mut Detail) -> i32 {
    // SAFETY: call validates all regions before it uses them.
    unsafe { a.call(stream::Mode::New, detail) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_welch_push(a: $WelchStreamArgs, detail: *mut Detail) -> i32 {
    // SAFETY: call validates all regions before it uses them.
    unsafe { a.call(stream::Mode::Push, detail) }
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_welch_finish(
    a: $WelchStreamArgs,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: call validates all regions before it uses them.
    unsafe { a.call(stream::Mode::Finish, detail) }
}
}

request! {
pub struct $PeriodogramArgs {
    pub x: View<$real>,

    pub rate: $real,
    pub window: View<$real>,
    pub detrend: u32,
    pub scaling: u32,
    pub out: Buffer<$real>,
    pub scratch: Buffer<$real>,

}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_periodogram(a: $PeriodogramArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),

        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],

    ];
    let operation = || {
        periodogram::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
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
}

request! {
pub struct $CrossArgs {
    pub x: View<$real>,
    pub y: View<$real>,
    pub rate: $real,
    pub window: View<$real>,
    pub overlap: usize,
    pub detrend: u32,
    pub scaling: u32,
    pub out: Buffer<Complex<$real>>,
    pub scratch: Buffer<$real>,
    pub result: Buffer<usize>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_cross_spectrum(a: $CrossArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.y.region("y"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0], a.result.regions("result")[1],
    ];
    let operation = || {
        let value = cross_spectrum::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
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
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_transfer_h1(a: $CrossArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.y.region("y"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0], a.result.regions("result")[1],
    ];
    let operation = || {
        let value = transfer_h1::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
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
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_transfer_h2(a: $CrossArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.y.region("y"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0], a.result.regions("result")[1],
    ];
    let operation = || {
        let value = transfer_h2::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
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
}

request! {
pub struct $CoherenceArgs {
    pub x: View<$real>,
    pub y: View<$real>,
    pub rate: $real,
    pub window: View<$real>,
    pub overlap: usize,
    pub detrend: u32,
    pub scaling: u32,
    pub out: Buffer<$real>,
    pub scratch: Buffer<$real>,
    pub result: Buffer<usize>,
}
}

c_export! {
pub unsafe extern "C" fn $rm_spectralest_coherence(a: $CoherenceArgs, detail: *mut Detail) -> i32 {
    let regions = [
        a.x.region("x"),
        a.y.region("y"),
        a.window.region("window"),
        a.out.regions("out")[0],
        a.out.regions("out")[1],
        a.scratch.regions("scratch")[0],
        a.scratch.regions("scratch")[1],
        a.result.regions("result")[0], a.result.regions("result")[1],
    ];
    let operation = || {
        let value = coherence::<$real>(
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.x.slice() },
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.y.slice() },
            a.rate,
            // SAFETY: run checked this region and all its aliases before the operation.
            unsafe { a.window.slice() },
            WelchOptions {
                overlap: a.overlap,
                detrend: choice(a.detrend, &[Detrend::None, Detrend::Constant], "detrend")?,
                scaling: choice(a.scaling, &[Scaling::Density, Scaling::Spectrum], "scaling")?,
            },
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
}

request! {
pub struct $CrossScratchLenArgs {
    pub n: usize,
    pub result: Buffer<usize>,
}
}
c_export! {
pub unsafe extern "C" fn $rm_spectralest_cross_spectrum_scratch_len(
    a: $CrossScratchLenArgs,
    detail: *mut Detail,
) -> i32 {
    let regions = [a.result.regions("result")[0], a.result.regions("result")[1]];
    let operation = || {
        let value = cross_spectrum_scratch_len::<$real>(a.n).ok_or(
            ricemath_spectral_est::Error::Overflow { function: "cross_spectrum_scratch_len" },
        )?;
        // SAFETY: run checked the result region before the operation.
        unsafe { a.result.set(value) }
    };
    // SAFETY: run validates all regions before it calls the operation.
    unsafe { run(detail, regions, operation) }
}
}

    };
}
precision!(
    f64,
    CosineWindowArgs,
    PolarArgs,
    KaiserArgs,
    CoherentGainArgs,
    NoiseBandwidthArgs,
    DpssArgs,
    WelchArgs,
    WelchUArgs,
    StftArgs,
    IstftArgs,
    AnalyticSignalArgs,
    StftUArgs,
    AnalyticSignalUArgs,
    MultitaperArgs,
    MultitaperAdaptiveArgs,
    MultitaperFTestArgs,
    MultitaperUArgs,
    LombScargleArgs,
    FastScratchLenArgs,
    LombScargleFastArgs,
    LombScargleUArgs,
    FalseAlarmProbabilityArgs,
    ToneFrequencyArgs,
    ToneFrequencyUArgs,
    NaffArgs,
    WelchStreamArgs,
    PeriodogramArgs,
    CrossArgs,
    CoherenceArgs,
    CrossScratchLenArgs,
    rm_spectralest_cosine_window,
    rm_spectralest_polar,
    rm_spectralest_kaiser,
    rm_spectralest_coherent_gain,
    rm_spectralest_noise_bandwidth,
    rm_spectralest_dpss,
    rm_spectralest_welch,
    rm_spectralest_welch_u,
    rm_spectralest_stft,
    rm_spectralest_istft,
    rm_spectralest_analytic_signal,
    rm_spectralest_stft_u,
    rm_spectralest_analytic_signal_u,
    rm_spectralest_multitaper,
    rm_spectralest_multitaper_adaptive,
    rm_spectralest_multitaper_f_test,
    rm_spectralest_multitaper_u,
    rm_spectralest_lomb_scargle,
    rm_spectralest_fast_scratch_len,
    rm_spectralest_lomb_scargle_fast,
    rm_spectralest_lomb_scargle_u,
    rm_spectralest_false_alarm_probability,
    rm_spectralest_tone_frequency,
    rm_spectralest_tone_frequency_u,
    rm_spectralest_naff,
    rm_spectralest_welch_new,
    rm_spectralest_welch_push,
    rm_spectralest_welch_finish,
    rm_spectralest_periodogram,
    rm_spectralest_cross_spectrum,
    rm_spectralest_coherence,
    rm_spectralest_transfer_h1,
    rm_spectralest_transfer_h2,
    rm_spectralest_cross_spectrum_scratch_len
);
precision!(
    f32,
    CosineWindowArgsF32,
    PolarArgsF32,
    KaiserArgsF32,
    CoherentGainArgsF32,
    NoiseBandwidthArgsF32,
    DpssArgsF32,
    WelchArgsF32,
    WelchUArgsF32,
    StftArgsF32,
    IstftArgsF32,
    AnalyticSignalArgsF32,
    StftUArgsF32,
    AnalyticSignalUArgsF32,
    MultitaperArgsF32,
    MultitaperAdaptiveArgsF32,
    MultitaperFTestArgsF32,
    MultitaperUArgsF32,
    LombScargleArgsF32,
    FastScratchLenArgsF32,
    LombScargleFastArgsF32,
    LombScargleUArgsF32,
    FalseAlarmProbabilityArgsF32,
    ToneFrequencyArgsF32,
    ToneFrequencyUArgsF32,
    NaffArgsF32,
    WelchStreamArgsF32,
    PeriodogramArgsF32,
    CrossArgsF32,
    CoherenceArgsF32,
    CrossScratchLenArgsF32,
    rm_spectralest_cosine_window_f32,
    rm_spectralest_polar_f32,
    rm_spectralest_kaiser_f32,
    rm_spectralest_coherent_gain_f32,
    rm_spectralest_noise_bandwidth_f32,
    rm_spectralest_dpss_f32,
    rm_spectralest_welch_f32,
    rm_spectralest_welch_u_f32,
    rm_spectralest_stft_f32,
    rm_spectralest_istft_f32,
    rm_spectralest_analytic_signal_f32,
    rm_spectralest_stft_u_f32,
    rm_spectralest_analytic_signal_u_f32,
    rm_spectralest_multitaper_f32,
    rm_spectralest_multitaper_adaptive_f32,
    rm_spectralest_multitaper_f_test_f32,
    rm_spectralest_multitaper_u_f32,
    rm_spectralest_lomb_scargle_f32,
    rm_spectralest_fast_scratch_len_f32,
    rm_spectralest_lomb_scargle_fast_f32,
    rm_spectralest_lomb_scargle_u_f32,
    rm_spectralest_false_alarm_probability_f32,
    rm_spectralest_tone_frequency_f32,
    rm_spectralest_tone_frequency_u_f32,
    rm_spectralest_naff_f32,
    rm_spectralest_welch_new_f32,
    rm_spectralest_welch_push_f32,
    rm_spectralest_welch_finish_f32,
    rm_spectralest_periodogram_f32,
    rm_spectralest_cross_spectrum_f32,
    rm_spectralest_coherence_f32,
    rm_spectralest_transfer_h1_f32,
    rm_spectralest_transfer_h2_f32,
    rm_spectralest_cross_spectrum_scratch_len_f32
);

//! Shared adapters compare C calls with direct Rust calls.
pub(crate) use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, Error, LombScargle, LombScargleUncertainty,
    MultitaperUncertainty, Polar, Scaling, Symmetry, Tapers, Weighting, Welch, WelchOptions,
    WelchUncertainty,
};
use ricemath_spectral_est_capi as c;
#[cfg(test)]
pub(crate) fn view<T>(x: &[T]) -> c::View<T> {
    c::View {
        data: x.as_ptr(),
        len: x.len(),
    }
}
#[cfg(test)]
pub(crate) fn buffer<T>(x: &mut [T], stage: &mut [T]) -> c::Buffer<T> {
    assert_eq!(x.len(), stage.len());
    c::Buffer {
        data: x.as_mut_ptr(),
        len: x.len(),
        staging: stage.as_mut_ptr(),
    }
}
/// Float dispatch for the two C precisions.
pub(crate) trait Float: ricemath_spectral_est::Float {
    fn cosine_window(
        window: CosineWindow,
        symmetry: Symmetry,
        out: &mut [Self],
    ) -> Result<(), Error>;
    fn polar(value: Complex<Self>, variance: ComplexVariance<Self>) -> Result<Polar<Self>, Error>;
    fn kaiser(beta: Self, out: &mut [Self]) -> Result<(), Error>;
    fn coherent_gain(window: &[Self]) -> Result<Self, Error>;
    fn noise_bandwidth(window: &[Self]) -> Result<Self, Error>;
    fn dpss(
        half_bandwidth: Self,
        count: usize,
        out: &mut [Self],
        ratios: &mut [Self],
        work: &mut [f64],
    ) -> Result<(), Error>;
    fn welch(
        x: &[Self],
        rate: Self,
        window: &[Self],
        options: WelchOptions,
        power: &mut [Self],
        scratch: &mut [Self],
    ) -> Result<(), Error>;
    fn welch_u(
        x: &[Self],
        std_dev: &[Self],
        rate: Self,
        window: &[Self],
        options: WelchOptions,
        power: &mut [Self],
        uncertainty: WelchUncertainty<'_, Self>,
        scratch: &mut [Self],
    ) -> Result<(), Error>;
    fn stft(
        x: &[Self],
        window: &[Self],
        hop: usize,
        out: &mut [Complex<Self>],
        scratch: &mut [Complex<Self>],
    ) -> Result<usize, Error>;
    fn istft(
        x: &[Complex<Self>],
        window: &[Self],
        hop: usize,
        out: &mut [Self],
        scratch: &mut [Complex<Self>],
    ) -> Result<usize, Error>;
    fn analytic_signal(
        x: &[Self],
        out: &mut [Complex<Self>],
        scratch: &mut [Complex<Self>],
    ) -> Result<(), Error>;
    fn stft_u(
        x: &[Self],
        std_dev: &[Self],
        window: &[Self],
        hop: usize,
        out: &mut [Complex<Self>],
        variance: &mut [ComplexVariance<Self>],
        scratch: &mut [Complex<Self>],
    ) -> Result<usize, Error>;
    fn analytic_signal_u(
        x: &[Self],
        std_dev: &[Self],
        out: &mut [Complex<Self>],
        variance: &mut [ComplexVariance<Self>],
        scratch: &mut [Complex<Self>],
    ) -> Result<(), Error>;
    fn multitaper(
        x: &[Self],
        rate: Self,
        tapers: Tapers<Self>,
        power: &mut [Self],
        scratch: &mut [f64],
    ) -> Result<(), Error>;
    fn multitaper_adaptive(
        x: &[Self],
        rate: Self,
        tapers: Tapers<Self>,
        power: &mut [Self],
        scratch: &mut [f64],
    ) -> Result<(), Error>;
    fn multitaper_f_test(
        x: &[Self],
        rate: Self,
        tapers: Tapers<Self>,
        f: &mut [Self],
        scratch: &mut [f64],
    ) -> Result<(), Error>;
    fn multitaper_u(
        x: &[Self],
        std_dev: &[Self],
        rate: Self,
        tapers: Tapers<Self>,
        weighting: Weighting,
        power: &mut [Self],
        uncertainty: MultitaperUncertainty<'_, Self>,
        scratch: &mut [f64],
    ) -> Result<(), Error>;
    fn lomb_scargle(
        t: &[Self],
        y: &[Self],
        std_dev: &[Self],
        frequencies: &[Self],
        options: LombScargle,
        power: &mut [Self],
    ) -> Result<(), Error>;
    fn lomb_scargle_fast(
        t: &[Self],
        y: &[Self],
        std_dev: &[Self],
        frequencies: &[Self],
        options: LombScargle,
        power: &mut [Self],
        scratch: &mut [f64],
    ) -> Result<(), Error>;
    fn lomb_scargle_u(
        t: &[Self],
        y: &[Self],
        std_dev: &[Self],
        frequencies: &[Self],
        options: LombScargle,
        power: &mut [Self],
        uncertainty: LombScargleUncertainty<'_, Self>,
    ) -> Result<(), Error>;
    fn false_alarm_probability(
        power: Self,
        samples: usize,
        options: LombScargle,
    ) -> Result<Self, Error>;
    fn tone_frequency(x: &[Complex<Self>], work: &mut [Complex<Self>]) -> Result<Self, Error>;
    fn tone_frequency_u(
        x: &[Complex<Self>],
        std_dev: &[Complex<Self>],
        work: &mut [Complex<Self>],
    ) -> Result<(Self, Self), Error>;
    fn naff(
        x: &[Complex<Self>],
        count: usize,
        out: &mut [Self],
        work: &mut [Complex<Self>],
    ) -> Result<(), Error>;
}
impl Float for f64 {
    fn cosine_window(
        window: CosineWindow,
        symmetry: Symmetry,
        out: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let expected = ricemath_spectral_est::cosine_window(window, symmetry, out);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_cosine_window(
                c::CosineWindowArgs {
                    window: match window {
                        CosineWindow::Rectangular => 0,
                        CosineWindow::Hann => 1,
                        CosineWindow::Hamming => 2,
                        CosineWindow::Blackman => 3,
                        CosineWindow::BlackmanHarris => 4,
                        CosineWindow::FlatTop => 5,
                        _ => 999,
                    },
                    symmetry: match symmetry {
                        Symmetry::Symmetric => 0,
                        Symmetry::Periodic => 1,
                    },
                    out: buffer(&mut c_out, &mut stage_out),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
            }
        }
        expected
    }
    fn polar(value: Complex<f64>, variance: ComplexVariance<f64>) -> Result<Polar<f64>, Error> {
        let mut result = [Polar {
            amplitude: 0.0,
            amplitude_std_dev: 0.0,
            phase: 0.0,
            phase_std_dev: 0.0,
        }];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::polar(value, variance);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_polar(
                c::PolarArgs {
                    value: value,
                    variance: variance,
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(
                    format!("{:?}", result[0]),
                    format!(
                        "{:?}",
                        Polar {
                            amplitude: 0.0,
                            amplitude_std_dev: 0.0,
                            phase: 0.0,
                            phase_std_dev: 0.0
                        }
                    )
                );
            }
        }
        expected
    }
    fn kaiser(beta: f64, out: &mut [f64]) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let expected = ricemath_spectral_est::kaiser(beta, out);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_kaiser(
                c::KaiserArgs {
                    beta: beta,
                    out: buffer(&mut c_out, &mut stage_out),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
            }
        }
        expected
    }
    fn coherent_gain(window: &[f64]) -> Result<f64, Error> {
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::coherent_gain(window);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_coherent_gain(
                c::CoherentGainArgs {
                    window: view(window),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn noise_bandwidth(window: &[f64]) -> Result<f64, Error> {
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::noise_bandwidth(window);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_noise_bandwidth(
                c::NoiseBandwidthArgs {
                    window: view(window),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn dpss(
        half_bandwidth: f64,
        count: usize,
        out: &mut [f64],
        ratios: &mut [f64],
        work: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_ratios = ratios.to_vec();
        let old_ratios = c_ratios.clone();
        let mut stage_ratios = c_ratios.clone();
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let expected = ricemath_spectral_est::dpss(half_bandwidth, count, out, ratios, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_dpss(
                c::DpssArgs {
                    half_bandwidth: half_bandwidth,
                    count: count,
                    out: buffer(&mut c_out, &mut stage_out),
                    ratios: buffer(&mut c_ratios, &mut stage_ratios),
                    work: buffer(&mut c_work, &mut stage_work),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_ratios), format!("{:?}", ratios));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_ratios), format!("{:?}", old_ratios));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
            }
        }
        expected
    }
    fn welch(
        x: &[f64],
        rate: f64,
        window: &[f64],
        options: WelchOptions,
        power: &mut [f64],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::welch(x, rate, window, options, power, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_welch(
                c::WelchArgs {
                    x: view(x),
                    rate: rate,
                    window: view(window),
                    overlap: options.overlap,
                    detrend: match options.detrend {
                        Detrend::None => 0,
                        Detrend::Constant => 1,
                    },
                    scaling: match options.scaling {
                        Scaling::Density => 0,
                        Scaling::Spectrum => 1,
                    },
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn welch_u(
        x: &[f64],
        std_dev: &[f64],
        rate: f64,
        window: &[f64],
        options: WelchOptions,
        power: &mut [f64],
        uncertainty: WelchUncertainty<'_, f64>,
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_uncertainty_std_dev = uncertainty.std_dev.to_vec();
        let old_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut stage_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut c_bias = uncertainty.bias.to_vec();
        let old_bias = c_bias.clone();
        let mut stage_bias = c_bias.clone();
        let mut c_degrees_of_freedom = uncertainty.degrees_of_freedom.to_vec();
        let old_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut stage_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::welch_u(
            x,
            std_dev,
            rate,
            window,
            options,
            power,
            WelchUncertainty {
                std_dev: &mut *uncertainty.std_dev,
                bias: &mut *uncertainty.bias,
                degrees_of_freedom: &mut *uncertainty.degrees_of_freedom,
            },
            scratch,
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_welch_u(
                c::WelchUArgs {
                    x: view(x),
                    std_dev: view(std_dev),
                    rate: rate,
                    window: view(window),
                    overlap: options.overlap,
                    detrend: match options.detrend {
                        Detrend::None => 0,
                        Detrend::Constant => 1,
                    },
                    scaling: match options.scaling {
                        Scaling::Density => 0,
                        Scaling::Spectrum => 1,
                    },
                    power: buffer(&mut c_power, &mut stage_power),
                    uncertainty_std_dev: buffer(
                        &mut c_uncertainty_std_dev,
                        &mut stage_uncertainty_std_dev,
                    ),
                    bias: buffer(&mut c_bias, &mut stage_bias),
                    degrees_of_freedom: buffer(
                        &mut c_degrees_of_freedom,
                        &mut stage_degrees_of_freedom,
                    ),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", uncertainty.std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", uncertainty.bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", uncertainty.degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", old_uncertainty_std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", old_bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", old_degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn stft(
        x: &[f64],
        window: &[f64],
        hop: usize,
        out: &mut [Complex<f64>],
        scratch: &mut [Complex<f64>],
    ) -> Result<usize, Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let mut result = [0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::stft(x, window, hop, out, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_stft(
                c::StftArgs {
                    x: view(x),
                    window: view(window),
                    hop: hop,
                    out: buffer(&mut c_out, &mut stage_out),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
            }
        }
        expected
    }
    fn istft(
        x: &[Complex<f64>],
        window: &[f64],
        hop: usize,
        out: &mut [f64],
        scratch: &mut [Complex<f64>],
    ) -> Result<usize, Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let mut result = [0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::istft(x, window, hop, out, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_istft(
                c::IstftArgs {
                    x: view(x),
                    window: view(window),
                    hop: hop,
                    out: buffer(&mut c_out, &mut stage_out),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
            }
        }
        expected
    }
    fn analytic_signal(
        x: &[f64],
        out: &mut [Complex<f64>],
        scratch: &mut [Complex<f64>],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::analytic_signal(x, out, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_analytic_signal(
                c::AnalyticSignalArgs {
                    x: view(x),
                    out: buffer(&mut c_out, &mut stage_out),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn stft_u(
        x: &[f64],
        std_dev: &[f64],
        window: &[f64],
        hop: usize,
        out: &mut [Complex<f64>],
        variance: &mut [ComplexVariance<f64>],
        scratch: &mut [Complex<f64>],
    ) -> Result<usize, Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_variance = variance.to_vec();
        let old_variance = c_variance.clone();
        let mut stage_variance = c_variance.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let mut result = [0];
        let mut result_stage = result;
        let expected =
            ricemath_spectral_est::stft_u(x, std_dev, window, hop, out, variance, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_stft_u(
                c::StftUArgs {
                    x: view(x),
                    std_dev: view(std_dev),
                    window: view(window),
                    hop: hop,
                    out: buffer(&mut c_out, &mut stage_out),
                    variance: buffer(&mut c_variance, &mut stage_variance),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", old_variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
            }
        }
        expected
    }
    fn analytic_signal_u(
        x: &[f64],
        std_dev: &[f64],
        out: &mut [Complex<f64>],
        variance: &mut [ComplexVariance<f64>],
        scratch: &mut [Complex<f64>],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_variance = variance.to_vec();
        let old_variance = c_variance.clone();
        let mut stage_variance = c_variance.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::analytic_signal_u(x, std_dev, out, variance, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_analytic_signal_u(
                c::AnalyticSignalUArgs {
                    x: view(x),
                    std_dev: view(std_dev),
                    out: buffer(&mut c_out, &mut stage_out),
                    variance: buffer(&mut c_variance, &mut stage_variance),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", old_variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper(
        x: &[f64],
        rate: f64,
        tapers: Tapers<f64>,
        power: &mut [f64],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper(x, rate, tapers, power, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper(
                c::MultitaperArgs {
                    x: view(x),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper_adaptive(
        x: &[f64],
        rate: f64,
        tapers: Tapers<f64>,
        power: &mut [f64],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper_adaptive(x, rate, tapers, power, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_adaptive(
                c::MultitaperAdaptiveArgs {
                    x: view(x),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper_f_test(
        x: &[f64],
        rate: f64,
        tapers: Tapers<f64>,
        f: &mut [f64],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_f = f.to_vec();
        let old_f = c_f.clone();
        let mut stage_f = c_f.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper_f_test(x, rate, tapers, f, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_f_test(
                c::MultitaperFTestArgs {
                    x: view(x),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    f: buffer(&mut c_f, &mut stage_f),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_f), format!("{:?}", f));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_f), format!("{:?}", old_f));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper_u(
        x: &[f64],
        std_dev: &[f64],
        rate: f64,
        tapers: Tapers<f64>,
        weighting: Weighting,
        power: &mut [f64],
        uncertainty: MultitaperUncertainty<'_, f64>,
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_uncertainty_std_dev = uncertainty.std_dev.to_vec();
        let old_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut stage_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut c_bias = uncertainty.bias.to_vec();
        let old_bias = c_bias.clone();
        let mut stage_bias = c_bias.clone();
        let mut c_degrees_of_freedom = uncertainty.degrees_of_freedom.to_vec();
        let old_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut stage_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper_u(
            x,
            std_dev,
            rate,
            tapers,
            weighting,
            power,
            MultitaperUncertainty {
                std_dev: &mut *uncertainty.std_dev,
                bias: &mut *uncertainty.bias,
                degrees_of_freedom: &mut *uncertainty.degrees_of_freedom,
            },
            scratch,
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_u(
                c::MultitaperUArgs {
                    x: view(x),
                    std_dev: view(std_dev),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    weighting: match weighting {
                        Weighting::Equal => 0,
                        Weighting::Adaptive => 1,
                    },
                    power: buffer(&mut c_power, &mut stage_power),
                    uncertainty_std_dev: buffer(
                        &mut c_uncertainty_std_dev,
                        &mut stage_uncertainty_std_dev,
                    ),
                    bias: buffer(&mut c_bias, &mut stage_bias),
                    degrees_of_freedom: buffer(
                        &mut c_degrees_of_freedom,
                        &mut stage_degrees_of_freedom,
                    ),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", uncertainty.std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", uncertainty.bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", uncertainty.degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", old_uncertainty_std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", old_bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", old_degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn lomb_scargle(
        t: &[f64],
        y: &[f64],
        std_dev: &[f64],
        frequencies: &[f64],
        options: LombScargle,
        power: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let expected =
            ricemath_spectral_est::lomb_scargle(t, y, std_dev, frequencies, options, power);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_lomb_scargle(
                c::LombScargleArgs {
                    t: view(t),
                    y: view(y),
                    std_dev: view(std_dev),
                    frequencies: view(frequencies),
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    power: buffer(&mut c_power, &mut stage_power),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
            }
        }
        expected
    }
    fn lomb_scargle_fast(
        t: &[f64],
        y: &[f64],
        std_dev: &[f64],
        frequencies: &[f64],
        options: LombScargle,
        power: &mut [f64],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::lomb_scargle_fast(
            t,
            y,
            std_dev,
            frequencies,
            options,
            power,
            scratch,
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_lomb_scargle_fast(
                c::LombScargleFastArgs {
                    t: view(t),
                    y: view(y),
                    std_dev: view(std_dev),
                    frequencies: view(frequencies),
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn lomb_scargle_u(
        t: &[f64],
        y: &[f64],
        std_dev: &[f64],
        frequencies: &[f64],
        options: LombScargle,
        power: &mut [f64],
        uncertainty: LombScargleUncertainty<'_, f64>,
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_uncertainty_std_dev = uncertainty.std_dev.to_vec();
        let old_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut stage_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut c_bias = uncertainty.bias.to_vec();
        let old_bias = c_bias.clone();
        let mut stage_bias = c_bias.clone();
        let expected = ricemath_spectral_est::lomb_scargle_u(
            t,
            y,
            std_dev,
            frequencies,
            options,
            power,
            LombScargleUncertainty {
                std_dev: &mut *uncertainty.std_dev,
                bias: &mut *uncertainty.bias,
            },
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_lomb_scargle_u(
                c::LombScargleUArgs {
                    t: view(t),
                    y: view(y),
                    std_dev: view(std_dev),
                    frequencies: view(frequencies),
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    power: buffer(&mut c_power, &mut stage_power),
                    uncertainty_std_dev: buffer(
                        &mut c_uncertainty_std_dev,
                        &mut stage_uncertainty_std_dev,
                    ),
                    bias: buffer(&mut c_bias, &mut stage_bias),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", uncertainty.std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", uncertainty.bias));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", old_uncertainty_std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", old_bias));
            }
        }
        expected
    }
    fn false_alarm_probability(
        power: f64,
        samples: usize,
        options: LombScargle,
    ) -> Result<f64, Error> {
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::false_alarm_probability(power, samples, options);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_false_alarm_probability(
                c::FalseAlarmProbabilityArgs {
                    power: power,
                    samples: samples,
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn tone_frequency(x: &[Complex<f64>], work: &mut [Complex<f64>]) -> Result<f64, Error> {
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::tone_frequency(x, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_tone_frequency(
                c::ToneFrequencyArgs {
                    x: view(x),
                    work: buffer(&mut c_work, &mut stage_work),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn tone_frequency_u(
        x: &[Complex<f64>],
        std_dev: &[Complex<f64>],
        work: &mut [Complex<f64>],
    ) -> Result<(f64, f64), Error> {
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let mut result = [c::ToneResult {
            frequency: 0.0,
            std_dev: 0.0,
        }];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::tone_frequency_u(x, std_dev, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_tone_frequency_u(
                c::ToneFrequencyUArgs {
                    x: view(x),
                    std_dev: view(std_dev),
                    work: buffer(&mut c_work, &mut stage_work),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    format!("{:?}", (result[0].frequency, result[0].std_dev)),
                    format!("{value:?}")
                );
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
                assert_eq!(
                    format!("{:?}", result[0]),
                    format!(
                        "{:?}",
                        c::ToneResult {
                            frequency: 0.0,
                            std_dev: 0.0
                        }
                    )
                );
            }
        }
        expected
    }
    fn naff(
        x: &[Complex<f64>],
        count: usize,
        out: &mut [f64],
        work: &mut [Complex<f64>],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let expected = ricemath_spectral_est::naff(x, count, out, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_naff(
                c::NaffArgs {
                    x: view(x),
                    count: count,
                    out: buffer(&mut c_out, &mut stage_out),
                    work: buffer(&mut c_work, &mut stage_work),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
            }
        }
        expected
    }
}
impl Float for f32 {
    fn cosine_window(
        window: CosineWindow,
        symmetry: Symmetry,
        out: &mut [f32],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let expected = ricemath_spectral_est::cosine_window(window, symmetry, out);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_cosine_window_f32(
                c::CosineWindowArgsF32 {
                    window: match window {
                        CosineWindow::Rectangular => 0,
                        CosineWindow::Hann => 1,
                        CosineWindow::Hamming => 2,
                        CosineWindow::Blackman => 3,
                        CosineWindow::BlackmanHarris => 4,
                        CosineWindow::FlatTop => 5,
                        _ => 999,
                    },
                    symmetry: match symmetry {
                        Symmetry::Symmetric => 0,
                        Symmetry::Periodic => 1,
                    },
                    out: buffer(&mut c_out, &mut stage_out),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
            }
        }
        expected
    }
    fn polar(value: Complex<f32>, variance: ComplexVariance<f32>) -> Result<Polar<f32>, Error> {
        let mut result = [Polar {
            amplitude: 0.0,
            amplitude_std_dev: 0.0,
            phase: 0.0,
            phase_std_dev: 0.0,
        }];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::polar(value, variance);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_polar_f32(
                c::PolarArgsF32 {
                    value: value,
                    variance: variance,
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(
                    format!("{:?}", result[0]),
                    format!(
                        "{:?}",
                        Polar {
                            amplitude: 0.0,
                            amplitude_std_dev: 0.0,
                            phase: 0.0,
                            phase_std_dev: 0.0
                        }
                    )
                );
            }
        }
        expected
    }
    fn kaiser(beta: f32, out: &mut [f32]) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let expected = ricemath_spectral_est::kaiser(beta, out);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_kaiser_f32(
                c::KaiserArgsF32 {
                    beta: beta,
                    out: buffer(&mut c_out, &mut stage_out),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
            }
        }
        expected
    }
    fn coherent_gain(window: &[f32]) -> Result<f32, Error> {
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::coherent_gain(window);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_coherent_gain_f32(
                c::CoherentGainArgsF32 {
                    window: view(window),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn noise_bandwidth(window: &[f32]) -> Result<f32, Error> {
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::noise_bandwidth(window);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_noise_bandwidth_f32(
                c::NoiseBandwidthArgsF32 {
                    window: view(window),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn dpss(
        half_bandwidth: f32,
        count: usize,
        out: &mut [f32],
        ratios: &mut [f32],
        work: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_ratios = ratios.to_vec();
        let old_ratios = c_ratios.clone();
        let mut stage_ratios = c_ratios.clone();
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let expected = ricemath_spectral_est::dpss(half_bandwidth, count, out, ratios, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_dpss_f32(
                c::DpssArgsF32 {
                    half_bandwidth: half_bandwidth,
                    count: count,
                    out: buffer(&mut c_out, &mut stage_out),
                    ratios: buffer(&mut c_ratios, &mut stage_ratios),
                    work: buffer(&mut c_work, &mut stage_work),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_ratios), format!("{:?}", ratios));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_ratios), format!("{:?}", old_ratios));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
            }
        }
        expected
    }
    fn welch(
        x: &[f32],
        rate: f32,
        window: &[f32],
        options: WelchOptions,
        power: &mut [f32],
        scratch: &mut [f32],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::welch(x, rate, window, options, power, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_welch_f32(
                c::WelchArgsF32 {
                    x: view(x),
                    rate: rate,
                    window: view(window),
                    overlap: options.overlap,
                    detrend: match options.detrend {
                        Detrend::None => 0,
                        Detrend::Constant => 1,
                    },
                    scaling: match options.scaling {
                        Scaling::Density => 0,
                        Scaling::Spectrum => 1,
                    },
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn welch_u(
        x: &[f32],
        std_dev: &[f32],
        rate: f32,
        window: &[f32],
        options: WelchOptions,
        power: &mut [f32],
        uncertainty: WelchUncertainty<'_, f32>,
        scratch: &mut [f32],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_uncertainty_std_dev = uncertainty.std_dev.to_vec();
        let old_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut stage_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut c_bias = uncertainty.bias.to_vec();
        let old_bias = c_bias.clone();
        let mut stage_bias = c_bias.clone();
        let mut c_degrees_of_freedom = uncertainty.degrees_of_freedom.to_vec();
        let old_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut stage_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::welch_u(
            x,
            std_dev,
            rate,
            window,
            options,
            power,
            WelchUncertainty {
                std_dev: &mut *uncertainty.std_dev,
                bias: &mut *uncertainty.bias,
                degrees_of_freedom: &mut *uncertainty.degrees_of_freedom,
            },
            scratch,
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_welch_u_f32(
                c::WelchUArgsF32 {
                    x: view(x),
                    std_dev: view(std_dev),
                    rate: rate,
                    window: view(window),
                    overlap: options.overlap,
                    detrend: match options.detrend {
                        Detrend::None => 0,
                        Detrend::Constant => 1,
                    },
                    scaling: match options.scaling {
                        Scaling::Density => 0,
                        Scaling::Spectrum => 1,
                    },
                    power: buffer(&mut c_power, &mut stage_power),
                    uncertainty_std_dev: buffer(
                        &mut c_uncertainty_std_dev,
                        &mut stage_uncertainty_std_dev,
                    ),
                    bias: buffer(&mut c_bias, &mut stage_bias),
                    degrees_of_freedom: buffer(
                        &mut c_degrees_of_freedom,
                        &mut stage_degrees_of_freedom,
                    ),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", uncertainty.std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", uncertainty.bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", uncertainty.degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", old_uncertainty_std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", old_bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", old_degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn stft(
        x: &[f32],
        window: &[f32],
        hop: usize,
        out: &mut [Complex<f32>],
        scratch: &mut [Complex<f32>],
    ) -> Result<usize, Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let mut result = [0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::stft(x, window, hop, out, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_stft_f32(
                c::StftArgsF32 {
                    x: view(x),
                    window: view(window),
                    hop: hop,
                    out: buffer(&mut c_out, &mut stage_out),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
            }
        }
        expected
    }
    fn istft(
        x: &[Complex<f32>],
        window: &[f32],
        hop: usize,
        out: &mut [f32],
        scratch: &mut [Complex<f32>],
    ) -> Result<usize, Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let mut result = [0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::istft(x, window, hop, out, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_istft_f32(
                c::IstftArgsF32 {
                    x: view(x),
                    window: view(window),
                    hop: hop,
                    out: buffer(&mut c_out, &mut stage_out),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
            }
        }
        expected
    }
    fn analytic_signal(
        x: &[f32],
        out: &mut [Complex<f32>],
        scratch: &mut [Complex<f32>],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::analytic_signal(x, out, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_analytic_signal_f32(
                c::AnalyticSignalArgsF32 {
                    x: view(x),
                    out: buffer(&mut c_out, &mut stage_out),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn stft_u(
        x: &[f32],
        std_dev: &[f32],
        window: &[f32],
        hop: usize,
        out: &mut [Complex<f32>],
        variance: &mut [ComplexVariance<f32>],
        scratch: &mut [Complex<f32>],
    ) -> Result<usize, Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_variance = variance.to_vec();
        let old_variance = c_variance.clone();
        let mut stage_variance = c_variance.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let mut result = [0];
        let mut result_stage = result;
        let expected =
            ricemath_spectral_est::stft_u(x, std_dev, window, hop, out, variance, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_stft_u_f32(
                c::StftUArgsF32 {
                    x: view(x),
                    std_dev: view(std_dev),
                    window: view(window),
                    hop: hop,
                    out: buffer(&mut c_out, &mut stage_out),
                    variance: buffer(&mut c_variance, &mut stage_variance),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", old_variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
            }
        }
        expected
    }
    fn analytic_signal_u(
        x: &[f32],
        std_dev: &[f32],
        out: &mut [Complex<f32>],
        variance: &mut [ComplexVariance<f32>],
        scratch: &mut [Complex<f32>],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_variance = variance.to_vec();
        let old_variance = c_variance.clone();
        let mut stage_variance = c_variance.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::analytic_signal_u(x, std_dev, out, variance, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_analytic_signal_u_f32(
                c::AnalyticSignalUArgsF32 {
                    x: view(x),
                    std_dev: view(std_dev),
                    out: buffer(&mut c_out, &mut stage_out),
                    variance: buffer(&mut c_variance, &mut stage_variance),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_variance), format!("{:?}", old_variance));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper(
        x: &[f32],
        rate: f32,
        tapers: Tapers<f32>,
        power: &mut [f32],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper(x, rate, tapers, power, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_f32(
                c::MultitaperArgsF32 {
                    x: view(x),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper_adaptive(
        x: &[f32],
        rate: f32,
        tapers: Tapers<f32>,
        power: &mut [f32],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper_adaptive(x, rate, tapers, power, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_adaptive_f32(
                c::MultitaperAdaptiveArgsF32 {
                    x: view(x),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper_f_test(
        x: &[f32],
        rate: f32,
        tapers: Tapers<f32>,
        f: &mut [f32],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_f = f.to_vec();
        let old_f = c_f.clone();
        let mut stage_f = c_f.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper_f_test(x, rate, tapers, f, scratch);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_f_test_f32(
                c::MultitaperFTestArgsF32 {
                    x: view(x),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    f: buffer(&mut c_f, &mut stage_f),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_f), format!("{:?}", f));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_f), format!("{:?}", old_f));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn multitaper_u(
        x: &[f32],
        std_dev: &[f32],
        rate: f32,
        tapers: Tapers<f32>,
        weighting: Weighting,
        power: &mut [f32],
        uncertainty: MultitaperUncertainty<'_, f32>,
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_uncertainty_std_dev = uncertainty.std_dev.to_vec();
        let old_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut stage_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut c_bias = uncertainty.bias.to_vec();
        let old_bias = c_bias.clone();
        let mut stage_bias = c_bias.clone();
        let mut c_degrees_of_freedom = uncertainty.degrees_of_freedom.to_vec();
        let old_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut stage_degrees_of_freedom = c_degrees_of_freedom.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::multitaper_u(
            x,
            std_dev,
            rate,
            tapers,
            weighting,
            power,
            MultitaperUncertainty {
                std_dev: &mut *uncertainty.std_dev,
                bias: &mut *uncertainty.bias,
                degrees_of_freedom: &mut *uncertainty.degrees_of_freedom,
            },
            scratch,
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_multitaper_u_f32(
                c::MultitaperUArgsF32 {
                    x: view(x),
                    std_dev: view(std_dev),
                    rate: rate,
                    half_bandwidth: tapers.half_bandwidth,
                    taper_count: tapers.count,
                    weighting: match weighting {
                        Weighting::Equal => 0,
                        Weighting::Adaptive => 1,
                    },
                    power: buffer(&mut c_power, &mut stage_power),
                    uncertainty_std_dev: buffer(
                        &mut c_uncertainty_std_dev,
                        &mut stage_uncertainty_std_dev,
                    ),
                    bias: buffer(&mut c_bias, &mut stage_bias),
                    degrees_of_freedom: buffer(
                        &mut c_degrees_of_freedom,
                        &mut stage_degrees_of_freedom,
                    ),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", uncertainty.std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", uncertainty.bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", uncertainty.degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", old_uncertainty_std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", old_bias));
                assert_eq!(
                    format!("{:?}", c_degrees_of_freedom),
                    format!("{:?}", old_degrees_of_freedom)
                );
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn lomb_scargle(
        t: &[f32],
        y: &[f32],
        std_dev: &[f32],
        frequencies: &[f32],
        options: LombScargle,
        power: &mut [f32],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let expected =
            ricemath_spectral_est::lomb_scargle(t, y, std_dev, frequencies, options, power);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_lomb_scargle_f32(
                c::LombScargleArgsF32 {
                    t: view(t),
                    y: view(y),
                    std_dev: view(std_dev),
                    frequencies: view(frequencies),
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    power: buffer(&mut c_power, &mut stage_power),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
            }
        }
        expected
    }
    fn lomb_scargle_fast(
        t: &[f32],
        y: &[f32],
        std_dev: &[f32],
        frequencies: &[f32],
        options: LombScargle,
        power: &mut [f32],
        scratch: &mut [f64],
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_scratch = scratch.to_vec();
        let old_scratch = c_scratch.clone();
        let mut stage_scratch = c_scratch.clone();
        let expected = ricemath_spectral_est::lomb_scargle_fast(
            t,
            y,
            std_dev,
            frequencies,
            options,
            power,
            scratch,
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_lomb_scargle_fast_f32(
                c::LombScargleFastArgsF32 {
                    t: view(t),
                    y: view(y),
                    std_dev: view(std_dev),
                    frequencies: view(frequencies),
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    power: buffer(&mut c_power, &mut stage_power),
                    scratch: buffer(&mut c_scratch, &mut stage_scratch),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", scratch));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(format!("{:?}", c_scratch), format!("{:?}", old_scratch));
            }
        }
        expected
    }
    fn lomb_scargle_u(
        t: &[f32],
        y: &[f32],
        std_dev: &[f32],
        frequencies: &[f32],
        options: LombScargle,
        power: &mut [f32],
        uncertainty: LombScargleUncertainty<'_, f32>,
    ) -> Result<(), Error> {
        let mut c_power = power.to_vec();
        let old_power = c_power.clone();
        let mut stage_power = c_power.clone();
        let mut c_uncertainty_std_dev = uncertainty.std_dev.to_vec();
        let old_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut stage_uncertainty_std_dev = c_uncertainty_std_dev.clone();
        let mut c_bias = uncertainty.bias.to_vec();
        let old_bias = c_bias.clone();
        let mut stage_bias = c_bias.clone();
        let expected = ricemath_spectral_est::lomb_scargle_u(
            t,
            y,
            std_dev,
            frequencies,
            options,
            power,
            LombScargleUncertainty {
                std_dev: &mut *uncertainty.std_dev,
                bias: &mut *uncertainty.bias,
            },
        );
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_lomb_scargle_u_f32(
                c::LombScargleUArgsF32 {
                    t: view(t),
                    y: view(y),
                    std_dev: view(std_dev),
                    frequencies: view(frequencies),
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    power: buffer(&mut c_power, &mut stage_power),
                    uncertainty_std_dev: buffer(
                        &mut c_uncertainty_std_dev,
                        &mut stage_uncertainty_std_dev,
                    ),
                    bias: buffer(&mut c_bias, &mut stage_bias),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_power), format!("{:?}", power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", uncertainty.std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", uncertainty.bias));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_power), format!("{:?}", old_power));
                assert_eq!(
                    format!("{:?}", c_uncertainty_std_dev),
                    format!("{:?}", old_uncertainty_std_dev)
                );
                assert_eq!(format!("{:?}", c_bias), format!("{:?}", old_bias));
            }
        }
        expected
    }
    fn false_alarm_probability(
        power: f32,
        samples: usize,
        options: LombScargle,
    ) -> Result<f32, Error> {
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::false_alarm_probability(power, samples, options);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_false_alarm_probability_f32(
                c::FalseAlarmProbabilityArgsF32 {
                    power: power,
                    samples: samples,
                    terms: options.terms,
                    fit_mean: u32::from(options.fit_mean),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn tone_frequency(x: &[Complex<f32>], work: &mut [Complex<f32>]) -> Result<f32, Error> {
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let mut result = [0.0];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::tone_frequency(x, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_tone_frequency_f32(
                c::ToneFrequencyArgsF32 {
                    x: view(x),
                    work: buffer(&mut c_work, &mut stage_work),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
                assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
            }
        }
        expected
    }
    fn tone_frequency_u(
        x: &[Complex<f32>],
        std_dev: &[Complex<f32>],
        work: &mut [Complex<f32>],
    ) -> Result<(f32, f32), Error> {
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let mut result = [c::ToneResult {
            frequency: 0.0,
            std_dev: 0.0,
        }];
        let mut result_stage = result;
        let expected = ricemath_spectral_est::tone_frequency_u(x, std_dev, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_tone_frequency_u_f32(
                c::ToneFrequencyUArgsF32 {
                    x: view(x),
                    std_dev: view(std_dev),
                    work: buffer(&mut c_work, &mut stage_work),
                    result: buffer(&mut result, &mut result_stage),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    format!("{:?}", (result[0].frequency, result[0].std_dev)),
                    format!("{value:?}")
                );
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
                assert_eq!(
                    format!("{:?}", result[0]),
                    format!(
                        "{:?}",
                        c::ToneResult {
                            frequency: 0.0,
                            std_dev: 0.0
                        }
                    )
                );
            }
        }
        expected
    }
    fn naff(
        x: &[Complex<f32>],
        count: usize,
        out: &mut [f32],
        work: &mut [Complex<f32>],
    ) -> Result<(), Error> {
        let mut c_out = out.to_vec();
        let old_out = c_out.clone();
        let mut stage_out = c_out.clone();
        let mut c_work = work.to_vec();
        let old_work = c_work.clone();
        let mut stage_work = c_work.clone();
        let expected = ricemath_spectral_est::naff(x, count, out, work);
        let mut detail = c::Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        };
        // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
        let status = unsafe {
            c::rm_spectralest_naff_f32(
                c::NaffArgsF32 {
                    x: view(x),
                    count: count,
                    out: buffer(&mut c_out, &mut stage_out),
                    work: buffer(&mut c_work, &mut stage_work),
                },
                &mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                let () = value;
                assert_eq!(format!("{:?}", c_out), format!("{:?}", out));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", work));
            }
            Err(error) => {
                let (kind, name) = match error {
                    Error::InvalidInput { name, .. } => (1, name),
                    Error::Length { name, .. } => (2, name),
                    Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(detail.kind, kind);
                assert_eq!(&detail.argument[..name.len()], name.as_bytes());
                assert_eq!(format!("{:?}", c_out), format!("{:?}", old_out));
                assert_eq!(format!("{:?}", c_work), format!("{:?}", old_work));
            }
        }
        expected
    }
}
#[cfg(test)]
pub(crate) fn cosine_window<T: Float>(
    window: CosineWindow,
    symmetry: Symmetry,
    out: &mut [T],
) -> Result<(), Error> {
    T::cosine_window(window, symmetry, out)
}
#[cfg(test)]
pub(crate) fn polar<T: Float>(
    value: Complex<T>,
    variance: ComplexVariance<T>,
) -> Result<Polar<T>, Error> {
    T::polar(value, variance)
}
#[cfg(test)]
pub(crate) fn kaiser<T: Float>(beta: T, out: &mut [T]) -> Result<(), Error> {
    T::kaiser(beta, out)
}
#[cfg(test)]
pub(crate) fn coherent_gain<T: Float>(window: &[T]) -> Result<T, Error> {
    T::coherent_gain(window)
}
#[cfg(test)]
pub(crate) fn noise_bandwidth<T: Float>(window: &[T]) -> Result<T, Error> {
    T::noise_bandwidth(window)
}
#[cfg(test)]
pub(crate) fn dpss<T: Float>(
    half_bandwidth: T,
    count: usize,
    out: &mut [T],
    ratios: &mut [T],
    work: &mut [f64],
) -> Result<(), Error> {
    T::dpss(half_bandwidth, count, out, ratios, work)
}
#[cfg(test)]
pub(crate) fn welch<T: Float>(
    x: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    power: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    T::welch(x, rate, window, options, power, scratch)
}
#[cfg(test)]
pub(crate) fn welch_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    power: &mut [T],
    uncertainty: WelchUncertainty<'_, T>,
    scratch: &mut [T],
) -> Result<(), Error> {
    T::welch_u(
        x,
        std_dev,
        rate,
        window,
        options,
        power,
        uncertainty,
        scratch,
    )
}
#[cfg(test)]
pub(crate) fn stft<T: Float>(
    x: &[T],
    window: &[T],
    hop: usize,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<usize, Error> {
    T::stft(x, window, hop, out, scratch)
}
#[cfg(test)]
pub(crate) fn istft<T: Float>(
    x: &[Complex<T>],
    window: &[T],
    hop: usize,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<usize, Error> {
    T::istft(x, window, hop, out, scratch)
}
#[cfg(test)]
pub(crate) fn analytic_signal<T: Float>(
    x: &[T],
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    T::analytic_signal(x, out, scratch)
}
#[cfg(test)]
pub(crate) fn stft_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    window: &[T],
    hop: usize,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<usize, Error> {
    T::stft_u(x, std_dev, window, hop, out, variance, scratch)
}
#[cfg(test)]
pub(crate) fn analytic_signal_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    T::analytic_signal_u(x, std_dev, out, variance, scratch)
}
#[cfg(test)]
pub(crate) fn multitaper<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    T::multitaper(x, rate, tapers, power, scratch)
}
#[cfg(test)]
pub(crate) fn multitaper_adaptive<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    T::multitaper_adaptive(x, rate, tapers, power, scratch)
}
#[cfg(test)]
pub(crate) fn multitaper_f_test<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    f: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    T::multitaper_f_test(x, rate, tapers, f, scratch)
}
#[cfg(test)]
pub(crate) fn multitaper_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    rate: T,
    tapers: Tapers<T>,
    weighting: Weighting,
    power: &mut [T],
    uncertainty: MultitaperUncertainty<'_, T>,
    scratch: &mut [f64],
) -> Result<(), Error> {
    T::multitaper_u(
        x,
        std_dev,
        rate,
        tapers,
        weighting,
        power,
        uncertainty,
        scratch,
    )
}
#[cfg(test)]
pub(crate) fn lomb_scargle<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
    power: &mut [T],
) -> Result<(), Error> {
    T::lomb_scargle(t, y, std_dev, frequencies, options, power)
}
#[cfg(test)]
pub(crate) fn fast_scratch_len(count: usize, options: LombScargle) -> Result<usize, Error> {
    let expected = ricemath_spectral_est::fast_scratch_len(count, options);
    let mut result = [0];
    let mut stage = [0];
    // SAFETY: Result and staging are separate live arrays.
    let status = unsafe {
        c::rm_spectralest_fast_scratch_len(
            c::FastScratchLenArgs {
                count,
                terms: options.terms,
                fit_mean: u32::from(options.fit_mean),
                result: buffer(&mut result, &mut stage),
            },
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status == 0, expected.is_ok());
    if let Ok(value) = expected {
        assert_eq!(result[0], value);
    }
    expected
}
#[cfg(test)]
pub(crate) fn lomb_scargle_fast<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    T::lomb_scargle_fast(t, y, std_dev, frequencies, options, power, scratch)
}
#[cfg(test)]
pub(crate) fn lomb_scargle_u<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
    power: &mut [T],
    uncertainty: LombScargleUncertainty<'_, T>,
) -> Result<(), Error> {
    T::lomb_scargle_u(t, y, std_dev, frequencies, options, power, uncertainty)
}
#[cfg(test)]
pub(crate) fn false_alarm_probability<T: Float>(
    power: T,
    samples: usize,
    options: LombScargle,
) -> Result<T, Error> {
    T::false_alarm_probability(power, samples, options)
}
#[cfg(test)]
pub(crate) fn tone_frequency<T: Float>(
    x: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    T::tone_frequency(x, work)
}
#[cfg(test)]
pub(crate) fn tone_frequency_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(T, T), Error> {
    T::tone_frequency_u(x, std_dev, work)
}
#[cfg(test)]
pub(crate) fn naff<T: Float>(
    x: &[Complex<T>],
    count: usize,
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    T::naff(x, count, out, work)
}

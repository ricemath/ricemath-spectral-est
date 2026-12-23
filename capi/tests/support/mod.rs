//! Shared adapters compare C calls with direct Rust calls.
use ricemath_spectral_est_capi as c;
pub(crate) use rust::{
    Complex, ComplexVariance, CosineWindow, Detrend, Error, LombScargle, LombScargleUncertainty,
    MultitaperUncertainty, Polar, Scaling, Symmetry, Tapers, Weighting, Welch, WelchOptions,
    WelchUncertainty,
};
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
pub(crate) trait Float: rust::Float {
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
macro_rules! compare_precision {
    ($real:ty, $rm_spectralest_false_alarm_probability:ident, $rm_spectralest_multitaper_adaptive:ident, $rm_spectralest_analytic_signal_u:ident, $rm_spectralest_multitaper_f_test:ident, $rm_spectralest_lomb_scargle_fast:ident, $rm_spectralest_tone_frequency_u:ident, $rm_spectralest_noise_bandwidth:ident, $rm_spectralest_analytic_signal:ident, $rm_spectralest_lomb_scargle_u:ident, $rm_spectralest_tone_frequency:ident, $rm_spectralest_coherent_gain:ident, $rm_spectralest_cosine_window:ident, $rm_spectralest_lomb_scargle:ident, $rm_spectralest_multitaper_u:ident, $FalseAlarmProbabilityArgs:ident, $rm_spectralest_multitaper:ident, $rm_spectralest_welch_u:ident, $MultitaperAdaptiveArgs:ident, $rm_spectralest_kaiser:ident, $rm_spectralest_stft_u:ident, $rm_spectralest_istft:ident, $rm_spectralest_polar:ident, $rm_spectralest_welch:ident, $LombScargleFastArgs:ident, $rm_spectralest_stft:ident, $AnalyticSignalUArgs:ident, $rm_spectralest_dpss:ident, $rm_spectralest_naff:ident, $MultitaperFTestArgs:ident, $AnalyticSignalArgs:ident, $NoiseBandwidthArgs:ident, $ToneFrequencyUArgs:ident, $ToneFrequencyArgs:ident, $CosineWindowArgs:ident, $LombScargleUArgs:ident, $CoherentGainArgs:ident, $LombScargleArgs:ident, $MultitaperUArgs:ident, $MultitaperArgs:ident, $WelchUArgs:ident, $KaiserArgs:ident, $ToneResult:ident, $IstftArgs:ident, $WelchArgs:ident, $StftUArgs:ident, $PolarArgs:ident, $DpssArgs:ident, $StftArgs:ident, $NaffArgs:ident) => {
        impl Float for $real {
            fn cosine_window(
                window: CosineWindow,
                symmetry: Symmetry,
                out: &mut [$real],
            ) -> Result<(), Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let expected = rust::cosine_window(window, symmetry, out);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_cosine_window(
                        c::$CosineWindowArgs {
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
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_out, &out);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                    }
                }
                expected
            }
            fn polar(
                value: Complex<$real>,
                variance: ComplexVariance<$real>,
            ) -> Result<Polar<$real>, Error> {
                let mut result = [Polar {
                    amplitude: 0.0,
                    amplitude_std_dev: 0.0,
                    phase: 0.0,
                    phase_std_dev: 0.0,
                }];
                let mut result_stage = result;
                let expected = rust::polar(value, variance);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_polar(
                        c::$PolarArgs {
                            value,
                            variance,
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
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
            fn kaiser(beta: $real, out: &mut [$real]) -> Result<(), Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let expected = rust::kaiser(beta, out);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_kaiser(
                        c::$KaiserArgs {
                            beta,
                            out: buffer(&mut c_out, &mut stage_out),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_out, &out);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                    }
                }
                expected
            }
            fn coherent_gain(window: &[$real]) -> Result<$real, Error> {
                let mut result = [0.0];
                let mut result_stage = result;
                let expected = rust::coherent_gain(window);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_coherent_gain(
                        c::$CoherentGainArgs {
                            window: view(window),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
                    }
                }
                expected
            }
            fn noise_bandwidth(window: &[$real]) -> Result<$real, Error> {
                let mut result = [0.0];
                let mut result_stage = result;
                let expected = rust::noise_bandwidth(window);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_noise_bandwidth(
                        c::$NoiseBandwidthArgs {
                            window: view(window),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
                    }
                }
                expected
            }
            fn dpss(
                half_bandwidth: $real,
                count: usize,
                out: &mut [$real],
                ratios: &mut [$real],
                work: &mut [f64],
            ) -> Result<(), Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_ratios, old_ratios, mut stage_ratios) = copies(ratios);
                let (mut c_work, old_work, mut stage_work) = copies(work);
                let expected = rust::dpss(half_bandwidth, count, out, ratios, work);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_dpss(
                        c::$DpssArgs {
                            half_bandwidth,
                            count,
                            out: buffer(&mut c_out, &mut stage_out),
                            ratios: buffer(&mut c_ratios, &mut stage_ratios),
                            work: buffer(&mut c_work, &mut stage_work),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_out, &out);
                        same(&c_ratios, &ratios);
                        same(&c_work, &work);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_ratios, &old_ratios);
                        same(&c_work, &old_work);
                    }
                }
                expected
            }
            fn welch(
                x: &[$real],
                rate: $real,
                window: &[$real],
                options: WelchOptions,
                power: &mut [$real],
                scratch: &mut [$real],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::welch(x, rate, window, options, power, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_welch(
                        c::$WelchArgs {
                            x: view(x),
                            rate,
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
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn welch_u(
                x: &[$real],
                std_dev: &[$real],
                rate: $real,
                window: &[$real],
                options: WelchOptions,
                power: &mut [$real],
                uncertainty: WelchUncertainty<'_, $real>,
                scratch: &mut [$real],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (
                    mut c_uncertainty_std_dev,
                    old_uncertainty_std_dev,
                    mut stage_uncertainty_std_dev,
                ) = copies(uncertainty.std_dev);
                let (mut c_bias, old_bias, mut stage_bias) = copies(uncertainty.bias);
                let (
                    mut c_degrees_of_freedom,
                    old_degrees_of_freedom,
                    mut stage_degrees_of_freedom,
                ) = copies(uncertainty.degrees_of_freedom);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::welch_u(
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
                    c::$rm_spectralest_welch_u(
                        c::$WelchUArgs {
                            x: view(x),
                            std_dev: view(std_dev),
                            rate,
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
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_uncertainty_std_dev, &uncertainty.std_dev);
                        same(&c_bias, &uncertainty.bias);
                        same(&c_degrees_of_freedom, &uncertainty.degrees_of_freedom);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_uncertainty_std_dev, &old_uncertainty_std_dev);
                        same(&c_bias, &old_bias);
                        same(&c_degrees_of_freedom, &old_degrees_of_freedom);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn stft(
                x: &[$real],
                window: &[$real],
                hop: usize,
                out: &mut [Complex<$real>],
                scratch: &mut [Complex<$real>],
            ) -> Result<usize, Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let mut result = [0];
                let mut result_stage = result;
                let expected = rust::stft(x, window, hop, out, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_stft(
                        c::$StftArgs {
                            x: view(x),
                            window: view(window),
                            hop,
                            out: buffer(&mut c_out, &mut stage_out),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                        same(&c_out, &out);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_scratch, &old_scratch);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
                    }
                }
                expected
            }
            fn istft(
                x: &[Complex<$real>],
                window: &[$real],
                hop: usize,
                out: &mut [$real],
                scratch: &mut [Complex<$real>],
            ) -> Result<usize, Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let mut result = [0];
                let mut result_stage = result;
                let expected = rust::istft(x, window, hop, out, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_istft(
                        c::$IstftArgs {
                            x: view(x),
                            window: view(window),
                            hop,
                            out: buffer(&mut c_out, &mut stage_out),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                        same(&c_out, &out);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_scratch, &old_scratch);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
                    }
                }
                expected
            }
            fn analytic_signal(
                x: &[$real],
                out: &mut [Complex<$real>],
                scratch: &mut [Complex<$real>],
            ) -> Result<(), Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::analytic_signal(x, out, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_analytic_signal(
                        c::$AnalyticSignalArgs {
                            x: view(x),
                            out: buffer(&mut c_out, &mut stage_out),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_out, &out);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn stft_u(
                x: &[$real],
                std_dev: &[$real],
                window: &[$real],
                hop: usize,
                out: &mut [Complex<$real>],
                variance: &mut [ComplexVariance<$real>],
                scratch: &mut [Complex<$real>],
            ) -> Result<usize, Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_variance, old_variance, mut stage_variance) = copies(variance);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let mut result = [0];
                let mut result_stage = result;
                let expected = rust::stft_u(x, std_dev, window, hop, out, variance, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_stft_u(
                        c::$StftUArgs {
                            x: view(x),
                            std_dev: view(std_dev),
                            window: view(window),
                            hop,
                            out: buffer(&mut c_out, &mut stage_out),
                            variance: buffer(&mut c_variance, &mut stage_variance),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                        same(&c_out, &out);
                        same(&c_variance, &variance);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_variance, &old_variance);
                        same(&c_scratch, &old_scratch);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0));
                    }
                }
                expected
            }
            fn analytic_signal_u(
                x: &[$real],
                std_dev: &[$real],
                out: &mut [Complex<$real>],
                variance: &mut [ComplexVariance<$real>],
                scratch: &mut [Complex<$real>],
            ) -> Result<(), Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_variance, old_variance, mut stage_variance) = copies(variance);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::analytic_signal_u(x, std_dev, out, variance, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_analytic_signal_u(
                        c::$AnalyticSignalUArgs {
                            x: view(x),
                            std_dev: view(std_dev),
                            out: buffer(&mut c_out, &mut stage_out),
                            variance: buffer(&mut c_variance, &mut stage_variance),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_out, &out);
                        same(&c_variance, &variance);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_variance, &old_variance);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn multitaper(
                x: &[$real],
                rate: $real,
                tapers: Tapers<$real>,
                power: &mut [$real],
                scratch: &mut [f64],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::multitaper(x, rate, tapers, power, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_multitaper(
                        c::$MultitaperArgs {
                            x: view(x),
                            rate,
                            half_bandwidth: tapers.half_bandwidth,
                            taper_count: tapers.count,
                            power: buffer(&mut c_power, &mut stage_power),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn multitaper_adaptive(
                x: &[$real],
                rate: $real,
                tapers: Tapers<$real>,
                power: &mut [$real],
                scratch: &mut [f64],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::multitaper_adaptive(x, rate, tapers, power, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_multitaper_adaptive(
                        c::$MultitaperAdaptiveArgs {
                            x: view(x),
                            rate,
                            half_bandwidth: tapers.half_bandwidth,
                            taper_count: tapers.count,
                            power: buffer(&mut c_power, &mut stage_power),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn multitaper_f_test(
                x: &[$real],
                rate: $real,
                tapers: Tapers<$real>,
                f: &mut [$real],
                scratch: &mut [f64],
            ) -> Result<(), Error> {
                let (mut c_f, old_f, mut stage_f) = copies(f);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::multitaper_f_test(x, rate, tapers, f, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_multitaper_f_test(
                        c::$MultitaperFTestArgs {
                            x: view(x),
                            rate,
                            half_bandwidth: tapers.half_bandwidth,
                            taper_count: tapers.count,
                            f: buffer(&mut c_f, &mut stage_f),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_f, &f);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_f, &old_f);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn multitaper_u(
                x: &[$real],
                std_dev: &[$real],
                rate: $real,
                tapers: Tapers<$real>,
                weighting: Weighting,
                power: &mut [$real],
                uncertainty: MultitaperUncertainty<'_, $real>,
                scratch: &mut [f64],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (
                    mut c_uncertainty_std_dev,
                    old_uncertainty_std_dev,
                    mut stage_uncertainty_std_dev,
                ) = copies(uncertainty.std_dev);
                let (mut c_bias, old_bias, mut stage_bias) = copies(uncertainty.bias);
                let (
                    mut c_degrees_of_freedom,
                    old_degrees_of_freedom,
                    mut stage_degrees_of_freedom,
                ) = copies(uncertainty.degrees_of_freedom);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected = rust::multitaper_u(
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
                    c::$rm_spectralest_multitaper_u(
                        c::$MultitaperUArgs {
                            x: view(x),
                            std_dev: view(std_dev),
                            rate,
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
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_uncertainty_std_dev, &uncertainty.std_dev);
                        same(&c_bias, &uncertainty.bias);
                        same(&c_degrees_of_freedom, &uncertainty.degrees_of_freedom);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_uncertainty_std_dev, &old_uncertainty_std_dev);
                        same(&c_bias, &old_bias);
                        same(&c_degrees_of_freedom, &old_degrees_of_freedom);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn lomb_scargle(
                t: &[$real],
                y: &[$real],
                std_dev: &[$real],
                frequencies: &[$real],
                options: LombScargle,
                power: &mut [$real],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let expected = rust::lomb_scargle(t, y, std_dev, frequencies, options, power);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_lomb_scargle(
                        c::$LombScargleArgs {
                            t: view(t),
                            y: view(y),
                            std_dev: view(std_dev),
                            frequencies: view(frequencies),
                            terms: options.terms,
                            fit_mean: u32::from(options.fit_mean),
                            power: buffer(&mut c_power, &mut stage_power),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                    }
                }
                expected
            }
            fn lomb_scargle_fast(
                t: &[$real],
                y: &[$real],
                std_dev: &[$real],
                frequencies: &[$real],
                options: LombScargle,
                power: &mut [$real],
                scratch: &mut [f64],
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (mut c_scratch, old_scratch, mut stage_scratch) = copies(scratch);
                let expected =
                    rust::lomb_scargle_fast(t, y, std_dev, frequencies, options, power, scratch);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_lomb_scargle_fast(
                        c::$LombScargleFastArgs {
                            t: view(t),
                            y: view(y),
                            std_dev: view(std_dev),
                            frequencies: view(frequencies),
                            terms: options.terms,
                            fit_mean: u32::from(options.fit_mean),
                            power: buffer(&mut c_power, &mut stage_power),
                            scratch: buffer(&mut c_scratch, &mut stage_scratch),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_scratch, &scratch);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_scratch, &old_scratch);
                    }
                }
                expected
            }
            fn lomb_scargle_u(
                t: &[$real],
                y: &[$real],
                std_dev: &[$real],
                frequencies: &[$real],
                options: LombScargle,
                power: &mut [$real],
                uncertainty: LombScargleUncertainty<'_, $real>,
            ) -> Result<(), Error> {
                let (mut c_power, old_power, mut stage_power) = copies(power);
                let (
                    mut c_uncertainty_std_dev,
                    old_uncertainty_std_dev,
                    mut stage_uncertainty_std_dev,
                ) = copies(uncertainty.std_dev);
                let (mut c_bias, old_bias, mut stage_bias) = copies(uncertainty.bias);
                let expected = rust::lomb_scargle_u(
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
                    c::$rm_spectralest_lomb_scargle_u(
                        c::$LombScargleUArgs {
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
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_power, &power);
                        same(&c_uncertainty_std_dev, &uncertainty.std_dev);
                        same(&c_bias, &uncertainty.bias);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_power, &old_power);
                        same(&c_uncertainty_std_dev, &old_uncertainty_std_dev);
                        same(&c_bias, &old_bias);
                    }
                }
                expected
            }
            fn false_alarm_probability(
                power: $real,
                samples: usize,
                options: LombScargle,
            ) -> Result<$real, Error> {
                let mut result = [0.0];
                let mut result_stage = result;
                let expected = rust::false_alarm_probability(power, samples, options);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_false_alarm_probability(
                        c::$FalseAlarmProbabilityArgs {
                            power,
                            samples,
                            terms: options.terms,
                            fit_mean: u32::from(options.fit_mean),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
                    }
                }
                expected
            }
            fn tone_frequency(
                x: &[Complex<$real>],
                work: &mut [Complex<$real>],
            ) -> Result<$real, Error> {
                let (mut c_work, old_work, mut stage_work) = copies(work);
                let mut result = [0.0];
                let mut result_stage = result;
                let expected = rust::tone_frequency(x, work);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_tone_frequency(
                        c::$ToneFrequencyArgs {
                            x: view(x),
                            work: buffer(&mut c_work, &mut stage_work),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(format!("{:?}", result[0]), format!("{value:?}"));
                        same(&c_work, &work);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_work, &old_work);
                        assert_eq!(format!("{:?}", result[0]), format!("{:?}", 0.0));
                    }
                }
                expected
            }
            fn tone_frequency_u(
                x: &[Complex<$real>],
                std_dev: &[Complex<$real>],
                work: &mut [Complex<$real>],
            ) -> Result<($real, $real), Error> {
                let (mut c_work, old_work, mut stage_work) = copies(work);
                let mut result = [c::$ToneResult {
                    frequency: 0.0,
                    std_dev: 0.0,
                }];
                let mut result_stage = result;
                let expected = rust::tone_frequency_u(x, std_dev, work);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_tone_frequency_u(
                        c::$ToneFrequencyUArgs {
                            x: view(x),
                            std_dev: view(std_dev),
                            work: buffer(&mut c_work, &mut stage_work),
                            result: buffer(&mut result, &mut result_stage),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        assert_eq!(
                            format!("{:?}", (result[0].frequency, result[0].std_dev)),
                            format!("{value:?}")
                        );
                        same(&c_work, &work);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_work, &old_work);
                        assert_eq!(
                            format!("{:?}", result[0]),
                            format!(
                                "{:?}",
                                c::$ToneResult {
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
                x: &[Complex<$real>],
                count: usize,
                out: &mut [$real],
                work: &mut [Complex<$real>],
            ) -> Result<(), Error> {
                let (mut c_out, old_out, mut stage_out) = copies(out);
                let (mut c_work, old_work, mut stage_work) = copies(work);
                let expected = rust::naff(x, count, out, work);
                let mut detail = c::Detail {
                    kind: 0,
                    argument: [0; 64],
                    reason: [0; 256],
                };
                // SAFETY: All arrays are initialized, alive and separate, with matching staging lengths.
                let status = unsafe {
                    c::$rm_spectralest_naff(
                        c::$NaffArgs {
                            x: view(x),
                            count,
                            out: buffer(&mut c_out, &mut stage_out),
                            work: buffer(&mut c_work, &mut stage_work),
                        },
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0, "{detail:?}");
                        let () = value;
                        same(&c_out, &out);
                        same(&c_work, &work);
                    }
                    Err(error) => {
                        check_error(error, status, &detail);
                        same(&c_out, &old_out);
                        same(&c_work, &old_work);
                    }
                }
                expected
            }
        }
    };
}
compare_precision!(
    f64,
    rm_spectralest_false_alarm_probability,
    rm_spectralest_multitaper_adaptive,
    rm_spectralest_analytic_signal_u,
    rm_spectralest_multitaper_f_test,
    rm_spectralest_lomb_scargle_fast,
    rm_spectralest_tone_frequency_u,
    rm_spectralest_noise_bandwidth,
    rm_spectralest_analytic_signal,
    rm_spectralest_lomb_scargle_u,
    rm_spectralest_tone_frequency,
    rm_spectralest_coherent_gain,
    rm_spectralest_cosine_window,
    rm_spectralest_lomb_scargle,
    rm_spectralest_multitaper_u,
    FalseAlarmProbabilityArgs,
    rm_spectralest_multitaper,
    rm_spectralest_welch_u,
    MultitaperAdaptiveArgs,
    rm_spectralest_kaiser,
    rm_spectralest_stft_u,
    rm_spectralest_istft,
    rm_spectralest_polar,
    rm_spectralest_welch,
    LombScargleFastArgs,
    rm_spectralest_stft,
    AnalyticSignalUArgs,
    rm_spectralest_dpss,
    rm_spectralest_naff,
    MultitaperFTestArgs,
    AnalyticSignalArgs,
    NoiseBandwidthArgs,
    ToneFrequencyUArgs,
    ToneFrequencyArgs,
    CosineWindowArgs,
    LombScargleUArgs,
    CoherentGainArgs,
    LombScargleArgs,
    MultitaperUArgs,
    MultitaperArgs,
    WelchUArgs,
    KaiserArgs,
    ToneResult,
    IstftArgs,
    WelchArgs,
    StftUArgs,
    PolarArgs,
    DpssArgs,
    StftArgs,
    NaffArgs
);
compare_precision!(
    f32,
    rm_spectralest_false_alarm_probability_f32,
    rm_spectralest_multitaper_adaptive_f32,
    rm_spectralest_analytic_signal_u_f32,
    rm_spectralest_multitaper_f_test_f32,
    rm_spectralest_lomb_scargle_fast_f32,
    rm_spectralest_tone_frequency_u_f32,
    rm_spectralest_noise_bandwidth_f32,
    rm_spectralest_analytic_signal_f32,
    rm_spectralest_lomb_scargle_u_f32,
    rm_spectralest_tone_frequency_f32,
    rm_spectralest_coherent_gain_f32,
    rm_spectralest_cosine_window_f32,
    rm_spectralest_lomb_scargle_f32,
    rm_spectralest_multitaper_u_f32,
    FalseAlarmProbabilityArgsF32,
    rm_spectralest_multitaper_f32,
    rm_spectralest_welch_u_f32,
    MultitaperAdaptiveArgsF32,
    rm_spectralest_kaiser_f32,
    rm_spectralest_stft_u_f32,
    rm_spectralest_istft_f32,
    rm_spectralest_polar_f32,
    rm_spectralest_welch_f32,
    LombScargleFastArgsF32,
    rm_spectralest_stft_f32,
    AnalyticSignalUArgsF32,
    rm_spectralest_dpss_f32,
    rm_spectralest_naff_f32,
    MultitaperFTestArgsF32,
    AnalyticSignalArgsF32,
    NoiseBandwidthArgsF32,
    ToneFrequencyUArgsF32,
    ToneFrequencyArgsF32,
    CosineWindowArgsF32,
    LombScargleUArgsF32,
    CoherentGainArgsF32,
    LombScargleArgsF32,
    MultitaperUArgsF32,
    MultitaperArgsF32,
    WelchUArgsF32,
    KaiserArgsF32,
    ToneResultF32,
    IstftArgsF32,
    WelchArgsF32,
    StftUArgsF32,
    PolarArgsF32,
    DpssArgsF32,
    StftArgsF32,
    NaffArgsF32
);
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
    let expected = rust::fast_scratch_len(count, options);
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

#[cfg(test)]
fn same<A: core::fmt::Debug, B: core::fmt::Debug>(a: &A, b: &B) {
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}
#[cfg(test)]
fn check_error(error: Error, status: i32, detail: &c::Detail) {
    let (kind, name) = match error {
        Error::InvalidInput { name, .. } => (1, name),
        Error::Length { name, .. } => (2, name),
        Error::Overflow { function } => (3, function),
        _ => (5, "internal"),
    };
    assert_eq!(status, kind);
    assert_eq!(detail.kind, kind);
    assert_eq!(&detail.argument[..name.len()], name.as_bytes());
    assert_ne!(detail.reason[0], 0);
}

#[cfg(test)]
fn copies<T: Copy>(values: &[T]) -> (Vec<T>, Vec<T>, Vec<T>) {
    (values.to_vec(), values.to_vec(), values.to_vec())
}

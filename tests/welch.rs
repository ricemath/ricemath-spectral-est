//! Fixture, streaming, and uncertainty checks for Welch spectra.
#[cfg(test)]
mod common;

use ricemath_spectral_est::{
    CosineWindow, Detrend, Error, Float, Scaling, Symmetry, Welch, WelchOptions, WelchUncertainty,
    cosine_window, welch, welch_u,
};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("welch") {
        let rate = T::from_f64(row.args[0].parse().unwrap());
        let n: usize = row.args[1].parse().unwrap();
        let options = WelchOptions {
            overlap: row.args[2].parse().unwrap(),
            detrend: if row.args[4] == "none" {
                Detrend::None
            } else {
                Detrend::Constant
            },
            scaling: if row.args[5] == "density" {
                Scaling::Density
            } else {
                Scaling::Spectrum
            },
        };
        let mut window = vec![T::ZERO; n];
        let kind = if row.args[3] == "hann" {
            CosineWindow::Hann
        } else {
            CosineWindow::Rectangular
        };
        cosine_window(kind, Symmetry::Periodic, &mut window).unwrap();
        let x: Vec<T> = common::list::<f64>(row.args[6])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut power = vec![T::ZERO; n / 2 + 1];
        welch(
            &x,
            rate,
            &window,
            options,
            &mut power,
            &mut vec![T::ZERO; 7 * n],
        )
        .unwrap();
        let expected = common::list::<f64>(row.value);
        assert_eq!(expected.len(), 2 * power.len());
        let limit = 64.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (k, (got, want)) in power.iter().zip(&expected[power.len()..]).enumerate() {
            assert!(
                (got.to_f64() - want).abs() <= limit,
                "{:?}: bin {k}, {got} != {want}",
                row.args
            );
            let frequency = rate.to_f64() * f64::from(u32::try_from(k).unwrap())
                / f64::from(u32::try_from(n).unwrap());
            assert!((frequency - expected[k]).abs() <= limit);
        }
    }
}

#[test]
fn fixtures_f64() {
    replay::<f64>();
}

#[test]
fn fixtures_f32() {
    replay::<f32>();
}

#[cfg(test)]
fn stream_properties<T: Float>() {
    for n in [1, 2, 3, 7, 11, 23] {
        let x: Vec<T> = (0..(4 * n + 3))
            .map(|i| T::from_f64((f64::from(u32::try_from(i).unwrap()) * 0.73).sin() + 0.3))
            .collect();
        let mut window = vec![T::ZERO; n];
        cosine_window(CosineWindow::Hamming, Symmetry::Periodic, &mut window).unwrap();
        for overlap in [0, n / 2, n - 1] {
            for detrend in [Detrend::None, Detrend::Constant] {
                for scaling in [Scaling::Density, Scaling::Spectrum] {
                    let options = WelchOptions {
                        overlap,
                        detrend,
                        scaling,
                    };
                    let mut batch = vec![T::ZERO; n / 2 + 1];
                    welch(
                        &x,
                        T::from_f64(3.0),
                        &window,
                        options,
                        &mut batch,
                        &mut vec![T::ZERO; 7 * n],
                    )
                    .unwrap();
                    for block in [1, 2, n + 1, x.len()] {
                        let mut out = vec![T::ZERO; batch.len() + 1];
                        *out.last_mut().unwrap() = T::from_f64(42.0);
                        let mut scratch = vec![T::ZERO; 7 * n];
                        let mut state =
                            Welch::new(T::from_f64(3.0), &window, options, &mut out, &mut scratch)
                                .unwrap();
                        state.push(&[]).unwrap();
                        for chunk in x.chunks(block) {
                            state.push(chunk).unwrap();
                        }
                        assert_eq!(state.finish().unwrap(), 1 + (x.len() - n) / (n - overlap));
                        assert_eq!(out[..batch.len()], batch);
                        assert_eq!(out[batch.len()], T::from_f64(42.0));
                    }
                }
            }
        }
    }
}

#[test]
fn blocks_have_the_same_bits_as_batch_at_other_sizes() {
    stream_properties::<f64>();
    stream_properties::<f32>();
}

#[cfg(test)]
fn named<T: core::fmt::Debug>(result: Result<T, Error>, argument: &str) {
    let error = result.unwrap_err();
    assert!(error.to_string().contains(argument), "{error}");
}

#[test]
fn invalid_inputs_name_arguments_and_leave_power_unchanged() {
    let mut out = [42.0; 3];
    let mut scratch = [0.0; 12];
    let options = WelchOptions::default();
    for rate in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        named(
            welch(&[1.0; 4], rate, &[1.0; 4], options, &mut out, &mut scratch),
            "rate",
        );
    }
    for window in [&[][..], &[0.0; 4], &[f64::NAN; 4], &[f64::INFINITY; 4]] {
        named(
            welch(&[1.0; 4], 1.0, window, options, &mut out, &mut scratch),
            "window",
        );
    }
    named(
        welch(&[1.0; 3], 1.0, &[1.0; 4], options, &mut out, &mut scratch),
        "x",
    );
    named(
        welch(
            &[f64::NAN; 4],
            1.0,
            &[1.0; 4],
            options,
            &mut out,
            &mut scratch,
        ),
        "x",
    );
    named(
        welch(
            &[1.0; 4],
            1.0,
            &[1.0; 4],
            WelchOptions {
                overlap: 4,
                ..options
            },
            &mut out,
            &mut scratch,
        ),
        "overlap",
    );
    named(
        welch(&[1.0; 4], 1.0, &[1.0; 4], options, &mut [], &mut scratch),
        "power",
    );
    named(
        welch(&[1.0; 4], 1.0, &[1.0; 4], options, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [42.0; 3]);
}

#[cfg(test)]
fn uncertain<T: Float>(
    x: &[T],
    sigma: &[T],
    window: &[T],
    options: WelchOptions,
) -> (Vec<T>, Vec<T>, Vec<T>, Vec<T>) {
    let frequencies = window.len() / 2 + 1;
    let mut p = vec![T::ZERO; frequencies];
    let mut u = p.clone();
    let mut bias = p.clone();
    let mut dof = p.clone();
    welch_u(
        x,
        sigma,
        T::from_f64(2.0),
        window,
        options,
        &mut p,
        WelchUncertainty {
            std_dev: &mut u,
            bias: &mut bias,
            degrees_of_freedom: &mut dof,
        },
        &mut vec![T::ZERO; x.len() + 8 * window.len()],
    )
    .unwrap();
    (p, u, bias, dof)
}

#[cfg(test)]
fn value_bits<T: Float>() {
    let x: Vec<T> = (0..19)
        .map(|i| T::from_f64((f64::from(i) * 0.43).cos()))
        .collect();
    let w = [T::ONE; 7];
    for detrend in [Detrend::None, Detrend::Constant] {
        let options = WelchOptions {
            overlap: 5,
            detrend,
            scaling: Scaling::Spectrum,
        };
        let mut p = vec![T::ZERO; 4];
        welch(
            &x,
            T::from_f64(2.0),
            &w,
            options,
            &mut p,
            &mut [T::ZERO; 80],
        )
        .unwrap();
        let (got, u, bias, _) = uncertain(&x, &[T::ZERO], &w, options);
        assert_eq!(got, p);
        assert!(u.iter().chain(&bias).all(|v| *v == T::ZERO));
        let scalar = uncertain(&x, &[T::from_f64(0.03)], &w, options);
        let list = uncertain(&x, &vec![T::from_f64(0.03); x.len()], &w, options);
        assert_eq!(scalar, list);
        assert_eq!(scalar.0, p);
    }
}

#[test]
fn uncertainty_values_have_batch_bits_and_zero_noise_is_zero() {
    value_bits::<f64>();
    value_bits::<f32>();
}

#[test]
fn uncertainty_rejects_invalid_std_dev_and_short_buffers() {
    let options = WelchOptions::default();
    for sigma in [
        vec![],
        vec![0.1; 2],
        vec![-0.1],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.1, 0.1, -0.1, 0.1],
    ] {
        let mut p = [42.0; 3];
        let mut u = [42.0; 3];
        let mut b = [42.0; 3];
        let mut d = [42.0; 3];
        named(
            welch_u(
                &[1.0; 4],
                &sigma,
                1.0,
                &[1.0; 4],
                options,
                &mut p,
                WelchUncertainty {
                    std_dev: &mut u,
                    bias: &mut b,
                    degrees_of_freedom: &mut d,
                },
                &mut [0.0; 12],
            ),
            "std_dev",
        );
        assert_eq!((p, u, b, d), ([42.0; 3], [42.0; 3], [42.0; 3], [42.0; 3]));
    }
    for short in 0..5 {
        let mut p = vec![42.0; if short == 0 { 2 } else { 3 }];
        let mut u = vec![42.0; if short == 1 { 2 } else { 3 }];
        let mut b = vec![42.0; if short == 2 { 2 } else { 3 }];
        let mut d = vec![42.0; if short == 3 { 2 } else { 3 }];
        let mut scratch = vec![0.0; if short == 4 { 19 } else { 20 }];
        named(
            welch_u(
                &[1.0; 4],
                &[0.1],
                1.0,
                &[1.0; 4],
                options,
                &mut p,
                WelchUncertainty {
                    std_dev: &mut u,
                    bias: &mut b,
                    degrees_of_freedom: &mut d,
                },
                &mut scratch,
            ),
            [
                "power",
                "uncertainty.std_dev",
                "uncertainty.bias",
                "uncertainty.degrees_of_freedom",
                "scratch",
            ][short],
        );
        assert!(
            p.iter()
                .chain(&u)
                .chain(&b)
                .chain(&d)
                .all(|v| f64::to_bits(*v) == 42.0_f64.to_bits())
        );
    }
}

#[test]
fn overlap_derivatives_match_finite_differences_and_bias_is_quadratic() {
    let x: Vec<f64> = (0..13).map(|i| (f64::from(i) * 0.61).sin() + 0.4).collect();
    let sigma: Vec<f64> = (0..13).map(|i| 0.01 + f64::from(i) * 0.001).collect();
    let w = [0.2, 0.7, 1.0, 0.8, 0.3];
    for detrend in [Detrend::None, Detrend::Constant] {
        for scaling in [Scaling::Density, Scaling::Spectrum] {
            let options = WelchOptions {
                overlap: 4,
                detrend,
                scaling,
            };
            let (p, u, bias, _) = uncertain(&x, &sigma, &w, options);
            let mut variance = [0.0; 3];
            let mut direct_bias = [0.0; 3];
            for j in 0..x.len() {
                let mut plus = x.clone();
                let mut minus = x.clone();
                plus[j] += 1e-5;
                minus[j] -= 1e-5;
                let mut a = [0.0; 3];
                let mut b = [0.0; 3];
                welch(&plus, 2.0, &w, options, &mut a, &mut [0.0; 15]).unwrap();
                welch(&minus, 2.0, &w, options, &mut b, &mut [0.0; 15]).unwrap();
                let mut impulse = vec![0.0; x.len()];
                impulse[j] = sigma[j];
                let mut noise = [0.0; 3];
                welch(&impulse, 2.0, &w, options, &mut noise, &mut [0.0; 15]).unwrap();
                for k in 0..3 {
                    variance[k] += ((a[k] - b[k]) / 2e-5 * sigma[j]).powi(2);
                    direct_bias[k] += noise[k];
                }
            }
            for k in 0..3 {
                assert!((u[k].powi(2) - variance[k]).abs() < 1e-12);
                assert!((bias[k] - direct_bias[k]).abs() < 1e-16);
                assert!(p[k] >= 0.0);
            }
        }
    }
}

#[cfg(test)]
fn normal(seed: &mut u64) -> f64 {
    let mut uniform = || {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (f64::from(u32::try_from(*seed >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let a = uniform();
    let b = uniform();
    (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
}

#[test]
fn fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom() {
    let x: Vec<f64> = (0..17).map(|i| (f64::from(i) * 0.7).sin() + 0.5).collect();
    let sigma: Vec<f64> = (0..17).map(|i| 0.002 + f64::from(i) * 0.0001).collect();
    let w = [0.3, 0.8, 1.0, 0.8, 0.3, 0.1];
    let runs = 6000;
    let mut seed = 97;
    for detrend in [Detrend::None, Detrend::Constant] {
        let options = WelchOptions {
            overlap: 4,
            detrend,
            scaling: Scaling::Density,
        };
        let (p, u, bias, dof) = uncertain(&x, &sigma, &w, options);
        let mut sum = [0.0; 4];
        let mut square = [0.0; 4];
        let mut noise_sum = [0.0; 4];
        let mut white_sum = [0.0; 4];
        let mut white_square = [0.0; 4];
        for _ in 0..runs {
            let noise: Vec<f64> = sigma.iter().map(|s| s * normal(&mut seed)).collect();
            let measured: Vec<f64> = x.iter().zip(&noise).map(|(v, e)| v + e).collect();
            let white: Vec<f64> = x.iter().map(|_| normal(&mut seed)).collect();
            let mut measured_power = [0.0; 4];
            let mut noise_power = [0.0; 4];
            let mut white_power = [0.0; 4];
            welch(
                &measured,
                2.0,
                &w,
                options,
                &mut measured_power,
                &mut [0.0; 18],
            )
            .unwrap();
            welch(&noise, 2.0, &w, options, &mut noise_power, &mut [0.0; 18]).unwrap();
            welch(&white, 2.0, &w, options, &mut white_power, &mut [0.0; 18]).unwrap();
            for k in 0..4 {
                let difference = measured_power[k] - p[k];
                sum[k] += difference;
                square[k] += difference * difference;
                noise_sum[k] += noise_power[k];
                white_sum[k] += white_power[k];
                white_square[k] += white_power[k].powi(2);
            }
        }
        for k in 0..4 {
            let mean = sum[k] / f64::from(runs);
            let variance = square[k] / f64::from(runs) - mean * mean;
            assert!(
                (variance.sqrt() / u[k] - 1.0).abs() < 0.06,
                "scatter bin {k}"
            );
            assert!((mean - bias[k]).abs() < 5.0 * u[k] / f64::from(runs).sqrt());
            assert!((noise_sum[k] / f64::from(runs) / bias[k] - 1.0).abs() < 0.06);
            let white_mean = white_sum[k] / f64::from(runs);
            let white_variance = white_square[k] / f64::from(runs) - white_mean.powi(2);
            let observed_dof = 2.0 * white_mean.powi(2) / white_variance;
            assert!(
                (observed_dof / dof[k] - 1.0).abs() < 0.09,
                "dof bin {k}: {observed_dof}, {}",
                dof[k]
            );
        }
    }
}

#[test]
fn singleton_and_zero_detrended_filters_have_zero_uncertainty_bias_and_degrees() {
    for n in [1, 2, 3, 9] {
        let x = vec![2.0_f64; 3 * n];
        let w = vec![1.0; n];
        let (p, u, bias, dof) = uncertain(&x, &[0.1], &w, WelchOptions::default());
        // Subtracting a computed mean can leave roundoff in the value.
        assert!(p[0].abs() <= 64.0 * f64::EPSILON.powi(2) * f64::from(u32::try_from(n).unwrap()));
        assert_eq!((u[0], bias[0], dof[0]), (0.0, 0.0, 0.0));
        let options = WelchOptions {
            detrend: Detrend::None,
            ..WelchOptions::default()
        };
        let (_, _, _, degrees) = uncertain(&x, &[0.1], &w, options);
        for (k, d) in degrees.iter().enumerate() {
            let expected = if k == 0 || (n % 2 == 0 && k == n / 2) {
                3.0
            } else {
                6.0
            };
            assert!((d - expected).abs() < 1e-12);
        }
    }
}

#[test]
fn density_obeys_parseval_and_spectrum_has_the_window_gain() {
    for n in [1, 2, 3, 5, 11, 25] {
        let mut w = vec![0.0; n];
        cosine_window(CosineWindow::Hamming, Symmetry::Periodic, &mut w).unwrap();
        let x: Vec<f64> = (0..(3 * n + n / 2))
            .map(|i| (f64::from(u32::try_from(i).unwrap()) * 0.79).cos())
            .collect();
        let energy: f64 = w.iter().map(|v| v * v).sum();
        let gain: f64 = w.iter().sum();
        for detrend in [Detrend::None, Detrend::Constant] {
            let options = WelchOptions {
                overlap: n / 2,
                detrend,
                scaling: Scaling::Density,
            };
            let mut density = vec![0.0; n / 2 + 1];
            let mut spectrum = density.clone();
            welch(&x, 2.0, &w, options, &mut density, &mut vec![0.0; 3 * n]).unwrap();
            welch(
                &x,
                2.0,
                &w,
                WelchOptions {
                    scaling: Scaling::Spectrum,
                    ..options
                },
                &mut spectrum,
                &mut vec![0.0; 3 * n],
            )
            .unwrap();
            let hop = n - options.overlap;
            let mut total = 0.0;
            let mut count = 0;
            for frame in x.windows(n).step_by(hop) {
                let mean = if detrend == Detrend::Constant {
                    frame.iter().sum::<f64>() / f64::from(u32::try_from(n).unwrap())
                } else {
                    0.0
                };
                total += frame
                    .iter()
                    .zip(&w)
                    .map(|(v, w)| ((v - mean) * w).powi(2))
                    .sum::<f64>()
                    / energy;
                count += 1;
            }
            let integrated =
                density.iter().sum::<f64>() * 2.0 / f64::from(u32::try_from(n).unwrap());
            assert!((integrated - total / f64::from(count)).abs() < 1e-12);
            for (d, s) in density.iter().zip(spectrum) {
                assert!((s - d * 2.0 * energy / (gain * gain)).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn invalid_stream_blocks_are_atomic_and_incomplete_streams_return_an_error() {
    let mut p = [42.0; 3];
    let mut scratch = [0.0; 12];
    let mut state = Welch::new(
        1.0,
        &[1.0; 4],
        WelchOptions::default(),
        &mut p,
        &mut scratch,
    )
    .unwrap();
    state.push(&[1.0, 2.0]).unwrap();
    named(state.push(&[3.0, 4.0, f64::NAN]), "x");
    named(state.push(&[f64::INFINITY]), "x");
    state.push(&[3.0, 4.0]).unwrap();
    assert_eq!(state.finish().unwrap(), 1);
    let mut expected = [0.0; 3];
    welch(
        &[1.0, 2.0, 3.0, 4.0],
        1.0,
        &[1.0; 4],
        WelchOptions::default(),
        &mut expected,
        &mut [0.0; 12],
    )
    .unwrap();
    assert_eq!(p, expected);
    for amount in 0..4 {
        let mut state = Welch::new(
            1.0,
            &[1.0; 4],
            WelchOptions::default(),
            &mut p,
            &mut scratch,
        )
        .unwrap();
        state.push(&[1.0; 4][..amount]).unwrap();
        named(state.finish(), "x");
    }
}

#[test]
fn uncertainty_preserves_buffer_tails_and_ignores_incomplete_segments() {
    let options = WelchOptions {
        overlap: 1,
        detrend: Detrend::None,
        scaling: Scaling::Density,
    };
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 100.0];
    let mut p = [42.0; 4];
    let mut u = [42.0; 4];
    let mut b = [42.0; 4];
    let mut d = [42.0; 4];
    let mut scratch = [42.0; 25];
    welch_u(
        &x,
        &[0.1],
        2.0,
        &[1.0; 4],
        options,
        &mut p,
        WelchUncertainty {
            std_dev: &mut u,
            bias: &mut b,
            degrees_of_freedom: &mut d,
        },
        &mut scratch,
    )
    .unwrap();
    assert_eq!(
        (p[3], u[3], b[3], d[3], scratch[24]),
        (42.0, 42.0, 42.0, 42.0, 42.0)
    );
    let (expected, std, bias, degrees) = uncertain(&x[..7], &[0.1], &[1.0; 4], options);
    assert_eq!(p[..3], expected);
    assert_eq!(u[..3], std);
    assert_eq!(b[..3], bias);
    assert_eq!(d[..3], degrees);
}

#[test]
fn extreme_finite_inputs_return_overflow_without_panics() {
    let options = WelchOptions {
        detrend: Detrend::None,
        ..WelchOptions::default()
    };
    assert!(matches!(
        welch(
            &[f64::MAX; 2],
            1.0,
            &[1.0; 2],
            options,
            &mut [0.0; 2],
            &mut [0.0; 6]
        ),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        welch_u(
            &[1.0; 2],
            &[f64::MAX],
            1.0,
            &[1.0; 2],
            options,
            &mut [0.0; 2],
            WelchUncertainty {
                std_dev: &mut [0.0; 2],
                bias: &mut [0.0; 2],
                degrees_of_freedom: &mut [0.0; 2]
            },
            &mut [0.0; 16]
        ),
        Err(Error::Overflow { .. })
    ));
    named(
        welch(
            &[1.0; 2],
            1.0,
            &[1.0, -1.0],
            WelchOptions {
                scaling: Scaling::Spectrum,
                ..options
            },
            &mut [0.0; 2],
            &mut [0.0; 2],
        ),
        "window",
    );
    named(
        welch(
            &[1.0; 2],
            1.0,
            &[1.0; 2],
            WelchOptions {
                overlap: usize::MAX,
                ..options
            },
            &mut [0.0; 2],
            &mut [0.0; 2],
        ),
        "overlap",
    );
}

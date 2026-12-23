// Frame and analytic-signal acceptance tests.
#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{
    Complex, ComplexVariance, CosineWindow, Error, Float, Symmetry, analytic_signal,
    analytic_signal_u, cosine_window, istft, stft, stft_u,
};

#[cfg(test)]
fn replay<T: Float>() {
    for function in ["stft", "analytic_signal"] {
        for row in common::rows(function) {
            assert_eq!(row.error, "");
            let input = if function == "stft" {
                row.args[2]
            } else {
                row.args[0]
            };
            let x: Vec<T> = common::list::<f64>(input)
                .into_iter()
                .map(T::from_f64)
                .collect();
            let expected = common::list::<f64>(row.value);
            let mut out = vec![Complex::ZERO; expected.len() / 2];
            if function == "stft" {
                let n: usize = row.args[0].parse().unwrap();
                let hop = row.args[1].parse().unwrap();
                let mut window = vec![T::ZERO; n];
                cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window).unwrap();
                let frames =
                    stft(&x, &window, hop, &mut out, &mut vec![Complex::ZERO; 2 * n]).unwrap();
                assert_eq!(frames * (n / 2 + 1), out.len());
            } else {
                analytic_signal(&x, &mut out, &mut vec![Complex::ZERO; 2 * x.len()]).unwrap();
            }
            let limit = 128.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
            for (got, want) in out.iter().zip(expected.chunks_exact(2)) {
                assert!(
                    (got.re.to_f64() - want[0]).abs() <= limit,
                    "{function}: {got:?} != {want:?}"
                );
                assert!(
                    (got.im.to_f64() - want[1]).abs() <= limit,
                    "{function}: {got:?} != {want:?}"
                );
            }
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
fn round_trip<T: Float>() {
    for n in [1_usize, 2, 3, 5, 7, 12, 17, 32] {
        for hop in [1, n.div_ceil(2), n] {
            let x: Vec<T> = (0..(3 * n + 2))
                .map(|i| T::from_f64((f64::from(u32::try_from(i).unwrap()) * 0.71).cos()))
                .collect();
            let w: Vec<T> = (0..n)
                .map(|j| {
                    T::from_f64(
                        0.5 + f64::from(u32::try_from(j).unwrap())
                            / f64::from(u32::try_from(n).unwrap()),
                    )
                })
                .collect();
            let count = 1 + (x.len() - n) / hop;
            let mut spectrum = vec![Complex::ZERO; count * (n / 2 + 1) + 1];
            let mut scratch = vec![Complex::ZERO; 2 * n];
            assert_eq!(
                stft(&x, &w, hop, &mut spectrum, &mut scratch).unwrap(),
                count
            );
            assert_eq!(*spectrum.last().unwrap(), Complex::ZERO);
            spectrum.pop();
            let covered = (count - 1) * hop + n;
            let mut out = vec![T::from_f64(42.0); x.len() + 1];
            assert_eq!(
                istft(&spectrum, &w, hop, &mut out, &mut scratch).unwrap(),
                covered
            );
            for (a, b) in out[..covered].iter().zip(&x) {
                assert!((a.to_f64() - b.to_f64()).abs() < 256.0 * T::EPSILON.to_f64());
            }
            assert!(
                out[covered..]
                    .iter()
                    .all(|v| v.to_f64().to_bits() == 42.0_f64.to_bits())
            );
        }
    }
}

#[test]
fn inverse_recovers_covered_samples_at_other_sizes() {
    round_trip::<f64>();
    round_trip::<f32>();
}

#[cfg(test)]
fn named<T: core::fmt::Debug>(result: Result<T, Error>, name: &str) {
    let error = result.unwrap_err();
    assert!(error.to_string().contains(name), "{error}");
}

#[test]
fn input_errors_name_arguments_and_preserve_output() {
    let mut out = [Complex::new(42.0, 0.0); 12];
    let mut scratch = [Complex::ZERO; 8];
    for w in [&[][..], &[f64::NAN], &[f64::INFINITY]] {
        named(stft(&[1.0; 4], w, 1, &mut out, &mut scratch), "window");
    }
    named(stft(&[1.0; 4], &[1.0; 4], 0, &mut out, &mut scratch), "hop");
    named(stft(&[1.0], &[1.0; 4], 1, &mut out, &mut scratch), "x");
    named(
        stft(&[f64::NAN; 4], &[1.0; 4], 1, &mut out, &mut scratch),
        "x",
    );
    named(stft(&[1.0; 4], &[1.0; 4], 1, &mut [], &mut scratch), "out");
    named(stft(&[1.0; 4], &[1.0; 4], 1, &mut out, &mut []), "scratch");
    for x in [&[][..], &[f64::NAN], &[f64::INFINITY]] {
        named(analytic_signal(x, &mut out, &mut scratch), "x");
    }
    named(analytic_signal(&[1.0; 4], &mut [], &mut scratch), "out");
    named(analytic_signal(&[1.0; 4], &mut out, &mut []), "scratch");
    assert!(out.iter().all(|v| v.re.to_bits() == 42.0_f64.to_bits()));
    let mut real = [42.0; 10];
    named(
        istft(
            &[Complex::ZERO; 6],
            &[0.0, 1.0, 1.0, 1.0],
            2,
            &mut real,
            &mut scratch,
        ),
        "window",
    );
    named(
        istft(&[Complex::ZERO; 6], &[1.0; 4], 5, &mut real, &mut scratch),
        "hop",
    );
    named(
        istft(&[Complex::ZERO; 5], &[1.0; 4], 1, &mut real, &mut scratch),
        "x",
    );
    named(
        istft(
            &[Complex::new(f64::NAN, 0.0); 3],
            &[1.0; 4],
            1,
            &mut real,
            &mut scratch,
        ),
        "x",
    );
    named(
        istft(&[Complex::ZERO; 3], &[1.0; 4], 1, &mut [], &mut scratch),
        "out",
    );
    named(
        istft(&[Complex::ZERO; 3], &[1.0; 4], 1, &mut real, &mut []),
        "scratch",
    );
    assert!(real.iter().all(|v| v.to_bits() == 42.0_f64.to_bits()));
}

#[cfg(test)]
fn uncertainties<T: Float>() {
    for n in [1, 2, 3, 5, 8, 11, 16] {
        let x: Vec<T> = (0..=(2 * n))
            .map(|i| T::from_f64(f64::from(u32::try_from(i).unwrap()).sin()))
            .collect();
        let sigma: Vec<T> = (0..x.len())
            .map(|i| T::from_f64(0.01 * f64::from(u32::try_from(i + 1).unwrap())))
            .collect();
        let window = vec![T::from_f64(0.75); n];
        let hop = n.div_ceil(2);
        let count = 1 + (x.len() - n) / hop;
        for analytic in [false, true] {
            let input = if analytic { &x[..n] } else { &x[..] };
            let noise = &sigma[..input.len()];
            let size = if analytic { n } else { count * (n / 2 + 1) };
            let mut plain = vec![Complex::ZERO; size];
            let mut out = plain.clone();
            let mut variance = vec![ComplexVariance::ZERO; size];
            let mut scratch = vec![Complex::ZERO; 3 * input.len()];
            if analytic {
                analytic_signal(input, &mut plain, &mut scratch).unwrap();
            } else {
                stft(input, &window, hop, &mut plain, &mut scratch).unwrap();
            }
            for std_dev in [noise, &[T::ZERO], &[T::from_f64(0.2)]] {
                if analytic {
                    analytic_signal_u(input, std_dev, &mut out, &mut variance, &mut scratch)
                        .unwrap();
                } else {
                    stft_u(
                        input,
                        std_dev,
                        &window,
                        hop,
                        &mut out,
                        &mut variance,
                        &mut scratch,
                    )
                    .unwrap();
                }
                for (a, b) in out.iter().zip(&plain) {
                    assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
                    assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
                }
                let mut direct = vec![ComplexVariance::<f64>::ZERO; size];
                for j in 0..input.len() {
                    let mut impulse = vec![T::ZERO; input.len()];
                    impulse[j] = if std_dev.len() == 1 {
                        std_dev[0]
                    } else {
                        std_dev[j]
                    };
                    if analytic {
                        analytic_signal(&impulse, &mut out, &mut scratch).unwrap();
                    } else {
                        stft(&impulse, &window, hop, &mut out, &mut scratch).unwrap();
                    }
                    for (v, y) in direct.iter_mut().zip(&out) {
                        v.re += y.re.to_f64().powi(2);
                        v.im += y.im.to_f64().powi(2);
                        v.covariance += y.re.to_f64() * y.im.to_f64();
                    }
                }
                for (a, b) in variance.iter().zip(&direct) {
                    for (got, want) in [
                        (a.re.to_f64(), b.re),
                        (a.im.to_f64(), b.im),
                        (a.covariance.to_f64(), b.covariance),
                    ] {
                        assert!(
                            (got - want).abs() < 256.0 * T::EPSILON.to_f64(),
                            "n={n}, analytic={analytic}: {a:?} != {b:?}"
                        );
                    }
                    if std_dev.len() == 1 && std_dev[0] == T::ZERO {
                        assert_eq!(*a, ComplexVariance::ZERO);
                    }
                }
            }
        }
    }
}

#[test]
fn exact_uncertainties_match_impulse_sums_and_values_have_identical_bits() {
    uncertainties::<f64>();
    uncertainties::<f32>();
}

#[test]
fn uncertainty_errors_name_std_dev_and_short_buffers() {
    for noise in [
        vec![],
        vec![0.1; 2],
        vec![-0.1],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.1, 0.1, -0.1, 0.1],
    ] {
        let mut out = [Complex::new(42.0, 0.0); 3];
        let mut variance = [ComplexVariance::ZERO; 4];
        let mut scratch = [Complex::ZERO; 12];
        named(
            stft_u(
                &[1.0; 4],
                &noise,
                &[1.0; 4],
                1,
                &mut out,
                &mut variance,
                &mut scratch,
            ),
            "std_dev",
        );
        named(
            analytic_signal_u(&[1.0; 4], &noise, &mut out, &mut variance, &mut scratch),
            "std_dev",
        );
        assert!(out.iter().all(|v| v.re.to_bits() == 42.0_f64.to_bits()));
    }
    let mut out = [Complex::ZERO; 4];
    let mut variance = [ComplexVariance::ZERO; 4];
    named(
        stft_u(
            &[1.0; 4],
            &[0.1],
            &[1.0; 4],
            1,
            &mut out,
            &mut [],
            &mut [Complex::ZERO; 8],
        ),
        "variance",
    );
    named(
        analytic_signal_u(
            &[1.0; 4],
            &[0.1],
            &mut out,
            &mut [],
            &mut [Complex::ZERO; 12],
        ),
        "variance",
    );
    named(
        stft_u(
            &[1.0; 4],
            &[0.1],
            &[1.0; 4],
            1,
            &mut out,
            &mut variance,
            &mut [Complex::ZERO; 7],
        ),
        "scratch",
    );
    named(
        analytic_signal_u(
            &[1.0; 4],
            &[0.1],
            &mut out,
            &mut variance,
            &mut [Complex::ZERO; 11],
        ),
        "scratch",
    );
}

#[test]
fn analytic_harmonics_at_other_odd_and_even_lengths() {
    for n in [3_usize, 5, 7, 12, 31, 64] {
        for k in [1, (n - 1) / 2] {
            let x: Vec<f64> = (0..n)
                .map(|j| {
                    let angle = core::f64::consts::TAU * f64::from(u32::try_from(k * j).unwrap())
                        / f64::from(u32::try_from(n).unwrap());
                    angle.cos()
                })
                .collect();
            let mut out = vec![Complex::new(42.0, 42.0); n + 1];
            analytic_signal(&x, &mut out, &mut vec![Complex::ZERO; 2 * n]).unwrap();
            for (j, value) in out[..n].iter().enumerate() {
                let angle = core::f64::consts::TAU * f64::from(u32::try_from(k * j).unwrap())
                    / f64::from(u32::try_from(n).unwrap());
                assert_eq!(value.re.to_bits(), x[j].to_bits());
                assert!(
                    (value.im - angle.sin()).abs()
                        < 128.0 * f64::EPSILON * f64::from(u32::try_from(n).unwrap())
                );
            }
            assert_eq!(out[n], Complex::new(42.0, 42.0));
        }
    }
}

#[test]
fn all_zero_windows_gaps_and_extreme_values_return_errors_without_panics() {
    let mut real = [42.0_f64; 8];
    let mut scratch = [Complex::ZERO; 16];
    for (window, hop) in [(&[0.0, 0.0, 0.0][..], 1), (&[1.0, 0.0, 1.0][..], 2)] {
        named(
            istft(&[Complex::ZERO; 4], window, hop, &mut real, &mut scratch),
            "window",
        );
    }
    named(istft(&[], &[1.0; 4], 1, &mut real, &mut scratch), "x");
    named(
        istft(&[Complex::ZERO; 3], &[1.0; 4], 0, &mut real, &mut scratch),
        "hop",
    );
    assert!(real.iter().all(|v| v.to_bits() == 42.0_f64.to_bits()));
    let mut out = [Complex::ZERO; 4];
    let mut variance = [ComplexVariance::ZERO; 4];
    assert!(matches!(
        stft(&[f64::MAX; 4], &[1.0; 4], 1, &mut out, &mut scratch),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        analytic_signal(&[f64::MAX; 4], &mut out, &mut scratch),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        stft_u(
            &[1.0; 4],
            &[f64::MAX],
            &[1.0; 4],
            1,
            &mut out,
            &mut variance,
            &mut scratch
        ),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        analytic_signal_u(
            &[1.0; 4],
            &[f64::MAX],
            &mut out,
            &mut variance,
            &mut scratch
        ),
        Err(Error::Overflow { .. })
    ));
    assert_eq!(
        stft(&[1.0; 4], &[0.0; 4], usize::MAX, &mut out, &mut scratch).unwrap(),
        1
    );
    assert!(out[..3].iter().all(|v| *v == Complex::ZERO));
}

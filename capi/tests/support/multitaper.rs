// Fixture, property, error and uncertainty checks for the multitaper functions.
#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{
    Error, Float, MultitaperUncertainty, Tapers, Weighting, multitaper, multitaper_adaptive,
    multitaper_f_test, multitaper_u,
};

#[cfg(test)]
fn r(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[cfg(test)]
type Four = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>);

#[cfg(test)]
fn scratch_len(n: usize, count: usize) -> usize {
    count * (n + 4) + 3 * n
}

#[cfg(test)]
fn replay<T: Float>(name: &str, adaptive: Option<bool>) {
    for row in common::rows(name) {
        let rate = T::from_f64(row.args[0].parse().unwrap());
        let tapers = Tapers {
            half_bandwidth: T::from_f64(row.args[1].parse().unwrap()),
            count: row.args[2].parse().unwrap(),
        };
        let x: Vec<T> = common::list::<f64>(row.args[3])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let n = x.len();
        let mut out = vec![T::ZERO; n / 2 + 1];
        let mut scratch = vec![0.0; scratch_len(n, tapers.count)];
        match adaptive {
            Some(false) => multitaper(&x, rate, tapers, &mut out, &mut scratch).unwrap(),
            Some(true) => multitaper_adaptive(&x, rate, tapers, &mut out, &mut scratch).unwrap(),
            None => multitaper_f_test(&x, rate, tapers, &mut out, &mut scratch).unwrap(),
        }
        let expected = common::list::<f64>(row.value);
        assert_eq!(expected.len(), out.len());
        let limit = 64.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (k, (got, want)) in out.iter().zip(&expected).enumerate() {
            assert!(
                (got.to_f64() - want).abs() <= limit,
                "{name}: bin {k}, {got} != {want}"
            );
        }
    }
}

#[test]
fn fixtures_f64() {
    replay::<f64>("multitaper", Some(false));
    replay::<f64>("multitaper_adaptive", Some(true));
    replay::<f64>("multitaper_f_test", None);
}

#[test]
fn fixtures_f32() {
    replay::<f32>("multitaper", Some(false));
    replay::<f32>("multitaper_adaptive", Some(true));
    replay::<f32>("multitaper_f_test", None);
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
fn white_noise_has_mean_density_of_variance_over_rate() {
    let mut seed = 7;
    for (n, half, count) in [(48_usize, 3.0, 5_usize), (33, 2.5, 4), (20, 2.0, 3)] {
        let rate = 8.0;
        let tapers = Tapers {
            half_bandwidth: half,
            count,
        };
        let mut scratch = vec![0.0; scratch_len(n, count)];
        let mut total = vec![0.0; n / 2 + 1];
        let mut total_adaptive = vec![0.0; n / 2 + 1];
        let mut power = vec![0.0; n / 2 + 1];
        let trials = 400;
        for _ in 0..trials {
            let x: Vec<f64> = (0..n).map(|_| normal(&mut seed)).collect();
            multitaper(&x, rate, tapers, &mut power, &mut scratch).unwrap();
            total.iter_mut().zip(&power).for_each(|(t, p)| *t += p);
            multitaper_adaptive(&x, rate, tapers, &mut power, &mut scratch).unwrap();
            assert!(power.iter().all(|p| *p >= 0.0));
            total_adaptive
                .iter_mut()
                .zip(&power)
                .for_each(|(t, p)| *t += p);
        }
        let trials = f64::from(trials);
        let mean = total.iter().sum::<f64>() / trials / r(total.len());
        let adaptive = total_adaptive.iter().sum::<f64>() / trials / r(total.len());
        // Each bin average has about 2*count degrees of freedom: the error is a few percent.
        assert!((mean * rate - 1.0).abs() < 0.05, "n {n}: {}", mean * rate);
        assert!(
            (adaptive * rate - 1.0).abs() < 0.08,
            "n {n}: {}",
            adaptive * rate
        );
    }
}

#[test]
fn f_test_is_large_at_a_line_and_scale_free() {
    let n = 64;
    let tapers = Tapers {
        half_bandwidth: 4.0,
        count: 7,
    };
    let mut seed = 3;
    let x: Vec<f64> = (0..n)
        .map(|j| 5.0 * (core::f64::consts::TAU * 8.0 * r(j) / 64.0).cos() + 0.1 * normal(&mut seed))
        .collect();
    let scaled: Vec<f64> = x.iter().map(|v| 3.0 * v).collect();
    let mut scratch = vec![0.0; scratch_len(n, 7)];
    let mut f = vec![0.0; n / 2 + 1];
    let mut g = vec![0.0; n / 2 + 1];
    multitaper_f_test(&x, 1.0, tapers, &mut f, &mut scratch).unwrap();
    multitaper_f_test(&scaled, 1.0, tapers, &mut g, &mut scratch).unwrap();
    assert!(f[8] > 100.0 && f[8] > 20.0 * f[20]);
    for (a, b) in f.iter().zip(&g) {
        assert!((a - b).abs() <= 1e-9 * a.max(1.0));
    }
}

#[cfg(test)]
fn named<R: core::fmt::Debug>(result: Result<R, Error>, argument: &str) {
    match result {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => {
            assert!(name.starts_with(argument), "{name} != {argument}");
        }
        other => panic!("expected an error for {argument}, got {other:?}"),
    }
}

#[test]
fn invalid_inputs_name_arguments_and_leave_power_unchanged() {
    let x = [1.0, 2.0, -1.0, 0.5, 0.25, 1.5, -0.5, 2.0];
    let ok = Tapers {
        half_bandwidth: 2.0,
        count: 2,
    };
    let mut scratch = vec![0.0; scratch_len(8, 2)];
    let mut p = [7.0; 5];
    named(multitaper(&x, 0.0, ok, &mut p, &mut scratch), "rate");
    named(multitaper(&x, f64::NAN, ok, &mut p, &mut scratch), "rate");
    named(multitaper(&[], 1.0, ok, &mut p, &mut scratch), "x");
    let mut bad = x;
    bad[3] = f64::INFINITY;
    named(multitaper(&bad, 1.0, ok, &mut p, &mut scratch), "x");
    for tapers in [
        Tapers { count: 0, ..ok },
        Tapers { count: 9, ..ok },
        Tapers {
            half_bandwidth: 0.0,
            ..ok
        },
        Tapers {
            half_bandwidth: 4.0,
            ..ok
        },
        Tapers {
            half_bandwidth: f64::NAN,
            ..ok
        },
    ] {
        named(multitaper(&x, 1.0, tapers, &mut p, &mut scratch), "tapers");
        named(
            multitaper_adaptive(&x, 1.0, tapers, &mut p, &mut scratch),
            "tapers",
        );
        named(
            multitaper_f_test(&x, 1.0, tapers, &mut p, &mut scratch),
            "tapers",
        );
    }
    named(
        multitaper_f_test(&x, 1.0, Tapers { count: 1, ..ok }, &mut p, &mut scratch),
        "tapers",
    );
    named(
        multitaper(&x, 1.0, ok, &mut [0.0; 4], &mut scratch),
        "power",
    );
    named(
        multitaper_f_test(&x, 1.0, ok, &mut [0.0; 4], &mut scratch),
        "f",
    );
    named(
        multitaper(&x, 1.0, ok, &mut p, &mut scratch[..10]),
        "scratch",
    );
    assert_eq!(p, [7.0; 5]);
}

#[cfg(test)]
fn run_u(
    x: &[f64],
    std_dev: &[f64],
    weighting: Weighting,
    tapers: Tapers<f64>,
) -> Result<Four, Error> {
    let bins = x.len() / 2 + 1;
    let (mut p, mut u, mut b, mut d) = (
        vec![0.0; bins],
        vec![0.0; bins],
        vec![0.0; bins],
        vec![0.0; bins],
    );
    let mut scratch = vec![0.0; scratch_len(x.len(), tapers.count)];
    multitaper_u(
        x,
        std_dev,
        1.5,
        tapers,
        weighting,
        &mut p,
        MultitaperUncertainty {
            std_dev: &mut u,
            bias: &mut b,
            degrees_of_freedom: &mut d,
        },
        &mut scratch,
    )?;
    Ok((p, u, b, d))
}

#[test]
fn uncertainty_values_have_the_bits_of_the_plain_functions_and_zero_gives_zero() {
    let mut seed = 11;
    let n = 24;
    let x: Vec<f64> = (0..n).map(|_| normal(&mut seed)).collect();
    let tapers = Tapers {
        half_bandwidth: 2.5,
        count: 4,
    };
    let mut scratch = vec![0.0; scratch_len(n, 4)];
    for (weighting, adaptive) in [(Weighting::Equal, false), (Weighting::Adaptive, true)] {
        let mut plain = vec![0.0; n / 2 + 1];
        if adaptive {
            multitaper_adaptive(&x, 1.5, tapers, &mut plain, &mut scratch).unwrap();
        } else {
            multitaper(&x, 1.5, tapers, &mut plain, &mut scratch).unwrap();
        }
        for std_dev in [&[0.0][..], &vec![0.0; n][..], &[0.2][..]] {
            let (p, u, b, d) = run_u(&x, std_dev, weighting, tapers).unwrap();
            assert!(
                p.iter()
                    .zip(&plain)
                    .all(|(a, b)| a.to_bits() == b.to_bits())
            );
            if std_dev[0] == 0.0 {
                assert!(u.iter().chain(&b).all(|v| *v == 0.0));
            } else {
                assert!(u.iter().all(|v| *v > 0.0));
                assert!(d.iter().all(|v| *v > 0.0 && *v <= 8.0 + 1e-9));
            }
        }
    }
}

#[test]
fn monte_carlo_scatter_and_bias_match_the_uncertainty() {
    let mut seed = 99;
    let n = 16;
    let tapers = Tapers {
        half_bandwidth: 2.5,
        count: 3,
    };
    let x: Vec<f64> = (0..n)
        .map(|j| 4.0 * (0.9 * r(j)).cos() + 3.0 * (2.1 * r(j)).sin() + 2.0)
        .collect();
    let sigma: Vec<f64> = (0..n).map(|j| 0.05 + 0.01 * r(j)).collect();
    let (_, u, b, _) = run_u(&x, &sigma, Weighting::Equal, tapers).unwrap();
    let bins = n / 2 + 1;
    let trials = 3000;
    let mut sum = vec![0.0; bins];
    let mut square = vec![0.0; bins];
    let mut scratch = vec![0.0; scratch_len(n, 3)];
    let mut power = vec![0.0; bins];
    let mut base = vec![0.0; bins];
    multitaper(&x, 1.5, tapers, &mut base, &mut scratch).unwrap();
    for _ in 0..trials {
        let noisy: Vec<f64> = x
            .iter()
            .zip(&sigma)
            .map(|(v, s)| v + s * normal(&mut seed))
            .collect();
        multitaper(&noisy, 1.5, tapers, &mut power, &mut scratch).unwrap();
        for k in 0..bins {
            sum[k] += power[k];
            square[k] += power[k] * power[k];
        }
    }
    let trials = f64::from(trials);
    for k in 0..bins {
        let mean = sum[k] / trials;
        let scatter = (square[k] / trials - mean * mean).sqrt();
        // Bins with a strong line are linear in the noise; the others are not tested for scatter.
        if base[k] > 100.0 * b[k] {
            assert!(
                (scatter / u[k] - 1.0).abs() < 0.12,
                "bin {k}: {scatter} vs {}",
                u[k]
            );
        }
        // The mean excess over the noise-free power is the bias.
        assert!(
            (mean - base[k] - b[k]).abs() < 0.1 * u[k].max(b[k]),
            "bin {k} bias"
        );
    }
}

#[test]
fn invalid_std_dev_names_std_dev() {
    let x = [1.0, 2.0, -1.0, 0.5, 0.25, 1.5, -0.5, 2.0];
    let tapers = Tapers {
        half_bandwidth: 2.0,
        count: 2,
    };
    for bad in [
        vec![-0.1],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.1; 3],
        vec![],
        vec![0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, -1.0],
    ] {
        named(run_u(&x, &bad, Weighting::Equal, tapers), "std_dev");
    }
    named(
        run_u(&x, &[0.1], Weighting::Equal, Tapers { count: 0, ..tapers }),
        "tapers",
    );
}

#[test]
fn sizes_without_fixtures_give_finite_nonnegative_results_without_panics() {
    let mut seed = 5;
    for n in [1_usize, 2, 3, 4, 7, 16, 31, 50] {
        let x: Vec<f64> = (0..n).map(|_| normal(&mut seed)).collect();
        let mut scratch = vec![0.0; scratch_len(n, n.min(3))];
        let mut p = vec![0.0; n / 2 + 1];
        for count in 1..=n.min(3) {
            for half in [0.6, 1.0, r(n) / 2.0 - 0.1] {
                let tapers = Tapers {
                    half_bandwidth: half,
                    count,
                };
                // Some combinations are refused; none panic.
                if multitaper(&x, 1.0, tapers, &mut p, &mut scratch).is_ok() {
                    assert!(p.iter().all(|v| v.is_finite() && *v >= 0.0));
                }
                let _ = multitaper_adaptive(&x, 1.0, tapers, &mut p, &mut scratch);
                let _ = multitaper_f_test(&x, 1.0, tapers, &mut p, &mut scratch);
            }
        }
    }
    let zeros = [0.0; 16];
    let tapers = Tapers {
        half_bandwidth: 2.0,
        count: 3,
    };
    let mut p = [1.0; 9];
    multitaper_adaptive(
        &zeros,
        1.0,
        tapers,
        &mut p,
        &mut vec![0.0; scratch_len(16, 3)],
    )
    .unwrap();
    assert_eq!(p, [0.0; 9]);
}

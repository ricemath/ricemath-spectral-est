//! Fixture, identity, statistics and error checks for the damped random walk.
use ricemath_spectral_est::Error;
use ricemath_spectral_est::drw::{
    DampedRandomWalk, bending_power_law, broken_power_law, drw_covariance, drw_covariance_u,
    drw_fit_mean, drw_log_likelihood, drw_power, drw_power_u, drw_simulate, drw_structure_function,
    drw_structure_function_u,
};

type Walk = DampedRandomWalk<f64>;

fn walk(std_dev: f64, tau: f64) -> Walk {
    DampedRandomWalk { std_dev, tau }
}

#[cfg(test)]
fn rows(function: &str) -> Vec<(Vec<&'static str>, &'static str, f64)> {
    let text = include_str!("fixtures/drw.tsv");
    let found: Vec<_> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c[0] == function).then(|| (c[1].split(';').collect(), c[3], c[4].parse().unwrap()))
        })
        .collect();
    assert!(!found.is_empty(), "no fixture rows for {function}");
    found
}

#[cfg(test)]
fn list(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

#[cfg(test)]
fn near(got: f64, want: f64, scale: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * scale,
        "{got} vs {want} (scale {scale})"
    );
}

#[test]
fn log_likelihood_equals_the_dense_form() {
    for (a, want, scale) in rows("log_likelihood") {
        let (t, y, s) = (list(a[0]), list(a[1]), list(a[2]));
        let (mean, sigma, tau): (f64, f64, f64) = (
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
            a[5].parse().unwrap(),
        );
        let got = drw_log_likelihood(&t, &y, &s, mean, walk(sigma, tau)).unwrap();
        near(got, want.parse().unwrap(), scale.max(1.0), 1e-11);
    }
}

#[test]
fn fit_mean_equals_the_dense_least_squares_mean() {
    for (a, want, scale) in rows("fit_mean") {
        let (t, y, s) = (list(a[0]), list(a[1]), list(a[2]));
        let w = walk(a[3].parse().unwrap(), a[4].parse().unwrap());
        let fit = drw_fit_mean(&t, &y, &s, w).unwrap();
        let v = list(want);
        near(fit.mean, v[0], scale.max(1.0), 1e-10);
        near(fit.std_err, v[1], scale.max(1.0), 1e-10);
        near(fit.log_likelihood, v[2], scale.max(1.0), 1e-10);
        let (hi, lo) = (
            drw_log_likelihood(&t, &y, &s, fit.mean + fit.std_err, w).unwrap(),
            drw_log_likelihood(&t, &y, &s, fit.mean, w).unwrap(),
        );
        near(lo - hi, 0.5, 1.0, 1e-8);
    }
}

#[test]
fn covariance_structure_function_and_power_equal_the_oracle() {
    for (function, tol) in [
        ("covariance", 1e-14),
        ("structure_function", 1e-14),
        ("power", 1e-14),
    ] {
        for (a, want, scale) in rows(function) {
            let (x, s, tau): (f64, f64, f64) = (
                a[0].parse().unwrap(),
                a[1].parse().unwrap(),
                a[2].parse().unwrap(),
            );
            let w = walk(s, tau);
            let got = match function {
                "covariance" => drw_covariance(x, w),
                "structure_function" => drw_structure_function(x, w),
                _ => drw_power(x, w),
            }
            .unwrap();
            near(got, want.parse().unwrap(), scale, tol);
        }
    }
}

#[test]
fn structure_function_squared_is_two_covariances_apart() {
    let w = walk(1.3, 4.0);
    let c0 = drw_covariance(0.0, w).unwrap();
    for lag in [1e-8, 0.5, 4.0, 40.0] {
        let b = drw_structure_function(lag, w).unwrap();
        near(
            b * b,
            2.0 * (c0 - drw_covariance(lag, w).unwrap()),
            c0,
            1e-12,
        );
    }
}

#[test]
fn power_integrates_to_the_variance() {
    let (sigma, tau) = (1.7f64, 3.0f64);
    let w = walk(sigma, tau);
    // integral of 4 s^2 tau / (1 + (2 pi tau f)^2) from 0 to F is 2 s^2 atan(2 pi tau F) / pi
    let big = 1e6;
    let closed = 2.0 * sigma * sigma * (2.0 * core::f64::consts::PI * tau * big).atan()
        / core::f64::consts::PI;
    let n = 2_000_000;
    // midpoint rule on u = atan(2 pi tau f): the integrand becomes smooth
    let top = (2.0 * core::f64::consts::PI * tau * big).atan();
    let mut sum = 0.0;
    for k in 0..n {
        let u = top * (f64::from(k) + 0.5) / f64::from(n);
        let f = u.tan() / (2.0 * core::f64::consts::PI * tau);
        let df = (1.0 + u.tan().powi(2)) / (2.0 * core::f64::consts::PI * tau);
        sum += drw_power(f, w).unwrap() * df * top / f64::from(n);
    }
    near(sum, closed, closed, 1e-6);
    near(closed, sigma * sigma, sigma * sigma, 1e-6);
}

#[test]
fn power_is_a_bending_power_law_and_laws_agree_far_from_the_bend() {
    let w = walk(0.8, 2.5);
    let bend = 1.0 / (2.0 * core::f64::consts::PI * 2.5);
    for f in [0.001, 0.05, 0.3, 4.0] {
        let d = bending_power_law(f, 4.0 * 0.64 * 2.5, bend, 0.0, 2.0).unwrap();
        near(d, drw_power(f, w).unwrap(), d, 1e-12);
    }
    assert_eq!(bending_power_law(2.0, 6.0, 2.0, 1.0, 3.0).unwrap(), 3.0);
    for f in [1e-4, 1e5] {
        let d = bending_power_law(f, 2.0, 1.0, 1.0, 2.5).unwrap();
        let e = broken_power_law(f, 2.0, 1.0, 1.0, 2.5).unwrap();
        near(d, e, e, 1e-3);
    }
    assert_eq!(broken_power_law(0.25, 2.0, 1.0, 2.0, -1.0).unwrap(), 32.0);
    assert_eq!(broken_power_law(4.0, 2.0, 1.0, 2.0, -1.0).unwrap(), 8.0);
}

#[test]
fn constructors_and_plain_struct_agree() {
    let (sigma, tau) = (1.2f64, 7.0f64);
    let plain = walk(sigma, tau);
    let hat = DampedRandomWalk::from_driving_amplitude(sigma * (2.0 / tau).sqrt(), tau).unwrap();
    let sf = DampedRandomWalk::from_sf_infinity(sigma * 2.0f64.sqrt(), tau).unwrap();
    for other in [hat, sf] {
        near(other.std_dev, sigma, sigma, 1e-15);
        for x in [0.0, 0.7, 12.0] {
            near(
                drw_covariance(x, other).unwrap(),
                drw_covariance(x, plain).unwrap(),
                2.0,
                1e-14,
            );
            near(
                drw_structure_function(x, other).unwrap(),
                drw_structure_function(x, plain).unwrap(),
                2.0,
                1e-14,
            );
            near(
                drw_power(x, other).unwrap(),
                drw_power(x, plain).unwrap(),
                20.0,
                1e-14,
            );
        }
    }
}

#[test]
fn uncertainty_forms_match_finite_differences() {
    let w = walk(1.1, 3.0);
    let (us, ut) = (0.05, 0.2);
    for x in [0.0, 0.4, 3.0, 9.0] {
        let cases: [(f64, f64, f64, f64); 3] = [
            {
                let (v, u) = drw_covariance_u(x, w, us, ut).unwrap();
                let d = |a: Walk| drw_covariance(x, a).unwrap();
                (
                    v,
                    u,
                    d(walk(1.1 + 1e-6, 3.0)) - d(walk(1.1 - 1e-6, 3.0)),
                    d(walk(1.1, 3.0 + 1e-6)) - d(walk(1.1, 3.0 - 1e-6)),
                )
            },
            {
                let (v, u) = drw_structure_function_u(x, w, us, ut).unwrap();
                let d = |a: Walk| drw_structure_function(x, a).unwrap();
                (
                    v,
                    u,
                    d(walk(1.1 + 1e-6, 3.0)) - d(walk(1.1 - 1e-6, 3.0)),
                    d(walk(1.1, 3.0 + 1e-6)) - d(walk(1.1, 3.0 - 1e-6)),
                )
            },
            {
                let (v, u) = drw_power_u(x / 10.0, w, us, ut).unwrap();
                let d = |a: Walk| drw_power(x / 10.0, a).unwrap();
                (
                    v,
                    u,
                    d(walk(1.1 + 1e-6, 3.0)) - d(walk(1.1 - 1e-6, 3.0)),
                    d(walk(1.1, 3.0 + 1e-6)) - d(walk(1.1, 3.0 - 1e-6)),
                )
            },
        ];
        for (v, u, ds, dt) in cases {
            assert!(v.is_finite());
            let want = ((ds / 2e-6 * us).powi(2) + (dt / 2e-6 * ut).powi(2)).sqrt();
            near(u, want, want.max(1e-3), 1e-5);
        }
    }
    assert_eq!(
        drw_structure_function_u(0.0, w, us, ut).unwrap(),
        (0.0, 0.0)
    );
}

#[test]
fn very_long_gaps_give_independent_gaussian_terms() {
    let w = walk(1.5, 1.0);
    let (t, y, s) = ([0.0, 1e4, 2e4], [0.3, -1.0, 2.0], [0.4, 0.2, 0.0]);
    let got = drw_log_likelihood(&t, &y, &s, 0.1, w).unwrap();
    let want: f64 = y
        .iter()
        .zip(s)
        .map(|(v, s)| {
            let f = 2.25 + s * s;
            -((2.0 * core::f64::consts::PI * f).ln() + (v - 0.1).powi(2) / f) / 2.0
        })
        .sum();
    near(got, want, want.abs(), 1e-12);
}

#[test]
fn splitmix_and_first_simulated_values_match_the_oracle() {
    let (a, want, _) = &rows("splitmix")[0];
    assert_eq!(a[0], "0");
    assert!(want.starts_with("16294208416658607535,"));
    for (a, want, scale) in rows("simulate") {
        let (t, s) = (list(a[0]), list(a[1]));
        let w = walk(a[3].parse().unwrap(), a[4].parse().unwrap());
        let mut out = vec![0.0; t.len()];
        drw_simulate(
            &t,
            &s,
            a[2].parse().unwrap(),
            w,
            a[5].parse().unwrap(),
            &mut out,
        )
        .unwrap();
        for (g, v) in out.iter().zip(list(want)) {
            near(*g, v, scale, 1e-12);
        }
    }
}

#[test]
fn simulation_is_repeatable_and_a_prefix_of_a_longer_one() {
    let w = walk(1.0, 5.0);
    let t: Vec<f64> = (0..10).map(|i| f64::from(i) * 1.3).collect();
    let (mut a, mut b, mut c) = ([0.0; 10], [0.0; 10], [0.0; 4]);
    drw_simulate(&t, &[0.2], 1.0, w, 99, &mut a).unwrap();
    drw_simulate(&t, &[0.2], 1.0, w, 99, &mut b).unwrap();
    drw_simulate(&t[..4], &[0.2], 1.0, w, 99, &mut c).unwrap();
    assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
    assert_eq!(
        a[..4].iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        c.map(f64::to_bits)
    );
    let mut d = [0.0; 10];
    drw_simulate(&t, &[0.0], 1.0, w, 99, &mut d).unwrap();
    assert_ne!(a, d);
}

#[test]
fn simulated_moments_agree_with_the_model() {
    let (sigma, tau, mean) = (1.2f64, 3.0f64, 2.0f64);
    let w = walk(sigma, tau);
    let t = [0.0, 1.0, 2.5];
    let n = 4000u32;
    let (mut m, mut v, mut cv) = (Vec::new(), Vec::new(), Vec::new());
    for seed in 0..u64::from(n) {
        let mut out = [0.0; 3];
        drw_simulate(&t, &[0.0], mean, w, seed + 1000, &mut out).unwrap();
        m.push(out[0] - mean);
        v.push((out[1] - mean).powi(2));
        cv.push((out[0] - mean) * (out[1] - mean));
    }
    let nf = f64::from(n);
    let stat = |x: &[f64]| {
        let mu = x.iter().sum::<f64>() / nf;
        let var = x.iter().map(|a| (a - mu).powi(2)).sum::<f64>() / (nf - 1.0);
        (mu, (var / nf).sqrt())
    };
    for (x, want) in [
        (&m, 0.0),
        (&v, sigma * sigma),
        (&cv, sigma * sigma * (-1.0f64 / tau).exp()),
    ] {
        let (mu, se) = stat(x);
        assert!((mu - want).abs() < 5.0 * se, "{mu} vs {want} (se {se})");
    }
}

#[test]
fn every_limited_argument_has_an_error() {
    let w = walk(1.0, 2.0);
    assert!(drw_covariance(1.0, walk(0.0, 2.0)).is_err());
    assert!(drw_covariance(1.0, walk(1.0, -2.0)).is_err());
    assert!(drw_covariance(f64::INFINITY, w).is_err());
    assert!(drw_structure_function(f64::NAN, w).is_err());
    assert!(drw_power(-0.1, w).is_err());
    assert!(drw_covariance_u(1.0, w, -0.1, 0.0).is_err());
    assert!(drw_power_u(1.0, w, 0.0, f64::NAN).is_err());
}

#[test]
fn power_laws_reject_invalid_arguments() {
    assert!(bending_power_law(0.0, 1.0, 1.0, 0.0, 2.0).is_err());
    assert!(bending_power_law(1.0, 0.0, 1.0, 0.0, 2.0).is_err());
    assert!(bending_power_law(1.0, 1.0, -1.0, 0.0, 2.0).is_err());
    assert!(bending_power_law(1.0, 1.0, 1.0, 2.0, 1.0).is_err());
    assert!(broken_power_law(1.0, 1.0, 0.0, 0.0, 2.0).is_err());
    assert!(broken_power_law(1.0, 1.0, 1.0, f64::NAN, 2.0).is_err());
}

#[test]
fn likelihood_fit_and_simulation_reject_invalid_arguments() {
    let w = walk(1.0, 2.0);
    let (t, y) = ([0.0, 1.0, 2.0], [0.0, 1.0, 0.0]);
    assert!(drw_log_likelihood(&[], &[], &[0.0], 0.0, w).is_err());
    assert!(drw_log_likelihood(&t, &y, &[0.0], f64::NAN, w).is_err());
    assert!(drw_log_likelihood(&[0.0, 0.0, 1.0], &y, &[0.0], 0.0, w).is_err());
    assert!(drw_log_likelihood(&[0.0, 2.0, 1.0], &y, &[0.0], 0.0, w).is_err());
    assert!(drw_log_likelihood(&t, &y, &[-1.0], 0.0, w).is_err());
    assert!(drw_log_likelihood(&t, &y, &[0.0; 2], 0.0, w).is_err());
    assert!(drw_log_likelihood(&t, &[0.0; 2], &[0.0], 0.0, w).is_err());
    assert!(drw_log_likelihood(&t, &[0.0, f64::NAN, 0.0], &[0.0], 0.0, w).is_err());
    assert!(drw_fit_mean(&t, &y, &[f64::NAN], w).is_err());
    assert!(drw_fit_mean(&t, &y, &[0.0], walk(1.0, 0.0)).is_err());
    let mut out = [0.0; 2];
    assert!(matches!(
        drw_simulate(&t, &[0.0], 0.0, w, 1, &mut out),
        Err(Error::Length { name: "out", .. })
    ));
    let mut out3 = [0.0; 3];
    assert!(drw_simulate(&t, &[0.0], f64::NAN, w, 1, &mut out3).is_err());
    assert!(drw_simulate(&t, &[-1.0], 0.0, w, 1, &mut out3).is_err());
    assert!(DampedRandomWalk::from_driving_amplitude(-1.0, 1.0).is_err());
    assert!(DampedRandomWalk::from_sf_infinity(1.0, f64::NAN).is_err());
}

#[test]
fn overflow_when_the_variance_underflows_to_zero() {
    let w = walk(1e-200, 1.0);
    assert!(matches!(
        drw_log_likelihood(&[0.0], &[0.0], &[0.0], 0.0, w),
        Err(Error::Overflow { .. })
    ));
}

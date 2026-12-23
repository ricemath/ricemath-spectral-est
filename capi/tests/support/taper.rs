use ricemath_spectral_est::Float as _;
// Fixture and property checks for tapers.
#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{Error, Float, coherent_gain, dpss, kaiser, noise_bandwidth};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("kaiser") {
        let beta = T::from_f64(row.args[0].parse().unwrap());
        let n = row.args[1].parse().unwrap();
        let mut out = vec![T::ZERO; n];
        kaiser(beta, &mut out).unwrap();
        for (got, want) in out.iter().zip(common::list::<f64>(row.value)) {
            close(*got, want, row.scale.parse().unwrap(), 128.0);
        }
    }
    for function in ["dpss", "dpss_ratios"] {
        for row in common::rows(function) {
            let n: usize = row.args[0].parse().unwrap();
            let half = T::from_f64(row.args[1].parse().unwrap());
            let count: usize = row.args[2].parse().unwrap();
            let mut out = vec![T::ZERO; n * count];
            let mut ratios = vec![T::ZERO; count];
            let mut work = vec![0.0; 3 * n];
            dpss(half, count, &mut out, &mut ratios, &mut work).unwrap();
            let result = if function == "dpss" { out } else { ratios };
            assert_eq!(result.len(), common::list::<f64>(row.value).len());
            for (got, want) in result.iter().zip(common::list::<f64>(row.value)) {
                close(*got, want, row.scale.parse().unwrap(), 256.0);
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

#[test]
fn orthonormal_tapers_at_other_sizes() {
    for n in [2, 3, 7, 17, 31, 65, 127] {
        let count = n.min(9);
        let mut out = vec![0.0; n * count];
        let mut ratios = vec![0.0; count];
        dpss(0.75, count, &mut out, &mut ratios, &mut vec![0.0; 3 * n]).unwrap();
        for (i, a) in out.chunks_exact(n).enumerate() {
            for (j, b) in out.chunks_exact(n).enumerate() {
                let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
                assert!(
                    (dot - f64::from(i == j)).abs() < 1e-12,
                    "n={n}, i={i}, j={j}: {dot}"
                );
            }
            for (x, y) in a.iter().zip(a.iter().rev()) {
                assert!((x - if i % 2 == 0 { *y } else { -*y }).abs() < 1e-12);
            }
            if i % 2 == 0 {
                assert!(a.iter().sum::<f64>() > 0.0);
            } else {
                assert!(a[0] > 0.0);
            }
        }
        assert!(ratios.iter().all(|r| (0.0..=1.0).contains(r)));
        assert!(ratios.windows(2).all(|r| r[0] + 1e-14 >= r[1]));
    }
}

#[test]
fn window_figures_and_kaiser_properties() {
    for n in [1, 3, 7, 19, 66] {
        let mut w = vec![0.0; n];
        for beta in [0.0, 2.0, 40.0, 700.0, 1e300] {
            kaiser(beta, &mut w).unwrap();
            assert!(w.iter().all(|x| x.is_finite() && (0.0..=1.0).contains(x)));
            assert!(w.iter().eq(w.iter().rev()));
        }
        kaiser(0.0, &mut w).unwrap();
        assert_eq!(coherent_gain(&w).unwrap(), 1.0);
        assert_eq!(noise_bandwidth(&w).unwrap(), 1.0);
    }
    assert_eq!(coherent_gain(&[0.0, 1.0, 0.0]).unwrap(), 1.0 / 3.0);
    assert_eq!(noise_bandwidth(&[0.0, 1.0, 0.0]).unwrap(), 3.0);
    assert_eq!(coherent_gain(&[1e308, 1e308]).unwrap(), 1e308);
    assert_eq!(noise_bandwidth(&[1e308, 1e308]).unwrap(), 1.0);
}

#[cfg(test)]
fn named<T: core::fmt::Debug>(result: Result<T, Error>, argument: &str) {
    let error = result.unwrap_err();
    assert!(error.to_string().contains(argument), "{error}");
}

#[test]
fn invalid_inputs_name_the_argument_and_preserve_outputs() {
    let mut out = [42.0; 12];
    for beta in [-1.0, f64::NAN, f64::INFINITY] {
        named(kaiser(beta, &mut out), "beta");
    }
    named(kaiser(1.0, &mut []), "out");
    let mut ratios = [42.0; 3];
    let mut work = [0.0; 12];
    for half in [0.0, -1.0, 2.0, f64::NAN, f64::INFINITY] {
        named(
            dpss(half, 3, &mut out, &mut ratios, &mut work),
            "half_bandwidth",
        );
    }
    named(dpss(1.0, 0, &mut out, &mut ratios, &mut work), "count");
    named(dpss(0.25, 7, &mut out, &mut ratios, &mut work), "out");
    named(dpss(0.25, 12, &mut out, &mut ratios, &mut work), "count");
    named(dpss(1.0, 3, &mut out, &mut [], &mut work), "ratios");
    named(dpss(1.0, 3, &mut out, &mut ratios, &mut []), "work");
    assert_eq!(out, [42.0; 12]);
    assert_eq!(ratios, [42.0; 3]);
    for w in [&[][..], &[f64::NAN][..], &[f64::INFINITY][..]] {
        named(coherent_gain(w), "window");
        named(noise_bandwidth(w), "window");
    }
    named(noise_bandwidth(&[1.0, -1.0]), "window");
    named(noise_bandwidth(&[0.0]), "window");
}

#[cfg(test)]
fn close<T: Float>(got: T, want: f64, scale: f64, ulps: f64) {
    assert!(
        (got.to_f64() - want).abs() <= ulps * T::EPSILON.to_f64() * scale,
        "got {got}, want {want}"
    );
}

#[test]
fn bandwidth_boundaries_and_singleton() {
    for n in [1, 4, 11, 24] {
        let size = f64::from(u32::try_from(n).unwrap());
        for half in [1e-10, 0.2 * size, (0.5 - 1e-10) * size] {
            let mut out = vec![0.0; n * n];
            let mut ratios = vec![0.0; n + 1];
            ratios[n] = 42.0;
            let mut work = vec![0.0; 3 * n + 1];
            work[3 * n] = 42.0;
            dpss(half, n, &mut out, &mut ratios, &mut work).unwrap();
            assert_eq!(ratios[n], 42.0);
            assert_eq!(work[3 * n], 42.0);
            for (i, a) in out.chunks_exact(n).enumerate() {
                let mut rayleigh = 0.0;
                let cosine = (core::f64::consts::TAU * half / size).cos();
                for (j, x) in a.iter().enumerate() {
                    let pos = f64::from(u32::try_from(j).unwrap());
                    let diagonal = ((size - 1.0) / 2.0 - pos).powi(2) * cosine;
                    rayleigh += diagonal * x * x;
                    if j + 1 < n {
                        rayleigh += (pos + 1.0) * (size - pos - 1.0) * x * a[j + 1];
                    }
                }
                for (j, x) in a.iter().enumerate() {
                    let pos = f64::from(u32::try_from(j).unwrap());
                    let mut residual = (((size - 1.0) / 2.0 - pos).powi(2) * cosine - rayleigh) * x;
                    if j > 0 {
                        residual += pos * (size - pos) / 2.0 * a[j - 1];
                    }
                    if j + 1 < n {
                        residual += (pos + 1.0) * (size - pos - 1.0) / 2.0 * a[j + 1];
                    }
                    assert!(
                        residual.abs() < 1e-11,
                        "n={n}, half={half}, k={i}: {residual}"
                    );
                }
                for (j, b) in out.chunks_exact(n).enumerate() {
                    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
                    assert!((dot - f64::from(i == j)).abs() < 1e-12);
                }
            }
            let total: f64 = ratios.iter().take(n).sum();
            assert!((total - 2.0 * half).abs() < 1e-12);
            if n == 1 {
                assert_eq!(out, [1.0]);
                assert!((ratios[0] - 2.0 * half).abs() < 1e-15);
            }
        }
    }
}

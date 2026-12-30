//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_spectral_est::cross::periodogram;
use ricemath_spectral_est::drw::{
    DampedRandomWalk, drw_covariance, drw_power, drw_structure_function,
};
use ricemath_spectral_est::lightcurve::excess_variance;
use ricemath_spectral_est::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Eight samples from three random numbers.
fn series(a: f64, b: f64, c: f64) -> [f64; 16] {
    core::array::from_fn(|j| {
        let k = f64::from(u32::try_from(j).unwrap());
        a * libm::sin(0.9 * k + b) + c * libm::cos(0.37 * k * k) + 0.1 * k
    })
}

const WINDOW: [f64; 8] = [
    0.0803, 0.3141, 0.7713, 0.9739, 0.9739, 0.7713, 0.3141, 0.0803,
];

fn power(x: &[f64]) -> [f64; 5] {
    let mut out = [0.0; 5];
    periodogram(
        x,
        2.0,
        &WINDOW,
        Scaling::Density,
        Detrend::Constant,
        &mut out,
        &mut [0.0; 64],
    )
    .unwrap();
    out
}

#[test]
fn walk_laws_hold() {
    law(
        21,
        [(0.1, 5.0), (0.2, 50.0), (0.0, 100.0)],
        |[sd, tau, lag]| {
            let walk = DampedRandomWalk { std_dev: sd, tau };
            close(
                "covariance at lag 0",
                drw_covariance(0.0, walk).unwrap(),
                sd * sd,
                1e-15,
            );
            // The structure function and the covariance: SF^2 = 2 (C(0) - C(lag)).
            let sf = drw_structure_function(lag, walk).unwrap();
            let c = drw_covariance(lag, walk).unwrap();
            close("sf squared", sf * sf, 2.0 * (sd * sd - c), 1e-9);
            // The power falls with frequency, and is symmetric in the scale of sigma.
            let doubled = DampedRandomWalk {
                std_dev: 2.0 * sd,
                tau,
            };
            let p = drw_power(lag / 50.0, walk).unwrap();
            close(
                "power scale law",
                drw_power(lag / 50.0, doubled).unwrap(),
                4.0 * p,
                1e-14,
            );
            assert!(drw_power(lag / 50.0 + 0.1, walk).unwrap() < p);
        },
    );
}

#[test]
fn power_scales_with_the_square_of_the_signal() {
    law(
        5,
        [(0.5, 3.0), (0.0, 6.0), (0.1, 2.0), (0.2, 40.0)],
        |[a, b, c, k]| {
            let x = series(a, b, c);
            let scaled: Vec<f64> = x.iter().map(|v| k * v).collect();
            let (p, q) = (power(&x[..8]), power(&scaled[..8]));
            for (p, q) in p.iter().zip(q) {
                close("scale law", q, k * k * p, 1e-11);
            }
        },
    );
}

#[test]
fn power_does_not_change_with_the_sign_or_the_offset_of_the_signal() {
    law(
        8,
        [(0.5, 3.0), (0.0, 6.0), (0.1, 2.0), (-50.0, 50.0)],
        |[a, b, c, offset]| {
            let x = series(a, b, c);
            let flipped: Vec<f64> = x.iter().map(|v| -v).collect();
            let shifted: Vec<f64> = x.iter().map(|v| v + offset).collect();
            let base = power(&x[..8]);
            for ((p, q), r) in base
                .iter()
                .zip(power(&flipped[..8]))
                .zip(power(&shifted[..8]))
            {
                close("sign", q, *p, 1e-12);
                // Constant detrending removes the offset; the error grows with the offset.
                assert!(
                    (r - p).abs() <= 1e-9 * (1.0 + p.abs()),
                    "offset: {r:e}, not {p:e}"
                );
            }
        },
    );
}

#[test]
fn windows_are_symmetric_and_the_gain_scales() {
    law(3, [(0.5, 20.0), (0.1, 10.0)], |[beta, k]| {
        let mut w = [0.0; 33];
        kaiser(beta, &mut w).unwrap();
        for j in 0..16 {
            close("kaiser symmetry", w[j], w[32 - j], 1e-12);
        }
        let scaled: Vec<f64> = w.iter().map(|v| k * v).collect();
        close(
            "coherent gain",
            coherent_gain(&scaled).unwrap(),
            k * coherent_gain(&w).unwrap(),
            1e-13,
        );
        // The noise bandwidth has no unit of the window scale.
        close(
            "noise bandwidth",
            noise_bandwidth(&scaled).unwrap(),
            noise_bandwidth(&w).unwrap(),
            1e-12,
        );
        let mut hann = [0.0_f64; 8];
        cosine_window(CosineWindow::Hann, Symmetry::Symmetric, &mut hann).unwrap();
        assert!(
            hann.iter()
                .zip(hann.iter().rev())
                .all(|(a, b)| (a - b).abs() < 1e-15)
        );
    });
}

#[test]
fn the_analytic_signal_keeps_the_real_part() {
    law(11, [(0.5, 3.0), (0.0, 6.0), (0.1, 2.0)], |[a, b, c]| {
        let x = series(a, b, c);
        let mut out = [Complex::new(0.0, 0.0); 16];
        analytic_signal(&x, &mut out, &mut [Complex::new(0.0, 0.0); 64]).unwrap();
        for (z, v) in out.iter().zip(x) {
            assert!(
                (z.re - v).abs() <= 1e-12 * (1.0 + v.abs()),
                "real part: {}, not {v}",
                z.re
            );
        }
    });
}

#[test]
fn a_conjugate_signal_has_the_opposite_frequency() {
    law(
        17,
        [(0.01, 0.2), (0.0, 6.2), (0.5, 2.0)],
        |[f, phase, amp]| {
            let tone: Vec<Complex<f64>> = (0..32)
                .map(|j| {
                    let p = core::f64::consts::TAU * f * f64::from(j) + phase;
                    Complex::new(amp * libm::cos(p), amp * libm::sin(p))
                })
                .collect();
            let conjugate: Vec<Complex<f64>> =
                tone.iter().map(|z| Complex::new(z.re, -z.im)).collect();
            let mut work = [Complex::new(0.0, 0.0); 128];
            let up = tone_frequency(&tone, &mut work).unwrap();
            let down = tone_frequency(&conjugate, &mut work).unwrap();
            assert!((up + down).abs() < 1e-9, "{up} and {down}");
            assert!((up - f).abs() < 1e-6, "found {up}, not {f}");
        },
    );
}

#[test]
fn the_excess_variance_scales_with_the_square_of_the_values() {
    law(
        29,
        [(0.5, 3.0), (0.0, 6.0), (0.1, 2.0), (0.5, 20.0)],
        |[a, b, c, k]| {
            let x = series(a, b, c).map(|v| v + 5.0);
            let noise = [0.1; 16];
            let scaled = x.map(|v| k * v);
            let noise_k = noise.map(|v| k * v);
            let base = excess_variance(&x, &noise).unwrap();
            let big = excess_variance(&scaled, &noise_k).unwrap();
            close("variance", big.variance, k * k * base.variance, 1e-11);
            close("normalized", big.normalized, base.normalized, 1e-9);
        },
    );
}

#[test]
fn a_polar_value_has_the_modulus_of_the_complex_value() {
    law(31, [(-5.0, 5.0), (-5.0, 5.0)], |[re, im]| {
        let variance = ComplexVariance {
            re: 0.01,
            im: 0.01,
            covariance: 0.0,
        };
        let p = polar(Complex::new(re, im), variance).unwrap();
        close("amplitude", p.amplitude, libm::hypot(re, im), 1e-14);
        let turned = polar(Complex::new(-re, -im), variance).unwrap();
        close("opposite sign", turned.amplitude, p.amplitude, 1e-14);
    });
}

#[test]
fn the_false_alarm_probability_falls_with_the_power() {
    law(37, [(0.01, 0.5), (0.0, 0.4)], |[p, d]| {
        let fit = LombScargle {
            terms: 1,
            fit_mean: true,
        };
        let (low, high) = (
            false_alarm_probability(p, 40, fit).unwrap(),
            false_alarm_probability(p + d, 40, fit).unwrap(),
        );
        assert!(
            (0.0..=1.0).contains(&low) && high <= low * (1.0 + 1e-12),
            "{low}, {high}"
        );
    });
}

#[test]
fn multitaper_power_scales_with_the_square_of_the_signal() {
    law(
        41,
        [(0.5, 3.0), (0.0, 6.0), (0.1, 2.0), (0.2, 40.0)],
        |[a, b, c, k]| {
            let x = series(a, b, c);
            let scaled = x.map(|v| k * v);
            let tapers = Tapers {
                half_bandwidth: 2.5,
                count: 3,
            };
            let (mut p, mut q) = ([0.0; 9], [0.0; 9]);
            multitaper(&x[..16], 1.0, tapers, &mut p, &mut [0.0; 1024]).unwrap();
            multitaper(&scaled, 1.0, tapers, &mut q, &mut [0.0; 1024]).unwrap();
            for (p, q) in p.iter().zip(q) {
                assert!(
                    (q - k * k * p).abs() <= 1e-10 * k * k * p.abs() + 1e-300,
                    "{q:e}, {p:e}"
                );
            }
        },
    );
}

#[test]
fn lomb_scargle_does_not_change_with_a_shift_of_the_times() {
    law(
        43,
        [(0.5, 3.0), (0.0, 6.0), (-100.0, 100.0)],
        |[a, b, shift]| {
            let t = [0.0, 0.7, 1.9, 3.1, 4.6, 5.2, 6.9, 8.3];
            let y = t.map(|v| a * libm::sin(1.3 * v + b) + 0.2 * v);
            let s = [0.1; 8];
            let fit = LombScargle {
                terms: 1,
                fit_mean: true,
            };
            let freq = [0.07, 0.19, 0.331];
            let (mut p, mut q) = ([0.0; 3], [0.0; 3]);
            lomb_scargle(&t, &y, &s, &freq, fit, &mut p).unwrap();
            lomb_scargle(&t.map(|v| v + shift), &y, &s, &freq, fit, &mut q).unwrap();
            for (p, q) in p.iter().zip(q) {
                assert!((q - p).abs() <= 1e-6 * (1.0 + p.abs()), "{q:e}, {p:e}");
            }
        },
    );
}

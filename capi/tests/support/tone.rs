// Fixture, property, error and uncertainty checks for the frequency of tones.
#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{Complex, Error, Float, naff, tone_frequency, tone_frequency_u};

#[cfg(test)]
fn signal<T: Float>(n: usize, amplitude: f64, phase: f64, f: f64) -> Vec<Complex<T>> {
    (0..n)
        .map(|j| {
            let a = core::f64::consts::TAU * (f * r(j) + phase);
            Complex::new(
                T::from_f64(amplitude * a.cos()),
                T::from_f64(amplitude * a.sin()),
            )
        })
        .collect()
}

#[cfg(test)]
fn replay<T: Float>(limit: impl Fn(f64) -> f64) {
    for row in common::rows("tone") {
        let n: usize = row.args[0].parse().unwrap();
        let (amplitude, phase) = (row.args[1].parse().unwrap(), row.args[2].parse().unwrap());
        let want: f64 = row.value.parse().unwrap();
        let x = signal::<T>(n, amplitude, phase, want);
        let mut work = vec![Complex::new(T::ZERO, T::ZERO); n];
        let got = tone_frequency(&x, &mut work).unwrap().to_f64();
        let bound = limit(row.scale.parse().unwrap());
        assert!(
            (got - want).abs() <= bound,
            "{:?}: {got} != {want}",
            row.args
        );
        let mut out = [T::ZERO; 1];
        naff(&x, 1, &mut out, &mut work).unwrap();
        assert_eq!(out[0].to_f64().to_bits(), got.to_bits());
    }
}

#[test]
fn fixtures_f64() {
    replay::<f64>(|_| 1e-10);
}

#[test]
fn fixtures_f32() {
    // The limit is 64 epsilon of f32 times the scale.
    replay::<f32>(|scale| 64.0 * f64::from(f32::EPSILON) * scale);
}

#[test]
fn naff_finds_two_tones_ten_bins_apart() {
    for n in [64_usize, 100, 256, 300] {
        for a in [0.0123, -0.2, 0.17, 0.3] {
            let b = a + 10.0 / r(n);
            let b = if b > 0.5 { b - 1.0 } else { b };
            let one = signal::<f64>(n, 2.0, 0.1, a);
            let two = signal::<f64>(n, 1.0, 0.7, b);
            let x: Vec<_> = one.iter().zip(&two).map(|(p, q)| *p + *q).collect();
            let mut work = vec![Complex::new(0.0, 0.0); n];
            let mut out = [0.0; 2];
            naff(&x, 2, &mut out, &mut work).unwrap();
            assert!((out[0] - a).abs() < 1e-3, "n {n}: {out:?} {a} {b}");
            assert!((out[1] - b).abs() < 1e-3, "n {n}: {out:?} {a} {b}");
        }
    }
}

#[test]
fn property_sizes_and_frequencies() {
    let mut seed = 7_u64;
    for n in [5_usize, 9, 17, 31, 100, 129, 500] {
        for _ in 0..4 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let f = (unit(seed) - 0.5) * 0.98;
            let x = signal::<f64>(n, 1.0, 0.3, f);
            let mut work = vec![Complex::new(0.0, 0.0); n];
            let got = tone_frequency(&x, &mut work).unwrap();
            assert!((got - f).abs() < 1e-9, "n {n}: {got} != {f}");
        }
    }
}

#[test]
fn errors_name_the_argument() {
    let x = signal::<f64>(16, 1.0, 0.0, 0.1);
    let mut work = vec![Complex::new(0.0, 0.0); 16];
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        _ => "other",
    };
    let short = tone_frequency(&x[..3], &mut work).unwrap_err();
    assert_eq!(name(short), "x");
    let e = tone_frequency(&x, &mut work[..8]).unwrap_err();
    assert_eq!(name(e), "work");
    let mut bad = x.clone();
    bad[3].re = f64::NAN;
    assert_eq!(name(tone_frequency(&bad, &mut work).unwrap_err()), "x");
    let zero = vec![Complex::new(0.0, 0.0); 16];
    assert_eq!(name(tone_frequency(&zero, &mut work).unwrap_err()), "x");
    let mut out = [0.0; 2];
    assert_eq!(name(naff(&x, 3, &mut out, &mut work).unwrap_err()), "out");
    assert_eq!(name(naff(&x, 0, &mut out, &mut work).unwrap_err()), "count");
    assert!(tone_frequency::<f64>(&[], &mut []).is_err());
}

#[test]
fn std_dev_errors_name_std_dev() {
    let x = signal::<f64>(16, 1.0, 0.0, 0.1);
    let mut work = vec![Complex::new(0.0, 0.0); 16];
    let bad = [
        vec![Complex::new(-1.0, 0.0)],
        vec![Complex::new(0.0, f64::NAN)],
        vec![Complex::new(f64::INFINITY, 0.0)],
        vec![Complex::new(0.1, 0.1); 5],
        vec![],
    ];
    for s in bad {
        match tone_frequency_u(&x, &s, &mut work).unwrap_err() {
            Error::InvalidInput { name, .. } | Error::Length { name, .. } => {
                assert_eq!(name, "std_dev");
            }
            e => panic!("{e:?}"),
        }
    }
}

#[test]
fn uncertainty_bits_zero_monte_carlo_and_bound() {
    let (n, f, s) = (64_usize, 0.1234, 0.05);
    let clean = signal::<f64>(n, 1.0, 0.2, f);
    let mut work = vec![Complex::new(0.0, 0.0); n];
    let plain = tone_frequency(&clean, &mut work).unwrap();
    let (value, zero) = tone_frequency_u(&clean, &[Complex::new(0.0, 0.0)], &mut work).unwrap();
    assert_eq!(value.to_bits(), plain.to_bits());
    assert_eq!(zero, 0.0);
    let (_, u) = tone_frequency_u(&clean, &[Complex::new(s, s)], &mut work).unwrap();
    let each = vec![Complex::new(s, s); n];
    let (_, u_each) = tone_frequency_u(&clean, &each, &mut work).unwrap();
    assert!((u - u_each).abs() <= 1e-12 * u);
    let nf = r(n);
    let bound = 6.0_f64.sqrt() * s / (core::f64::consts::TAU * (nf * (nf * nf - 1.0)).sqrt());
    assert!(u >= bound, "{u} below the bound {bound}");
    // Monte Carlo with a fixed seed.
    let mut state = 12345_u64;
    let mut uniform = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        unit(state)
    };
    let trials = 2000;
    let mut found = Vec::new();
    for _ in 0..trials {
        let x: Vec<_> = clean
            .iter()
            .map(|c| {
                let r = (-2.0 * uniform().ln()).sqrt() * s;
                let a = core::f64::consts::TAU * uniform();
                Complex::new(c.re + r * a.cos(), c.im + r * a.sin())
            })
            .collect();
        found.push(tone_frequency(&x, &mut work).unwrap());
    }
    let mean = found.iter().sum::<f64>() / f64::from(trials);
    let var = found.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (f64::from(trials) - 1.0);
    let ratio = var.sqrt() / u;
    // The sampling error of a standard deviation is 1 / sqrt(2 trials) = 1.6 percent.
    assert!((ratio - 1.0).abs() < 0.08, "ratio {ratio}");
}

#[cfg(test)]
fn r(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[cfg(test)]
fn unit(state: u64) -> f64 {
    (f64::from(u32::try_from(state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
}

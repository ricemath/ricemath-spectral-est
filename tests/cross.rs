//! Fixture, identity and error checks for the cross spectrum, coherence and transfer functions.
use ricemath_spectral_est::cross::{
    coherence, cross_spectrum, cross_spectrum_scratch_len, periodogram, transfer_h1, transfer_h2,
};
use ricemath_spectral_est::{
    Complex, CosineWindow, Detrend, Error, Float, Scaling, Symmetry, WelchOptions, cosine_window,
    welch,
};

struct Case {
    n: usize,
    options: WelchOptions,
    window: Vec<f64>,
    x: Vec<f64>,
    y: Vec<f64>,
    value: &'static str,
    scale: f64,
}

#[cfg(test)]
fn cases(function: &str) -> Vec<Case> {
    let text = include_str!("fixtures/cross.tsv");
    let list = |t: &str| -> Vec<f64> { t.split(',').map(|v| v.parse().unwrap()).collect() };
    let mut found = Vec::new();
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] != function {
            continue;
        }
        let a: Vec<&str> = c[1].split(';').collect();
        let n: usize = a[1].parse().unwrap();
        let mut window = vec![0.0; n];
        let kind = if a[3] == "hann" {
            CosineWindow::Hann
        } else {
            CosineWindow::Rectangular
        };
        cosine_window(kind, Symmetry::Periodic, &mut window).unwrap();
        found.push(Case {
            n,
            options: WelchOptions {
                overlap: a[2].parse().unwrap(),
                detrend: if a[4] == "none" {
                    Detrend::None
                } else {
                    Detrend::Constant
                },
                scaling: if a[5] == "density" {
                    Scaling::Density
                } else {
                    Scaling::Spectrum
                },
            },
            window,
            x: list(a[6]),
            y: list(a[7]),
            value: c[3],
            scale: c[4].parse().unwrap(),
        });
    }
    assert!(!found.is_empty());
    found
}

#[cfg(test)]
fn close(got: f64, want: f64, scale: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-10 * scale,
        "{what}: {got} != {want}"
    );
}

#[cfg(test)]
fn parts(value: &str) -> (Vec<f64>, Vec<f64>) {
    let (re, im) = value.split_once('|').unwrap();
    let f = |t: &str| -> Vec<f64> { t.split(',').map(|v| v.parse().unwrap()).collect() };
    (f(re), f(im))
}

#[test]
fn cross_spectrum_matches_the_direct_sum() {
    for c in cases("cross") {
        let mut out = vec![Complex::ZERO; c.n / 2 + 1];
        let mut scratch = vec![0.0; c.n * 2];
        cross_spectrum(
            &c.x,
            &c.y,
            8.0,
            &c.window,
            c.options,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let (re, im) = parts(c.value);
        for (k, v) in out.iter().enumerate() {
            close(v.re, re[k], c.scale, "re");
            close(v.im, im[k], c.scale, "im");
        }
    }
}

#[test]
fn coherence_matches_the_direct_sum() {
    for c in cases("coherence") {
        let mut out = vec![0.0; c.n / 2 + 1];
        let mut scratch = vec![0.0; c.n * 2];
        let n = coherence(
            &c.x,
            &c.y,
            8.0,
            &c.window,
            c.options,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        assert!(n >= 2);
        let want: Vec<f64> = c.value.split(',').map(|v| v.parse().unwrap()).collect();
        for (k, v) in out.iter().enumerate() {
            assert!((0.0..=1.0).contains(v));
            if want[k] != 0.0 {
                close(*v, want[k], 1.0, "coherence");
            }
        }
    }
}

#[test]
fn transfer_functions_match_the_direct_sum() {
    for c in cases("h1") {
        let mut out = vec![Complex::ZERO; c.n / 2 + 1];
        transfer_h1(
            &c.x,
            &c.y,
            8.0,
            &c.window,
            c.options,
            &mut out,
            &mut vec![0.0; c.n * 2],
        )
        .unwrap();
        let (re, im) = parts(c.value);
        for (k, v) in out.iter().enumerate() {
            if re[k] != 0.0 || im[k] != 0.0 {
                close(v.re, re[k], c.scale, "h1 re");
                close(v.im, im[k], c.scale, "h1 im");
            }
        }
    }
    for c in cases("h2") {
        let mut out = vec![Complex::ZERO; c.n / 2 + 1];
        transfer_h2(
            &c.x,
            &c.y,
            8.0,
            &c.window,
            c.options,
            &mut out,
            &mut vec![0.0; c.n * 2],
        )
        .unwrap();
        let (re, im) = parts(c.value);
        for (k, v) in out.iter().enumerate() {
            if re[k] != 0.0 || im[k] != 0.0 {
                close(v.re, re[k], c.scale, "h2 re");
                close(v.im, im[k], c.scale, "h2 im");
            }
        }
    }
}

#[cfg(test)]
fn signal(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let t = f64::from(u32::try_from(i).unwrap());
            (0.37 * t).sin() + 0.5 * (1.3 * t + 0.4).cos() + 0.1 * (t * t).sin()
        })
        .collect()
}

#[cfg(test)]
fn setup(n: usize) -> (Vec<f64>, WelchOptions) {
    let mut window = vec![0.0; n];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window).unwrap();
    (
        window,
        WelchOptions {
            overlap: n / 2,
            ..WelchOptions::default()
        },
    )
}

#[test]
fn self_cross_spectrum_is_welch() {
    let x = signal(96);
    let (window, options) = setup(16);
    let mut out = vec![Complex::ZERO; 9];
    cross_spectrum(&x, &x, 2.0, &window, options, &mut out, &mut [0.0; 32]).unwrap();
    let mut power = vec![0.0; 9];
    welch(&x, 2.0, &window, options, &mut power, &mut [0.0; 48]).unwrap();
    for (c, p) in out.iter().zip(&power) {
        assert!((c.re - p).abs() <= 1e-12 * p.abs().max(1e-30) + 1e-18);
        assert_eq!(c.im, 0.0);
    }
}

#[test]
fn scaled_copy_has_unit_coherence_and_the_gain() {
    let x = signal(96);
    let y: Vec<f64> = x.iter().map(|v| -2.5 * v).collect();
    let (window, options) = setup(16);
    let mut out = vec![0.0; 9];
    let n = coherence(&x, &y, 1.0, &window, options, &mut out, &mut [0.0; 32]).unwrap();
    assert!(n >= 2);
    for v in &out[1..8] {
        assert!((v - 1.0).abs() < 1e-12);
    }
    let mut h = vec![Complex::ZERO; 9];
    transfer_h1(&x, &y, 1.0, &window, options, &mut h, &mut [0.0; 32]).unwrap();
    let mut g = vec![Complex::ZERO; 9];
    transfer_h2(&x, &y, 1.0, &window, options, &mut g, &mut [0.0; 32]).unwrap();
    for (a, b) in h[1..8].iter().zip(&g[1..8]) {
        assert!((a.re + 2.5).abs() < 1e-10 && a.im.abs() < 1e-10);
        assert!((b.re + 2.5).abs() < 1e-10 && b.im.abs() < 1e-10);
    }
}

#[test]
fn delay_gives_negative_linear_phase() {
    // A circular delay of d samples inside one segment: y[j] = x[(j - d) mod n].
    let n = 16;
    let d = 3;
    let base = signal(n);
    let x: Vec<f64> = base.iter().chain(&base).copied().collect();
    let y: Vec<f64> = (0..2 * n).map(|j| base[(j + n - d) % n]).collect();
    let options = WelchOptions {
        detrend: Detrend::None,
        ..WelchOptions::default()
    };
    let mut h = vec![Complex::ZERO; n / 2 + 1];
    transfer_h1(&x, &y, 1.0, &[1.0; 16], options, &mut h, &mut [0.0; 32]).unwrap();
    for (k, v) in h.iter().enumerate().take(n / 2).skip(1) {
        let want = -2.0 * core::f64::consts::PI * f64::from(u32::try_from(k * d).unwrap())
            / f64::from(u32::try_from(n).unwrap());
        let (s, c) = want.sin_cos();
        assert!(
            (v.re - c).abs() < 1e-9 && (v.im - s).abs() < 1e-9,
            "bin {k}"
        );
    }
}

#[test]
fn periodogram_is_one_segment_welch() {
    let x = signal(16);
    let (window, _) = setup(16);
    let mut p = vec![0.0; 9];
    periodogram(
        &x,
        4.0,
        &window,
        Scaling::Spectrum,
        Detrend::Constant,
        &mut p,
        &mut [0.0; 48],
    )
    .unwrap();
    let mut q = vec![0.0; 9];
    let options = WelchOptions {
        scaling: Scaling::Spectrum,
        ..WelchOptions::default()
    };
    welch(&x, 4.0, &window, options, &mut q, &mut [0.0; 48]).unwrap();
    assert_eq!(p, q);
}

#[test]
fn f32_runs() {
    let x: Vec<f32> = signal(48).iter().map(|v| f32::from_f64(*v)).collect();
    let mut window = [0.0_f32; 16];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window).unwrap();
    let mut out = [0.0_f32; 9];
    let len = cross_spectrum_scratch_len::<f32>(16).unwrap();
    let mut scratch = vec![0.0_f32; len];
    coherence(
        &x,
        &x,
        1.0,
        &window,
        WelchOptions::default(),
        &mut out,
        &mut scratch,
    )
    .unwrap();
    assert!((out[2] - 1.0).abs() < 1e-5);
}

#[cfg(test)]
fn name(e: Result<usize, Error>) -> &'static str {
    match e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn invalid_inputs_give_errors() {
    let x = signal(48);
    let (window, options) = setup(16);
    let mut out = vec![Complex::ZERO; 9];
    let mut s = vec![0.0; 32];
    assert_eq!(
        name(cross_spectrum(
            &x,
            &x[..40],
            1.0,
            &window,
            options,
            &mut out,
            &mut s
        )),
        "y"
    );
    let mut bad = x.clone();
    bad[3] = f64::NAN;
    assert_eq!(
        name(cross_spectrum(
            &x, &bad, 1.0, &window, options, &mut out, &mut s
        )),
        "y"
    );
    assert_eq!(
        name(cross_spectrum(
            &bad, &x, 1.0, &window, options, &mut out, &mut s
        )),
        "x"
    );
    assert_eq!(
        name(cross_spectrum(
            &x, &x, 0.0, &window, options, &mut out, &mut s
        )),
        "rate"
    );
    let o = WelchOptions {
        overlap: 16,
        ..options
    };
    assert_eq!(
        name(cross_spectrum(&x, &x, 1.0, &window, o, &mut out, &mut s)),
        "overlap"
    );
    assert_eq!(
        name(cross_spectrum(&x, &x, 1.0, &[], options, &mut out, &mut s)),
        "window"
    );
    assert_eq!(
        name(cross_spectrum(
            &x,
            &x,
            1.0,
            &window,
            options,
            &mut out,
            &mut s[..4]
        )),
        "scratch"
    );
    assert_eq!(
        name(cross_spectrum(
            &x[..8],
            &x[..8],
            1.0,
            &window,
            options,
            &mut out,
            &mut s
        )),
        "x"
    );
}

#[test]
fn one_segment_and_short_inputs_give_errors() {
    let x = signal(48);
    let (window, options) = setup(16);
    let mut out = vec![Complex::ZERO; 9];
    let mut cout = vec![0.0; 9];
    let mut s = vec![0.0; 32];
    assert_eq!(
        name(cross_spectrum(
            &x,
            &x,
            1.0,
            &window,
            options,
            &mut out[..4],
            &mut s
        )),
        "out"
    );
    // One segment is an error for the coherence.
    assert_eq!(
        name(coherence(
            &x[..16],
            &x[..16],
            1.0,
            &window,
            options,
            &mut cout,
            &mut s
        )),
        "x"
    );
    assert_eq!(
        name(transfer_h1(
            &x,
            &x[..9],
            1.0,
            &window,
            options,
            &mut out,
            &mut s
        )),
        "y"
    );
    assert_eq!(
        name(transfer_h2(
            &x,
            &x[..9],
            1.0,
            &window,
            options,
            &mut out,
            &mut s
        )),
        "y"
    );
    let mut p = vec![0.0; 9];
    let e = periodogram(
        &x[..15],
        1.0,
        &window,
        Scaling::Density,
        Detrend::None,
        &mut p,
        &mut [0.0; 48],
    );
    assert!(matches!(e, Err(Error::InvalidInput { name: "x", .. })));
}

/// A constant window removes DC exactly after constant detrending.
#[cfg(test)]
fn detrended_dc<T: Float>() {
    let x: Vec<T> = (0..27).map(|i| T::from_f64(f64::from(i).sin() + 0.3)).collect();
    let y: Vec<T> = x.iter().map(|v| *v * T::from_f64(1.7)).collect();
    let window = [T::from_f64(0.75); 9];
    let options = WelchOptions {
        overlap: 3,
        detrend: Detrend::Constant,
        scaling: Scaling::Density,
    };
    let mut scratch = vec![T::ZERO; cross_spectrum_scratch_len::<T>(9).unwrap()];
    let mut c = [T::ONE; 5];
    coherence(&x, &y, T::ONE, &window, options, &mut c, &mut scratch).unwrap();
    assert_eq!(c[0], T::ZERO);
    assert!(c[1] > T::from_f64(0.9));
    let mut h = [Complex::new(T::ONE, T::ONE); 5];
    for run in [cross_spectrum::<T>, transfer_h1::<T>, transfer_h2::<T>] {
        run(&x, &y, T::ONE, &window, options, &mut h, &mut scratch).unwrap();
        assert_eq!(h[0], Complex::ZERO);
        assert!(h[1].re.abs() + h[1].im.abs() > T::ZERO);
    }
}

#[test]
fn constant_detrending_removes_dc_for_a_constant_window() {
    detrended_dc::<f64>();
    detrended_dc::<f32>();
}

use ricemath_spectral_est::Float;

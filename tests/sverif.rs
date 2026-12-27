//! SVERIF check of release 0.1: fresh oracle points, edges, error paths and properties.
//! The points come from `tests/sverif/generated/fresh_points.tsv` (made by
//! `tools/sverif/fresh_points.py`). Findings that fail today are `#[ignore]` with a reason.
#[cfg(test)]
mod common;

use ricemath_spectral_est::cross::{
    coherence, cross_spectrum, cross_spectrum_scratch_len, periodogram, transfer_h1, transfer_h2,
};
use ricemath_spectral_est::drw::{
    DampedRandomWalk, drw_covariance, drw_log_likelihood, drw_power, drw_structure_function,
};
use ricemath_spectral_est::lightcurve::{StructureEstimator, structure_function};
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, Error, Float, LombScargle, Scaling, Symmetry,
    Tapers, WelchOptions, WelchUncertainty, analytic_signal, analytic_signal_u, coherent_gain,
    cosine_window, dpss, false_alarm_probability, fast_scratch_len, istft, kaiser, lomb_scargle,
    lomb_scargle_fast, multitaper, multitaper_adaptive, multitaper_f_test, noise_bandwidth, polar,
    stft, stft_u, tone_frequency, welch, welch_u,
};

/// One fresh point: the function, its inputs, the oracle values and the upstream values.
#[cfg(test)]
struct Point {
    name: &'static str,
    args: Vec<&'static str>,
    oracle: Vec<f64>,
    upstream: Vec<f64>,
}

#[cfg(test)]
fn points(function: &str) -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let mut found = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&'static str> = line.split('\t').collect();
        if c[0] != function {
            continue;
        }
        let n = c.len();
        let upstream = if c[n - 1] == "-" {
            Vec::new()
        } else {
            common::list(c[n - 1])
        };
        found.push(Point {
            name: c[0],
            args: c[1..n - 2].to_vec(),
            oracle: common::list(c[n - 2]),
            upstream,
        });
    }
    assert!(!found.is_empty(), "no fresh points for {function}");
    found
}

/// True when every number of the inputs is exact in f32.
#[cfg(test)]
fn exact32(p: &Point) -> bool {
    p.args.iter().all(|a| {
        a.split(',').all(|i| {
            i.parse::<f32>().map_or(true, |v| {
                (f64::from(v) - i.parse::<f64>().unwrap_or(f64::NAN)).abs() == 0.0
            })
        })
    })
}

/// Compare with the oracle and with the upstream value; `bound` is the absolute limit.
#[cfg(test)]
fn compare<T: Float>(p: &Point, got: &[T], bound: f64) {
    for want in [&p.oracle, &p.upstream] {
        if want.is_empty() {
            continue;
        }
        assert_eq!(got.len(), want.len(), "{} {:?}", p.name, p.args);
        for (g, w) in got.iter().zip(want.iter()) {
            assert!(
                (g.to_f64() - w).abs() <= bound,
                "{} {:?}: {g} != {w}",
                p.name,
                p.args
            );
        }
    }
}

#[cfg(test)]
fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

#[cfg(test)]
fn kind(name: &str) -> CosineWindow {
    match name {
        "rectangular" => CosineWindow::Rectangular,
        "hann" => CosineWindow::Hann,
        "hamming" => CosineWindow::Hamming,
        "blackman" => CosineWindow::Blackman,
        "blackman_harris" => CosineWindow::BlackmanHarris,
        _ => CosineWindow::FlatTop,
    }
}

#[cfg(test)]
fn sym(name: &str) -> Symmetry {
    if name == "periodic" {
        Symmetry::Periodic
    } else {
        Symmetry::Symmetric
    }
}

#[cfg(test)]
fn floats<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn windows_and_kaiser<T: Float>() {
    for p in points("cosine_window") {
        let mut out = vec![T::ZERO; p.args[2].parse().unwrap()];
        cosine_window(kind(p.args[0]), sym(p.args[1]), &mut out).unwrap();
        compare(&p, &out, 8.0 * eps::<T>());
    }
    for p in points("kaiser")
        .into_iter()
        .filter(|p| exact32(p) || eps::<T>() < 1e-10)
    {
        let mut out = vec![T::ZERO; p.args[1].parse().unwrap()];
        kaiser(T::from_f64(p.args[0].parse().unwrap()), &mut out).unwrap();
        compare(&p, &out, 8.0 * eps::<T>());
    }
}

#[test]
fn f1_kaiser_large_beta_meets_the_route_tolerance() {
    for p in points("kaiser").into_iter().filter(|p| p.args[0] == "20.0") {
        let mut out = vec![0.0_f64; 64];
        kaiser(20.0, &mut out).unwrap();
        compare(&p, &out, 8.0 * f64::EPSILON);
    }
}

#[test]
fn fresh_windows_and_kaiser_f64() {
    windows_and_kaiser::<f64>();
}

#[test]
fn fresh_windows_and_kaiser_f32() {
    windows_and_kaiser::<f32>();
}

#[cfg(test)]
fn tapers<T: Float>() {
    for (p, r) in points("dpss").into_iter().zip(points("dpss_ratios")) {
        let n: usize = p.args[0].parse().unwrap();
        let count: usize = p.args[2].parse().unwrap();
        let mut out = vec![T::ZERO; n * count];
        let mut ratios = vec![T::ZERO; count];
        dpss(
            T::from_f64(p.args[1].parse().unwrap()),
            count,
            &mut out,
            &mut ratios,
            &mut vec![0.0; 3 * n],
        )
        .unwrap();
        compare(&p, &out, 64.0 * eps::<T>());
        compare(&r, &ratios, 64.0 * eps::<T>());
        for t in out.chunks(n) {
            let sum: f64 = t.iter().map(|v| v.to_f64() * v.to_f64()).sum();
            assert!((sum - 1.0).abs() < 1e-5 + 1e3 * eps::<T>());
        }
    }
}

#[test]
fn fresh_dpss_f64() {
    tapers::<f64>();
}

#[test]
fn fresh_dpss_f32() {
    tapers::<f32>();
}

#[cfg(test)]
fn polars<T: Float>() {
    for p in points("polar").into_iter().filter(exact32) {
        let a: Vec<T> = p
            .args
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let v = ComplexVariance {
            re: a[2],
            im: a[3],
            covariance: a[4],
        };
        let r = polar(Complex::new(a[0], a[1]), v).unwrap();
        let got = [r.amplitude, r.amplitude_std_dev, r.phase, r.phase_std_dev];
        let bound = if eps::<T>() < 1e-10 {
            1e-14 * 8.0
        } else {
            64.0 * eps::<T>() * 8.0
        };
        compare(&p, &got, bound);
    }
}

#[test]
fn fresh_polar_f64() {
    polars::<f64>();
}

#[test]
fn fresh_polar_f32() {
    polars::<f32>();
}

#[cfg(test)]
fn spectra<T: Float>() {
    for p in points("welch") {
        let n: usize = p.args[1].parse().unwrap();
        let options = WelchOptions {
            overlap: p.args[2].parse().unwrap(),
            detrend: if p.args[4] == "none" {
                Detrend::None
            } else {
                Detrend::Constant
            },
            scaling: if p.args[5] == "density" {
                Scaling::Density
            } else {
                Scaling::Spectrum
            },
        };
        let mut window = vec![T::ZERO; n];
        cosine_window(kind(p.args[3]), Symmetry::Periodic, &mut window).unwrap();
        let x = floats::<T>(p.args[6]);
        let rate = T::from_f64(p.args[0].parse().unwrap());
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
        let top = p.oracle.iter().fold(0.0_f64, |m, v| m.max(*v));
        compare(&p, &power, 64.0 * eps::<T>() * top.max(1e-3));
        // The value part of the uncertainty form has the same bits (D2.6).
        let zeros = vec![T::ZERO; x.len()];
        let (mut a, mut b, mut c) = (
            vec![T::ZERO; n / 2 + 1],
            vec![T::ZERO; n / 2 + 1],
            vec![T::ZERO; n / 2 + 1],
        );
        let mut again = vec![T::ZERO; n / 2 + 1];
        let u = WelchUncertainty {
            std_dev: &mut a,
            bias: &mut b,
            degrees_of_freedom: &mut c,
        };
        welch_u(
            &x,
            &zeros,
            rate,
            &window,
            options,
            &mut again,
            u,
            &mut vec![T::ZERO; 16 * n],
        )
        .unwrap();
        assert!(
            again
                .iter()
                .zip(&power)
                .all(|(l, r)| l.to_f64().to_bits() == r.to_f64().to_bits())
        );
        assert!(
            a.iter().all(|v| v.to_f64() == 0.0),
            "zero std_dev gives zero uncertainty"
        );
    }
}

#[test]
fn fresh_welch_f64() {
    spectra::<f64>();
}

#[test]
fn fresh_welch_f32() {
    spectra::<f32>();
}

#[cfg(test)]
fn frames<T: Float>() {
    for p in points("stft") {
        let size: usize = p.args[0].parse().unwrap();
        let hop: usize = p.args[1].parse().unwrap();
        let x = floats::<T>(p.args[2]);
        let mut w = vec![T::ZERO; size];
        cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut w).unwrap();
        let count = (x.len() - size) / hop + 1;
        let mut out = vec![Complex::ZERO; count * (size / 2 + 1)];
        let got = stft(&x, &w, hop, &mut out, &mut vec![Complex::ZERO; 2 * size]).unwrap();
        assert_eq!(got, count);
        let flat: Vec<T> = out.iter().flat_map(|v| [v.re, v.im]).collect();
        compare(
            &p,
            &flat,
            128.0 * eps::<T>() * f64::from(u32::try_from(size).unwrap()),
        );
    }
    for p in points("analytic_signal") {
        let x = floats::<T>(p.args[0]);
        let mut out = vec![Complex::ZERO; x.len()];
        analytic_signal(&x, &mut out, &mut vec![Complex::ZERO; 2 * x.len()]).unwrap();
        let flat: Vec<T> = out.iter().flat_map(|v| [v.re, v.im]).collect();
        compare(
            &p,
            &flat,
            128.0 * eps::<T>() * f64::from(u32::try_from(x.len()).unwrap()),
        );
    }
}

#[test]
fn fresh_stft_and_analytic_signal_f64() {
    frames::<f64>();
}

#[test]
fn fresh_stft_and_analytic_signal_f32() {
    frames::<f32>();
}

#[cfg(test)]
fn options(terms: usize, mean: &str) -> LombScargle {
    LombScargle {
        terms,
        fit_mean: mean == "1",
    }
}

#[cfg(test)]
fn uneven<T: Float>() {
    for p in points("lomb_scargle") {
        let o = options(p.args[0].parse().unwrap(), p.args[1]);
        let (t, y, s, f) = (
            floats::<T>(p.args[2]),
            floats::<T>(p.args[3]),
            floats::<T>(p.args[4]),
            floats::<T>(p.args[5]),
        );
        let mut power = vec![T::ZERO; f.len()];
        lomb_scargle(&t, &y, &s, &f, o, &mut power).unwrap();
        compare(&p, &power, 64.0 * eps::<T>());
    }
    for p in points("false_alarm_probability")
        .into_iter()
        .filter(|p| exact32(p) || eps::<T>() < 1e-10)
    {
        let o = options(p.args[2].parse().unwrap(), p.args[3]);
        let got = false_alarm_probability(
            T::from_f64(p.args[0].parse().unwrap()),
            p.args[1].parse().unwrap(),
            o,
        )
        .unwrap();
        compare(&p, &[got], if eps::<T>() < 1e-10 { 1e-12 } else { 1e-5 });
    }
}

#[test]
fn fresh_uneven_f64() {
    uneven::<f64>();
}

#[test]
fn fresh_uneven_f32() {
    uneven::<f32>();
}

#[cfg(test)]
fn tones<T: Float>(limit: f64) {
    for p in points("tone") {
        let n: usize = p.args[0].parse().unwrap();
        let (amp, phase): (f64, f64) = (p.args[1].parse().unwrap(), p.args[2].parse().unwrap());
        let f = p.oracle[0];
        let x: Vec<Complex<T>> = (0..n)
            .map(|j| {
                let a = core::f64::consts::TAU * (f * f64::from(u32::try_from(j).unwrap()) + phase);
                Complex::new(T::from_f64(amp * a.cos()), T::from_f64(amp * a.sin()))
            })
            .collect();
        let got = tone_frequency(&x, &mut vec![Complex::ZERO; n]).unwrap();
        compare(&p, &[got], limit);
    }
}

#[test]
fn fresh_tone_f64() {
    tones::<f64>(1e-10);
}

#[test]
fn fresh_tone_f32() {
    tones::<f32>(64.0 * f64::from(f32::EPSILON));
}

#[test]
fn fresh_drw_formulas() {
    for (name, tol) in [
        ("drw_covariance", 1e-14),
        ("drw_structure_function", 1e-14),
        ("drw_power", 1e-14),
    ] {
        for p in points(name) {
            let a: Vec<f64> = p.args.iter().map(|s| s.parse().unwrap()).collect();
            let w = DampedRandomWalk {
                std_dev: a[1],
                tau: a[2],
            };
            let got = match name {
                "drw_covariance" => drw_covariance(a[0], w),
                "drw_structure_function" => drw_structure_function(a[0], w),
                _ => drw_power(a[0], w),
            }
            .unwrap();
            compare(&p, &[got], tol * a[1] * a[1].max(1.0) * 4.0 * a[2].max(1.0));
        }
    }
}

#[test]
fn fresh_points_are_not_fixtures() {
    // The generator drops fixture inputs; here a window point and the fixture rows differ.
    let fixed = common::rows("cosine_window");
    assert!(
        fixed
            .iter()
            .all(|r| r.error.is_empty() && !r.scale.is_empty())
    );
    let lengths: Vec<&str> = fixed.iter().map(|r| r.args[2]).collect();
    assert!(
        points("cosine_window")
            .iter()
            .all(|p| !lengths.contains(&p.args[2]))
    );
}

// ----- edges, error paths and properties -----

#[cfg(test)]
fn named<T: core::fmt::Debug>(r: Result<T, Error>, argument: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, argument),
        other => panic!("expected InvalidInput {argument}, got {other:?}"),
    }
}

#[test]
fn d3_2_nonfinite_floats_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut out = [7.0_f64; 4];
        named(kaiser(bad, &mut out), "beta");
        assert_eq!(out, [7.0; 4], "out unchanged");
        let mut r = [0.0; 2];
        named(
            dpss(bad, 2, &mut out, &mut r, &mut [0.0; 12]),
            "half_bandwidth",
        );
        assert!(polar(Complex::new(bad, 1.0), ComplexVariance::ZERO).is_err());
        assert!(
            false_alarm_probability(
                bad,
                10,
                LombScargle {
                    terms: 1,
                    fit_mean: true
                }
            )
            .is_err()
        );
        let w = DampedRandomWalk {
            std_dev: 1.0,
            tau: 1.0,
        };
        assert!(drw_covariance(bad, w).is_err());
        assert!(drw_power(bad, w).is_err());
    }
}

#[test]
fn d3_5_and_d3_6_length_and_input_errors() {
    assert!(matches!(
        cosine_window::<f64>(CosineWindow::Hann, Symmetry::Periodic, &mut []),
        Err(Error::Length { .. } | Error::InvalidInput { .. })
    ));
    named(kaiser(-1.0, &mut [0.0; 3]), "beta");
    let short = tone_frequency(&[Complex::new(1.0, 0.0); 8], &mut [Complex::ZERO; 2]);
    assert!(
        matches!(
            short,
            Err(Error::Length { .. } | Error::InvalidInput { .. })
        ),
        "{short:?}"
    );
}

#[test]
fn d3_10_one_point_windows_are_one_and_symmetric_halves_match() {
    for k in [
        "rectangular",
        "hann",
        "hamming",
        "blackman",
        "blackman_harris",
        "flat_top",
    ] {
        for s in ["symmetric", "periodic"] {
            let mut one = [0.0_f64; 1];
            cosine_window(kind(k), sym(s), &mut one).unwrap();
            assert_eq!(one[0], 1.0, "{k} {s}");
        }
        for n in [2_usize, 7, 64, 129] {
            let mut w = vec![0.0_f64; n];
            cosine_window(kind(k), Symmetry::Symmetric, &mut w).unwrap();
            for i in 0..n / 2 {
                assert_eq!(w[i].to_bits(), w[n - 1 - i].to_bits(), "{k} n {n} i {i}");
            }
        }
    }
}

#[test]
fn d3_12_polar_of_zero_and_negative_variance() {
    let v = ComplexVariance {
        re: 0.25,
        im: 0.25,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(0.0, 0.0), v).is_err());
    let neg = ComplexVariance {
        re: -1.0,
        im: 0.25,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(3.0, 4.0), neg).is_err());
}

#[test]
fn d3_13_false_alarm_limits_and_samples() {
    let o = LombScargle {
        terms: 2,
        fit_mean: true,
    };
    assert_eq!(false_alarm_probability(0.0, 20, o).unwrap(), 1.0);
    assert_eq!(false_alarm_probability(1.0, 20, o).unwrap(), 0.0);
    for samples in [4, 5] {
        match false_alarm_probability(0.5, samples, o) {
            Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => {
                assert_eq!(name, "samples");
            }
            other => panic!("expected an error naming samples, got {other:?}"),
        }
    }
    assert!(false_alarm_probability(0.5, 6, o).is_ok());
    for terms in [0, 5] {
        named(
            false_alarm_probability(
                0.5,
                40,
                LombScargle {
                    terms,
                    fit_mean: true,
                },
            ),
            "options",
        );
    }
}

#[test]
fn d3_7_error_write_has_no_path_in_the_public_api() {
    // The variant exists and prints; no public function takes a writer, so no call returns it.
    assert_eq!(Error::Write.to_string(), "the writer reported an error");
}

#[test]
fn f2_error_write_is_documented_as_unreachable() {
    let doc = include_str!("../src/error.rs");
    assert!(doc.contains("No function of this crate returns this variant today"));
    for file in [
        include_str!("../src/welch.rs"),
        include_str!("../src/frames.rs"),
        include_str!("../src/multitaper.rs"),
        include_str!("../src/uneven.rs"),
        include_str!("../src/taper.rs"),
    ] {
        assert!(!file.contains("Error::Write"));
    }
}

#[test]
fn d3_19_drw_rejects_bad_parameters() {
    for (s, t) in [(0.0, 1.0), (-1.0, 1.0), (1.0, 0.0), (1.0, -2.0)] {
        assert!(drw_covariance(1.0, DampedRandomWalk { std_dev: s, tau: t }).is_err());
    }
}

#[test]
fn d3_2_window_figures_error_paths() {
    assert!(coherent_gain::<f64>(&[]).is_err());
    assert!(noise_bandwidth::<f64>(&[]).is_err());
    let g = coherent_gain(&[1.0, 3.0]).unwrap();
    assert_eq!(g, 2.0);
    assert_eq!(noise_bandwidth(&[1.0, 3.0]).unwrap(), 2.0 * 10.0 / 16.0);
}

#[test]
fn d4_2_kaiser_properties() {
    let mut w = [0.0_f64; 33];
    kaiser(0.0, &mut w).unwrap();
    assert!(w.iter().all(|v| (*v - 1.0).abs() == 0.0));
    let mut last = 1.0;
    for beta in [1.0, 4.0, 8.0, 14.0] {
        kaiser(beta, &mut w).unwrap();
        assert!((w[16] - 1.0).abs() < 1e-15);
        assert!((0..16).all(|i| w[i].to_bits() == w[32 - i].to_bits()));
        assert!(w[0] < last, "narrower with beta");
        last = w[0];
    }
}

#[test]
fn d4_9_analytic_real_part_is_input() {
    for n in [3_usize, 8, 31, 64, 100] {
        let x: Vec<f64> = (0..n)
            .map(|i| f64::from(u32::try_from(i * 7 % 13).unwrap()) / 4.0 - 1.0)
            .collect();
        let mut out = vec![Complex::ZERO; n];
        analytic_signal(&x, &mut out, &mut vec![Complex::ZERO; 2 * n]).unwrap();
        for (a, b) in out.iter().zip(&x) {
            assert!((a.re - b).abs() < 1e-12, "n {n}");
        }
    }
}

#[test]
fn f3_cgo_binds_the_functions_of_pure_go() {
    let cgo = include_str!("../go/cgo/spectralestcgo.go");
    assert!(cgo.contains("func CrossSpectrumScratchLen("));
    for name in [
        "Periodogram",
        "CrossSpectrum",
        "Coherence",
        "TransferH1",
        "TransferH2",
        "DrwCovariance",
        "DrwCovarianceU",
        "DrwStructureFunction",
        "DrwStructureFunctionU",
        "DrwPower",
        "DrwPowerU",
        "DrwFromDrivingAmplitude",
        "DrwFromSfInfinity",
        "DrwLogLikelihood",
        "DrwFitMean",
        "DrwSimulate",
        "BendingPowerLaw",
        "BrokenPowerLaw",
        "StructureFunction",
        "InterpolatedCrossCorrelation",
        "DiscreteCorrelation",
        "ExcessVarianceOf",
        "CorrelationIntervalOf",
    ] {
        for suffix in ["", "F32"] {
            assert!(
                cgo.contains(&format!("func {name}{suffix}(")),
                "go/cgo lacks {name}{suffix}"
            );
        }
    }
}

/// The bound of a fresh point: `rel` times the largest oracle value, and at least `rel`.
#[cfg(test)]
fn bound_of(p: &Point, rel64: f64, rel32: f64, single: bool) -> f64 {
    let top = p.oracle.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    (if single { rel32 } else { rel64 }) * top
}

#[cfg(test)]
fn cross_setup<T: Float>(p: &Point) -> (T, Vec<T>, WelchOptions, Vec<T>, Vec<T>) {
    let n: usize = p.args[1].parse().unwrap();
    let mut window = vec![T::ZERO; n];
    cosine_window(kind(p.args[3]), Symmetry::Periodic, &mut window).unwrap();
    let options = WelchOptions {
        overlap: p.args[2].parse().unwrap(),
        detrend: if p.args[4] == "none" {
            Detrend::None
        } else {
            Detrend::Constant
        },
        scaling: if p.args[5] == "density" {
            Scaling::Density
        } else {
            Scaling::Spectrum
        },
    };
    let rate = T::from_f64(p.args[0].parse().unwrap());
    (rate, window, options, floats(p.args[6]), floats(p.args[7]))
}

#[cfg(test)]
fn cross_family<T: Float>() {
    let single = eps::<T>() > 1e-10;
    for p in points("cross_spectrum") {
        let (rate, w, o, x, y) = cross_setup::<T>(&p);
        let bins = w.len() / 2 + 1;
        let mut out = vec![Complex::ZERO; bins];
        let mut scratch = vec![T::ZERO; cross_spectrum_scratch_len::<T>(w.len()).unwrap()];
        cross_spectrum(&x, &y, rate, &w, o, &mut out, &mut scratch).unwrap();
        let flat: Vec<T> = out
            .iter()
            .map(|v| v.re)
            .chain(out.iter().map(|v| v.im))
            .collect();
        compare(&p, &flat, bound_of(&p, 1e-10, 2e-4, single));
    }
    for p in points("coherence") {
        let (rate, w, o, x, y) = cross_setup::<T>(&p);
        let mut out = vec![T::ZERO; w.len() / 2 + 1];
        let mut scratch = vec![T::ZERO; cross_spectrum_scratch_len::<T>(w.len()).unwrap()];
        coherence(&x, &y, rate, &w, o, &mut out, &mut scratch).unwrap();
        compare(&p, &out, if single { 2e-3 } else { 1e-9 });
    }
    for (name, h2) in [("transfer_h1", false), ("transfer_h2", true)] {
        for p in points(name) {
            let (rate, w, o, x, y) = cross_setup::<T>(&p);
            let mut out = vec![Complex::ZERO; w.len() / 2 + 1];
            let mut scratch = vec![T::ZERO; cross_spectrum_scratch_len::<T>(w.len()).unwrap()];
            if h2 {
                transfer_h2(&x, &y, rate, &w, o, &mut out, &mut scratch).unwrap();
            } else {
                transfer_h1(&x, &y, rate, &w, o, &mut out, &mut scratch).unwrap();
            }
            let flat: Vec<T> = out
                .iter()
                .map(|v| v.re)
                .chain(out.iter().map(|v| v.im))
                .collect();
            compare(&p, &flat, bound_of(&p, 1e-9, 5e-3, single));
        }
    }
    for p in points("periodogram") {
        let n: usize = p.args[1].parse().unwrap();
        let mut w = vec![T::ZERO; n];
        cosine_window(kind(p.args[2]), Symmetry::Periodic, &mut w).unwrap();
        let detrend = if p.args[3] == "none" {
            Detrend::None
        } else {
            Detrend::Constant
        };
        let scaling = if p.args[4] == "density" {
            Scaling::Density
        } else {
            Scaling::Spectrum
        };
        let x = floats::<T>(p.args[5]);
        let mut out = vec![T::ZERO; n / 2 + 1];
        let mut scratch = vec![T::ZERO; 8 * n + 16];
        let rate = T::from_f64(p.args[0].parse().unwrap());
        periodogram(&x, rate, &w, scaling, detrend, &mut out, &mut scratch).unwrap();
        compare(&p, &out, bound_of(&p, 1e-10, 2e-4, single));
    }
}

#[test]
fn fresh_cross_family_f64() {
    cross_family::<f64>();
}

#[test]
fn fresh_cross_family_f32() {
    cross_family::<f32>();
}

#[cfg(test)]
fn multitapers<T: Float>() {
    let single = eps::<T>() > 1e-10;
    for name in ["multitaper", "multitaper_adaptive", "multitaper_f_test"] {
        for p in points(name) {
            let x = floats::<T>(p.args[3]);
            let n = x.len();
            let t = Tapers {
                half_bandwidth: T::from_f64(p.args[1].parse().unwrap()),
                count: p.args[2].parse().unwrap(),
            };
            let rate = T::from_f64(p.args[0].parse().unwrap());
            let mut out = vec![T::ZERO; n / 2 + 1];
            let mut scratch = vec![0.0; t.count * (n + 4) + 5 * n];
            match name {
                "multitaper" => multitaper(&x, rate, t, &mut out, &mut scratch),
                "multitaper_adaptive" => multitaper_adaptive(&x, rate, t, &mut out, &mut scratch),
                _ => multitaper_f_test(&x, rate, t, &mut out, &mut scratch),
            }
            .unwrap();
            let rel = if name == "multitaper_f_test" {
                1e-7
            } else {
                1e-9
            };
            compare(&p, &out, bound_of(&p, rel, 2e-3, single));
        }
    }
}

#[test]
fn fresh_multitaper_family_f64() {
    multitapers::<f64>();
}

#[test]
fn fresh_multitaper_family_f32() {
    multitapers::<f32>();
}

#[cfg(test)]
fn fast_lomb<T: Float>() {
    for p in points("lomb_scargle_fast") {
        let o = LombScargle {
            terms: p.args[0].parse().unwrap(),
            fit_mean: p.args[1] == "1",
        };
        let (t, y, s, f) = (
            floats::<T>(p.args[2]),
            floats::<T>(p.args[3]),
            floats::<T>(p.args[4]),
            floats::<T>(p.args[5]),
        );
        let mut out = vec![T::ZERO; f.len()];
        let mut scratch = vec![0.0; fast_scratch_len(f.len(), o).unwrap()];
        lomb_scargle_fast(&t, &y, &s, &f, o, &mut out, &mut scratch).unwrap();
        // The fast form is an approximation of the fit: the bound is that of the approximation.
        compare(&p, &out, if eps::<T>() > 1e-10 { 5e-3 } else { 1e-5 });
    }
}

#[test]
fn fresh_lomb_scargle_fast_f64() {
    fast_lomb::<f64>();
}

#[test]
fn fresh_lomb_scargle_fast_f32() {
    fast_lomb::<f32>();
}

#[cfg(test)]
fn structure_and_likelihood<T: Float>() {
    let single = eps::<T>() > 1e-10;
    for p in points("structure_function") {
        let est = if p.args[0] == "rms" {
            StructureEstimator::RootMeanSquare
        } else {
            StructureEstimator::MeanAbsolute
        };
        let (t, y, s, e) = (
            floats::<T>(p.args[1]),
            floats::<T>(p.args[2]),
            floats::<T>(p.args[3]),
            floats::<T>(p.args[4]),
        );
        let m = e.len() - 1;
        let (mut sq, mut pairs, mut work) = (vec![T::ZERO; m], vec![0_u64; m], vec![0.0; 3 * m]);
        structure_function(&t, &y, &s, &e, est, &mut sq, &mut pairs, &mut work).unwrap();
        compare(&p, &sq, bound_of(&p, 1e-10, 1e-4, single));
    }
    for p in points("drw_log_likelihood") {
        let (t, y, s) = (
            floats::<T>(p.args[0]),
            floats::<T>(p.args[1]),
            floats::<T>(p.args[2]),
        );
        let walk = DampedRandomWalk {
            std_dev: T::from_f64(p.args[4].parse().unwrap()),
            tau: T::from_f64(p.args[5].parse().unwrap()),
        };
        let mean = T::from_f64(p.args[3].parse().unwrap());
        let got = drw_log_likelihood(&t, &y, &s, mean, walk).unwrap();
        compare(&p, &[got], bound_of(&p, 1e-9, 1e-4, single));
    }
}

#[test]
fn fresh_structure_function_and_drw_likelihood_f64() {
    structure_and_likelihood::<f64>();
}

#[test]
fn fresh_structure_function_and_drw_likelihood_f32() {
    structure_and_likelihood::<f32>();
}

#[cfg(test)]
fn wave(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let t = f64::from(u32::try_from(i).unwrap());
            (0.9 * t).sin() + 0.5 * (2.3 * t + 0.4).cos() + 0.25 * (t * t).sin()
        })
        .collect()
}

#[test]
fn d3_4_overflow_is_returned_for_a_result_that_does_not_fit() {
    let x = vec![1e200; 16];
    let t = Tapers {
        half_bandwidth: 2.0,
        count: 3,
    };
    let mut p = vec![7.0; 9];
    let r = multitaper(&x, 1.0, t, &mut p, &mut vec![0.0; 3 * 20 + 80]);
    assert!(matches!(r, Err(Error::Overflow { .. })), "{r:?}");
}

#[test]
fn d3_1_range_ends_of_the_scratch_and_option_limits() {
    let o = |terms| LombScargle {
        terms,
        fit_mean: true,
    };
    assert!(fast_scratch_len(2, o(0)).is_err());
    assert!(fast_scratch_len(2, o(1)).is_ok());
    assert!(fast_scratch_len(2, o(4)).is_ok());
    assert!(fast_scratch_len(2, o(5)).is_err());
    assert!(fast_scratch_len(1, o(1)).is_err());
    let w = vec![1.0; 8];
    let x = wave(8);
    let (mut out, mut scratch) = (vec![0.0; 5], vec![0.0; 64]);
    let run = |overlap, out: &mut [f64], scratch: &mut [f64]| {
        let options = WelchOptions {
            overlap,
            ..WelchOptions::default()
        };
        welch(&x, 1.0, &w, options, out, scratch)
    };
    assert!(run(7, &mut out, &mut scratch).is_ok());
    assert!(run(8, &mut out, &mut scratch).is_err());
}

#[test]
fn d4_1_rectangular_is_one_and_hann_overlap_adds_to_a_constant() {
    let mut w = vec![0.0_f64; 16];
    cosine_window(CosineWindow::Rectangular, Symmetry::Periodic, &mut w).unwrap();
    assert!(w.iter().all(|v| (*v - 1.0).abs() < 1e-15));
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut w).unwrap();
    for i in 0..8 {
        assert!((w[i] + w[i + 8] - 1.0).abs() < 1e-14);
    }
}

#[test]
fn d4_3_dpss_tapers_are_orthonormal_and_ratios_fall() {
    let (n, count) = (40, 4);
    let (mut out, mut ratios) = (vec![0.0; n * count], vec![0.0; count]);
    dpss(3.0, count, &mut out, &mut ratios, &mut vec![0.0; 3 * n]).unwrap();
    for a in 0..count {
        for b in 0..count {
            let dot: f64 = (0..n).map(|i| out[a * n + i] * out[b * n + i]).sum();
            let want = if a == b { 1.0 } else { 0.0 };
            assert!((dot - want).abs() < 1e-9, "{a} {b} {dot}");
        }
    }
    assert!(ratios.iter().all(|r| *r > 0.0 && *r <= 1.0));
    assert!(ratios.windows(2).all(|p| p[0] > p[1]));
}

#[test]
fn d4_4_to_d4_8_welch_and_cross_properties() {
    let n = 32;
    let x = wave(n);
    let y: Vec<f64> = x.iter().map(|v| 2.0 * v).collect();
    let mut rect = vec![0.0; n];
    cosine_window(CosineWindow::Rectangular, Symmetry::Periodic, &mut rect).unwrap();
    let spectrum = WelchOptions {
        overlap: 0,
        detrend: Detrend::None,
        scaling: Scaling::Spectrum,
    };
    // D4.4: Parseval for one rectangular segment.
    let mut p = vec![0.0; n / 2 + 1];
    welch(&x, 1.0, &rect, spectrum, &mut p, &mut vec![0.0; 8 * n]).unwrap();
    let mean_square = x.iter().map(|v| v * v).sum::<f64>() / 32.0;
    assert!((p.iter().sum::<f64>() - mean_square).abs() < 1e-12);
    // D4.6: a scale of 2 gives power times 4 and the same coherence.
    let mut q = vec![0.0; n / 2 + 1];
    welch(&y, 1.0, &rect, spectrum, &mut q, &mut vec![0.0; 8 * n]).unwrap();
    assert!(p.iter().zip(&q).all(|(a, b)| (4.0 * a - b).abs() < 1e-12));
    // D4.7 and D4.8 on a long input with Hann segments.
    let long = wave(128);
    let scaled: Vec<f64> = long.iter().map(|v| 3.0 * v).collect();
    let mut hann = vec![0.0; 16];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut hann).unwrap();
    let o = WelchOptions {
        overlap: 8,
        ..WelchOptions::default()
    };
    let mut scratch = vec![0.0; 8 * 16 + 16];
    let (mut c1, mut c2) = (vec![0.0; 9], vec![0.0; 9]);
    coherence(&long, &scaled, 1.0, &hann, o, &mut c1, &mut scratch).unwrap();
    let noisy: Vec<f64> = long
        .iter()
        .zip(wave(128).iter().rev())
        .map(|(a, b)| a + b)
        .collect();
    coherence(&long, &noisy, 1.0, &hann, o, &mut c2, &mut scratch).unwrap();
    assert!(c1.iter().all(|v| (v - 1.0).abs() < 1e-9));
    assert!(c2.iter().all(|v| (0.0..=1.0).contains(v)));
    let (mut h1, mut h2) = (vec![Complex::ZERO; 9], vec![Complex::ZERO; 9]);
    transfer_h1(&long, &scaled, 1.0, &hann, o, &mut h1, &mut scratch).unwrap();
    transfer_h2(&long, &scaled, 1.0, &hann, o, &mut h2, &mut scratch).unwrap();
    for (a, b) in h1.iter().zip(&h2) {
        assert!((a.re - b.re).abs() < 1e-9 && (a.im - b.im).abs() < 1e-9);
    }
    // D4.8: the cross spectrum of x with itself is real and equals the periodogram.
    let mut cs = vec![Complex::ZERO; 9];
    cross_spectrum(&long, &long, 1.0, &hann, o, &mut cs, &mut scratch).unwrap();
    let mut wl = vec![0.0; 9];
    welch(&long, 1.0, &hann, o, &mut wl, &mut scratch).unwrap();
    for (c, w) in cs.iter().zip(&wl) {
        assert!(c.im.abs() < 1e-12 && (c.re - w).abs() < 1e-12 * (1.0 + w.abs()));
    }
    let mut per = vec![0.0; 9];
    let (d, s) = (Detrend::None, Scaling::Density);
    periodogram(&long[..16], 1.0, &hann, s, d, &mut per, &mut scratch).unwrap();
    assert!(per.iter().all(|v| *v >= 0.0));
}

#[test]
fn d4_13_and_d4_14_lomb_scargle_properties() {
    let t: Vec<f64> = (0..40)
        .map(|i| f64::from(i) * 0.5 + f64::from(i % 3) * 0.125)
        .collect();
    let y: Vec<f64> = t.iter().map(|v| 2.0 + (0.7 * v).sin()).collect();
    let o = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    let f = [0.05, 0.11, 0.2, 0.31];
    let mut base = [0.0; 4];
    lomb_scargle(&t, &y, &[0.5], &f, o, &mut base).unwrap();
    assert!(base.iter().all(|v| (0.0..=1.0).contains(v)));
    let shifted: Vec<f64> = t.iter().map(|v| v + 100.0).collect();
    let up: Vec<f64> = y.iter().map(|v| v + 9.0).collect();
    let mut a = [0.0; 4];
    lomb_scargle(&shifted, &y, &[0.5], &f, o, &mut a).unwrap();
    assert!(a.iter().zip(&base).all(|(p, q)| (p - q).abs() < 1e-9));
    lomb_scargle(&t, &up, &[0.5], &f, o, &mut a).unwrap();
    assert!(a.iter().zip(&base).all(|(p, q)| (p - q).abs() < 1e-9));
    let rev = [f[3], f[2], f[1], f[0]];
    lomb_scargle(&t, &y, &[0.5], &rev, o, &mut a).unwrap();
    assert!(
        a.iter()
            .rev()
            .zip(&base)
            .all(|(p, q)| (p - q).abs() < 1e-12)
    );
    let (mut last, mut last_n) = (1.0, 1.0);
    for k in 1..10_u8 {
        let p = f64::from(k) / 10.0;
        let v = false_alarm_probability(p, 30, o).unwrap();
        assert!((0.0..=1.0).contains(&v) && v <= last);
        last = v;
        let w = false_alarm_probability(0.3, 10 + 5 * usize::from(k), o).unwrap();
        assert!(w <= last_n);
        last_n = w;
    }
}

#[test]
fn d4_16_drw_properties() {
    let w = DampedRandomWalk {
        std_dev: 1.5,
        tau: 2.0,
    };
    assert_eq!(drw_covariance(0.0, w).unwrap(), 2.25);
    let mut last_c = 3.0_f64;
    let mut last_p = 100.0_f64;
    for k in 1..30 {
        let l = f64::from(k) * 0.4;
        let c = drw_covariance(l, w).unwrap();
        assert!(c < last_c);
        last_c = c;
        let p = drw_power(l / 10.0, w).unwrap();
        assert!(p < last_p);
        last_p = p;
        let sf = drw_structure_function(l, w).unwrap();
        assert!((sf * sf - 2.0 * (2.25 - c)).abs() < 1e-12);
    }
    let far = drw_structure_function(200.0, w).unwrap();
    assert!((far - 2.0_f64.sqrt() * 1.5).abs() < 1e-9);
}

#[cfg(test)]
fn window_figures<T: Float>() {
    for p in points("window_figures") {
        let w = floats::<T>(p.args[0]);
        let got = [coherent_gain(&w).unwrap(), noise_bandwidth(&w).unwrap()];
        compare(&p, &got, 32.0 * eps::<T>());
    }
}

#[test]
fn fresh_window_figures_f64() {
    window_figures::<f64>();
}

#[test]
fn fresh_window_figures_f32() {
    window_figures::<f32>();
}

#[test]
#[ignore = "F6: README and CHANGELOG omit the public drw_covariance function"]
fn f6_readme_and_changelog_list_the_public_drw_covariance() {
    for text in [
        include_str!("../README.md"),
        include_str!("../CHANGELOG.md"),
    ] {
        assert!(
            text.contains("drw_covariance"),
            "F6: missing drw_covariance"
        );
    }
}

#[test]
#[ignore = "F6: Complex::new has no doc example"]
fn f6_complex_constructor_has_a_doc_example() {
    assert!(
        include_str!("../src/complex.rs").contains("```"),
        "F6: Complex::new has no doc example"
    );
}

// Given neighbouring lengths, both transform routes must have fresh oracle inputs.
#[test]
fn r2_neighbouring_lengths_have_oracles() {
    for n in [127, 128, 129] {
        assert!(points("stft").iter().any(|p| p.args[0] == n.to_string()));
        assert!(
            points("analytic_signal")
                .iter()
                .any(|p| floats::<f64>(p.args[0]).len() == n)
        );
    }
}

#[cfg(test)]
fn r2_named<T: core::fmt::Debug>(result: Result<T, Error>, name: &str) {
    match result.unwrap_err() {
        Error::InvalidInput { name: got, .. } | Error::Length { name: got, .. } => {
            assert_eq!(got, name);
        }
        error => panic!("expected {name}, got {error:?}"),
    }
}

#[cfg(test)]
fn r2_taper_limits<T: Float>(tiny: T, largest: T) {
    let seven = T::from_f64(7.0);
    for beta in [
        T::ZERO,
        tiny,
        T::from_f64(600.0),
        T::from_f64(601.0),
        largest,
    ] {
        for n in [1, 2, 3, 8, 9] {
            let mut out = vec![seven; n];
            kaiser(beta, &mut out).unwrap();
            assert!(
                out.iter()
                    .all(|v| v.is_finite() && *v >= T::ZERO && *v <= T::ONE)
            );
            assert_eq!(out, out.iter().copied().rev().collect::<Vec<_>>());
            if n % 2 == 1 {
                assert_eq!(out[n / 2], T::ONE);
            }
        }
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut out = [seven; 4];
        r2_named(kaiser(T::from_f64(bad), &mut out), "beta");
        assert_eq!(out, [seven; 4]);
    }
    r2_named(kaiser(T::ZERO, &mut []), "out");
    for w in [
        vec![],
        vec![T::from_f64(f64::NAN)],
        vec![T::from_f64(f64::INFINITY)],
        vec![T::from_f64(f64::NEG_INFINITY)],
    ] {
        r2_named(coherent_gain(&w), "window");
        r2_named(noise_bandwidth(&w), "window");
    }
    for w in [[T::ZERO; 2], [T::ONE, -T::ONE]] {
        r2_named(noise_bandwidth(&w), "window");
        assert_eq!(coherent_gain(&w).unwrap(), T::ZERO);
    }
    for value in [tiny, largest, -largest] {
        assert_eq!(coherent_gain(&[value; 3]).unwrap(), value);
        assert_eq!(noise_bandwidth(&[value; 3]).unwrap(), T::ONE);
    }
    // A residual subnormal sum makes the exact bandwidth exceed either output type.
    assert!(matches!(
        noise_bandwidth(&[T::ONE, -T::ONE, tiny]),
        Err(Error::Overflow {
            function: "noise_bandwidth"
        })
    ));
}

#[cfg(test)]
fn r2_dpss_limits<T: Float>(tiny: T) {
    let seven = T::from_f64(7.0);
    for (count, len, half, ratios_len, work_len, name) in [
        (0, 8, 1.0, 2, 24, "count"),
        (1, 0, 1.0, 2, 24, "out"),
        (3, 8, 1.0, 3, 24, "out"),
        (3, 6, 0.5, 3, 24, "count"),
        (2, 8, 1.0, 1, 12, "ratios"),
        (2, 8, 1.0, 2, 11, "work"),
        (2, 8, 0.0, 2, 12, "half_bandwidth"),
        (2, 8, -1.0, 2, 12, "half_bandwidth"),
        (2, 8, 2.0, 2, 12, "half_bandwidth"),
        (2, 8, f64::MAX, 2, 12, "half_bandwidth"),
        (2, 8, f64::NAN, 2, 12, "half_bandwidth"),
        (2, 8, f64::INFINITY, 2, 12, "half_bandwidth"),
        (2, 8, f64::NEG_INFINITY, 2, 12, "half_bandwidth"),
    ] {
        let (mut out, mut ratios, mut work) = (
            vec![seven; len],
            vec![seven; ratios_len],
            vec![7.0; work_len],
        );
        r2_named(
            dpss(T::from_f64(half), count, &mut out, &mut ratios, &mut work),
            name,
        );
        assert!(out.iter().chain(&ratios).all(|v| *v == seven));
        assert_eq!(work, vec![7.0; work_len]);
    }
    for n in [1, 2, 7, 16] {
        let size = f64::from(u32::try_from(n).unwrap());
        for half in [tiny, T::from_f64(size * (0.5 - eps::<T>()))] {
            for count in [1, n] {
                let (mut out, mut ratios, mut work) = (
                    vec![T::ZERO; n * count],
                    vec![seven; count + 1],
                    vec![7.0; 3 * n + 1],
                );
                dpss(half, count, &mut out, &mut ratios, &mut work).unwrap();
                assert_eq!(ratios[count], seven);
                assert_eq!(work[3 * n], 7.0);
                assert!(
                    ratios[..count]
                        .iter()
                        .all(|r| r.is_finite() && *r >= T::ZERO && *r <= T::ONE)
                );
                for (i, a) in out.chunks_exact(n).enumerate() {
                    for (j, b) in out.chunks_exact(n).enumerate() {
                        let dot: f64 = a.iter().zip(b).map(|(x, y)| x.to_f64() * y.to_f64()).sum();
                        assert!((dot - f64::from(i == j)).abs() <= 64.0 * eps::<T>());
                    }
                }
            }
        }
    }
}

#[test]
fn r2_taper_boundaries_f64() {
    r2_taper_limits(f64::from_bits(1), f64::MAX);
    r2_dpss_limits(f64::from_bits(1));
}

#[test]
fn r2_taper_boundaries_f32() {
    r2_taper_limits(f32::from_bits(1), f32::MAX);
    r2_dpss_limits(f32::from_bits(1));
}

#[cfg(test)]
fn r2_analytic_properties<T: Float>() {
    for n in [127, 128, 129] {
        let size = f64::from(u32::try_from(n).unwrap());
        // Even periodic input, exactly zero DC (and zero Nyquist for even n).
        let mut x = vec![T::ZERO; n];
        x[0] = T::from_f64(2.0);
        x[2] = -T::ONE;
        x[n - 2] = -T::ONE;
        let mut out = vec![Complex::ZERO; n];
        analytic_signal(&x, &mut out, &mut vec![Complex::ZERO; 2 * n]).unwrap();
        let dot: f64 = out.iter().map(|z| z.re.to_f64() * z.im.to_f64()).sum();
        assert!(dot.abs() <= 128.0 * eps::<T>());
        for (z, value) in out.iter().zip(&x) {
            assert_eq!(z.re.to_f64().to_bits(), value.to_f64().to_bits());
        }
        let re_energy: f64 = out.iter().map(|z| z.re.to_f64().powi(2)).sum();
        let im_energy: f64 = out.iter().map(|z| z.im.to_f64().powi(2)).sum();
        assert!((re_energy - im_energy).abs() <= 128.0 * eps::<T>() * re_energy);
        // Independent full complex DFT, accumulated in f64 for either output type.
        let mut negative_power = 0.0;
        let mut positive_power = 0.0;
        for k in 0..n {
            let frequency = f64::from(u32::try_from(k).unwrap());
            let (mut re, mut im) = (0.0, 0.0);
            for (j, z) in out.iter().enumerate() {
                let angle =
                    core::f64::consts::TAU * frequency * f64::from(u32::try_from(j).unwrap())
                        / size;
                let (sin, cos) = angle.sin_cos();
                re += z.re.to_f64() * cos + z.im.to_f64() * sin;
                im += z.im.to_f64() * cos - z.re.to_f64() * sin;
            }
            let power = re * re + im * im;
            if k > n / 2 {
                negative_power += power;
            } else if k > 0 {
                positive_power += power;
            }
        }
        assert!(positive_power > 1.0);
        assert!(negative_power / positive_power <= (128.0 * eps::<T>()).powi(2));
    }
}

#[cfg(test)]
fn r2_same_bits<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) {
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(b) {
        assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
        assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
    }
}

#[cfg(test)]
fn r2_frame_closure<T: Float>() {
    for n in [7, 8, 16] {
        let hop = n / 2;
        let length = n + 3 * hop;
        let x: Vec<T> = (0..length)
            .map(|i| T::from_f64(f64::from(u32::try_from(i % 9).unwrap()) / 8.0))
            .collect();
        let mut window = vec![T::ZERO; n];
        // Hamming at half overlap is constant for even lengths, with nonzero edges.
        cosine_window(CosineWindow::Hamming, Symmetry::Periodic, &mut window).unwrap();
        if n % 2 == 0 {
            for i in 0..hop {
                assert!(
                    (window[i].to_f64() + window[i + hop].to_f64() - 1.08).abs()
                        <= 8.0 * eps::<T>()
                );
            }
        }
        let bins = 4 * (n / 2 + 1);
        let mut plain = vec![Complex::ZERO; bins];
        let mut scratch = vec![Complex::ZERO; 3 * length];
        assert_eq!(stft(&x, &window, hop, &mut plain, &mut scratch).unwrap(), 4);
        let mut recovered = vec![T::ZERO; length];
        assert_eq!(
            istft(&plain, &window, hop, &mut recovered, &mut scratch).unwrap(),
            length
        );
        for (a, b) in recovered.iter().zip(&x) {
            assert!((a.to_f64() - b.to_f64()).abs() <= 128.0 * eps::<T>());
        }
        let mut analytic = vec![Complex::ZERO; length];
        analytic_signal(&x, &mut analytic, &mut scratch).unwrap();
        r2_frame_uncertainties(&x, &window, hop, &plain, &analytic, &mut scratch);
    }
}

#[cfg(test)]
fn r2_frame_uncertainties<T: Float>(
    x: &[T],
    window: &[T],
    hop: usize,
    plain: &[Complex<T>],
    analytic: &[Complex<T>],
    scratch: &mut [Complex<T>],
) {
    let bins = plain.len();
    let length = x.len();
    for sigma in [T::ZERO, T::from_f64(0.25)] {
        let mut values = vec![Complex::ZERO; bins];
        let mut broadcast = vec![ComplexVariance::ZERO; bins];
        let mut array = vec![ComplexVariance::ZERO; bins];
        assert_eq!(
            stft_u(
                x,
                &[sigma],
                window,
                hop,
                &mut values,
                &mut broadcast,
                scratch
            )
            .unwrap(),
            4
        );
        r2_same_bits(&values, plain);
        stft_u(
            x,
            &vec![sigma; length],
            window,
            hop,
            &mut values,
            &mut array,
            scratch,
        )
        .unwrap();
        r2_same_bits(&values, plain);
        assert_eq!(broadcast, array);
        if sigma == T::ZERO {
            assert_eq!(broadcast, vec![ComplexVariance::ZERO; bins]);
        }
        let mut values = vec![Complex::ZERO; length];
        let mut broadcast = vec![ComplexVariance::ZERO; length];
        let mut array = vec![ComplexVariance::ZERO; length];
        analytic_signal_u(x, &[sigma], &mut values, &mut broadcast, scratch).unwrap();
        r2_same_bits(&values, analytic);
        analytic_signal_u(x, &vec![sigma; length], &mut values, &mut array, scratch).unwrap();
        r2_same_bits(&values, analytic);
        assert_eq!(broadcast, array);
        if sigma == T::ZERO {
            assert_eq!(broadcast, vec![ComplexVariance::ZERO; length]);
        }
    }
}

#[test]
fn r2_analytic_spectrum_and_frame_closure_f64() {
    r2_analytic_properties::<f64>();
    r2_frame_closure::<f64>();
}

#[test]
fn r2_analytic_spectrum_and_frame_closure_f32() {
    r2_analytic_properties::<f32>();
    r2_frame_closure::<f32>();
}

#[cfg(test)]
fn r2_frame_limits<T: Float>(tiny: T, largest: T) {
    let one = T::ONE;
    let marker = Complex::new(T::from_f64(7.0), T::from_f64(3.0));
    for n in [1, 3, 4] {
        let x = vec![one; n];
        let window = vec![one; n];
        let mut out = vec![marker; n + 1];
        let mut scratch = vec![Complex::ZERO; 3 * n];
        r2_named(stft(&x, &window, 0, &mut out, &mut scratch), "hop");
        r2_named(stft(&x, &[], 1, &mut out, &mut scratch), "window");
        r2_named(stft(&[], &window, 1, &mut out, &mut scratch), "x");
        r2_named(stft(&x, &window, 1, &mut [], &mut scratch), "out");
        r2_named(
            stft(&x, &window, 1, &mut out, &mut scratch[..2 * n - 1]),
            "scratch",
        );
        r2_named(analytic_signal(&[], &mut out, &mut scratch), "x");
        r2_named(analytic_signal(&x, &mut out[..n - 1], &mut scratch), "out");
        r2_named(
            analytic_signal(&x, &mut out, &mut scratch[..2 * n - 1]),
            "scratch",
        );
        assert_eq!(out, vec![marker; n + 1]);
        r2_frame_noise_limits(&x, &window, &mut out, &mut scratch, marker);
        // An arbitrarily large hop is valid for a single whole frame.
        assert_eq!(
            stft(&x, &window, usize::MAX, &mut out, &mut scratch).unwrap(),
            1
        );
        assert_eq!(out[n], marker);
        analytic_signal(&vec![tiny; n], &mut out, &mut scratch).unwrap();
        assert!(
            out[..n]
                .iter()
                .all(|z| z.re.is_finite() && z.im.is_finite())
        );
        assert_eq!(out[n], marker);
        let mut recovered = vec![one; n + 1];
        r2_named(istft(&[], &window, 1, &mut recovered, &mut scratch), "x");
        r2_named(
            istft(
                &vec![Complex::ZERO; n / 2 + 1],
                &vec![T::ZERO; n],
                1,
                &mut recovered,
                &mut scratch,
            ),
            "window",
        );
        r2_named(
            istft(
                &vec![Complex::ZERO; n / 2 + 1],
                &window,
                1,
                &mut [],
                &mut scratch,
            ),
            "out",
        );
        r2_named(
            istft(
                &vec![Complex::ZERO; n / 2 + 1],
                &window,
                1,
                &mut recovered,
                &mut scratch[..2 * n - 1],
            ),
            "scratch",
        );
        r2_named(
            istft(
                &vec![Complex::ZERO; 2 * (n / 2 + 1)],
                &window,
                n + 1,
                &mut recovered,
                &mut scratch,
            ),
            "hop",
        );
        assert_eq!(recovered, vec![one; n + 1]);
    }
    r2_frame_overflow(tiny, largest);
}

#[cfg(test)]
fn r2_frame_noise_limits<T: Float>(
    x: &[T],
    window: &[T],
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
    marker: Complex<T>,
) {
    let n = x.len();
    let one = T::ONE;
    let mut variance = vec![ComplexVariance::ZERO; n + 1];
    r2_named(
        stft_u(x, &[one], window, 1, out, &mut [], scratch),
        "variance",
    );
    r2_named(
        analytic_signal_u(x, &[one], out, &mut [], scratch),
        "variance",
    );
    r2_named(
        analytic_signal_u(x, &[one], out, &mut variance, &mut scratch[..3 * n - 1]),
        "scratch",
    );
    for noise in [
        vec![],
        vec![one; n + 1],
        vec![-one],
        vec![T::from_f64(f64::NAN)],
        vec![T::from_f64(f64::INFINITY)],
        vec![T::from_f64(f64::NEG_INFINITY)],
    ] {
        r2_named(
            stft_u(x, &noise, window, 1, out, &mut variance, scratch),
            "std_dev",
        );
        r2_named(
            analytic_signal_u(x, &noise, out, &mut variance, scratch),
            "std_dev",
        );
    }
    assert_eq!(out, vec![marker; n + 1]);
    assert_eq!(variance, vec![ComplexVariance::ZERO; n + 1]);
}

#[cfg(test)]
fn r2_frame_nonfinite<T: Float>() {
    let marker = Complex::new(T::from_f64(7.0), T::from_f64(3.0));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = T::from_f64(bad);
        let mut out = [marker; 3];
        let mut scratch = [Complex::ZERO; 12];
        r2_named(
            stft(&[bad; 4], &[T::ONE; 4], 1, &mut out, &mut scratch),
            "x",
        );
        r2_named(
            stft(&[T::ONE; 4], &[bad; 4], 1, &mut out, &mut scratch),
            "window",
        );
        r2_named(analytic_signal(&[bad; 3], &mut out, &mut scratch), "x");
        assert_eq!(out, [marker; 3]);
        for bad_frame in [Complex::new(bad, T::ZERO), Complex::new(T::ZERO, bad)] {
            let mut real = [T::ONE; 4];
            r2_named(
                istft(&[bad_frame; 3], &[T::ONE; 4], 1, &mut real, &mut scratch),
                "x",
            );
            assert_eq!(real, [T::ONE; 4]);
        }
    }
}

#[cfg(test)]
fn r2_frame_overflow<T: Float>(tiny: T, largest: T) {
    for n in [3, 4] {
        let mut out = vec![Complex::ZERO; n];
        let mut scratch = vec![Complex::ZERO; 3 * n];
        let mut variance = vec![ComplexVariance::ZERO; n];
        let x = vec![largest; n];
        assert!(matches!(
            stft(&x, &vec![T::ONE; n], 1, &mut out, &mut scratch),
            Err(Error::Overflow { function: "frames" })
        ));
        assert!(matches!(
            analytic_signal(&x, &mut out, &mut scratch),
            Err(Error::Overflow { function: "frames" })
        ));
        assert!(matches!(
            stft(&x, &vec![largest; n], 1, &mut out, &mut scratch),
            Err(Error::Overflow { function: "frames" })
        ));
        assert!(matches!(
            stft_u(
                &vec![T::ZERO; n],
                &[largest],
                &vec![T::ONE; n],
                1,
                &mut out,
                &mut variance,
                &mut scratch
            ),
            Err(Error::Overflow { function: "frames" })
        ));
        assert!(matches!(
            analytic_signal_u(
                &vec![T::ZERO; n],
                &[largest],
                &mut out,
                &mut variance,
                &mut scratch
            ),
            Err(Error::Overflow { function: "frames" })
        ));
        let mut real = vec![T::ZERO; n];
        let frames = vec![Complex::new(largest, T::ZERO); n / 2 + 1];
        assert!(matches!(
            istft(
                &frames,
                &vec![T::from_f64(0.25); n],
                1,
                &mut real,
                &mut scratch
            ),
            Err(Error::Overflow { function: "frames" })
        ));
        // A finite inverse frame divided by a subnormal window cannot fit.
        let frames = vec![Complex::new(T::ONE, T::ZERO); n / 2 + 1];
        let result = istft(&frames, &vec![tiny; n], 1, &mut real, &mut scratch);
        if eps::<T>() < 1e-10 {
            r2_named(result, "window");
        } else {
            assert!(matches!(
                result,
                Err(Error::Overflow { function: "frames" })
            ));
        }
    }
}

#[test]
fn r2_frame_boundaries_and_overflow_f64() {
    r2_frame_limits(f64::from_bits(1), f64::MAX);
    r2_frame_nonfinite::<f64>();
}

#[test]
fn r2_frame_boundaries_and_overflow_f32() {
    r2_frame_limits(f32::from_bits(1), f32::MAX);
    r2_frame_nonfinite::<f32>();
}

// Given a large exact offset, window sums must retain the small exact variations.
#[test]
fn r2_f32_large_offset_and_small_variation() {
    let x: Vec<f32> = (0..128_u32)
        .map(|i| 65_536.0 + f32::from(u16::try_from(i % 8).unwrap()) / 64.0)
        .collect();
    let sum: f64 = x.iter().map(|v| f64::from(*v)).sum();
    let squares: f64 = x.iter().map(|v| f64::from(*v).powi(2)).sum();
    let gain = coherent_gain(&x).unwrap();
    assert!((f64::from(gain) - sum / 128.0).abs() <= f64::from(f32::EPSILON) * 65_536.0);
    let bandwidth = noise_bandwidth(&x).unwrap();
    assert!(
        (f64::from(bandwidth) - 128.0 * squares / sum.powi(2)).abs() <= f64::from(f32::EPSILON)
    );
    let mut out = vec![Complex::ZERO; 128];
    analytic_signal(&x, &mut out, &mut vec![Complex::ZERO; 256]).unwrap();
    for (a, b) in out.iter().zip(&x) {
        assert_eq!(a.re.to_bits(), b.to_bits());
    }
    // Remove the offset exactly, then compare Hilbert parts. The offset has no Hilbert part.
    let centered: Vec<f32> = x.iter().map(|v| *v - 65_536.0).collect();
    let mut reference = vec![Complex::ZERO; 128];
    analytic_signal(&centered, &mut reference, &mut vec![Complex::ZERO; 256]).unwrap();
    for (a, b) in out.iter().zip(&reference) {
        assert!((a.im - b.im).abs() <= 128.0 * f32::EPSILON);
    }
}

// Given representable bandwidth endpoints, both output types must accept the
// interior neighbour, reject the exterior neighbour, and ignore old work data.
#[cfg(test)]
fn r2_dpss_adjacent_bandwidths<T: Float>(lower: T, upper: T, outside: T) {
    let n = 8;
    let marker = T::from_f64(7.0);
    for half in [lower, upper] {
        let mut out = [marker; 64];
        let mut ratios = [marker; 9];
        let mut work = [f64::NAN; 25];
        dpss(half, n, &mut out, &mut ratios, &mut work).unwrap();
        assert!(out.iter().all(|v| v.is_finite()));
        assert!(
            ratios[..n]
                .iter()
                .all(|r| r.is_finite() && *r >= T::ZERO && *r <= T::ONE)
        );
        assert_eq!(ratios[n], marker);
        assert!(work[24].is_nan());
        for (i, a) in out.chunks_exact(n).enumerate() {
            for (j, b) in out.chunks_exact(n).enumerate() {
                let dot: f64 = a.iter().zip(b).map(|(x, y)| x.to_f64() * y.to_f64()).sum();
                assert!((dot - f64::from(i == j)).abs() <= 64.0 * eps::<T>());
            }
        }
    }
    for half in [-lower, T::ZERO, T::from_f64(4.0), outside] {
        let mut out = [marker; 64];
        let mut ratios = [marker; 8];
        let mut work = [7.0; 24];
        r2_named(
            dpss(half, n, &mut out, &mut ratios, &mut work),
            "half_bandwidth",
        );
        assert_eq!(out, [marker; 64]);
        assert_eq!(ratios, [marker; 8]);
        assert_eq!(work, [7.0; 24]);
    }
    // A huge count must fail before any length arithmetic or buffer mutation.
    let mut out = [marker; 8];
    let mut ratios = [marker; 8];
    let mut work = [7.0; 24];
    r2_named(
        dpss(T::ONE, usize::MAX, &mut out, &mut ratios, &mut work),
        "out",
    );
    assert_eq!(out, [marker; 8]);
    assert_eq!(ratios, [marker; 8]);
    assert_eq!(work, [7.0; 24]);
}

#[test]
fn r2_dpss_adjacent_bandwidths_f64() {
    r2_dpss_adjacent_bandwidths(
        f64::from_bits(1),
        f64::from_bits(4.0_f64.to_bits() - 1),
        f64::from_bits(4.0_f64.to_bits() + 1),
    );
}

#[test]
fn r2_dpss_adjacent_bandwidths_f32() {
    r2_dpss_adjacent_bandwidths(
        f32::from_bits(1),
        f32::from_bits(4.0_f32.to_bits() - 1),
        f32::from_bits(4.0_f32.to_bits() + 1),
    );
}

// Given unequal independent noise, compare both Fourier routes with the
// coefficient-square definition in spec/stft.yaml and spec/analytic_signal.yaml.
#[cfg(test)]
fn r2_frame_direct_moments<T: Float>() {
    for n in [127, 128, 129] {
        let size = f64::from(u32::try_from(n).unwrap());
        let hop = n / 2;
        let length = n + hop;
        let x: Vec<T> = (0..length)
            .map(|j| T::from_f64(f64::from(u32::try_from(j % 7).unwrap()) / 8.0))
            .collect();
        let noise: Vec<T> = (0..length)
            .map(|j| T::from_f64(f64::from(u32::try_from(1 + j % 11).unwrap()) / 64.0))
            .collect();
        let window: Vec<T> = (0..n)
            .map(|j| T::from_f64(f64::from(u32::try_from(1 + j % 3).unwrap()) / 4.0))
            .collect();
        let bins = n / 2 + 1;
        let mut values = vec![Complex::ZERO; 2 * bins];
        let mut moments = vec![ComplexVariance::ZERO; 2 * bins];
        let mut scratch = vec![Complex::ZERO; 3 * n];
        assert_eq!(
            stft_u(
                &x,
                &noise,
                &window,
                hop,
                &mut values,
                &mut moments,
                &mut scratch
            )
            .unwrap(),
            2
        );
        for (frame, row) in moments.chunks_exact(bins).enumerate() {
            for (k, got) in row.iter().enumerate() {
                let mut want = ComplexVariance::<f64>::ZERO;
                for (j, w) in window.iter().enumerate() {
                    let phase =
                        core::f64::consts::TAU * f64::from(u32::try_from(k * j).unwrap()) / size;
                    let (sin, cos) = phase.sin_cos();
                    let sigma = w.to_f64() * noise[frame * hop + j].to_f64();
                    want.re += (sigma * cos).powi(2);
                    want.im += (sigma * sin).powi(2);
                    want.covariance -= sigma.powi(2) * sin * cos;
                }
                for (actual, expected) in [
                    (got.re, want.re),
                    (got.im, want.im),
                    (got.covariance, want.covariance),
                ] {
                    assert!((actual.to_f64() - expected).abs() <= 128.0 * eps::<T>() * size);
                }
            }
        }
        r2_analytic_direct_moments(&x[..n], &noise[..n], &mut scratch);
    }
}

#[cfg(test)]
fn r2_analytic_direct_moments<T: Float>(x: &[T], noise: &[T], scratch: &mut [Complex<T>]) {
    let n = x.len();
    let size = f64::from(u32::try_from(n).unwrap());
    let mut values = vec![Complex::ZERO; n];
    let mut moments = vec![ComplexVariance::ZERO; n];
    analytic_signal_u(x, noise, &mut values, &mut moments, scratch).unwrap();
    // Finite sine sums are independent of the implementation's closed-form kernel.
    let kernel: Vec<f64> = (0..n)
        .map(|lag| {
            2.0 / size
                * (1..n.div_ceil(2))
                    .map(|k| {
                        (core::f64::consts::TAU * f64::from(u32::try_from(k * lag).unwrap()) / size)
                            .sin()
                    })
                    .sum::<f64>()
        })
        .collect();
    for (i, got) in moments.iter().enumerate() {
        let imaginary: f64 = noise[..n]
            .iter()
            .enumerate()
            .map(|(j, s)| (s.to_f64() * kernel[(i + n - j) % n]).powi(2))
            .sum();
        assert!((got.re.to_f64() - noise[i].to_f64().powi(2)).abs() <= eps::<T>());
        assert!((got.im.to_f64() - imaginary).abs() <= 128.0 * eps::<T>() * size);
        assert_eq!(got.covariance, T::ZERO);
    }
}

#[test]
fn r2_frame_direct_moments_f64() {
    r2_frame_direct_moments::<f64>();
}

#[test]
fn r2_frame_direct_moments_f32() {
    r2_frame_direct_moments::<f32>();
}

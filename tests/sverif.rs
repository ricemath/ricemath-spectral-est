//! SVERIF check of release 0.1: fresh oracle points, edges, error paths and properties.
//! The points come from `tests/sverif/generated/fresh_points.tsv` (made by
//! `tools/sverif/fresh_points.py`). Findings that fail today are `#[ignore]` with a reason.
#[cfg(test)]
mod common;

use ricemath_spectral_est::cross::{
    coherence, cross_spectrum, cross_spectrum_scratch_len, periodogram, transfer_h1, transfer_h2,
};
use ricemath_spectral_est::drw::{
    DampedRandomWalk, bending_power_law, broken_power_law, drw_covariance, drw_covariance_u,
    drw_fit_mean, drw_log_likelihood, drw_power, drw_power_u, drw_simulate, drw_structure_function,
    drw_structure_function_u,
};
use ricemath_spectral_est::lightcurve::{
    Interpolate, StructureEstimator, discrete_correlation, interpolated_cross_correlation,
    structure_function,
};
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, Error, Float, LombScargle,
    LombScargleUncertainty, Scaling, Symmetry, Tapers, WelchOptions, WelchUncertainty,
    analytic_signal, coherent_gain, cosine_window, dpss, false_alarm_probability, fast_scratch_len,
    kaiser, lomb_scargle, lomb_scargle_fast, lomb_scargle_u, multitaper, multitaper_adaptive,
    multitaper_f_test, naff, noise_bandwidth, polar, stft, tone_frequency, tone_frequency_u, welch,
    welch_u,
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
        if eps::<T>() < 1e-10 {
            for (value, expected) in got.iter().zip(&p.oracle) {
                assert!((value.to_f64() - expected).abs() <= 1e-14 * (1.0 + expected.abs()));
            }
        } else {
            compare(&p, &got, 64.0 * eps::<T>() * 8.0);
        }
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
        compare(&p, &out, if eps::<T>() > 1e-10 { 5e-3 } else { 1e-10 });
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
fn f6_complex_constructor_has_a_doc_example() {
    assert!(
        include_str!("../src/complex.rs").contains("```"),
        "F6: Complex::new has no doc example"
    );
}

/// Read the public declarations, not a second hand-maintained name list.
#[cfg(test)]
fn public_sources() -> [(&'static str, &'static str); 12] {
    [
        ("Complex", include_str!("../src/complex.rs")),
        ("cross", include_str!("../src/cross.rs")),
        ("DampedRandomWalk", include_str!("../src/drw.rs")),
        ("frames", include_str!("../src/frames.rs")),
        ("lightcurve", include_str!("../src/lightcurve.rs")),
        ("multitaper", include_str!("../src/multitaper.rs")),
        ("taper", include_str!("../src/taper.rs")),
        ("tone", include_str!("../src/tone.rs")),
        ("uncertainty", include_str!("../src/uncertainty.rs")),
        ("uneven", include_str!("../src/uneven.rs")),
        ("Welch", include_str!("../src/welch.rs")),
        ("window", include_str!("../src/window.rs")),
    ]
}

/// Public methods need the type name to distinguish the two constructors.
#[cfg(test)]
fn public_functions() -> Vec<String> {
    let mut names = Vec::new();
    for (owner, source) in public_sources() {
        for line in source.lines() {
            let text = line.trim_start();
            let Some(rest) = text
                .strip_prefix("pub fn ")
                .or_else(|| text.strip_prefix("pub const fn "))
            else {
                continue;
            };
            let name = rest.split(['<', '(']).next().unwrap();
            names.push(if line.starts_with(' ') {
                format!("{owner}::{name}")
            } else {
                name.to_owned()
            });
        }
    }
    names
}

#[test]
fn f6_complete_public_names_are_listed() {
    for name in public_functions() {
        for (path, text) in [
            ("README.md", include_str!("../README.md")),
            ("CHANGELOG.md", include_str!("../CHANGELOG.md")),
        ] {
            assert!(
                text.contains(&format!("`{name}`")),
                "F6: {path} lacks {name}"
            );
        }
    }
    for source in public_sources()
        .map(|(_, source)| source)
        .into_iter()
        .chain([
            include_str!("../src/error.rs"),
            include_str!("../src/float.rs"),
        ])
    {
        for line in source.lines() {
            if let Some(rest) = line
                .strip_prefix("pub struct ")
                .or_else(|| line.strip_prefix("pub enum "))
                .or_else(|| line.strip_prefix("pub trait "))
            {
                let name = rest.split(['<', ':', ' ', '{']).next().unwrap();
                for text in [
                    include_str!("../README.md"),
                    include_str!("../CHANGELOG.md"),
                ] {
                    assert!(
                        text.contains(&format!("`{name}`")),
                        "F6: missing public type {name}"
                    );
                }
            }
        }
    }
    let primitive = include_str!("../src/float.rs")
        .split("macro_rules!")
        .next()
        .unwrap();
    for line in primitive.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("fn ") {
            let name = rest.split('(').next().unwrap();
            for text in [
                include_str!("../README.md"),
                include_str!("../CHANGELOG.md"),
                include_str!("../docs/sverif/report.md"),
            ] {
                assert!(
                    text.contains(&format!("`Float::{name}`")),
                    "F6: missing primitive method {name}"
                );
            }
        }
    }
}

#[test]
fn documentation_audit_covers_every_public_function() {
    let report = include_str!("../docs/sverif/report.md");
    for name in public_functions() {
        let prefix = format!("| `{name}` |");
        let row = report
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("F4: no contract and oracle audit for {name}"));
        let cells: Vec<&str> = row.split('|').filter(|v| !v.trim().is_empty()).collect();
        assert_eq!(cells.len(), 9, "F4: incomplete audit row for {name}");
    }
    for heading in [
        "Units", "Range", "f32", "Errors", "Output", "Example", "Source", "Oracle",
    ] {
        assert!(
            report.contains(heading),
            "F4: missing audit field {heading}"
        );
    }
}

/// Independent closed forms fill routes that formerly had only closure tests.
#[test]
fn audit_definition_oracles() {
    audit_model_definitions();
    audit_inverse_definition();
    audit_lightcurve_definitions();
}

#[cfg(test)]
fn audit_model_definitions() {
    use ricemath_spectral_est::drw::{bending_power_law, broken_power_law};
    // The two definitions in docs/methods/drw.md, evaluated without the crate's helpers.
    for frequency in [0.5_f64, 1.0, 2.0, 4.0] {
        let ratio = frequency / 2.0;
        let bend = 3.0 / (1.0 + ratio * ratio);
        let broken = if ratio <= 1.0 {
            3.0
        } else {
            3.0 / (ratio * ratio)
        };
        assert_eq!(
            bending_power_law(frequency, 3.0, 2.0, 0.0, 2.0).unwrap(),
            bend
        );
        assert_eq!(
            broken_power_law(frequency, 3.0, 2.0, 0.0, 2.0).unwrap(),
            broken
        );
    }
    let from_drive = DampedRandomWalk::from_driving_amplitude(2.0_f64, 8.0).unwrap();
    assert_eq!(from_drive.std_dev, 2.0 * (8.0_f64 / 2.0).sqrt());
    let from_sf = DampedRandomWalk::from_sf_infinity(2.0_f64, 8.0).unwrap();
    assert_eq!(from_sf.std_dev, 2.0 / 2.0_f64.sqrt());
}

#[cfg(test)]
fn audit_inverse_definition() {
    use ricemath_spectral_est::istft;
    // Inverse DFT of a DC-only spectrum, from the normalization in spec/stft.yaml.
    let mut out = [0.0; 4];
    istft(
        &[Complex::new(8.0, 0.0), Complex::ZERO, Complex::ZERO],
        &[1.0; 4],
        4,
        &mut out,
        &mut [Complex::ZERO; 8],
    )
    .unwrap();
    assert_eq!(out, [8.0 / 4.0; 4]);
}

#[cfg(test)]
fn audit_lightcurve_definitions() {
    use ricemath_spectral_est::lightcurve::{
        Interpolate, correlation_interval, discrete_correlation, excess_variance,
        interpolated_cross_correlation,
    };
    let t = [0.0, 1.0, 2.0, 3.0];
    let a = [1.0_f64, 3.0, 2.0, 6.0];
    let b = [2.0_f64, 1.0, 5.0, 4.0];
    let mean_a = a.iter().sum::<f64>() / 4.0;
    let mean_b = b.iter().sum::<f64>() / 4.0;
    let sum_a = a.iter().map(|v| (v - mean_a).powi(2)).sum::<f64>();
    let sum_b = b.iter().map(|v| (v - mean_b).powi(2)).sum::<f64>();
    let products: Vec<f64> = a
        .iter()
        .zip(b)
        .map(|(x, y)| (x - mean_a) * (y - mean_b) / (sum_a * sum_b).sqrt())
        .collect();
    let pearson = products.iter().sum::<f64>();
    let (mut r, mut pairs) = ([0.0], [0_usize]);
    interpolated_cross_correlation(
        &t,
        &a,
        &t,
        &b,
        &[0.0],
        Interpolate::Both,
        3,
        &mut r,
        &mut pairs,
    )
    .unwrap();
    assert!((r[0] - pearson).abs() <= 8.0 * f64::EPSILON);
    assert_eq!(pairs[0], a.len());
    let (mut err, mut counts) = ([0.0], [0_u64]);
    discrete_correlation(
        &t,
        &a,
        &[0.0],
        &t,
        &b,
        &[0.0],
        &[-0.5, 0.5],
        &mut r,
        &mut err,
        &mut counts,
        &mut [0.0; 2],
    )
    .unwrap();
    let error = (products
        .iter()
        .map(|v| (4.0 * v - pearson).powi(2))
        .sum::<f64>()
        / (4.0 * 3.0))
        .sqrt();
    assert!((r[0] - pearson).abs() <= 8.0 * f64::EPSILON);
    assert!((err[0] - error).abs() <= 8.0 * f64::EPSILON);
    assert_eq!(counts[0], 4);
    let excess = excess_variance(&a, &[0.0]).unwrap();
    assert!((excess.variance - sum_a / 3.0).abs() <= 8.0 * f64::EPSILON);
    assert!((excess.normalized - sum_a / (3.0 * mean_a * mean_a)).abs() <= 8.0 * f64::EPSILON);
    // At r=0 the Alexander series in spec/lightcurve.yaml has zbar=0.
    let n = 10.0_f64;
    let sz =
        ((1.0 + 4.0 / (2.0 * (n - 1.0)) + 22.0 / (6.0 * (n - 1.0).powi(2))) / (n - 1.0)).sqrt();
    let interval = correlation_interval(0.0_f64, 10).unwrap();
    assert!((interval.lower_error - sz.tanh()).abs() <= 8.0 * f64::EPSILON);
    assert!((interval.upper_error - sz.tanh()).abs() <= 8.0 * f64::EPSILON);
}

/// Embedded inputs also work when the package harness relocates test binaries.
#[cfg(test)]
fn audit_specs() -> [(&'static str, &'static str); 23] {
    [
        (
            "spec/analytic_signal.yaml",
            include_str!("../spec/analytic_signal.yaml"),
        ),
        (
            "spec/coherence.yaml",
            include_str!("../spec/coherence.yaml"),
        ),
        ("spec/complex.yaml", include_str!("../spec/complex.yaml")),
        (
            "spec/cosine_window.yaml",
            include_str!("../spec/cosine_window.yaml"),
        ),
        (
            "spec/cross_spectrum.yaml",
            include_str!("../spec/cross_spectrum.yaml"),
        ),
        ("spec/dpss.yaml", include_str!("../spec/dpss.yaml")),
        ("spec/drw.yaml", include_str!("../spec/drw.yaml")),
        (
            "spec/false_alarm_probability.yaml",
            include_str!("../spec/false_alarm_probability.yaml"),
        ),
        ("spec/kaiser.yaml", include_str!("../spec/kaiser.yaml")),
        (
            "spec/lightcurve.yaml",
            include_str!("../spec/lightcurve.yaml"),
        ),
        (
            "spec/lomb_scargle.yaml",
            include_str!("../spec/lomb_scargle.yaml"),
        ),
        (
            "spec/lomb_scargle_fast.yaml",
            include_str!("../spec/lomb_scargle_fast.yaml"),
        ),
        (
            "spec/multitaper.yaml",
            include_str!("../spec/multitaper.yaml"),
        ),
        (
            "spec/multitaper_adaptive.yaml",
            include_str!("../spec/multitaper_adaptive.yaml"),
        ),
        (
            "spec/multitaper_f_test.yaml",
            include_str!("../spec/multitaper_f_test.yaml"),
        ),
        ("spec/naff.yaml", include_str!("../spec/naff.yaml")),
        (
            "spec/periodogram.yaml",
            include_str!("../spec/periodogram.yaml"),
        ),
        ("spec/polar.yaml", include_str!("../spec/polar.yaml")),
        ("spec/stft.yaml", include_str!("../spec/stft.yaml")),
        (
            "spec/tone_frequency.yaml",
            include_str!("../spec/tone_frequency.yaml"),
        ),
        (
            "spec/transfer_function.yaml",
            include_str!("../spec/transfer_function.yaml"),
        ),
        ("spec/welch.yaml", include_str!("../spec/welch.yaml")),
        (
            "spec/window_figures.yaml",
            include_str!("../spec/window_figures.yaml"),
        ),
    ]
}

#[cfg(test)]
fn validation_test_sources() -> [(&'static str, &'static str); 12] {
    [
        ("tests/window.rs", include_str!("window.rs")),
        ("tests/taper.rs", include_str!("taper.rs")),
        ("tests/polar.rs", include_str!("polar.rs")),
        ("tests/welch.rs", include_str!("welch.rs")),
        ("tests/cross.rs", include_str!("cross.rs")),
        ("tests/frames.rs", include_str!("frames.rs")),
        ("tests/multitaper.rs", include_str!("multitaper.rs")),
        ("tests/uneven.rs", include_str!("uneven.rs")),
        ("tests/tone.rs", include_str!("tone.rs")),
        ("tests/drw.rs", include_str!("drw.rs")),
        ("tests/lightcurve.rs", include_str!("lightcurve.rs")),
        ("tests/sverif.rs", include_str!("sverif.rs")),
    ]
}

#[test]
fn validation_clauses_have_tests_and_audited_bounds() {
    let report = include_str!("../docs/sverif/report.md");
    for (path, source) in audit_specs() {
        let mut route = "";
        let mut clause = "";
        for line in source.lines() {
            if let Some(value) = line.strip_prefix("  - route: ") {
                route = value;
            }
            if let Some(value) = line.strip_prefix("    what: ") {
                clause = value;
            }
            if let Some(target) = line.strip_prefix("    test: ") {
                let (file, name) = target.split_once("::").unwrap();
                let (_, test) = validation_test_sources()
                    .into_iter()
                    .find(|(path, _)| *path == file)
                    .unwrap();
                assert!(
                    test.contains(&format!("fn {name}(")),
                    "F4: missing {target}"
                );
                assert!(
                    report.contains(&format!("| `{path}` | {route} | {clause} | `{target}` |")),
                    "F4: unaudited clause {path}: {clause} ({target})"
                );
            }
        }
    }
    // Inspect the tested function, so audit assertion text cannot satisfy itself.
    for (source, name, comparison) in [
        (
            include_str!("taper.rs"),
            "replay",
            "row.scale.parse().unwrap(), 8.0",
        ),
        (
            include_str!("uneven.rs"),
            "fast_agrees_with_direct",
            "(a - b).abs() < 1e-10",
        ),
        (
            include_str!("polar.rs"),
            "polar_replays_the_fixtures",
            "1e-14 * (1.0 + e.abs())",
        ),
        (
            include_str!("sverif.rs"),
            "polars",
            "1e-14 * (1.0 + expected.abs())",
        ),
        (
            include_str!("sverif.rs"),
            "fast_lomb",
            "{ 5e-3 } else { 1e-10 }",
        ),
        (
            include_str!("sverif.rs"),
            "windows_and_kaiser",
            "8.0 * eps::<T>()",
        ),
        (
            include_str!("tone.rs"),
            "fixtures_f64",
            "replay::<f64>(|_| 1e-10)",
        ),
        (
            include_str!("tone.rs"),
            "fixtures_f32",
            "64.0 * f64::from(f32::EPSILON) * scale",
        ),
    ] {
        let declaration = format!("\nfn {name}");
        let body = source
            .split_once(&declaration)
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(body.contains(comparison), "F4: unaudited bound in {name}");
    }
}

#[test]
fn public_function_examples_and_precision_rules_are_explicit() {
    for (owner, source) in public_sources() {
        let mut offset = 0;
        for line in source.split_inclusive('\n') {
            let text = line.trim_start();
            if text.starts_with("pub fn ") || text.starts_with("pub const fn ") {
                let doc = source[..offset].rsplit("\n\n").next().unwrap();
                assert!(
                    doc.contains("/// ```"),
                    "F6: no example for {owner}: {text}"
                );
                assert!(
                    doc.contains("f32"),
                    "F4: no precision rule for {owner}: {text}"
                );
                assert!(
                    doc.contains("# Errors")
                        || owner == "Complex"
                        || text.contains("cross_spectrum_scratch_len"),
                    "F4: no error rule for {owner}: {text}"
                );
            }
            offset += line.len();
        }
    }
}

#[test]
fn upstream_exclusions_and_oracle_routes_are_recorded() {
    let report = include_str!("../docs/sverif/report.md");
    for name in [
        "barthann",
        "bartlett",
        "blackman",
        "blackmanharris",
        "bohman",
        "boxcar",
        "chebwin",
        "cosine",
        "dpss",
        "exponential",
        "flattop",
        "gaussian",
        "general_cosine",
        "general_gaussian",
        "general_hamming",
        "hamming",
        "hann",
        "kaiser",
        "kaiser_bessel_derived",
        "lanczos",
        "nuttall",
        "parzen",
        "taylor",
        "triang",
        "tukey",
        "scipy.signal.spectrogram",
        "scipy.signal.detrend",
        "scipy.signal.check_COLA",
        "astropy.timeseries.LombScargle",
    ] {
        assert!(
            report.contains(&format!("`{name}`")),
            "F4: no upstream scope reason for {name}"
        );
    }
    for path in [
        "window_figures",
        "periodogram",
        "false_alarm_probability",
        "lomb_scargle_fast",
    ] {
        let name = format!("spec/{path}.yaml");
        let (_, spec) = audit_specs()
            .into_iter()
            .find(|(file, _)| *file == name)
            .unwrap();
        assert!(
            spec.contains("route: O"),
            "F4: no independent route for {path}"
        );
    }
}
// ----- F4 recheck fix 3: uneven and tone checks -----

#[cfg(test)]
fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

#[cfg(test)]
fn uneven_times(n: usize, offset: f64) -> Vec<f64> {
    (0..n)
        .map(|i| offset + 0.5 * idx(i) + 0.125 * idx(i % 3))
        .collect()
}

#[test]
fn d4_13_pure_sinusoid_has_unit_peak_and_f32_large_offset_is_accurate() {
    let o = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    let f0 = 0.0625;
    let t = uneven_times(64, 0.0);
    let y: Vec<f64> = t
        .iter()
        .map(|v| (core::f64::consts::TAU * f0 * v).sin())
        .collect();
    let f = [0.03, f0, 0.11];
    let mut p = [0.0; 3];
    lomb_scargle(&t, &y, &[1.0], &f, o, &mut p).unwrap();
    assert!((p[1] - 1.0).abs() < 1e-9, "peak {}", p[1]);
    assert!(p[0] < p[1] && p[2] < p[1]);
    // f32 with a large time offset: the inputs are the same f32 values in both types.
    let t32: Vec<f32> = uneven_times(64, 8192.0)
        .iter()
        .map(|v| <f32 as Float>::from_f64(*v))
        .collect();
    let y32: Vec<f32> = y.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
    let tw: Vec<f64> = t32.iter().map(|v| f64::from(*v)).collect();
    let yw: Vec<f64> = y32.iter().map(|v| f64::from(*v)).collect();
    let f32s = [0.03_f32, 0.0625, 0.11];
    let fw = [0.03_f64, 0.0625, 0.11].map(|v| f64::from(<f32 as Float>::from_f64(v)));
    let (mut a, mut b) = ([0.0_f32; 3], [0.0_f64; 3]);
    lomb_scargle(&t32, &y32, &[1.0], &f32s, o, &mut a).unwrap();
    lomb_scargle(&tw, &yw, &[1.0], &fw, o, &mut b).unwrap();
    for (x, z) in a.iter().zip(&b) {
        assert!(x.is_finite() && (f64::from(*x) - z).abs() < 1e-3, "{x} {z}");
    }
}

// ----- SVERIF F4: DRW and light-curve fresh points, error names, broadcast, stochastic -----

#[cfg(test)]
fn scalar<T: Float>(text: &str) -> T {
    T::from_f64(text.parse().unwrap())
}

#[cfg(test)]
fn walk_of<T: Float>(std_dev: &str, tau: &str) -> DampedRandomWalk<T> {
    DampedRandomWalk {
        std_dev: scalar(std_dev),
        tau: scalar(tau),
    }
}

#[cfg(test)]
fn shifted_tone<T: Float>(f: f64, n: usize, conj: bool, shift: f64) -> Vec<Complex<T>> {
    (0..n)
        .map(|j| {
            let a = core::f64::consts::TAU * (f + shift) * idx(j);
            let s = if conj { -a.sin() } else { a.sin() };
            Complex::new(T::from_f64(a.cos()), T::from_f64(s))
        })
        .collect()
}

#[cfg(test)]
fn tone_metamorphic<T: Float>(limit: f64) {
    let n = 128;
    let ask = |x: &[Complex<T>]| {
        tone_frequency(x, &mut vec![Complex::ZERO; n])
            .unwrap()
            .to_f64()
    };
    for f in [0.3, -0.2, 0.0123, 0.5 - 1.0 / 4096.0, -0.5 + 1.0 / 4096.0] {
        let base = ask(&shifted_tone::<T>(f, n, false, 0.0));
        assert!((base - f).abs() < limit, "{f} {base}");
        // Conjugation negates the frequency.
        let c = ask(&shifted_tone::<T>(f, n, true, 0.0));
        assert!((c + f).abs() < limit, "conj {f} {c}");
        // Modulation by a tone of 0.125 cycles per sample moves it, wrapped to [-0.5, 0.5].
        let m = ask(&shifted_tone::<T>(f, n, false, 0.125));
        let mut want = f + 0.125;
        if want > 0.5 {
            want -= 1.0;
        }
        let d = (m - want).abs();
        assert!(d.min((1.0 - d).abs()) < limit, "mod {f} {m} {want}");
    }
}

#[cfg(test)]
fn drw_family<T: Float>() {
    let single = eps::<T>() > 1e-10;
    for p in points("drw_fit_mean") {
        let (t, y, s) = (
            floats::<T>(p.args[0]),
            floats::<T>(p.args[1]),
            floats::<T>(p.args[2]),
        );
        let m = drw_fit_mean(&t, &y, &s, walk_of(p.args[3], p.args[4])).unwrap();
        let got = [m.mean, m.std_err, m.log_likelihood];
        compare(&p, &got, bound_of(&p, 1e-9, 1e-4, single));
    }
    for p in points("drw_simulate") {
        let (t, s) = (floats::<T>(p.args[0]), floats::<T>(p.args[1]));
        let mut out = vec![T::ZERO; t.len()];
        let seed: u64 = p.args[5].parse().unwrap();
        let walk = walk_of(p.args[3], p.args[4]);
        drw_simulate(&t, &s, scalar(p.args[2]), walk, seed, &mut out).unwrap();
        compare(&p, &out, bound_of(&p, 1e-10, 1e-5, single));
    }
    for p in points("bending_power_law") {
        let a = &p.args;
        let got = bending_power_law(
            scalar::<T>(a[0]),
            scalar(a[1]),
            scalar(a[2]),
            scalar(a[3]),
            scalar(a[4]),
        )
        .unwrap();
        compare(&p, &[got], bound_of(&p, 1e-12, 1e-6, single));
    }
    for p in points("broken_power_law") {
        let a = &p.args;
        let got = broken_power_law(
            scalar::<T>(a[0]),
            scalar(a[1]),
            scalar(a[2]),
            scalar(a[3]),
            scalar(a[4]),
        )
        .unwrap();
        compare(&p, &[got], bound_of(&p, 1e-12, 1e-6, single));
    }
}

#[test]
fn d4_15_tone_modulation_and_conjugation_f64() {
    tone_metamorphic::<f64>(1e-9);
}

#[test]
fn d4_15_tone_modulation_and_conjugation_f32() {
    tone_metamorphic::<f32>(64.0 * f64::from(f32::EPSILON));
}

#[test]
fn d3_16_close_tones_follow_the_documented_limit() {
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("10 bins") && report.contains("1e-3"));
    let n = 256;
    let (f1, f2) = (0.1, 0.1 + 10.0 / 256.0);
    let x: Vec<Complex<f64>> = (0..n)
        .map(|j| {
            let (a, b) = (
                core::f64::consts::TAU * f1 * idx(j),
                core::f64::consts::TAU * f2 * idx(j),
            );
            Complex::new(a.cos() + b.cos(), a.sin() + b.sin())
        })
        .collect();
    let mut out = [0.0; 2];
    naff(&x, 2, &mut out, &mut vec![Complex::ZERO; n]).unwrap();
    let mut got = out;
    got.sort_by(f64::total_cmp);
    assert!(
        (got[0] - f1).abs() < 1e-3 && (got[1] - f2).abs() < 1e-3,
        "{got:?}"
    );
}

#[test]
fn fresh_drw_fit_simulate_and_power_laws_f64() {
    drw_family::<f64>();
}

#[test]
fn fresh_drw_fit_simulate_and_power_laws_f32() {
    drw_family::<f32>();
}

#[cfg(test)]
fn correlations<T: Float>() {
    let single = eps::<T>() > 1e-10;
    for p in points("interpolated_cross_correlation") {
        let mode = match p.args[0] {
            "first" => Interpolate::First,
            "second" => Interpolate::Second,
            _ => Interpolate::Both,
        };
        let (ta, a) = (floats::<T>(p.args[1]), floats::<T>(p.args[2]));
        let (tb, b) = (floats::<T>(p.args[3]), floats::<T>(p.args[4]));
        let lags = floats::<T>(p.args[5]);
        let (mut r, mut n) = (vec![T::ZERO; lags.len()], vec![0_usize; lags.len()]);
        let min_pairs = p.args[6].parse().unwrap();
        interpolated_cross_correlation(&ta, &a, &tb, &b, &lags, mode, min_pairs, &mut r, &mut n)
            .unwrap();
        let mut got = r.clone();
        got.extend(
            n.iter()
                .map(|v| T::from_f64(f64::from(u32::try_from(*v).unwrap()))),
        );
        compare(&p, &got, bound_of(&p, 1e-9, 1e-5, single));
    }
    for p in points("discrete_correlation") {
        let (ta, a, sa) = (
            floats::<T>(p.args[0]),
            floats::<T>(p.args[1]),
            floats::<T>(p.args[2]),
        );
        let (tb, b, sb) = (
            floats::<T>(p.args[3]),
            floats::<T>(p.args[4]),
            floats::<T>(p.args[5]),
        );
        let edges = floats::<T>(p.args[6]);
        let m = edges.len() - 1;
        let (mut r, mut e) = (vec![T::ZERO; m], vec![T::ZERO; m]);
        let (mut n, mut work) = (vec![0_u64; m], vec![0.0; 2 * m]);
        discrete_correlation(
            &ta, &a, &sa, &tb, &b, &sb, &edges, &mut r, &mut e, &mut n, &mut work,
        )
        .unwrap();
        let mut got = r.clone();
        got.extend(e.iter().copied());
        got.extend(
            n.iter()
                .map(|v| T::from_f64(f64::from(u32::try_from(*v).unwrap()))),
        );
        compare(&p, &got, bound_of(&p, 1e-9, 1e-5, single));
    }
}

#[test]
fn fresh_correlations_f64() {
    correlations::<f64>();
}

#[test]
fn fresh_correlations_f32() {
    correlations::<f32>();
}

#[cfg(test)]
fn length_named<R: core::fmt::Debug>(r: Result<R, Error>, argument: &str) {
    match r {
        Err(Error::Length { name, .. }) => assert_eq!(name, argument),
        other => panic!("expected Length {argument}, got {other:?}"),
    }
}

#[cfg(test)]
const WALK: DampedRandomWalk<f64> = DampedRandomWalk {
    std_dev: 1.0,
    tau: 2.0,
};

#[test]
fn d3_19_drw_errors_name_each_argument_and_keep_outputs() {
    let (t, y, s) = ([0.0, 1.0, 2.5], [0.5, -0.5, 0.25], [0.1, 0.1, 0.1]);
    let ll = |t: &[f64], y: &[f64], s: &[f64], m: f64, w| drw_log_likelihood(t, y, s, m, w);
    named(ll(&[0.0, 1.0, 1.0], &y, &s, 0.0, WALK), "t");
    named(ll(&[0.0, 2.0, 1.0], &y, &s, 0.0, WALK), "t");
    named(ll(&[0.0, f64::NAN, 1.0], &y, &s, 0.0, WALK), "t");
    named(ll(&[], &[], &s, 0.0, WALK), "t");
    named(ll(&t, &[0.0, f64::INFINITY, 0.0], &s, 0.0, WALK), "y");
    named(ll(&t, &y, &[0.1, -0.1, 0.1], 0.0, WALK), "std_dev");
    named(ll(&t, &y, &[0.1, f64::NAN, 0.1], 0.0, WALK), "std_dev");
    named(ll(&t, &y, &s, f64::NAN, WALK), "mean");
    length_named(ll(&t, &y[..2], &s, 0.0, WALK), "y");
    length_named(ll(&t, &y, &s[..2], 0.0, WALK), "std_dev");
    for (sd, tau, name) in [
        (0.0, 2.0, "walk.std_dev"),
        (f64::NAN, 2.0, "walk.std_dev"),
        (1.0, 0.0, "walk.tau"),
        (1.0, -1.0, "walk.tau"),
        (1.0, f64::INFINITY, "walk.tau"),
    ] {
        let w = DampedRandomWalk { std_dev: sd, tau };
        named(ll(&t, &y, &s, 0.0, w), name);
        named(drw_fit_mean(&t, &y, &s, w), name);
        named(drw_covariance(1.0, w), name);
        named(drw_structure_function(1.0, w), name);
        named(drw_power(0.1, w), name);
        let mut out = [7.0; 3];
        named(drw_simulate(&t, &s, 0.0, w, 1, &mut out), name);
        assert_eq!(out, [7.0; 3], "out unchanged");
    }
    named(drw_fit_mean(&[0.0, 0.0, 1.0], &y, &s, WALK), "t");
    named(drw_fit_mean(&[1.0, 0.5, 2.0], &y, &s, WALK), "t");
    named(drw_fit_mean(&t, &[f64::NAN, 0.0, 0.0], &s, WALK), "y");
    named(drw_fit_mean(&t, &y, &[-1.0, 0.0, 0.0], WALK), "std_dev");
    let mut out = [7.0; 3];
    named(
        drw_simulate(&[1.0, 1.0, 2.0], &s, 0.0, WALK, 1, &mut out),
        "t",
    );
    named(
        drw_simulate(&[2.0, 1.0, 3.0], &s, 0.0, WALK, 1, &mut out),
        "t",
    );
    named(drw_simulate(&t, &[-0.1], 0.0, WALK, 1, &mut out), "std_dev");
    named(drw_simulate(&t, &s, f64::NAN, WALK, 1, &mut out), "mean");
    length_named(drw_simulate(&t, &s[..2], 0.0, WALK, 1, &mut out), "std_dev");
    assert_eq!(out, [7.0; 3], "out unchanged");
    let mut short = [7.0; 2];
    length_named(drw_simulate(&t, &s, 0.0, WALK, 1, &mut short), "out");
    assert_eq!(short, [7.0; 2], "out unchanged");
    named(drw_covariance(f64::NAN, WALK), "lag");
    named(drw_structure_function(f64::INFINITY, WALK), "lag");
    named(drw_power(f64::NAN, WALK), "frequency");
    named(drw_power(-0.5, WALK), "frequency");
    for bad in [-1.0, f64::NAN] {
        named(drw_covariance_u(1.0, WALK, bad, 0.1), "std_dev_u");
        named(drw_covariance_u(1.0, WALK, 0.1, bad), "tau_u");
        named(drw_structure_function_u(1.0, WALK, bad, 0.1), "std_dev_u");
        named(drw_structure_function_u(1.0, WALK, 0.1, bad), "tau_u");
        named(drw_power_u(0.1, WALK, bad, 0.1), "std_dev_u");
        named(drw_power_u(0.1, WALK, 0.1, bad), "tau_u");
    }
    named(bending_power_law(0.0, 1.0, 1.0, 0.0, 2.0), "frequency");
    named(bending_power_law(1.0, -1.0, 1.0, 0.0, 2.0), "amplitude");
    named(bending_power_law(1.0, 1.0, 0.0, 0.0, 2.0), "bend_frequency");
    named(bending_power_law(1.0, 1.0, 1.0, f64::NAN, 2.0), "slope");
    named(bending_power_law(1.0, 1.0, 1.0, 2.0, 2.0), "slope_high");
    named(bending_power_law(1.0, 1.0, 1.0, 3.0, 2.0), "slope_high");
    named(broken_power_law(f64::NAN, 1.0, 1.0, 0.0, 2.0), "frequency");
    named(broken_power_law(1.0, 0.0, 1.0, 0.0, 2.0), "amplitude");
    named(broken_power_law(1.0, 1.0, -1.0, 0.0, 2.0), "bend_frequency");
    named(broken_power_law(1.0, 1.0, 1.0, 0.0, f64::INFINITY), "slope");
}

#[test]
fn d3_20_lightcurve_errors_name_each_argument_and_keep_outputs() {
    let (t, y, s) = ([0.0, 1.0, 2.0, 3.5], [0.5, -0.5, 0.25, 1.0], [0.1; 4]);
    let sf = |t: &[f64], std: &[f64], edges: &[f64]| {
        let m = edges.len().saturating_sub(1);
        let (mut sq, mut n, mut w) = (vec![7.0; m], vec![7_u64; m], vec![7.0; 3 * m]);
        let r = structure_function(
            t,
            &y,
            std,
            edges,
            StructureEstimator::RootMeanSquare,
            &mut sq,
            &mut n,
            &mut w,
        );
        assert!(sq.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()) || r.is_ok());
        assert!(n.iter().all(|v| *v == 7) || r.is_ok());
        r
    };
    named(sf(&t, &s, &[1.0, 1.0]), "lag_edges");
    named(sf(&t, &s, &[2.0, 1.0]), "lag_edges");
    named(sf(&t, &s, &[-1.0, 1.0]), "lag_edges");
    named(sf(&t, &s, &[f64::NAN, 1.0]), "lag_edges");
    named(sf(&t, &s, &[1.0]), "lag_edges");
    named(sf(&t, &[0.1, -0.1, 0.1, 0.1], &[0.0, 1.0]), "std_dev");
    named(sf(&t, &[f64::NAN; 4], &[0.0, 1.0]), "std_dev");
    named(sf(&[0.0, f64::NAN, 2.0, 3.0], &s, &[0.0, 1.0]), "t");
    length_named(sf(&t, &s[..3], &[0.0, 1.0]), "std_dev");
    let (mut sq, mut n, mut w) = ([7.0; 2], [7_u64; 1], [0.0; 6]);
    let r = structure_function(
        &t,
        &y,
        &s,
        &[0.0, 1.0],
        StructureEstimator::MeanAbsolute,
        &mut sq,
        &mut n,
        &mut w,
    );
    length_named(r, "squared");
    assert_eq!((sq, n), ([7.0; 2], [7_u64; 1]));
    let icc = |ta: &[f64], lags: &[f64], mp: usize| {
        let (mut r, mut n) = ([7.0; 2], [7_usize; 2]);
        let out = interpolated_cross_correlation(
            ta,
            &y,
            &t,
            &y,
            lags,
            Interpolate::Both,
            mp,
            &mut r,
            &mut n,
        );
        assert_eq!((r, n), ([7.0; 2], [7; 2]), "outputs unchanged");
        out
    };
    named(icc(&[0.0, 0.0, 1.0, 2.0], &[0.0, 1.0], 3), "t_a");
    named(icc(&[0.0, 2.0, 1.0, 3.0], &[0.0, 1.0], 3), "t_a");
    named(icc(&t, &[0.0, f64::NAN], 3), "lags");
    named(icc(&t, &[0.0, 1.0], 2), "min_pairs");
    length_named(icc(&t[..3], &[0.0, 1.0], 3), "a");
    let mut r1 = [7.0; 1];
    let mut n2 = [7_usize; 2];
    let r = interpolated_cross_correlation(
        &t,
        &y,
        &t,
        &y,
        &[0.0, 1.0],
        Interpolate::First,
        3,
        &mut r1,
        &mut n2,
    );
    length_named(r, "correlation");
    assert_eq!((r1, n2), ([7.0], [7; 2]));
}

#[test]
fn d3_20_discrete_correlation_errors_name_each_argument() {
    let (t, y, s) = ([0.0, 1.0, 2.0, 3.5], [0.5, -0.5, 0.25, 1.0], [0.1; 4]);
    let dc = |sa: &[f64], edges: &[f64], ya: &[f64]| {
        let m = edges.len().saturating_sub(1);
        let (mut r, mut e, mut n, mut w) =
            (vec![7.0; m], vec![7.0; m], vec![7_u64; m], vec![0.0; 2 * m]);
        let out = discrete_correlation(
            &t, ya, sa, &t, &y, &s, edges, &mut r, &mut e, &mut n, &mut w,
        );
        assert!(
            out.is_ok()
                || (r.iter().all(|v| v.to_bits() == 7.0_f64.to_bits())
                    && n.iter().all(|v| *v == 7))
        );
        out
    };
    named(dc(&[0.1, -0.1, 0.1, 0.1], &[0.0, 1.0], &y), "std_dev_a");
    named(dc(&s, &[1.0, 1.0], &y), "lag_edges");
    named(dc(&s, &[0.0], &y), "lag_edges");
    named(dc(&s, &[0.0, 1.0], &[1.0; 4]), "a");
    named(dc(&s, &[0.0, 1.0], &[f64::NAN, 0.0, 0.0, 0.0]), "a");
    length_named(dc(&s[..2], &[0.0, 1.0], &y), "std_dev_a");
}

#[test]
fn d3_17_scalar_std_dev_equals_the_broadcast_array_bit_for_bit() {
    let t: Vec<f64> = (0..20)
        .map(|i| f64::from(i) * 0.75 + 0.1 * f64::from(i % 3))
        .collect();
    let y = wave(20);
    let one = [0.3];
    let all = [0.3; 20];
    let a = drw_log_likelihood(&t, &y, &one, 0.1, WALK).unwrap();
    let b = drw_log_likelihood(&t, &y, &all, 0.1, WALK).unwrap();
    assert_eq!(a.to_bits(), b.to_bits());
    let (m, n) = (
        drw_fit_mean(&t, &y, &one, WALK).unwrap(),
        drw_fit_mean(&t, &y, &all, WALK).unwrap(),
    );
    assert_eq!(m.mean.to_bits(), n.mean.to_bits());
    assert_eq!(m.std_err.to_bits(), n.std_err.to_bits());
    assert_eq!(m.log_likelihood.to_bits(), n.log_likelihood.to_bits());
    let (mut p, mut q) = ([0.0; 20], [0.0; 20]);
    drw_simulate(&t, &one, 1.0, WALK, 5, &mut p).unwrap();
    drw_simulate(&t, &all, 1.0, WALK, 5, &mut q).unwrap();
    assert!(p.iter().zip(&q).all(|(u, v)| u.to_bits() == v.to_bits()));
    let edges = [0.0, 1.0, 3.0, 9.0];
    let run = |std: &[f64]| {
        let (mut sq, mut c, mut w) = ([0.0; 3], [0_u64; 3], [0.0; 9]);
        structure_function(
            &t,
            &y,
            std,
            &edges,
            StructureEstimator::RootMeanSquare,
            &mut sq,
            &mut c,
            &mut w,
        )
        .unwrap();
        (sq, c)
    };
    let (x, z) = (run(&one), run(&all));
    assert!(
        x.0.iter()
            .zip(&z.0)
            .all(|(u, v)| u.to_bits() == v.to_bits())
            && x.1 == z.1
    );
    let lag_edges = [-9.0, -1.0, 1.0, 9.0];
    let dc = |std: &[f64]| {
        let (mut r, mut e, mut c, mut w) = ([0.0; 3], [0.0; 3], [0_u64; 3], [0.0; 6]);
        discrete_correlation(
            &t, &y, std, &t, &y, std, &lag_edges, &mut r, &mut e, &mut c, &mut w,
        )
        .unwrap();
        (r, e, c)
    };
    let (x, z) = (dc(&one), dc(&all));
    assert!(
        x.0.iter()
            .zip(&z.0)
            .all(|(u, v)| u.to_bits() == v.to_bits())
    );
    assert!(
        x.1.iter()
            .zip(&z.1)
            .all(|(u, v)| u.to_bits() == v.to_bits())
            && x.2 == z.2
    );
}

#[cfg(test)]
fn uncertainty_forms<T: Float>() {
    let n = 64;
    let x = shifted_tone::<T>(0.2, n, false, 0.0);
    let mut work = vec![Complex::ZERO; n];
    let f = tone_frequency(&x, &mut work).unwrap();
    let zero = Complex::new(T::ZERO, T::ZERO);
    let (g, u) = tone_frequency_u(&x, &[zero], &mut work).unwrap();
    assert_eq!(g.to_f64().to_bits(), f.to_f64().to_bits());
    assert_eq!(u.to_f64(), 0.0);
    let s = Complex::new(T::from_f64(0.01), T::from_f64(0.02));
    let (g1, u1) = tone_frequency_u(&x, &[s], &mut work).unwrap();
    let (g2, u2) = tone_frequency_u(&x, &vec![s; n], &mut work).unwrap();
    assert_eq!(g1.to_f64().to_bits(), g2.to_f64().to_bits());
    assert_eq!(u1.to_f64().to_bits(), u2.to_f64().to_bits());
    assert!(u1.to_f64() > 0.0);
    let neg = Complex::new(T::from_f64(-1.0), T::ZERO);
    named(tone_frequency_u(&x, &[neg], &mut work), "std_dev");
    assert!(matches!(
        tone_frequency_u(&x, &[s, s], &mut work),
        Err(Error::Length {
            name: "std_dev",
            ..
        })
    ));

    let o = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    let t: Vec<T> = uneven_times(32, 0.0)
        .iter()
        .map(|v| T::from_f64(*v))
        .collect();
    let y: Vec<T> = t
        .iter()
        .map(|v| T::from_f64((0.7 * v.to_f64()).sin()))
        .collect();
    let fr = [T::from_f64(0.05), T::from_f64(0.11)];
    let mut base = [T::ZERO; 2];
    lomb_scargle(&t, &y, &[T::from_f64(0.5)], &fr, o, &mut base).unwrap();
    let run = |sd: &[T]| {
        let (mut p, mut s, mut b) = ([T::ZERO; 2], [T::ZERO; 2], [T::ZERO; 2]);
        let r = lomb_scargle_u(
            &t,
            &y,
            sd,
            &fr,
            o,
            &mut p,
            LombScargleUncertainty {
                std_dev: &mut s,
                bias: &mut b,
            },
        );
        (r, p, s)
    };
    let (r, p, s) = run(&[T::from_f64(0.5)]);
    r.unwrap();
    let (r, p2, s2) = run(&[T::from_f64(0.5); 32]);
    r.unwrap();
    for k in 0..2 {
        assert_eq!(p[k].to_f64().to_bits(), base[k].to_f64().to_bits());
        assert_eq!(p[k].to_f64().to_bits(), p2[k].to_f64().to_bits());
        assert_eq!(s[k].to_f64().to_bits(), s2[k].to_f64().to_bits());
        assert!(s[k].to_f64() > 0.0);
    }
    let (r, _, _) = run(&[T::from_f64(-0.5)]);
    named(r, "std_dev");
    let (r, _, _) = run(&[T::from_f64(0.5); 3]);
    assert!(matches!(r, Err(Error::Length { .. })));
}

#[test]
fn d3_17_uncertainty_forms_f64() {
    uncertainty_forms::<f64>();
}

#[test]
fn d3_17_uncertainty_forms_f32() {
    uncertainty_forms::<f32>();
}

#[test]
fn d3_3_extreme_uneven_arguments_return_results_or_named_errors() {
    let o = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    let t = [0.0_f32, 1.0, 2.5, 4.0, 5.0];
    let y = [1.0_f32, -1.0, 0.5, 2.0, -0.5];
    let mut p = [0.0_f32; 1];
    for bad in [f32::NAN, f32::INFINITY] {
        let mut tb = t;
        tb[2] = bad;
        assert!(matches!(
            lomb_scargle(&tb, &y, &[1.0], &[0.1], o, &mut p),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    for big in [f32::MAX, f32::MIN_POSITIVE / 4.0] {
        let r = lomb_scargle(&t, &y.map(|v| v * big), &[1.0], &[0.1], o, &mut p);
        match r {
            Ok(()) => assert!(p[0].is_finite()),
            Err(Error::Overflow { .. } | Error::InvalidInput { .. }) => {}
            Err(e) => panic!("{e:?}"),
        }
    }
}

#[cfg(test)]
fn series(seed: u64, n: usize, step: f64, noise: f64, walk: DampedRandomWalk<f64>) -> Vec<f64> {
    let t: Vec<f64> = (0..n)
        .map(|i| step * f64::from(u32::try_from(i).unwrap()))
        .collect();
    let mut out = vec![0.0; n];
    drw_simulate(&t, &[noise], 2.0, walk, seed, &mut out).unwrap();
    out
}

#[test]
fn d4_18_long_series_moments_agree_with_the_model() {
    let walk = DampedRandomWalk {
        std_dev: 1.5,
        tau: 4.0,
    };
    let n = 20_000;
    let x = series(77, n, 1.0, 0.5, walk);
    let nf = f64::from(u32::try_from(n).unwrap());
    let mean = x.iter().sum::<f64>() / nf;
    let var = x.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / nf;
    let lag1 = x
        .windows(2)
        .map(|w| (w[0] - mean) * (w[1] - mean))
        .sum::<f64>()
        / nf;
    // The standard error of the mean is about sigma sqrt(2 tau / n) = 0.03.
    assert!((mean - 2.0).abs() < 0.15, "mean {mean}");
    let want_var = 1.5 * 1.5 + 0.25;
    assert!((var / want_var - 1.0).abs() < 0.08, "variance {var}");
    let want_lag1 = 1.5 * 1.5 * (-0.25_f64).exp();
    assert!((lag1 / want_lag1 - 1.0).abs() < 0.08, "lag 1 {lag1}");
}

#[test]
fn d4_19_average_likelihood_is_highest_near_the_true_model() {
    let truth = DampedRandomWalk {
        std_dev: 1.0,
        tau: 5.0,
    };
    let n = 150;
    let t: Vec<f64> = (0..n).map(f64::from).collect();
    let runs = 40_u64;
    let at = |std_dev: f64, tau: f64| {
        let mut total = 0.0;
        for seed in 0..runs {
            let y = series(1000 + seed, usize::try_from(n).unwrap(), 1.0, 0.2, truth);
            let w = DampedRandomWalk { std_dev, tau };
            total += drw_log_likelihood(&t, &y, &[0.2], 2.0, w).unwrap();
        }
        total / 40.0
    };
    let best = at(1.0, 5.0);
    for (sd, tau) in [(1.0, 1.5), (1.0, 20.0), (0.5, 5.0), (2.0, 5.0)] {
        let other = at(sd, tau);
        assert!(best > other, "({sd}, {tau}): {other} >= {best}");
    }
}

#[cfg(test)]
fn normal(state: &mut u64) -> f64 {
    let mut next = || {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(*state >> 40).unwrap()) + 0.5) / 16_777_216.0
    };
    let (u, v) = (next(), next());
    (-2.0 * u.ln()).sqrt() * (core::f64::consts::TAU * v).cos()
}

#[cfg(test)]
type Form = (
    &'static str,
    fn(f64, DampedRandomWalk<f64>) -> Result<f64, Error>,
    f64,
);

#[test]
fn d2_20_drw_uncertainties_match_the_scatter_of_perturbed_inputs() {
    let (s, tau, us, ut) = (1.5, 4.0, 0.03, 0.08);
    let base = DampedRandomWalk { std_dev: s, tau };
    let forms: [Form; 3] = [
        ("covariance", drw_covariance::<f64>, 3.0),
        ("structure_function", drw_structure_function::<f64>, 3.0),
        ("power", drw_power::<f64>, 0.05),
    ];
    let got = [
        drw_covariance_u(3.0, base, us, ut).unwrap(),
        drw_structure_function_u(3.0, base, us, ut).unwrap(),
        drw_power_u(0.05, base, us, ut).unwrap(),
    ];
    let mut state = 12_345_u64;
    let n = 4000_u32;
    let draws: Vec<(f64, f64)> = (0..n)
        .map(|_| (s + us * normal(&mut state), tau + ut * normal(&mut state)))
        .collect();
    for ((name, f, x), (value, u)) in forms.iter().zip(got) {
        let vals: Vec<f64> = draws
            .iter()
            .map(|(a, b)| {
                f(
                    *x,
                    DampedRandomWalk {
                        std_dev: *a,
                        tau: *b,
                    },
                )
                .unwrap()
            })
            .collect();
        let m = vals.iter().sum::<f64>() / f64::from(n);
        let sd = (vals.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / f64::from(n - 1)).sqrt();
        assert_eq!(
            value.to_bits(),
            f(*x, base).unwrap().to_bits(),
            "{name} value"
        );
        assert!(
            (sd / u - 1.0).abs() < 0.06,
            "{name}: scatter {sd}, reported {u}"
        );
    }
}

#[test]
fn d4_20_drw_uncertainty_forms_have_zero_spreads_and_the_value_bits() {
    let walk: DampedRandomWalk<f64> = DampedRandomWalk {
        std_dev: 1.25,
        tau: 3.5,
    };
    for x in [0.0, 0.3, 2.0, 40.0] {
        let f = x / 8.0;
        let forms = [
            (
                drw_covariance(x, walk).unwrap(),
                drw_covariance_u(x, walk, 0.0, 0.0).unwrap(),
            ),
            (
                drw_structure_function(x, walk).unwrap(),
                drw_structure_function_u(x, walk, 0.0, 0.0).unwrap(),
            ),
            (
                drw_power(f, walk).unwrap(),
                drw_power_u(f, walk, 0.0, 0.0).unwrap(),
            ),
        ];
        for (plain, (value, u)) in forms {
            assert_eq!(value.to_bits(), plain.to_bits());
            assert_eq!(u, 0.0);
        }
        // The value does not depend on the uncertainties.
        let a = drw_covariance_u(x, walk, 0.5, 0.25).unwrap().0;
        assert_eq!(a.to_bits(), drw_covariance(x, walk).unwrap().to_bits());
        let b = drw_power_u(f, walk, 0.5, 0.25).unwrap().0;
        assert_eq!(b.to_bits(), drw_power(f, walk).unwrap().to_bits());
    }
    // A zero spread of one input removes its term, and a zero lag has a zero structure error.
    let both = drw_power_u(0.1, walk, 0.1, 0.1).unwrap().1;
    let only_s = drw_power_u(0.1, walk, 0.1, 0.0).unwrap().1;
    let only_t = drw_power_u(0.1, walk, 0.0, 0.1).unwrap().1;
    assert!((both - only_s.hypot(only_t)).abs() <= 1e-15 * both);
    assert_eq!(
        drw_structure_function_u(0.0, walk, 0.1, 0.1).unwrap().0,
        0.0
    );
}

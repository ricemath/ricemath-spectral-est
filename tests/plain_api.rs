//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//! C names of the methods: `drw_from_driving_amplitude` and `drw_from_sf_infinity` are the two
//! constructors of `DampedRandomWalk`; `welch_new`, `welch_push` and `welch_finish` are `Welch::new`,
//! `Welch::push` and `Welch::finish`.

use core::fmt::Debug;
use ricemath_spectral_est::cross::{
    coherence, cross_spectrum, cross_spectrum_scratch_len, periodogram, transfer_h1, transfer_h2,
};
use ricemath_spectral_est::drw::{
    DampedRandomWalk, bending_power_law, broken_power_law, drw_covariance, drw_fit_mean,
    drw_log_likelihood, drw_power, drw_simulate, drw_structure_function,
};
use ricemath_spectral_est::lightcurve::{
    Interpolate, StructureEstimator, correlation_interval, discrete_correlation, excess_variance,
    interpolated_cross_correlation, structure_function,
};
use ricemath_spectral_est::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

/// Times, values and errors of an uneven series.
const T: [f64; 8] = [0.0, 0.7, 1.9, 3.1, 4.6, 5.2, 6.9, 8.3];
const Y: [f64; 8] = [1.37, 0.82, -0.44, 2.11, 0.93, -1.27, 0.58, 1.76];
const S: [f64; 8] = [0.11, 0.23, 0.17, 0.29, 0.13, 0.19, 0.31, 0.21];
/// A second series, on other times.
const T2: [f64; 7] = [0.3, 1.1, 2.4, 3.7, 5.0, 6.2, 8.1];
const Y2: [f64; 7] = [0.71, 1.93, 0.27, -0.86, 1.44, 0.35, -0.62];
const S2: [f64; 7] = [0.14, 0.18, 0.26, 0.12, 0.22, 0.16, 0.27];
const LAGS: [f64; 5] = [0.0, 1.3, 2.9, 4.7, 7.1];
const FREQ: [f64; 4] = [0.07, 0.19, 0.331, 0.47];
/// An even series of 16 samples and a window of 8.
const X: [f64; 16] = [
    0.37, 1.21, -0.58, 0.94, 1.73, -0.41, 0.12, -1.36, 0.67, 0.29, -0.83, 1.58, 0.05, -0.97, 1.11,
    0.46,
];
const X2: [f64; 16] = [
    -0.21, 0.83, 0.45, -1.12, 0.76, 1.04, -0.39, 0.28, -0.66, 0.91, 0.18, -0.74, 1.27, -0.33, 0.52,
    -0.88,
];
const WIN: [f64; 8] = [
    0.0803, 0.3141, 0.7713, 0.9739, 0.9739, 0.7713, 0.3141, 0.0803,
];

fn options() -> WelchOptions {
    WelchOptions {
        overlap: 3,
        detrend: Detrend::Constant,
        scaling: Scaling::Density,
    }
}

fn walk() -> DampedRandomWalk<f64> {
    DampedRandomWalk {
        std_dev: 0.83,
        tau: 3.7,
    }
}

fn fit() -> LombScargle {
    LombScargle {
        terms: 2,
        fit_mean: true,
    }
}

fn tones() -> Vec<Complex<f64>> {
    let (a, b) = (0.2371_f64, 0.0613_f64);
    (0..16)
        .map(|j| {
            let phase = 2.0 * core::f64::consts::PI * (a + b) * f64::from(j);
            Complex::new(libm::cos(phase) + 0.01 * f64::from(j), libm::sin(phase))
        })
        .collect()
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        Complex::new(0.37_f64, -1.29);
        with(&[0.0; 8], |out| cosine_window(CosineWindow::Hann, Symmetry::Periodic, out));
        with(&[0.0; 8], |out| cosine_window(CosineWindow::Hamming, Symmetry::Symmetric, out));
        with(&[0.0; 9], |out| cosine_window(CosineWindow::BlackmanHarris, Symmetry::Periodic, out));
        with(&[0.0; 7], |out| cosine_window(CosineWindow::FlatTop, Symmetry::Symmetric, out));
        with(&[0.0_f32; 8], |out| cosine_window(CosineWindow::Blackman, Symmetry::Periodic, out));
        with(&[0.0; 9], |out| kaiser(5.37, out));
        with(&[0.0_f32; 9], |out| kaiser(3.91_f32, out));
        coherent_gain(&WIN);
        noise_bandwidth(&WIN);
        coherent_gain(&[0.3_f32, 0.9, 0.7]);
        with(&[0.0; 16], |out| dpss(2.6, 2, out, &mut [0.0; 2], &mut [0.0; 256]));
        with(&[0.0; 12], |out| dpss(3.3, 1, out, &mut [0.0; 1], &mut [0.0; 256]));
        polar(Complex::new(0.83, -1.41), ComplexVariance { re: 0.021, im: 0.034, covariance: 0.007 });
        polar(Complex::new(-2.3_f32, 0.77), ComplexVariance { re: 0.05, im: 0.04, covariance: -0.01 });
        with(&[0.0; 5], |out| welch(&X, 3.7, &WIN, options(), out, &mut [0.0; 64]));
        with(&[0.0; 5], |out| welch(&X2, 1.9, &WIN, WelchOptions::default(), out, &mut [0.0; 64]));
        with(&[0.0_f32; 5], |out| welch(&[0.3_f32, 1.1, -0.7, 0.9, 1.4, -0.2, 0.6, -1.3, 0.8, 0.1], 2.3, &[0.2, 0.8, 0.9, 0.4, 0.1, 0.5, 0.7, 0.3][..8], options(), out, &mut [0.0; 64]));
        welch_stream();
        with(&[Complex::new(0.0, 0.0); 3 * 5], |out| stft(&X, &WIN, 4, out, &mut [Complex::new(0.0, 0.0); 64]));
        with(&[0.0; 16], |out| istft(&stft_of_x(), &WIN, 4, out, &mut [Complex::new(0.0, 0.0); 64]));
        with(&[Complex::new(0.0, 0.0); 16], |out| analytic_signal(&X, out, &mut [Complex::new(0.0, 0.0); 64]));
        with(&[Complex::new(0.0_f32, 0.0); 8], |out| analytic_signal(&[0.4_f32, 1.3, -0.9, 0.2, 1.7, -0.6, 0.8, -1.1], out, &mut [Complex::new(0.0, 0.0); 64]));
        multitaper_call(false);
        multitaper_call(true);
        with(&[0.0; 9], |out| multitaper_f_test(&X, 2.3, Tapers { half_bandwidth: 2.5, count: 3 }, out, &mut [0.0; 512]));
        tone_frequency(&tones(), &mut [Complex::new(0.0, 0.0); 64]);
        with(&[0.0; 2], |out| naff(&tones(), 2, out, &mut [Complex::new(0.0, 0.0); 64]));
        tone_frequency(&tones()[..8], &mut [Complex::new(0.0, 0.0); 64]);
    }
    .to_vec()
}

fn stft_of_x() -> Vec<Complex<f64>> {
    let mut out = vec![Complex::new(0.0, 0.0); 15];
    stft(&X, &WIN, 4, &mut out, &mut [Complex::new(0.0, 0.0); 64]).unwrap();
    out
}

fn welch_stream() -> (Result<usize, Error>, Vec<f64>) {
    let mut power = [0.0; 5];
    let mut scratch = [0.0; 64];
    let mut stream = Welch::new(3.7, &WIN, options(), &mut power, &mut scratch).unwrap();
    stream.push(&X[..5]).unwrap();
    stream.push(&X[5..]).unwrap();
    let count = stream.finish();
    (count, power.to_vec())
}

fn multitaper_call(adaptive: bool) -> (Result<(), Error>, Vec<f64>) {
    let mut power = [0.0; 9];
    let tapers = Tapers {
        half_bandwidth: 2.5,
        count: 3,
    };
    let mut scratch = [0.0; 512];
    let result = if adaptive {
        multitaper_adaptive(&X, 2.3, tapers, &mut power, &mut scratch)
    } else {
        multitaper(&X, 2.3, tapers, &mut power, &mut scratch)
    };
    (result, power.to_vec())
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        cross_spectrum_scratch_len::<f64>(16);
        with(&[0.0; 5], |out| periodogram(&X[..8], 3.7, &WIN, Scaling::Density, Detrend::Constant, out, &mut [0.0; 64]));
        with(&[0.0; 5], |out| periodogram(&X2[..8], 1.3, &WIN, Scaling::Spectrum, Detrend::None, out, &mut [0.0; 64]));
        with(&[Complex::new(0.0, 0.0); 5], |out| cross_spectrum(&X, &X2, 3.7, &WIN, options(), out, &mut [0.0; 64]));
        with(&[0.0; 5], |out| coherence(&X, &X2, 3.7, &WIN, options(), out, &mut [0.0; 64]));
        with(&[Complex::new(0.0, 0.0); 5], |out| transfer_h1(&X, &X2, 3.7, &WIN, options(), out, &mut [0.0; 64]));
        with(&[Complex::new(0.0, 0.0); 5], |out| transfer_h2(&X, &X2, 3.7, &WIN, options(), out, &mut [0.0; 64]));
        DampedRandomWalk::from_driving_amplitude(0.61_f64, 4.3);
        DampedRandomWalk::from_sf_infinity(1.17_f64, 2.9);
        DampedRandomWalk::from_sf_infinity(1.17_f32, 2.9);
        drw_covariance(1.7, walk());
        drw_covariance(0.31_f32, DampedRandomWalk { std_dev: 0.83, tau: 3.7 });
        drw_structure_function(1.7, walk());
        drw_structure_function(23.9, walk());
        drw_power(0.137, walk());
        drw_power(0.91_f32, DampedRandomWalk { std_dev: 0.83, tau: 3.7 });
        bending_power_law(0.173, 2.9, 0.41, 1.1, 2.3);
        bending_power_law(0.73, 1.3, 0.41, 0.6, 2.9);
        broken_power_law(0.173, 2.9, 0.41, 1.1, 2.3);
        broken_power_law(0.93, 2.9, 0.41, 1.1, 2.3);
        drw_log_likelihood(&T, &Y, &S, 0.63, walk());
        drw_fit_mean(&T, &Y, &S, walk());
        with(&[0.0; 8], |out| drw_simulate(&T, &S, 0.63, walk(), 12345, out));
        with(&[0.0; 8], |out| drw_simulate(&T, &S, 0.63, walk(), 987_654_321, out));
        with(&[0.0; 4], |out| structure_function(&T, &Y, &S, &LAGS, StructureEstimator::RootMeanSquare, out, &mut [0_u64; 4], &mut [0.0; 64]));
        with(&[0.0; 4], |out| structure_function(&T, &Y, &S, &LAGS, StructureEstimator::MeanAbsolute, out, &mut [0_u64; 4], &mut [0.0; 64]));
        with(&[0.0; 4], |out| interpolated_cross_correlation(&T, &Y, &T2, &Y2, &[-1.1, 0.0, 1.3, 2.7], Interpolate::First, 3, out, &mut [0_usize; 4]));
        with(&[0.0; 4], |out| interpolated_cross_correlation(&T, &Y, &T2, &Y2, &[-1.1, 0.0, 1.3, 2.7], Interpolate::Both, 3, out, &mut [0_usize; 4]));
        with(&[0.0; 4], |out| discrete_correlation(&T, &Y, &S, &T2, &Y2, &S2, &LAGS, out, &mut [0.0; 4], &mut [0_u64; 4], &mut [0.0; 64]));
        excess_variance(&Y, &S);
        excess_variance(&[1.7_f32, 0.9, 2.4, 1.1], &[0.2, 0.3, 0.1, 0.25]);
        correlation_interval(0.63, 40);
        correlation_interval(-0.27_f32, 12);
        with(&[0.0; 4], |out| lomb_scargle(&T, &Y, &S, &FREQ, fit(), out));
        with(&[0.0; 4], |out| lomb_scargle(&T, &Y, &S, &FREQ, LombScargle { terms: 1, fit_mean: false }, out));
        fast_scratch_len(8, fit());
        with(&[0.0; 4], |out| lomb_scargle_fast(&T, &Y, &S, &[0.07, 0.19, 0.31, 0.43], fit(), out, &mut [0.0; 1024]));
        false_alarm_probability(0.37, 8, fit());
        false_alarm_probability(0.12_f32, 25, LombScargle { terms: 1, fit_mean: true });
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

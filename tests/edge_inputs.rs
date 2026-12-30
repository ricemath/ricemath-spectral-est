//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//! C names of the methods: `drw_from_driving_amplitude` and `drw_from_sf_infinity` are the two
//! constructors of `DampedRandomWalk`; `welch_new`, `welch_push` and `welch_finish` are `Welch::new`,
//! `Welch::push` and `Welch::finish`.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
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
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: 0, -1 as the largest value, the smallest and the largest value of the types.
const WHOLE: [usize; 6] = [0, 1, 2, usize::MAX, usize::MAX - 1, usize::MAX / 2 + 1];

/// Runs the call; a panic gives the name of the function.
fn check<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
) -> Result<(), String> {
    let result = catch_unwind(AssertUnwindSafe(call));
    let Ok(result) = result else {
        return Err(format!("panic in {name}{a:?}"));
    };
    if let Ok(value) = result {
        if a.iter().any(|x| x.is_nan()) {
            return Err(format!("{name}{a:?}: NaN was accepted"));
        }
        let text = format!("{value:?}");
        if text.contains("NaN") {
            return Err(format!("{name}{a:?} gave {text}"));
        }
    }
    Ok(())
}

fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    if let Err(message) = check(name, a, call) {
        panic!("{message}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
/// It gives the first fault, or nothing.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) -> Option<String> {
    if let Err(e) = call(good) {
        return Some(format!("{name}: the good input fails: {e:?}"));
    }
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if let Err(message) = check(name, &a, || call(a)) {
                        return Some(message);
                    }
                }
            }
        }
    }
    None
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        let faults: Vec<String> = [$(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call)),+]
            .into_iter()
            .flatten()
            .collect();
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    };
}

/// Eight values that start with `a` and `b`.
fn eight(a: f64, b: f64) -> [f64; 8] {
    [a, b, 0.5, -0.3, 0.9, 1.1, -0.7, 0.2]
}

/// Sixteen values that start with `a` and `b`.
fn sixteen(a: f64, b: f64) -> [f64; 16] {
    let (e, f) = (eight(a, b), eight(0.2, 0.3));
    core::array::from_fn(|j| if j < 8 { e[j] } else { f[j - 8] })
}

/// A window of eight values that starts with `a` and `b`.
fn window(a: f64, b: f64) -> [f64; 8] {
    [a, b, 0.9, 0.95, 0.95, 0.9, 0.3, 0.1]
}

/// Complex samples that start with `(a, b)` and `(c, d)`.
fn tone(a: f64, b: f64, c: f64, d: f64) -> Vec<Complex<f64>> {
    let mut v: Vec<Complex<f64>> = (0..10)
        .map(|j| {
            let p = 0.7 * f64::from(j);
            Complex::new(libm::cos(p), libm::sin(p))
        })
        .collect();
    v[0] = Complex::new(a, b);
    v[1] = Complex::new(c, d);
    v
}

fn zero_c() -> [Complex<f64>; 64] {
    [Complex::new(0.0, 0.0); 64]
}

fn walk(std_dev: f64, tau: f64) -> DampedRandomWalk<f64> {
    DampedRandomWalk { std_dev, tau }
}

fn options() -> WelchOptions {
    WelchOptions {
        overlap: 3,
        ..WelchOptions::default()
    }
}

fn fit() -> LombScargle {
    LombScargle {
        terms: 2,
        fit_mean: true,
    }
}

#[test]
fn windows_and_tapers() {
    sweeps! {
        // name(argument = good value, ...) => call;
        kaiser(beta = 5.3) => {
            let mut out = [0.0; 9];
            kaiser(beta, &mut out).map(|()| out)
        };
        coherent_gain(a = 0.3, b = 0.9) => coherent_gain(&[a, b, 0.7]);
        noise_bandwidth(a = 0.3, b = 0.9) => noise_bandwidth(&[a, b, 0.7]);
        dpss(half_bandwidth = 2.6) => {
            let (mut out, mut ratios) = ([0.0; 16], [0.0; 2]);
            dpss(half_bandwidth, 2, &mut out, &mut ratios, &mut [0.0; 256]).map(|()| (out, ratios))
        };
    }
    for count in WHOLE {
        let (mut out, mut ratios) = ([0.0; 16], [0.0; 2]);
        let name = "dpss";
        run(name, &[], || {
            dpss(2.6, count, &mut out, &mut ratios, &mut [0.0; 256])
        });
    }
    for len in 0..4 {
        let mut out = [0.0; 3];
        run("cosine_window", &[], || {
            cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut out[..len])
        });
        run("cosine_window", &[], || {
            cosine_window(CosineWindow::FlatTop, Symmetry::Symmetric, &mut out[..len])
        });
    }
}

#[test]
fn polar_and_welch() {
    sweeps! {
        polar(re = 0.8, im = -1.4, vr = 0.02, vi = 0.03, cov = 0.005) => {
            polar(Complex::new(re, im), ComplexVariance { re: vr, im: vi, covariance: cov })
        };
        welch(a = 0.4, b = 1.1, rate = 3.7, w0 = 0.3, w1 = 0.8) => {
            let mut power = [0.0; 5];
            welch(&eight(a, b), rate, &window(w0, w1), options(), &mut power, &mut [0.0; 64]).map(|()| power)
        };
        welch_stream(a = 0.4, rate = 3.7, w0 = 0.3) => {
            let mut power = [0.0; 5];
            let mut scratch = [0.0; 64];
            let w = window(w0, 0.8);
            let mut stream = Welch::new(rate, &w, options(), &mut power, &mut scratch)?;
            stream.push(&eight(a, 1.1))?;
            stream.push(&eight(0.2, a))?;
            stream.finish().map(|n| (n, power))
        };
        periodogram(a = 0.4, rate = 3.7, w0 = 0.3, w1 = 0.8) => {
            let mut power = [0.0; 5];
            periodogram(&eight(a, 1.1), rate, &window(w0, w1), Scaling::Density, Detrend::Constant, &mut power, &mut [0.0; 64]).map(|()| power)
        };
    }
    for n in WHOLE {
        run("cross_spectrum_scratch_len", &[], || {
            cross_spectrum_scratch_len::<f64>(n).ok_or(n)
        });
    }
    for overlap in WHOLE {
        let mut power = [0.0; 5];
        let opt = WelchOptions {
            overlap,
            ..WelchOptions::default()
        };
        run("welch", &[], || {
            welch(
                &eight(0.4, 1.1),
                3.7,
                &window(0.3, 0.8),
                opt,
                &mut power,
                &mut [0.0; 64],
            )
        });
    }
}

#[test]
fn cross_spectra() {
    sweeps! {
        cross_spectrum(x = 0.4, y = 1.1, rate = 3.7, w0 = 0.3) => {
            let mut out = [Complex::new(0.0, 0.0); 5];
            cross_spectrum(&sixteen(x, 1.1), &sixteen(y, 0.3), rate, &window(w0, 0.8), options(), &mut out, &mut [0.0; 64]).map(|n| (n, out))
        };
        coherence(x = 0.4, y = 1.1, rate = 3.7, w0 = 0.3) => {
            let mut out = [0.0; 5];
            coherence(&sixteen(x, 1.1), &sixteen(y, 0.3), rate, &window(w0, 0.8), options(), &mut out, &mut [0.0; 64]).map(|n| (n, out))
        };
        transfer_h1(x = 0.4, y = 1.1, rate = 3.7, w0 = 0.3) => {
            let mut out = [Complex::new(0.0, 0.0); 5];
            transfer_h1(&sixteen(x, 1.1), &sixteen(y, 0.3), rate, &window(w0, 0.8), options(), &mut out, &mut [0.0; 64]).map(|n| (n, out))
        };
        transfer_h2(x = 0.4, y = 1.1, rate = 3.7, w0 = 0.3) => {
            let mut out = [Complex::new(0.0, 0.0); 5];
            transfer_h2(&sixteen(x, 1.1), &sixteen(y, 0.3), rate, &window(w0, 0.8), options(), &mut out, &mut [0.0; 64]).map(|n| (n, out))
        };
    }
}

#[test]
fn frames_and_multitaper() {
    sweeps! {
        stft(a = 0.4, b = 1.1, w0 = 0.3, w1 = 0.8) => {
            let mut out = [Complex::new(0.0, 0.0); 15];
            let x = [eight(a, b), eight(b, a)].concat();
            stft(&x, &window(w0, w1), 4, &mut out, &mut zero_c()).map(|n| (n, out))
        };
        istft(a = 0.4, b = 1.1, w0 = 0.3, w1 = 0.8) => {
            let mut out = [0.0; 16];
            let x = tone(a, b, w1, a);
            istft(&x, &window(w0, w1), 4, &mut out, &mut zero_c()).map(|n| (n, out))
        };
        analytic_signal(a = 0.4, b = 1.1) => {
            let mut out = [Complex::new(0.0, 0.0); 8];
            analytic_signal(&eight(a, b), &mut out, &mut zero_c()).map(|()| out)
        };
        multitaper(a = 0.4, b = 1.1, rate = 2.3, hb = 2.5) => {
            let mut out = [0.0; 5];
            multitaper(&eight(a, b), rate, Tapers { half_bandwidth: hb, count: 3 }, &mut out, &mut [0.0; 512]).map(|()| out)
        };
        multitaper_adaptive(a = 0.4, b = 1.1, rate = 2.3, hb = 2.5) => {
            let mut out = [0.0; 5];
            multitaper_adaptive(&eight(a, b), rate, Tapers { half_bandwidth: hb, count: 3 }, &mut out, &mut [0.0; 512]).map(|()| out)
        };
        multitaper_f_test(a = 0.4, b = 1.1, rate = 2.3, hb = 2.5) => {
            let mut out = [0.0; 5];
            multitaper_f_test(&eight(a, b), rate, Tapers { half_bandwidth: hb, count: 3 }, &mut out, &mut [0.0; 512]).map(|()| out)
        };
    }
    for hop in WHOLE {
        let mut out = [Complex::new(0.0, 0.0); 15];
        run("stft", &[], || {
            stft(
                &eight(0.4, 1.1),
                &window(0.3, 0.8),
                hop,
                &mut out,
                &mut zero_c(),
            )
        });
        let mut real = [0.0; 16];
        run("istft", &[], || {
            istft(
                &tone(0.4, 1.1, 0.3, 0.8),
                &window(0.3, 0.8),
                hop,
                &mut real,
                &mut zero_c(),
            )
        });
    }
    for count in WHOLE {
        let mut out = [0.0; 5];
        let tapers = Tapers {
            half_bandwidth: 2.5,
            count,
        };
        run("multitaper", &[], || {
            multitaper(&eight(0.4, 1.1), 2.3, tapers, &mut out, &mut [0.0; 512])
        });
        run("multitaper_adaptive", &[], || {
            multitaper_adaptive(&eight(0.4, 1.1), 2.3, tapers, &mut out, &mut [0.0; 512])
        });
        run("multitaper_f_test", &[], || {
            multitaper_f_test(&eight(0.4, 1.1), 2.3, tapers, &mut out, &mut [0.0; 512])
        });
    }
}

#[test]
fn tones() {
    sweeps! {
        tone_frequency(a = 0.4, b = 1.1, c = 0.3, d = 0.8) => {
            tone_frequency(&tone(a, b, c, d), &mut zero_c())
        };
        naff(a = 0.4, b = 1.1, c = 0.3, d = 0.8) => {
            let mut out = [0.0; 2];
            naff(&tone(a, b, c, d), 2, &mut out, &mut zero_c()).map(|()| out)
        };
    }
    for count in WHOLE {
        let mut out = [0.0; 2];
        run("naff", &[], || {
            naff(&tone(0.4, 1.1, 0.3, 0.8), count, &mut out, &mut zero_c())
        });
    }
}

#[test]
fn damped_random_walk() {
    sweeps! {
        from_driving_amplitude(a = 0.6, tau = 4.3) => DampedRandomWalk::from_driving_amplitude(a, tau);
        from_sf_infinity(a = 1.2, tau = 2.9) => DampedRandomWalk::from_sf_infinity(a, tau);
        drw_covariance(lag = 1.7, sd = 0.8, tau = 3.7) => drw_covariance(lag, walk(sd, tau));
        drw_structure_function(lag = 1.7, sd = 0.8, tau = 3.7) => drw_structure_function(lag, walk(sd, tau));
        drw_power(f = 0.14, sd = 0.8, tau = 3.7) => drw_power(f, walk(sd, tau));
        bending_power_law(f = 0.17, amp = 2.9, bend = 0.41, lo = 1.1, hi = 2.3) => bending_power_law(f, amp, bend, lo, hi);
        broken_power_law(f = 0.17, amp = 2.9, brk = 0.41, lo = 1.1, hi = 2.3) => broken_power_law(f, amp, brk, lo, hi);
        drw_log_likelihood(t0 = 0.0, y0 = 1.4, s0 = 0.1, mean = 0.6, sd = 0.8, tau = 3.7) => {
            drw_log_likelihood(&[t0, 0.7, 1.9, 3.1], &[y0, 0.8, -0.4, 2.1], &[s0, 0.2, 0.17, 0.29], mean, walk(sd, tau))
        };
        drw_fit_mean(t0 = 0.0, y0 = 1.4, s0 = 0.1, sd = 0.8, tau = 3.7) => {
            drw_fit_mean(&[t0, 0.7, 1.9, 3.1], &[y0, 0.8, -0.4, 2.1], &[s0, 0.2, 0.17, 0.29], walk(sd, tau))
        };
        drw_simulate(t0 = 0.0, s0 = 0.1, mean = 0.6, sd = 0.8, tau = 3.7) => {
            let mut out = [0.0; 4];
            drw_simulate(&[t0, 0.7, 1.9, 3.1], &[s0, 0.2, 0.17, 0.29], mean, walk(sd, tau), 7, &mut out).map(|()| out)
        };
    }
}

#[test]
fn light_curves() {
    sweeps! {
        structure_function(t0 = 0.0, y0 = 1.4, s0 = 0.1, e0 = 0.0, e1 = 1.3) => {
            let (mut sq, mut pairs) = ([0.0; 2], [0_u64; 2]);
            structure_function(&[t0, 0.7, 1.9, 3.1], &[y0, 0.8, -0.4, 2.1], &[s0, 0.2, 0.17, 0.29], &[e0, e1, 4.0], StructureEstimator::RootMeanSquare, &mut sq, &mut pairs, &mut [0.0; 64]).map(|()| (sq, pairs))
        };
        interpolated_cross_correlation(t0 = 0.0, a0 = 1.4, t1 = 0.3, b0 = 0.8, lag = 0.5) => {
            let (mut c, mut pairs) = ([0.0; 3], [0_usize; 3]);
            interpolated_cross_correlation(&[t0, 0.7, 1.9, 3.1, 4.4], &[a0, 0.8, -0.4, 2.1, 0.3], &[t1, 1.1, 2.4, 3.7, 5.0], &[b0, 1.9, 0.3, -0.9, 1.4], &[-1.0, lag, 1.5], Interpolate::Both, 3, &mut c, &mut pairs).map(|()| (c, pairs))
        };
        discrete_correlation(t0 = 0.0, a0 = 1.4, s0 = 0.1, t1 = 0.3, b0 = 0.8, e1 = 1.3) => {
            let (mut c, mut err, mut pairs) = ([0.0; 2], [0.0; 2], [0_u64; 2]);
            discrete_correlation(&[t0, 0.7, 1.9, 3.1], &[a0, 0.8, -0.4, 2.1], &[s0, 0.2, 0.17, 0.29], &[t1, 1.1, 2.4, 3.7], &[b0, 1.9, 0.3, -0.9], &[0.14, 0.18, 0.26, 0.12], &[-1.0, 0.0, e1], &mut c, &mut err, &mut pairs, &mut [0.0; 64]).map(|()| (c, err, pairs))
        };
        excess_variance(y0 = 1.4, s0 = 0.1) => excess_variance(&[y0, 0.8, -0.4, 2.1], &[s0, 0.2, 0.17, 0.29]);
        correlation_interval(r = 0.63) => correlation_interval(r, 40);
    }
    for pairs in WHOLE {
        run("correlation_interval", &[], || {
            correlation_interval(0.63, pairs)
        });
    }
    for min_pairs in WHOLE {
        let (mut c, mut p) = ([0.0; 2], [0_usize; 2]);
        run("interpolated_cross_correlation", &[], || {
            interpolated_cross_correlation(
                &[0.0, 1.0, 2.0, 3.5],
                &[1.0, 0.2, 0.7, 0.1],
                &[0.2, 1.1, 2.4, 3.7],
                &[0.4, 0.9, 0.1, 0.6],
                &[0.0, 0.5],
                Interpolate::First,
                min_pairs,
                &mut c,
                &mut p,
            )
        });
    }
}

#[test]
fn uneven_samples() {
    let times = |t0: f64, y0: f64, s0: f64| {
        (
            [t0, 0.7, 1.9, 3.1, 4.6, 5.2],
            [y0, 0.8, -0.4, 2.1, 0.9, -1.3],
            [s0, 0.2, 0.17, 0.29, 0.13, 0.19],
        )
    };
    sweeps! {
        lomb_scargle(t0 = 0.0, y0 = 1.4, s0 = 0.1, f0 = 0.07, f1 = 0.3) => {
            let (t, y, s) = times(t0, y0, s0);
            let mut power = [0.0; 3];
            lomb_scargle(&t, &y, &s, &[f0, f1, 0.4], fit(), &mut power).map(|()| power)
        };
        lomb_scargle_fast(t0 = 0.0, y0 = 1.4, s0 = 0.1, f0 = 0.07, step = 0.12) => {
            let (t, y, s) = times(t0, y0, s0);
            let mut power = [0.0; 3];
            lomb_scargle_fast(&t, &y, &s, &[f0, f0 + step, f0 + 2.0 * step], fit(), &mut power, &mut [0.0; 1024]).map(|()| power)
        };
        false_alarm_probability(p = 0.37) => false_alarm_probability(p, 8, fit());
    }
    for n in WHOLE {
        run("false_alarm_probability", &[], || {
            false_alarm_probability(0.37, n, fit())
        });
        run("fast_scratch_len", &[], || fast_scratch_len(n, fit()));
    }
    for terms in WHOLE {
        let options = LombScargle {
            terms,
            fit_mean: false,
        };
        let (t, y, s) = times(0.0, 1.4, 0.1);
        let mut power = [0.0; 3];
        run("lomb_scargle", &[], || {
            lomb_scargle(&t, &y, &s, &[0.07, 0.3, 0.4], options, &mut power)
        });
        run("false_alarm_probability", &[], || {
            false_alarm_probability(0.37, 8, options)
        });
    }
}

/// Empty lists and lists of a wrong length give an error, never a panic.
#[test]
fn empty_and_wrong_lengths() {
    let e: [f64; 0] = [];
    let ec: [Complex<f64>; 0] = [];
    let mut out = [0.0; 0];
    let mut outc: [Complex<f64>; 0] = [];
    for n in [0_usize, 1, 3] {
        let x = &eight(0.4, 1.1)[..n];
        let w = &window(0.3, 0.8)[..n];
        let mut o = [0.0; 9];
        let mut oc = [Complex::new(0.0, 0.0); 9];
        let mut os = [0.0_f64; 2];
        let tapers = Tapers {
            half_bandwidth: 2.5,
            count: 3,
        };
        run("welch", &[], || {
            welch(x, 1.0, w, options(), &mut o[..n], &mut [0.0; 64])
        });
        run("welch", &[], || {
            welch(&e, 1.0, &e, options(), &mut out, &mut [])
        });
        run("periodogram", &[], || {
            periodogram(
                x,
                1.0,
                w,
                Scaling::Density,
                Detrend::None,
                &mut o[..n],
                &mut [0.0; 64],
            )
        });
        run("cross_spectrum", &[], || {
            cross_spectrum(x, &e, 1.0, w, options(), &mut oc[..n], &mut [0.0; 64])
        });
        run("coherence", &[], || {
            coherence(x, &e, 1.0, w, options(), &mut o[..n], &mut [0.0; 64])
        });
        run("transfer_h1", &[], || {
            transfer_h1(x, &e, 1.0, w, options(), &mut oc[..n], &mut [0.0; 64])
        });
        run("transfer_h2", &[], || {
            transfer_h2(x, &e, 1.0, w, options(), &mut oc[..n], &mut [0.0; 64])
        });
        run("stft", &[], || stft(x, w, 1, &mut oc[..n], &mut outc));
        run("istft", &[], || istft(&ec, w, 1, &mut o[..n], &mut outc));
        run("analytic_signal", &[], || {
            analytic_signal(x, &mut oc[..n], &mut outc)
        });
        run("multitaper", &[], || {
            multitaper(x, 1.0, tapers, &mut o[..n], &mut [])
        });
        run("multitaper_adaptive", &[], || {
            multitaper_adaptive(x, 1.0, tapers, &mut o[..n], &mut [])
        });
        run("multitaper_f_test", &[], || {
            multitaper_f_test(x, 1.0, tapers, &mut o[..n], &mut [])
        });
        run("kaiser", &[], || kaiser(3.0, &mut o[..n]));
        run("coherent_gain", &[], || coherent_gain(w));
        run("noise_bandwidth", &[], || noise_bandwidth(w));
        run("dpss", &[], || {
            dpss(2.5, 2, &mut o[..n], &mut os[..n.min(2)], &mut [])
        });
        run("tone_frequency", &[], || tone_frequency(&ec, &mut outc));
        run("naff", &[], || naff(&ec, 1, &mut o[..n], &mut outc));
    }
}

/// Empty lists and lists of a wrong length in the series functions give an error, never a panic.
#[test]
fn empty_and_wrong_lengths_of_series() {
    let e: [f64; 0] = [];
    for n in [0_usize, 1, 3] {
        let x = &eight(0.4, 1.1)[..n];
        let w = &window(0.3, 0.8)[..n];
        let mut o = [0.0; 9];
        run("drw_log_likelihood", &[], || {
            drw_log_likelihood(x, w, &e, 0.0, walk(1.0, 1.0))
        });
        run("drw_fit_mean", &[], || {
            drw_fit_mean(x, &e, w, walk(1.0, 1.0))
        });
        run("drw_simulate", &[], || {
            drw_simulate(x, &e, 0.0, walk(1.0, 1.0), 1, &mut o[..n])
        });
        run("structure_function", &[], || {
            structure_function(
                x,
                w,
                &e,
                &e,
                StructureEstimator::MeanAbsolute,
                &mut o[..n],
                &mut [0_u64; 0],
                &mut [],
            )
        });
        run("interpolated_cross_correlation", &[], || {
            interpolated_cross_correlation(
                x,
                w,
                &e,
                &e,
                &e,
                Interpolate::Both,
                3,
                &mut o[..n],
                &mut [0_usize; 0],
            )
        });
        run("discrete_correlation", &[], || {
            discrete_correlation(
                x,
                w,
                &e,
                &e,
                &e,
                &e,
                &e,
                &mut o[..n],
                &mut [],
                &mut [0_u64; 0],
                &mut [],
            )
        });
        run("excess_variance", &[], || excess_variance(x, &e));
        run("lomb_scargle", &[], || {
            lomb_scargle(x, w, &e, &e, fit(), &mut o[..n])
        });
        run("lomb_scargle_fast", &[], || {
            lomb_scargle_fast(x, w, &e, &e, fit(), &mut o[..n], &mut [])
        });
        let mut stream_power = [0.0; 5];
        let mut stream_scratch = [0.0; 0];
        run("Welch::new", &[], || {
            Welch::new(
                1.0,
                w,
                options(),
                &mut stream_power[..n],
                &mut stream_scratch,
            )
            .map(|_| ())
        });
    }
}

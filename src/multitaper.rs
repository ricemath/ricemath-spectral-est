//! Multitaper spectra after Thomson (1982): equal or adaptive weights, the F-test for lines, and uncertainty.

use crate::phase::{advance, fill, lookup, reduce};
use crate::{Error, Float, dpss};

/// The Slepian tapers of a multitaper estimate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tapers<T> {
    /// The time-bandwidth product `n*W`. It must be in `(0, n/2)`.
    pub half_bandwidth: T,
    /// The number of tapers, at least 1 and at most `n`.
    pub count: usize,
}

/// How the tapers are weighted in [`multitaper_u`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weighting {
    /// Every taper has the same weight, as in [`multitaper`].
    Equal,
    /// The adaptive weights of [`multitaper_adaptive`].
    Adaptive,
}

/// Caller-owned uncertainty outputs of [`multitaper_u`]. Each slice needs `n/2 + 1` entries.
#[derive(Debug)]
pub struct MultitaperUncertainty<'a, T> {
    /// Standard uncertainty from the first derivative of the power, with the weights held.
    pub std_dev: &'a mut [T],
    /// Expected power of the independent input noise. This is not subtracted.
    pub bias: &'a mut [T],
    /// Equivalent degrees of freedom for white Gaussian input, from the weights.
    pub degrees_of_freedom: &'a mut [T],
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn overflow() -> Error {
    Error::Overflow {
        function: "multitaper",
    }
}

fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

fn finite<T: Float>(value: f64) -> Result<T, Error> {
    let result = T::from_f64(value);
    if value.is_finite() && result.is_finite() {
        Ok(result)
    } else {
        Err(overflow())
    }
}

fn buffer(name: &'static str, needed: usize, found: usize) -> Result<(), Error> {
    if found < needed {
        Err(Error::Length {
            name,
            expected: needed,
            found,
        })
    } else {
        Ok(())
    }
}

fn check<T: Float>(x: &[T], rate: T, tapers: Tapers<T>) -> Result<usize, Error> {
    if !rate.is_finite() || rate <= T::ZERO {
        return Err(invalid("rate", "must be finite and positive"));
    }
    let n = x.len();
    if n == 0 || u32::try_from(n).is_err() {
        return Err(invalid("x", "length must be in 1..=u32::MAX"));
    }
    if !x.iter().all(|v| v.is_finite()) {
        return Err(invalid("x", "each sample must be finite"));
    }
    if tapers.count == 0 || tapers.count > n {
        return Err(invalid("tapers", "count must be in 1..=n"));
    }
    let half = tapers.half_bandwidth.to_f64();
    if !(half.is_finite() && half > 0.0 && half < real(n) / 2.0) {
        return Err(invalid("tapers", "half_bandwidth must be in (0, n/2)"));
    }
    Ok(n / 2 + 1)
}

/// Doubles needed in `scratch`: tapers, ratios, the `dpss` work, and three arrays of `count`, and the table of `2 * n` sine and cosine values.
fn needed(n: usize, count: usize) -> Result<usize, Error> {
    count
        .checked_mul(n + 4)
        .and_then(|v| v.checked_add(3 * n))
        .and_then(|v| v.checked_add(n.checked_mul(2)?))
        .ok_or_else(overflow)
}

struct Work<'a> {
    tapers: &'a [f64],
    ratios: &'a [f64],
    re: &'a mut [f64],
    im: &'a mut [f64],
    weight: &'a mut [f64],
    table: &'a mut [f64],
}

fn prepare<T: Float>(n: usize, tapers: Tapers<T>, scratch: &mut [f64]) -> Result<Work<'_>, Error> {
    let count = tapers.count;
    let total = needed(n, count)?;
    buffer("scratch", total, scratch.len())?;
    let found = scratch.len();
    let used = scratch.get_mut(..total).ok_or(Error::Length {
        name: "scratch",
        expected: total,
        found,
    })?;
    let (taper_block, rest) = used.split_at_mut(n * count);
    let (ratios, rest) = rest.split_at_mut(count);
    let (dpss_work, rest) = rest.split_at_mut(3 * n);
    let (re, rest) = rest.split_at_mut(count);
    let (im, rest) = rest.split_at_mut(count);
    let (weight, rest) = rest.split_at_mut(count);
    let table = rest.get_mut(..2 * n).unwrap_or_default();
    fill(table, n);
    dpss(
        tapers.half_bandwidth.to_f64(),
        count,
        taper_block,
        ratios,
        dpss_work,
    )?;
    Ok(Work {
        tapers: taper_block,
        ratios,
        re,
        im,
        weight,
        table,
    })
}

fn transforms<T: Float>(x: &[T], work: &mut Work<'_>, k: usize) {
    let n = x.len();
    for ((taper, re), im) in work
        .tapers
        .chunks_exact(n)
        .zip(work.re.iter_mut())
        .zip(work.im.iter_mut())
    {
        let mut sum_re = 0.0;
        let mut sum_im = 0.0;
        let step = reduce(k, 1, n);
        let mut r = 0;
        for (v, h) in x.iter().zip(taper) {
            let (sin, cos) = lookup(&*work.table, r);
            r = advance(r, step, n);
            let weighted = v.to_f64() * h;
            sum_re += weighted * cos;
            sum_im += weighted * sin;
        }
        *re = sum_re;
        *im = sum_im;
    }
}

fn single(re: f64, im: f64, rate: f64) -> f64 {
    (re * re + im * im) / rate
}

/// Sets the weights for the spectrum `s`, and returns their sum.
fn set_weights(work: &mut Work<'_>, s: f64, noise: f64) -> f64 {
    let mut bottom = 0.0;
    for (w, lambda) in work.weight.iter_mut().zip(work.ratios) {
        let denominator = lambda * s + (1.0 - lambda) * noise;
        *w = if denominator > 0.0 {
            let d = libm::sqrt(*lambda) * s / denominator;
            d * d
        } else {
            0.0
        };
        bottom += *w;
    }
    bottom
}

fn weighted_mean(work: &Work<'_>, rate: f64) -> f64 {
    let top: f64 = work
        .weight
        .iter()
        .zip(work.re.iter().zip(&*work.im))
        .map(|(w, (r, i))| w * single(*r, *i, rate))
        .sum();
    top / work.weight.iter().sum::<f64>()
}

fn adapt(work: &mut Work<'_>, noise: f64, rate: f64, adaptive: bool) -> f64 {
    let count = work.re.len();
    if !adaptive {
        work.weight.fill(1.0);
        return weighted_mean(work, rate);
    }
    let mut s = work
        .re
        .iter()
        .zip(&*work.im)
        .take(2)
        .map(|(r, i)| single(*r, *i, rate))
        .sum::<f64>()
        / real(count.min(2));
    for _ in 0..2000 {
        if set_weights(work, s, noise) <= 0.0 {
            break;
        }
        let next = weighted_mean(work, rate);
        let change = (next - s).abs();
        s = next;
        if change <= 1e-13 * s.abs() {
            break;
        }
    }
    // The weights of the final value are the ones the derivative holds.
    if set_weights(work, s, noise) > 0.0 {
        weighted_mean(work, rate)
    } else {
        s
    }
}

fn run<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    adaptive: bool,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    let bins = check(x, rate, tapers)?;
    buffer("power", bins, power.len())?;
    let n = x.len();
    let mut work = prepare(n, tapers, scratch)?;
    let rate = rate.to_f64();
    let noise = x.iter().map(|v| v.to_f64() * v.to_f64()).sum::<f64>() / real(n) / rate;
    for (k, p) in power.iter_mut().take(bins).enumerate() {
        transforms(x, &mut work, k);
        *p = finite(adapt(&mut work, noise, rate, adaptive))?;
    }
    Ok(())
}

/// Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for [`welch`](fn@crate::welch) averaging.
///
/// The multitaper power with equal weights: the mean of `|FFT(taper*x)|^2 / rate`.
///
/// The power is the two-sided density for the `n/2 + 1` frequencies `0..=rate/2`. No mean is
/// taken off. The tapers are the Slepian sequences of [`dpss`]. `scratch` takes
/// `count*(n + 4) + 5*n` values.
///
/// # How it fits
/// [`multitaper_adaptive`](fn@crate::multitaper_adaptive) weights the tapers by their quality. [`multitaper_f_test`](fn@crate::multitaper_f_test) tests for a pure tone. [`multitaper_u`](fn@crate::multitaper_u) adds errors. The tapers come from [`dpss`](fn@crate::dpss). The method is the [multitaper method](https://en.wikipedia.org/wiki/Multitaper).
///
/// # Errors
/// Input errors name `rate`, `x`, `tapers`, `power` or `scratch`. Input errors leave `power`
/// unchanged. A non-finite result gives [`Error::Overflow`].
///
/// Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{multitaper, Tapers};
/// let mut power = [0.0; 5];
/// let t = Tapers { half_bandwidth: 2.0, count: 2 };
/// multitaper(&[1.0; 8], 2.0, t, &mut power, &mut [0.0; 80])?;
/// assert!(power[0] > power[4]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Thomson 1982 (formula; not read)
/// - Percival and Walden 1993 (algorithm; not read)
/// - Method: `docs/methods/multitaper.md#multitaper`
/// - Gap: Thomson 1982 and Percival and Walden 1993 were not read
pub fn multitaper<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    run(x, rate, tapers, false, power, scratch)
}

/// Estimates the power spectrum like [`multitaper`](fn@crate::multitaper), with a weight for each taper at each frequency. Use it when the spectrum has a large range.
///
/// The multitaper power with the adaptive weights of Thomson.
///
/// Start from the mean of the first two single-taper spectra. Repeat
/// `S = sum(d_k^2 S_k) / sum(d_k^2)` with `d_k = sqrt(r_k) S / (r_k S + (1 - r_k) V)`,
/// `r_k` the taper concentration and `V = mean(x^2) / rate`, until the change is below
/// `1e-13` of `S`, at most 2000 steps. Units, buffers and errors follow [`multitaper`].
///
/// # How it fits
/// It has the same inputs as [`multitaper`](fn@crate::multitaper). With [`multitaper_u`](fn@crate::multitaper_u), pass `Weighting::Adaptive` to get these weights with an uncertainty. See the [multitaper method](https://en.wikipedia.org/wiki/Multitaper).
///
/// # Errors
/// The errors of [`multitaper`].
///
/// Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{multitaper_adaptive, Tapers};
/// let mut power = [0.0; 5];
/// let t = Tapers { half_bandwidth: 2.0, count: 3 };
/// multitaper_adaptive(&[1.0, -1.0, 0.5, 2.0, 0.0, 1.0, -2.0, 1.0], 2.0, t, &mut power, &mut [0.0; 120])?;
/// assert!(power.iter().all(|p| *p >= 0.0));
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Thomson 1982 (formula; not read)
/// - Method: `docs/methods/multitaper.md#multitaper_adaptive`
/// - Gap: Thomson 1982 was not read
pub fn multitaper_adaptive<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    run(x, rate, tapers, true, power, scratch)
}

/// Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.
///
/// The F value of a line at each frequency, with 2 and `2K - 2` degrees of freedom.
///
/// The line amplitude is `mu = sum(s_k X_k) / sum(s_k^2)` with `s_k` the sum of taper `k`.
/// The value is `(K - 1) |mu|^2 sum(s_k^2) / sum |X_k - mu s_k|^2`. A bin with no line
/// gives 0. A bin with a line and no residual gives [`Error::Overflow`].
/// At least 2 tapers are needed. `f` has `n/2 + 1` entries; `scratch` follows [`multitaper`].
///
/// # How it fits
/// It uses the same tapers as [`multitaper`](fn@crate::multitaper). For the frequency of a line in a complex record, see [`tone_frequency`](fn@crate::tone_frequency). The test is the [F-test](https://en.wikipedia.org/wiki/F-test).
///
/// # Errors
/// The errors of [`multitaper`], with `f` for the output name, and `tapers` when `count < 2`.
///
/// Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{multitaper_f_test, Tapers};
/// let x: Vec<f64> = (0..16).map(|j| (0.5 * j as f64).cos() + 0.01 * ((j * j) % 7) as f64).collect();
/// let mut f = [0.0; 9];
/// let t = Tapers { half_bandwidth: 2.5, count: 4 };
/// multitaper_f_test(&x, 1.0, t, &mut f, &mut [0.0; 400])?;
/// assert!(f.iter().all(|v| *v >= 0.0));
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Thomson 1982 (formula; not read)
/// - Method: `docs/methods/multitaper.md#multitaper_f_test`
/// - Gap: Thomson 1982 was not read
pub fn multitaper_f_test<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    f: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    let bins = check(x, rate, tapers)?;
    buffer("f", bins, f.len())?;
    if tapers.count < 2 {
        return Err(invalid("tapers", "the F-test needs at least 2 tapers"));
    }
    let n = x.len();
    let mut work = prepare(n, tapers, scratch)?;
    let flats: f64 = work
        .tapers
        .chunks_exact(n)
        .map(|t| t.iter().sum::<f64>())
        .map(|s| s * s)
        .sum();
    for (k, out) in f.iter_mut().take(bins).enumerate() {
        transforms(x, &mut work, k);
        let mut line_re = 0.0;
        let mut line_im = 0.0;
        for (t, (re, im)) in work
            .tapers
            .chunks_exact(n)
            .zip(work.re.iter().zip(&*work.im))
        {
            let s: f64 = t.iter().sum();
            line_re += s * re / flats;
            line_im += s * im / flats;
        }
        let mut rest = 0.0;
        for (t, (re, im)) in work
            .tapers
            .chunks_exact(n)
            .zip(work.re.iter().zip(&*work.im))
        {
            let s: f64 = t.iter().sum();
            let dr = re - line_re * s;
            let di = im - line_im * s;
            rest += dr * dr + di * di;
        }
        let top = real(tapers.count - 1) * (line_re * line_re + line_im * line_im) * flats;
        *out = if top == 0.0 {
            T::ZERO
        } else {
            finite(top / rest)?
        };
    }
    Ok(())
}

fn sigma<T: Float>(std_dev: &[T], i: usize) -> f64 {
    std_dev
        .get(i)
        .or_else(|| std_dev.first())
        .map_or(0.0, |s| s.to_f64())
}

/// Gives the multitaper power with its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.
///
/// The multitaper power with its uncertainty, noise bias and degrees of freedom.
///
/// `std_dev` has one standard uncertainty per sample, or one for all. Sample errors are
/// independent. Power is quadratic, so the standard uncertainty is a first-order result
/// from the derivative of `sum(w_k |X_k|^2) / sum(w_k) / rate`, with the weights `w_k` held
/// (adaptive weights are not differentiated). The bias is the expected power of the noise
/// alone, `sum(w_k sum_j (h_kj s_j)^2) / sum(w_k) / rate`; it is returned, not subtracted.
/// The degrees of freedom are `2 (sum w)^2 / sum w^2` for white Gaussian input, and half of
/// that at frequency 0 and at the Nyquist frequency of an even `n`.
/// The power has the same bits as [`multitaper`] or [`multitaper_adaptive`]. Zero `std_dev`
/// gives zero uncertainty and bias. `scratch` follows [`multitaper`].
///
/// # How it fits
/// It is the error-carrying form of [`multitaper`](fn@crate::multitaper) and [`multitaper_adaptive`](fn@crate::multitaper_adaptive). For the Welch form, see [`welch_u`](fn@crate::welch_u). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`multitaper`]. A `std_dev` of wrong length, or with a negative or
/// non-finite value, gives an error that names `std_dev`. A short output names its field.
///
/// Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{multitaper_u, MultitaperUncertainty, Tapers, Weighting};
/// let (mut p, mut u, mut b, mut d) = ([0.0; 5], [0.0; 5], [0.0; 5], [0.0; 5]);
/// let t = Tapers { half_bandwidth: 2.0, count: 2 };
/// multitaper_u(&[1.0; 8], &[0.1], 1.0, t, Weighting::Equal, &mut p,
///     MultitaperUncertainty { std_dev: &mut u, bias: &mut b, degrees_of_freedom: &mut d },
///     &mut [0.0; 80])?;
/// assert!((b[0] - 0.01_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `multitaper`; see its references.
/// - Gap: same as `multitaper`, which has a gap
pub fn multitaper_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    rate: T,
    tapers: Tapers<T>,
    weighting: Weighting,
    power: &mut [T],
    uncertainty: MultitaperUncertainty<'_, T>,
    scratch: &mut [f64],
) -> Result<(), Error> {
    let bins = check(x, rate, tapers)?;
    buffer("power", bins, power.len())?;
    let n = x.len();
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    if !std_dev.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
        return Err(invalid(
            "std_dev",
            "each value must be finite and nonnegative",
        ));
    }
    let MultitaperUncertainty {
        std_dev: ustd,
        bias: bias_out,
        degrees_of_freedom: dof_out,
    } = uncertainty;
    buffer("uncertainty.std_dev", bins, ustd.len())?;
    buffer("uncertainty.bias", bins, bias_out.len())?;
    buffer("uncertainty.degrees_of_freedom", bins, dof_out.len())?;
    let mut work = prepare(n, tapers, scratch)?;
    let rate = rate.to_f64();
    let adaptive = weighting == Weighting::Adaptive;
    let noise = x.iter().map(|v| v.to_f64() * v.to_f64()).sum::<f64>() / real(n) / rate;
    for (k, (((p, u), b), d)) in power
        .iter_mut()
        .zip(ustd.iter_mut())
        .zip(bias_out.iter_mut())
        .zip(dof_out.iter_mut())
        .take(bins)
        .enumerate()
    {
        transforms(x, &mut work, k);
        let value = adapt(&mut work, noise, rate, adaptive);
        *p = finite(value)?;
        let total: f64 = work.weight.iter().sum();
        let squares: f64 = work.weight.iter().map(|w| w * w).sum();
        let mut variance = 0.0;
        let mut expected = 0.0;
        let step = reduce(k, 1, n);
        let mut r = 0;
        for j in 0..n {
            let (sin, cos) = lookup(&*work.table, r);
            r = advance(r, step, n);
            let s = sigma(std_dev, j);
            let mut gradient = 0.0;
            for (((taper, w), re), im) in work
                .tapers
                .chunks_exact(n)
                .zip(&*work.weight)
                .zip(&*work.re)
                .zip(&*work.im)
            {
                let h = taper.get(j).copied().unwrap_or(0.0);
                gradient += w * 2.0 * h * (re * cos + im * sin);
                expected += w * h * h * s * s;
            }
            let g = gradient * s / total / rate;
            variance += g * g;
        }
        *u = finite(libm::sqrt(variance))?;
        *b = finite(expected / total / rate)?;
        let edge = k == 0 || (n % 2 == 0 && k == n / 2);
        *d = finite(if edge { 1.0 } else { 2.0 } * total * total / squares)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/multitaper.rs"]
mod forms;
pub use forms::*;

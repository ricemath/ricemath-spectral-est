//! Multitaper spectra after Thomson (1982): equal or adaptive weights, the F-test for lines, and uncertainty.

use crate::{Error, Float, dpss};

/// The Slepian tapers of a multitaper estimate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tapers<T> {
    /// The time-bandwidth product `n*W`. It must be in `(0, n/2)`.
    pub(crate) half_bandwidth: T,
    /// The number of tapers, at least 1 and at most `n`.
    pub(crate) count: usize,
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

/// The sine and cosine of `2*pi*k*j/n`, with the integer product reduced first.
fn phase(k: usize, j: usize, n: usize) -> (f64, f64) {
    let product =
        u64::from(u32::try_from(k).unwrap_or(0)) * u64::from(u32::try_from(j).unwrap_or(0));
    let size = u64::from(u32::try_from(n).unwrap_or(1));
    let remainder = product % size;
    if remainder == 0 {
        return (0.0, 1.0);
    }
    if 2 * remainder == size {
        return (0.0, -1.0);
    }
    let position = f64::from(u32::try_from(remainder).unwrap_or(0));
    libm::sincos(core::f64::consts::TAU * position / real(n))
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

/// Doubles needed in `scratch`: tapers, ratios, the `dpss` work, and three arrays of `count`.
fn needed(n: usize, count: usize) -> Result<usize, Error> {
    count
        .checked_mul(n + 4)
        .and_then(|v| v.checked_add(3 * n))
        .ok_or_else(overflow)
}

struct Work<'a> {
    tapers: &'a [f64],
    ratios: &'a [f64],
    re: &'a mut [f64],
    im: &'a mut [f64],
    weight: &'a mut [f64],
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
    let (im, weight) = rest.split_at_mut(count);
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
        for (j, (v, h)) in x.iter().zip(taper).enumerate() {
            let (sin, cos) = phase(k, j, n);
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
/// `count*(n + 4) + 3*n` values.
///
/// # How it fits
/// [`multitaper_adaptive`](fn@crate::multitaper_adaptive) weights the tapers by their quality. [`multitaper_f_test`](fn@crate::multitaper_f_test) tests for a pure tone. [`multitaper_u`](fn@crate::multitaper_u) adds errors. The tapers come from [`dpss`](fn@crate::dpss). The method is the [multitaper method](https://en.wikipedia.org/wiki/Multitaper).
///
/// # Errors
/// Input errors name `rate`, `x`, `tapers`, `power` or `scratch`. Input errors leave `power`
/// unchanged. A non-finite result gives [`Error::Overflow`].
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
pub(crate) fn multitaper<T: Float>(
    x: &[T],
    rate: T,
    tapers: Tapers<T>,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    run(x, rate, tapers, false, power, scratch)
}

//! The frequency of tones to better than one spectrum bin.
//!
//! The signal is multiplied by a periodic Hann window. The largest bin of the direct transform
//! gives the first estimate. Newton steps on the squared size of the windowed transform at the
//! exact frequency then find the top of the peak. The result is in cycles per sample, from `-0.5`
//! to `0.5`. All sums use `f64`; for `f32` input the windowed samples in `work` have `f32`
//! rounding, so the `f32` limit that the tests hold is 64 epsilon, about `7.6e-6` cycles per sample.
//!
//! The uncertainty of `tone_frequency_u` is the first derivative of the estimate with respect to
//! each sample. The errors of two samples are independent. The estimate is not linear in the
//! samples, so the result is a first-order value, tested against a Monte Carlo run. It cannot be
//! below the Cramer-Rao bound `sqrt(6) s / (2 pi A sqrt(n (n^2 - 1)))` for one tone of amplitude
//! `A` in white noise of standard deviation `s` in each part.
//!
//! `naff` removes the strongest tone by its windowed projection and searches again. The Hann
//! leakage of a tone 10 bins away is small, so the frequency error of the second tone is below
//! `1e-3` cycles per sample for tones of equal size at `n = 256`.

use crate::{Complex, Error, Float};

const TAU: f64 = core::f64::consts::TAU;

fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn trig(a: f64) -> (f64, f64) {
    <f64 as Float>::sin_cos(a)
}

fn hann(j: usize, n: usize) -> f64 {
    0.5 - 0.5 * <f64 as Float>::cos(TAU * real(j) / real(n))
}

fn check<T: Float>(x: &[Complex<T>], work: &[Complex<T>]) -> Result<(), Error> {
    let n = x.len();
    if n < 4 {
        return Err(Error::Length {
            name: "x",
            expected: 4,
            found: n,
        });
    }
    if work.len() < n {
        return Err(Error::Length {
            name: "work",
            expected: n,
            found: work.len(),
        });
    }
    if real(n).is_infinite() {
        return Err(Error::Overflow { function: "tone" });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(invalid("x", "each sample must be finite"));
    }
    Ok(())
}

/// Put the windowed samples in `work`.
fn load<T: Float>(x: &[Complex<T>], work: &mut [Complex<T>]) {
    let n = x.len();
    for (j, (w, v)) in work.iter_mut().zip(x).enumerate() {
        let h = hann(j, n);
        *w = Complex::new(
            T::from_f64(h * v.re.to_f64()),
            T::from_f64(h * v.im.to_f64()),
        );
    }
}

/// The transform at the bin `k`, as a squared size.
fn bin_power<T: Float>(work: &[Complex<T>], k: usize) -> f64 {
    let n = work.len();
    let (mut re, mut im) = (0.0, 0.0);
    for (j, v) in work.iter().enumerate() {
        let r = j.wrapping_mul(k) % n;
        let (s, c) = trig(-TAU * real(r) / real(n));
        let (a, b) = (v.re.to_f64(), v.im.to_f64());
        re += a * c - b * s;
        im += a * s + b * c;
    }
    re * re + im * im
}

/// The transform, its first and its second derivative at the frequency `f`.
struct Sums {
    x: (f64, f64),
    d1: (f64, f64),
    d2: (f64, f64),
}

fn sums<T: Float>(work: &[Complex<T>], f: f64) -> Sums {
    let mut s = Sums {
        x: (0.0, 0.0),
        d1: (0.0, 0.0),
        d2: (0.0, 0.0),
    };
    for (j, v) in work.iter().enumerate() {
        let (sin, cos) = trig(-TAU * f * real(j));
        let (a, b) = (v.re.to_f64(), v.im.to_f64());
        let (tr, ti) = (a * cos - b * sin, a * sin + b * cos);
        let t = TAU * real(j);
        s.x.0 += tr;
        s.x.1 += ti;
        s.d1.0 += t * ti;
        s.d1.1 -= t * tr;
        s.d2.0 -= t * t * tr;
        s.d2.1 -= t * t * ti;
    }
    s
}

/// The slope and the curvature of the squared size.
fn slopes(s: &Sums) -> (f64, f64) {
    let slope = 2.0 * (s.x.0 * s.d1.0 + s.x.1 * s.d1.1);
    let curve = 2.0 * (s.d1.0 * s.d1.0 + s.d1.1 * s.d1.1 + s.x.0 * s.d2.0 + s.x.1 * s.d2.1);
    (slope, curve)
}

/// Wrap a frequency into `-0.5..=0.5`.
fn wrap(f: f64) -> f64 {
    if f > 0.5 {
        f - 1.0
    } else if f < -0.5 {
        f + 1.0
    } else {
        f
    }
}

/// The frequency of the strongest tone in the windowed samples of `work`.
fn peak<T: Float>(work: &[Complex<T>]) -> Result<f64, Error> {
    let n = work.len();
    let mut best = (0, -1.0);
    for k in 0..n {
        let p = bin_power(work, k);
        if p > best.1 {
            best = (k, p);
        }
    }
    if best.1 <= 0.0 || !best.1.is_finite() {
        return Err(invalid(
            "x",
            "has no tone: the spectrum is zero or too large",
        ));
    }
    let k = real(best.0);
    let mut f = if best.0 * 2 > n {
        (k - real(n)) / real(n)
    } else {
        k / real(n)
    };
    // The peak is within one bin of the largest bin. Newton steps stay inside a bracket; a step
    // that leaves it, or a point that is not concave, gives a bisection step.
    let limit = 1.0 / real(n);
    let (mut lo, mut hi) = (f - limit, f + limit);
    for _ in 0..100 {
        let (slope, curve) = slopes(&sums(work, f));
        if slope > 0.0 {
            lo = f;
        } else {
            hi = f;
        }
        if slope == 0.0 {
            break;
        }
        let newton = f - slope / curve;
        let next = if curve < 0.0 && newton >= lo && newton <= hi {
            newton
        } else {
            f64::midpoint(lo, hi)
        };
        let step = next - f;
        f = next;
        if !step.is_finite() || step.abs() < 1e-15 {
            break;
        }
    }
    Ok(wrap(f))
}

/// Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.
///
/// The frequency of the strongest tone in `x`, in cycles per sample, from `-0.5` to `0.5`.
///
/// The rule: a periodic Hann window, the largest bin of the transform, then Newton steps on the
/// squared size of the windowed transform. `work` holds the windowed samples and needs at least
/// `x.len()` places. The function reads `x` and changes only `work`.
///
/// # How it fits
/// For the uncertainty of the frequency, use [`tone_frequency_u`](fn@crate::tone_frequency_u). For more than one tone, use [`naff`](fn@crate::naff). The steps are [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # Errors
/// [`Error::Length`] naming `x` when it has fewer than 4 samples, and naming `work` when it is
/// too short. [`Error::InvalidInput`] naming `x` when a sample is not finite or all samples are
/// zero.
///
/// Frequency and its standard uncertainty are in cycles per sample.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{Complex, tone_frequency};
/// let x: Vec<Complex<f64>> = (0..64)
///     .map(|j| {
///         let a = std::f64::consts::TAU * 0.1234567 * j as f64;
///         Complex::new(a.cos(), a.sin())
///     })
///     .collect();
/// let mut work = vec![Complex::new(0.0, 0.0); 64];
/// let f = tone_frequency(&x, &mut work)?;
/// assert!((f - 0.1234567).abs() < 1e-10);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Laskar 1990 (algorithm; not read)
/// - Method: `docs/methods/tone.md#tone_frequency`
/// - Gap: Laskar 1990 was not read
pub fn tone_frequency<T: Float>(x: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error> {
    check(x, work)?;
    let work = work.get_mut(..x.len()).unwrap_or_default();
    load(x, work);
    Ok(T::from_f64(peak(work)?))
}

fn sigma<T: Float>(std_dev: &[Complex<T>], j: usize) -> (f64, f64) {
    std_dev
        .get(j)
        .or_else(|| std_dev.first())
        .map_or((0.0, 0.0), |s| (s.re.to_f64(), s.im.to_f64()))
}

/// Finds the frequency of the strongest tone and gives its standard uncertainty. Use it when the samples have a known error.
///
/// The frequency of the strongest tone and its standard uncertainty, by the first derivative.
///
/// The frequency has the same bits as [`tone_frequency`]. `std_dev` has one value for all
/// samples or one for each sample: the standard uncertainty of the real part in `re` and of the
/// imaginary part in `im`. The errors of two samples are independent. The estimate is not linear
/// in the samples, so the result is the first-order value, exact only for small errors. A
/// `std_dev` of zeros gives an uncertainty of zero.
///
/// # How it fits
/// It is the error-carrying form of [`tone_frequency`](fn@crate::tone_frequency). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`tone_frequency`], and [`Error::Length`] or [`Error::InvalidInput`] naming
/// `std_dev` when its length is not 1 and not `x.len()`, or a value is negative or not finite.
///
/// Frequency and its standard uncertainty are in cycles per sample.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{Complex, tone_frequency_u};
/// let x: Vec<Complex<f64>> = (0..64)
///     .map(|j| {
///         let a = std::f64::consts::TAU * 0.2 * j as f64;
///         Complex::new(a.cos(), a.sin())
///     })
///     .collect();
/// let mut work = vec![Complex::new(0.0, 0.0); 64];
/// let (f, u) = tone_frequency_u(&x, &[Complex::new(0.01, 0.01)], &mut work)?;
/// assert!((f - 0.2).abs() < 1e-10 && u > 0.0 && u < 1e-3);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `tone_frequency`; see its references.
/// - Gap: same as `tone_frequency`, which has a gap
pub fn tone_frequency_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(T, T), Error> {
    check(x, work)?;
    if std_dev.len() != 1 && std_dev.len() != x.len() {
        return Err(Error::Length {
            name: "std_dev",
            expected: x.len(),
            found: std_dev.len(),
        });
    }
    let ok = |v: T| v.is_finite() && v >= T::ZERO;
    if !std_dev.iter().all(|s| ok(s.re) && ok(s.im)) {
        return Err(invalid(
            "std_dev",
            "each value must be finite and not negative",
        ));
    }
    let n = x.len();
    let work = work.get_mut(..n).unwrap_or_default();
    load(x, work);
    let f = peak(work)?;
    let s = sums(work, f);
    let (_, curve) = slopes(&s);
    let mut variance = 0.0;
    for j in 0..n {
        let (sin, cos) = trig(-TAU * f * real(j));
        let h = hann(j, n);
        let (cr, ci) = (h * cos, h * sin);
        let t = TAU * real(j);
        let (dr, di) = (t * ci, -t * cr);
        let gu = 2.0 * ((cr * s.d1.0 + ci * s.d1.1) + (s.x.0 * dr + s.x.1 * di));
        let gv = 2.0 * ((cr * s.d1.1 - ci * s.d1.0) - (s.x.0 * di - s.x.1 * dr));
        let (su, sv) = sigma(std_dev, j);
        variance += su * su * gu * gu + sv * sv * gv * gv;
    }
    let u = <f64 as Float>::sqrt(variance) / curve.abs();
    if !u.is_finite() {
        return Err(Error::Overflow {
            function: "tone_frequency_u",
        });
    }
    Ok((T::from_f64(f), T::from_f64(u)))
}

/// Finds the frequencies of the strongest tones in a complex record, strongest first. Use it when a record has several tones.
///
/// The frequencies of the `count` strongest tones in `x`, strongest first, in `out`.
///
/// Each step finds the strongest tone as `tone_frequency` does, removes it from the samples by
/// its windowed projection, and searches again. The first tone has the bits of
/// [`tone_frequency`]. Tones closer than about 4 bins are not separated well. `work` holds the
/// windowed residual and needs at least `x.len()` places. After an error the first places of
/// `out` can hold the tones found so far.
///
/// # How it fits
/// It repeats the step of [`tone_frequency`](fn@crate::tone_frequency). For one tone, call [`tone_frequency`](fn@crate::tone_frequency) directly.
///
/// # Errors
/// The errors of [`tone_frequency`], and [`Error::Length`] naming `out` when it has fewer than
/// `count` places. [`Error::InvalidInput`] naming `count` when it is zero.
///
/// Frequency and its standard uncertainty are in cycles per sample.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{Complex, naff};
/// let x: Vec<Complex<f64>> = (0..256)
///     .map(|j| {
///         let p = std::f64::consts::TAU * 0.1 * j as f64;
///         let q = std::f64::consts::TAU * 0.15 * j as f64;
///         Complex::new(2.0 * p.cos() + q.cos(), 2.0 * p.sin() + q.sin())
///     })
///     .collect();
/// let mut work = vec![Complex::new(0.0, 0.0); 256];
/// let mut out = [0.0; 2];
/// naff(&x, 2, &mut out, &mut work)?;
/// assert!((out[0] - 0.1).abs() < 1e-3 && (out[1] - 0.15).abs() < 1e-3);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Laskar 1990 (algorithm; not read)
/// - Method: `docs/methods/tone.md#naff`
/// - Gap: Laskar 1990 was not read
pub fn naff<T: Float>(
    x: &[Complex<T>],
    count: usize,
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check(x, work)?;
    if count == 0 {
        return Err(invalid("count", "must be at least 1"));
    }
    if out.len() < count {
        return Err(Error::Length {
            name: "out",
            expected: count,
            found: out.len(),
        });
    }
    let n = x.len();
    let work = work.get_mut(..n).unwrap_or_default();
    load(x, work);
    for (i, slot) in out.iter_mut().take(count).enumerate() {
        let f = peak(work)?;
        *slot = T::from_f64(f);
        if i + 1 == count {
            break;
        }
        let s = sums(work, f);
        let area = real(n) * 0.5;
        let (ar, ai) = (s.x.0 / area, s.x.1 / area);
        for (j, v) in work.iter_mut().enumerate() {
            let (sin, cos) = trig(TAU * f * real(j));
            let h = hann(j, n);
            let (pr, pi) = (h * (ar * cos - ai * sin), h * (ar * sin + ai * cos));
            *v = Complex::new(
                T::from_f64(v.re.to_f64() - pr),
                T::from_f64(v.im.to_f64() - pi),
            );
        }
    }
    Ok(())
}

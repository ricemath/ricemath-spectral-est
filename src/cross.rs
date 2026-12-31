//! Periodogram, cross power spectral density, coherence and transfer function of two real signals.
//!
//! The segments, windows, detrending and scaling are those of [`welch`](fn@crate::welch).
//! The method is Welch averaging of the product of the Fourier transforms of two signals
//! (read: none, locator: missing). The equations come from the definitions below.
//!
//! For each segment, `X_k` and `Y_k` are the windowed transforms of `x` and `y` with the kernel
//! `exp(-2 pi i j k / n)`. The cross spectrum is `Pxy = mean(conj(X) * Y)` scaled as in `welch`:
//! **`x` is conjugated**. A signal `y` that is `x` delayed by `d` samples has the phase
//! `-2 pi k d / n` (negative for a delay), for the bins without wrap-around.

use crate::phase::{fill, table_len};
use crate::welch::{
    buffer, finite, invalid, normalization, overflow, real, samples, segment_mean, side, transform,
};
use crate::{Complex, Detrend, Error, Float, Scaling, WelchOptions, welch};

/// Sums over the segments for one bin.
struct Sums {
    xx: f64,
    yy: f64,
    re: f64,
    im: f64,
}

struct Setup<'a, T> {
    x: &'a [T],
    y: &'a [T],
    window: &'a [T],
    options: WelchOptions,
    table: &'a [T],
    denominator: f64,
    count: usize,
}

/// The number of `T` values of `scratch` that [`cross_spectrum`] and its relatives need for segments of length `n`.
///
/// `None` when the size does not fit in `usize`.
///
/// The result counts `T` entries, not bytes: `2*n` for `f64` and `6*n` for `f32`. Any `usize` `n` is accepted; arithmetic overflow returns `None`.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_spectral_est::cross::cross_spectrum_scratch_len::<f64>(8), Some(16));
/// assert_eq!(ricemath_spectral_est::cross::cross_spectrum_scratch_len::<f32>(8), Some(48));
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/cross.md#cross_spectrum_scratch_len`
#[must_use]
pub fn cross_spectrum_scratch_len<T: Float>(n: usize) -> Option<usize> {
    table_len::<T>(n)
}

fn setup<'a, T: Float>(
    x: &'a [T],
    y: &'a [T],
    rate: T,
    window: &'a [T],
    options: WelchOptions,
    scratch: &'a mut [T],
) -> Result<Setup<'a, T>, Error> {
    let denominator = normalization(rate, window, options)?;
    buffer("x", window.len(), x.len())?;
    if y.len() != x.len() {
        return Err(Error::Length {
            name: "y",
            expected: x.len(),
            found: y.len(),
        });
    }
    samples(x)?;
    if !y.iter().all(|v| v.is_finite()) {
        return Err(invalid("y", "each sample must be finite"));
    }
    let needed = table_len::<T>(window.len()).ok_or_else(overflow)?;
    buffer("scratch", needed, scratch.len())?;
    let found = scratch.len();
    let table = scratch.get_mut(..needed).ok_or(Error::Length {
        name: "scratch",
        expected: needed,
        found,
    })?;
    fill(table, window.len());
    let hop = window.len() - options.overlap;
    let count = (x.len() - window.len()) / hop + 1;
    if u32::try_from(count).is_err() {
        return Err(overflow());
    }
    Ok(Setup {
        x,
        y,
        window,
        options,
        table,
        denominator,
        count,
    })
}

impl<T: Float> Setup<'_, T> {
    fn bin(&self, k: usize) -> Sums {
        let n = self.window.len();
        let hop = n - self.options.overlap;
        let mut s = Sums {
            xx: 0.0,
            yy: 0.0,
            re: 0.0,
            im: 0.0,
        };
        // For a constant window, sum(w * (x - mean(x))) is exactly zero.
        // Do not divide floating-point cancellation noise to form a DC ratio.
        if k == 0
            && self.options.detrend == Detrend::Constant
            && self
                .window
                .first()
                .is_some_and(|first| self.window.iter().all(|w| w == first))
        {
            return s;
        }
        for i in 0..self.count {
            let a = self.x.get(i * hop..i * hop + n).unwrap_or(&[]);
            let b = self.y.get(i * hop..i * hop + n).unwrap_or(&[]);
            let (xr, xi) = transform(
                a,
                self.window,
                segment_mean(a, self.options.detrend),
                self.table,
                k,
            );
            let (yr, yi) = transform(
                b,
                self.window,
                segment_mean(b, self.options.detrend),
                self.table,
                k,
            );
            s.xx += xr * xr + xi * xi;
            s.yy += yr * yr + yi * yi;
            // `transform` has the kernel exp(+i...); the kernel exp(-i...) is its conjugate.
            // conj(X) * Y with X = xr - i xi and Y = yr - i yi.
            s.re += xr * yr + xi * yi;
            s.im += xi * yr - xr * yi;
        }
        s
    }

    /// The factor that turns a sum into a one-sided mean.
    fn factor(&self, k: usize) -> f64 {
        side(k, self.window.len()) / (real(self.count) * self.denominator)
    }
}

fn out_len<U>(name: &'static str, n: usize, out: &[U]) -> Result<usize, Error> {
    let bins = n / 2 + 1;
    buffer(name, bins, out.len())?;
    Ok(bins)
}

fn pair<T: Float>(re: f64, im: f64) -> Result<Complex<T>, Error> {
    Ok(Complex::new(finite(re)?, finite(im)?))
}

/// Gives the power spectrum of one real signal, from one segment. Use it for a short record where no averaging is wanted.
///
/// The segment is all of `x`: `x.len()` must equal `window.len()`. The result is
/// [`welch`](fn@crate::welch) with no overlap on one segment, with the same window,
/// detrending and scaling. Units: the square of the unit of `x` per hertz for
/// [`Scaling::Density`] (with `rate` in hertz), or the square of the unit of `x` for
/// [`Scaling::Spectrum`]. `power` needs `n/2 + 1` entries and `scratch` needs `n` entries plus
/// [`cross_spectrum_scratch_len`](fn@crate::cross::cross_spectrum_scratch_len).
///
/// # How it fits
/// For many segments, use [`welch`](fn@crate::welch). A [periodogram](https://en.wikipedia.org/wiki/Periodogram) has no averaging, so its error does not fall with more data.
///
/// # Errors
/// Names `x` when its length differs from `window.len()`, and every error of [`welch`](fn@crate::welch).
///
/// Density has sample unit squared per unit rate; spectrum has sample unit squared.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{cross::periodogram, Detrend, Scaling};
/// let mut power = [0.0; 3];
/// periodogram(&[1.0; 4], 2.0, &[1.0; 4], Scaling::Density, Detrend::None, &mut power, &mut [0.0; 12])?;
/// assert_eq!(power, [2.0, 0.0, 0.0]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/cross.md#periodogram`
pub fn periodogram<T: Float>(
    x: &[T],
    rate: T,
    window: &[T],
    scaling: Scaling,
    detrend: Detrend,
    power: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    if x.len() != window.len() {
        return Err(invalid("x", "length must equal the window length"));
    }
    let options = WelchOptions {
        overlap: 0,
        detrend,
        scaling,
    };
    welch(x, rate, window, options, power, scratch)
}

/// Estimates the cross power spectral density of two signals by Welch averaging. Use it to see which frequencies two signals share, and their phase.
///
/// `out[k] = mean over segments of conj(X_k) * Y_k`, scaled and made one-sided as in
/// [`welch`](fn@crate::welch). **`x` is conjugated.** The phase `atan2(im, re)` is the phase of
/// `y` minus the phase of `x`; a `y` that is `x` delayed by `d` samples has phase `-2 pi k d / n`.
/// With `y == x` the result is the `welch` power with zero imaginary part. Units: unit of `x` times
/// unit of `y` per hertz (density) or without "per hertz" (spectrum). `x` and `y` must have the
/// same length. Returns the number of segments. `out` needs `n/2 + 1` entries and `scratch` needs
/// [`cross_spectrum_scratch_len`](fn@crate::cross::cross_spectrum_scratch_len) entries.
///
/// # How it fits
/// [`coherence`](fn@crate::cross::coherence) and the transfer functions [`transfer_h1`](fn@crate::cross::transfer_h1) and [`transfer_h2`](fn@crate::cross::transfer_h2) use the same segments.
///
/// # Errors
/// The input errors of [`welch`](fn@crate::welch) apply to `x`, `rate`, `window` and `overlap`. A different length of `y`, or a non-finite `y`, names `y`. A short `out` or `scratch` names it. A result that does not fit gives [`Error::Overflow`].
///
/// Frequency bins are in the unit of rate. Density has unit x times unit y per unit rate; spectrum omits per unit rate.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{cross::cross_spectrum, Detrend, WelchOptions};
/// let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
/// let mut out = [ricemath_spectral_est::Complex::ZERO; 3];
/// let n = cross_spectrum(&[1.0; 4], &[2.0; 4], 2.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
/// assert_eq!(n, 1);
/// assert_eq!(out[0].re, 4.0);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Welch 1967 (see-also; not read)
/// - Method: `docs/methods/cross.md#cross_spectrum`
pub fn cross_spectrum<T: Float>(
    x: &[T],
    y: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    out: &mut [Complex<T>],
    scratch: &mut [T],
) -> Result<usize, Error> {
    let s = setup(x, y, rate, window, options, scratch)?;
    let bins = out_len("out", window.len(), out)?;
    for (k, slot) in out.iter_mut().take(bins).enumerate() {
        let sum = s.bin(k);
        let f = s.factor(k);
        *slot = pair(sum.re * f, sum.im * f)?;
    }
    Ok(s.count)
}

/// Estimates the magnitude-squared coherence of two signals. It is 0 to 1: 1 means a fixed linear link at that frequency.
///
/// `out[k] = |Pxy|^2 / (Pxx * Pyy)` from the Welch sums of [`cross_spectrum`](fn@crate::cross::cross_spectrum).
/// It has no unit. Two or more segments are needed: with one segment the value is always 1,
/// so one segment is an error. A bin where `Pxx` or `Pyy` is zero gives 0. `out` needs `n/2 + 1`
/// entries. Returns the number of segments.
///
/// # How it fits
/// The method is [coherence](https://en.wikipedia.org/wiki/Coherence_(signal_processing)). For the gain and phase of the link, use [`transfer_h1`](fn@crate::cross::transfer_h1).
///
/// # Errors
/// The errors of [`cross_spectrum`](fn@crate::cross::cross_spectrum), and `x` when fewer than two segments fit.
///
/// The output has no unit and is from 0 to 1.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{cross::coherence, Detrend, WelchOptions};
/// let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
/// let x = [1.0, 2.0, -1.0, 0.5, 0.25, -2.0, 1.5, 1.0];
/// let y: Vec<f64> = x.iter().map(|v| 3.0 * v).collect();
/// let mut out = [0.0; 3];
/// coherence(&x, &y, 1.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
/// assert!((out[1] - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/cross.md#coherence`
pub fn coherence<T: Float>(
    x: &[T],
    y: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    out: &mut [T],
    scratch: &mut [T],
) -> Result<usize, Error> {
    let s = setup(x, y, rate, window, options, scratch)?;
    if s.count < 2 {
        return Err(invalid(
            "x",
            "coherence needs two or more segments; one segment always gives 1",
        ));
    }
    let bins = out_len("out", window.len(), out)?;
    for (k, slot) in out.iter_mut().take(bins).enumerate() {
        let sum = s.bin(k);
        let value = if sum.xx > 0.0 && sum.yy > 0.0 {
            ((sum.re * sum.re + sum.im * sum.im) / (sum.xx * sum.yy)).min(1.0)
        } else {
            0.0
        };
        *slot = finite(value)?;
    }
    Ok(s.count)
}

/// Estimates the transfer function `H1 = Pxy / Pxx` of a system with input `x` and output `y`. Use it when the noise is in the output.
///
/// `x` is conjugated in `Pxy` (see [`cross_spectrum`](fn@crate::cross::cross_spectrum)), so the phase of
/// `H1` is the phase of the output minus that of the input; a pure delay of `d` samples gives
/// `-2 pi k d / n`. The result has the unit of `y` over the unit of `x`. A bin where `Pxx` is
/// zero gives 0. `out` needs `n/2 + 1` entries. Returns the number of segments.
///
/// # How it fits
/// [`transfer_h2`](fn@crate::cross::transfer_h2) is the other usual estimate (noise in the input). They agree when the coherence is 1.
///
/// # Errors
/// The errors of [`cross_spectrum`](fn@crate::cross::cross_spectrum).
///
/// The output unit is the unit of y divided by the unit of x.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{cross::transfer_h1, Complex, Detrend, WelchOptions};
/// let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
/// let x = [1.0, 2.0, -1.0, 0.5];
/// let y: Vec<f64> = x.iter().map(|v| 2.0 * v).collect();
/// let mut out = [Complex::ZERO; 3];
/// transfer_h1(&x, &y, 1.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
/// assert!((out[1].re - 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/cross.md#transfer_h1`
pub fn transfer_h1<T: Float>(
    x: &[T],
    y: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    out: &mut [Complex<T>],
    scratch: &mut [T],
) -> Result<usize, Error> {
    let s = setup(x, y, rate, window, options, scratch)?;
    let bins = out_len("out", window.len(), out)?;
    for (k, slot) in out.iter_mut().take(bins).enumerate() {
        let sum = s.bin(k);
        // Pxy / Pxx; the common scale factor cancels.
        *slot = if sum.xx > 0.0 {
            pair(sum.re / sum.xx, sum.im / sum.xx)?
        } else {
            Complex::ZERO
        };
    }
    Ok(s.count)
}

/// Estimates the transfer function `H2 = Pyy / Pyx` of a system with input `x` and output `y`. Use it when the noise is in the input.
///
/// `Pyx = conj(Pxy)`, so `H2 = Pyy / conj(Pxy)`. The phase has the same sign as in
/// [`transfer_h1`](fn@crate::cross::transfer_h1): output minus input, `-2 pi k d / n` for a delay of `d`
/// samples. The unit is the unit of `y` over the unit of `x`. A bin where `Pxy` is zero gives 0.
/// `out` needs `n/2 + 1` entries. Returns the number of segments.
///
/// # How it fits
/// See [`transfer_h1`](fn@crate::cross::transfer_h1) for the other estimate.
///
/// # Errors
/// The errors of [`cross_spectrum`](fn@crate::cross::cross_spectrum).
///
/// The output unit is the unit of y divided by the unit of x.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{cross::transfer_h2, Complex, Detrend, WelchOptions};
/// let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
/// let x = [1.0, 2.0, -1.0, 0.5];
/// let y: Vec<f64> = x.iter().map(|v| 2.0 * v).collect();
/// let mut out = [Complex::ZERO; 3];
/// transfer_h2(&x, &y, 1.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
/// assert!((out[1].re - 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/cross.md#transfer_h2`
pub fn transfer_h2<T: Float>(
    x: &[T],
    y: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    out: &mut [Complex<T>],
    scratch: &mut [T],
) -> Result<usize, Error> {
    let s = setup(x, y, rate, window, options, scratch)?;
    let bins = out_len("out", window.len(), out)?;
    for (k, slot) in out.iter_mut().take(bins).enumerate() {
        let sum = s.bin(k);
        let m = sum.re * sum.re + sum.im * sum.im;
        // Pyy / conj(Pxy) = Pyy * Pxy / |Pxy|^2
        *slot = if m > 0.0 {
            pair(sum.yy * sum.re / m, sum.yy * sum.im / m)?
        } else {
            Complex::ZERO
        };
    }
    Ok(s.count)
}

#[rustfmt::skip]
#[path = "generated/cross.rs"]
mod forms;
pub use forms::*;

//! One-sided mean periodograms and their uncertainty.

use crate::phase::{advance, fill, lookup, reduce, table_len};
use crate::{Error, Float};

/// The normalization of each periodogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scaling {
    /// Power per unit frequency: divide by rate times the window energy.
    #[default]
    Density,
    /// Power per bin: divide by the square of the window sum.
    Spectrum,
}

/// The operation on each segment before the window is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Detrend {
    /// Keep the samples.
    None,
    /// Subtract the unweighted segment mean.
    #[default]
    Constant,
}

/// Welch segment settings. The window length is the segment length.
///
/// The default is no overlap, constant detrending, and density scaling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WelchOptions {
    /// Samples shared by adjacent segments. Must be less than the window length.
    pub overlap: usize,
    /// The operation before the window is applied.
    pub detrend: Detrend,
    /// The output normalization.
    pub scaling: Scaling,
}

/// Caller-owned uncertainty outputs. Each slice needs `window.len()/2 + 1` entries.
#[derive(Debug)]
pub struct WelchUncertainty<'a, T> {
    /// Standard uncertainty from the first derivative of power.
    pub std_dev: &'a mut [T],
    /// Expected power of the independent input noise. This is not subtracted.
    pub bias: &'a mut [T],
    /// Equivalent degrees of freedom for independent white Gaussian input samples.
    /// A bin whose detrended filter is zero has zero degrees of freedom.
    pub degrees_of_freedom: &'a mut [T],
}

pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

pub(crate) fn length(name: &'static str, expected: usize, found: usize) -> Error {
    Error::Length {
        name,
        expected,
        found,
    }
}

pub(crate) fn overflow() -> Error {
    Error::Overflow { function: "welch" }
}

pub(crate) fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

pub(crate) fn finite<T: Float>(value: f64) -> Result<T, Error> {
    let result = T::from_f64(value);
    if value.is_finite() && result.is_finite() {
        Ok(result)
    } else {
        Err(overflow())
    }
}

pub(crate) fn buffer(name: &'static str, needed: usize, found: usize) -> Result<(), Error> {
    if found < needed {
        Err(length(name, needed, found))
    } else {
        Ok(())
    }
}

pub(crate) fn samples<T: Float>(x: &[T]) -> Result<(), Error> {
    if x.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("x", "each sample must be finite"))
    }
}

pub(crate) fn normalization<T: Float>(
    rate: T,
    window: &[T],
    options: WelchOptions,
) -> Result<f64, Error> {
    if !rate.is_finite() || rate <= T::ZERO {
        return Err(invalid("rate", "must be finite and positive"));
    }
    if window.is_empty() || u32::try_from(window.len()).is_err() {
        return Err(invalid("window", "length must be in 1..=u32::MAX"));
    }
    if options.overlap >= window.len() {
        return Err(invalid("overlap", "must be less than the window length"));
    }
    let mut sum = 0.0;
    let mut energy = 0.0;
    for w in window {
        if !w.is_finite() {
            return Err(invalid("window", "each value must be finite"));
        }
        sum += w.to_f64();
        energy += w.to_f64() * w.to_f64();
    }
    let denominator = match options.scaling {
        Scaling::Density => rate.to_f64() * energy,
        Scaling::Spectrum => sum * sum,
    };
    if denominator <= 0.0 || !denominator.is_finite() {
        return Err(invalid(
            "window",
            "normalization must be finite and positive",
        ));
    }
    Ok(denominator)
}

pub(crate) fn side(k: usize, n: usize) -> f64 {
    if k == 0 || (n % 2 == 0 && k == n / 2) {
        1.0
    } else {
        2.0
    }
}

/// The mean of a segment, or 0 when the detrend is off.
pub(crate) fn segment_mean<T: Float>(x: &[T], detrend: Detrend) -> f64 {
    if detrend == Detrend::Constant {
        x.iter()
            .fold(0.0, |sum, v| sum + v.to_f64() / real(x.len()))
    } else {
        0.0
    }
}

pub(crate) fn transform<T: Float>(
    x: &[T],
    window: &[T],
    mean: f64,
    table: &[T],
    k: usize,
) -> (f64, f64) {
    let mut re = 0.0;
    let mut im = 0.0;
    let step = reduce(k, 1, window.len());
    let mut r = 0;
    for (v, w) in x.iter().zip(window) {
        let (sin, cos) = lookup(table, r);
        r = advance(r, step, window.len());
        let weighted = (v.to_f64() - mean) * w.to_f64();
        re += weighted * cos;
        im += weighted * sin;
    }
    (re, im)
}

/// A Welch mean accumulated from blocks. All storage belongs to the caller.
///
/// Only complete segments contribute. Incomplete final samples are ignored.
/// Blocks may end at any sample. Their boundaries do not change the result bits.
#[derive(Debug)]
pub struct Welch<'a, T> {
    window: &'a [T],
    options: WelchOptions,
    power: &'a mut [T],
    frame: &'a mut [T],
    table: &'a mut [T],
    filled: usize,
    segments: u32,
    denominator: f64,
}

impl<'a, T: Float> Welch<'a, T> {
    /// Starts a Welch average that takes its samples in blocks. Use it when the whole record does not fit in memory, or when data arrive over time.
    ///
    /// Starts a mean with zero complete segments. Clears the used part of `power`.
    /// `power` needs `window.len()/2 + 1` entries and `scratch` needs `window.len()` entries and the table of sine and cosine values: `2 * window.len()` more for `f64`, `6 * window.len()` more for `f32`.
    /// Supply a periodic window for the usual Welch convention.
    ///
    /// # How it fits
    /// Add samples with [`Welch::push`](crate::Welch::push) and end with [`Welch::finish`](crate::Welch::finish). [`welch`](fn@crate::welch) does the same for one slice.
    ///
    /// # Errors
    /// Names `rate`, `window`, or `overlap` for invalid settings. Names `power` or
    /// `scratch` for a short buffer. Input errors leave both buffers unchanged.
    ///
    /// Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.
    ///
    /// For f32, input rounding is retained and outputs are rounded to f32.
    /// The f64 form retains f64 precision. Buffer sizes follow the rules above.
    ///
    /// # Examples
    /// ```
    /// use ricemath_spectral_est::{Welch, WelchOptions};
    /// let mut power = [0.0; 3];
    /// let mut scratch = [0.0; 12];
    /// let mut state = Welch::new(1.0, &[1.0; 4], WelchOptions::default(), &mut power, &mut scratch)?;
    /// state.push(&[1.0, 2.0])?;
    /// state.push(&[3.0, 4.0])?;
    /// assert_eq!(state.finish()?, 1);
    /// # Ok::<(), ricemath_spectral_est::Error>(())
    /// ```
    ///
    /// # References
    /// - Welch 1967 (algorithm; not read)
    /// - Method: `docs/methods/welch.md#welchnew`
    /// - Gap: Welch 1967 was not read
    pub fn new(
        rate: T,
        window: &'a [T],
        options: WelchOptions,
        power: &'a mut [T],
        scratch: &'a mut [T],
    ) -> Result<Self, Error> {
        let denominator = normalization(rate, window, options)?;
        let bins = window.len() / 2 + 1;
        buffer("power", bins, power.len())?;
        let needed = table_len::<T>(window.len())
            .and_then(|v| v.checked_add(window.len()))
            .ok_or_else(overflow)?;
        buffer("scratch", needed, scratch.len())?;
        let found = power.len();
        let power = power.get_mut(..bins).ok_or(length("power", bins, found))?;
        let found = scratch.len();
        let (frame, table) = scratch
            .get_mut(..needed)
            .ok_or(length("scratch", needed, found))?
            .split_at_mut(window.len());
        fill(table, window.len());
        power.fill(T::ZERO);
        Ok(Self {
            window,
            options,
            power,
            frame,
            table,
            filled: 0,
            segments: 0,
            denominator,
        })
    }

    /// Adds a block of samples, in time order, to a running Welch average.
    ///
    /// Adds samples, in time order. An empty block has no effect.
    ///
    /// # How it fits
    /// Start with [`Welch::new`](crate::Welch::new) and end with [`Welch::finish`](crate::Welch::finish).
    ///
    /// # Errors
    /// Non-finite samples name `x` and leave the state unchanged. More than
    /// `u32::MAX` complete segments, or a power sum that does not fit, gives
    /// [`Error::Overflow`]. Discard the state after an overflow.
    ///
    /// Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.
    ///
    /// For f32, input rounding is retained and outputs are rounded to f32.
    /// The f64 form retains f64 precision. Buffer sizes follow the rules above.
    ///
    /// # Examples
    /// ```
    /// use ricemath_spectral_est::{Welch, WelchOptions};
    /// let mut power = [0.0; 2];
    /// let mut scratch = [0.0; 6];
    /// let mut state = Welch::new(1.0, &[1.0; 2], WelchOptions::default(), &mut power, &mut scratch)?;
    /// state.push(&[2.0])?;
    /// state.push(&[2.0])?;
    /// state.finish()?;
    /// assert_eq!(power, [0.0; 2]);
    /// # Ok::<(), ricemath_spectral_est::Error>(())
    /// ```
    ///
    /// # References
    /// - Welch 1967 (algorithm; not read)
    /// - Method: `docs/methods/welch.md#welchpush`
    /// - Gap: Welch 1967 was not read
    pub fn push(&mut self, x: &[T]) -> Result<(), Error> {
        samples(x)?;
        for value in x {
            let found = self.frame.len();
            let slot = self.frame.get_mut(self.filled).ok_or(length(
                "scratch",
                self.filled.saturating_add(1),
                found,
            ))?;
            *slot = *value;
            self.filled += 1;
            if self.filled == self.window.len() {
                self.add_segment()?;
                let hop = self.window.len() - self.options.overlap;
                self.frame.copy_within(hop.., 0);
                self.filled = self.options.overlap;
            }
        }
        Ok(())
    }

    fn add_segment(&mut self) -> Result<(), Error> {
        self.segments = self.segments.checked_add(1).ok_or_else(overflow)?;
        let mean = segment_mean(self.frame, self.options.detrend);
        for (k, sum) in self.power.iter_mut().enumerate() {
            let (re, im) = transform(self.frame, self.window, mean, self.table, k);
            *sum = finite(sum.to_f64() + re * re + im * im)?;
        }
        Ok(())
    }

    /// Ends a running Welch average and writes the mean power.
    ///
    /// Writes the mean into the original `power` buffer and returns the segment count.
    /// Unused buffer entries are unchanged.
    ///
    /// # How it fits
    /// Start with [`Welch::new`](crate::Welch::new) and add samples with [`Welch::push`](crate::Welch::push). [`welch`](fn@crate::welch) does all three steps for one slice.
    ///
    /// # Errors
    /// Names `x` if no complete segment was supplied. A result that does not fit
    /// gives [`Error::Overflow`]. On overflow, some outputs may be written.
    ///
    /// Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.
    ///
    /// For f32, input rounding is retained and outputs are rounded to f32.
    /// The f64 form retains f64 precision. Buffer sizes follow the rules above.
    ///
    /// # Examples
    /// ```
    /// use ricemath_spectral_est::{Welch, WelchOptions};
    /// let mut power = [0.0; 2];
    /// let mut scratch = [0.0; 6];
    /// let mut state = Welch::new(1.0, &[1.0; 2], WelchOptions::default(), &mut power, &mut scratch)?;
    /// state.push(&[0.0, 1.0, 0.0, 1.0])?;
    /// assert_eq!(state.finish()?, 2);
    /// assert!((power[1] - 0.5_f64).abs() < 1e-15);
    /// # Ok::<(), ricemath_spectral_est::Error>(())
    /// ```
    ///
    /// # References
    /// - Welch 1967 (algorithm; not read)
    /// - Method: `docs/methods/welch.md#welchfinish`
    /// - Gap: Welch 1967 was not read
    pub fn finish(self) -> Result<usize, Error> {
        if self.segments == 0 {
            return Err(invalid("x", "needs one complete segment"));
        }
        for (k, value) in self.power.iter_mut().enumerate() {
            *value = finite(
                value.to_f64() / f64::from(self.segments) * side(k, self.window.len())
                    / self.denominator,
            )?;
        }
        usize::try_from(self.segments).map_err(|_| overflow())
    }
}

/// Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.
///
/// Computes the mean of complete, one-sided real periodograms.
///
/// The segment length is `window.len()`, with hop `window.len() - options.overlap`.
/// Supply a periodic window. There is no padding. Trailing incomplete samples are
/// ignored. One full-length segment is a periodogram. Frequencies are `k*rate/n`.
/// Interior bins are doubled; DC and the even-length Nyquist bin are not.
/// `power` needs `n/2 + 1` entries; `scratch` needs `n` entries and the table of sine and cosine values: `2 * n` more for `f64`, `6 * n` more for `f32`. Extra entries are unchanged.
///
/// # How it fits
/// Make the window with [`cosine_window`](fn@crate::cosine_window) or [`kaiser`](fn@crate::kaiser). For data in blocks, use [`Welch`](crate::Welch). For the error of each bin, use [`welch_u`](fn@crate::welch_u). For a short record, try [`multitaper`](fn@crate::multitaper). The method is [Welch's method](https://en.wikipedia.org/wiki/Welch%27s_method).
///
/// # Errors
/// Names `x` for non-finite samples or fewer than `n` samples. Names `rate` unless
/// finite and positive, `window` unless its length is in `1..=u32::MAX` with finite
/// entries and positive finite normalization, and `overlap` unless less than `n`.
/// A short buffer names `power` or `scratch`. Input errors leave outputs unchanged.
/// An unrepresentable power sum or result gives [`Error::Overflow`] and may leave
/// partial output. At most `u32::MAX` segments are supported.
///
/// Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{welch, WelchOptions, Detrend};
/// let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
/// let mut power = [0.0; 3];
/// welch(&[1.0; 4], 2.0, &[1.0; 4], options, &mut power, &mut [0.0; 12])?;
/// assert_eq!(power, [2.0, 0.0, 0.0]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Welch 1967 (algorithm; not read)
/// - Harris 1978 (see-also; not read)
/// - Method: `docs/methods/welch.md#welch`
/// - Gap: Welch 1967 and Harris 1978 were not read
pub fn welch<T: Float>(
    x: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    power: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    normalization(rate, window, options)?;
    buffer("x", window.len(), x.len())?;
    samples(x)?;
    let mut state = Welch::new(rate, window, options, power, scratch)?;
    state.push(x)?;
    state.finish()?;
    Ok(())
}

fn kernels<T: Float>(
    window: &[T],
    detrend: Detrend,
    k: usize,
    table: &[T],
    a: &mut [T],
    b: &mut [T],
) -> Result<(), Error> {
    let mut sum_a = 0.0;
    let mut sum_b = 0.0;
    let step = reduce(k, 1, window.len());
    let mut r = 0;
    for (w, (a, b)) in window.iter().zip(a.iter_mut().zip(b.iter_mut())) {
        let (sin, cos) = lookup(table, r);
        r = advance(r, step, window.len());
        *a = finite(w.to_f64() * cos)?;
        *b = finite(w.to_f64() * sin)?;
        sum_a += a.to_f64();
        sum_b += b.to_f64();
    }
    if detrend == Detrend::Constant {
        for (a, b) in a.iter_mut().zip(b) {
            *a = finite(a.to_f64() - sum_a / real(window.len()))?;
            *b = finite(b.to_f64() - sum_b / real(window.len()))?;
        }
    }
    Ok(())
}

// tr(A)^2/tr(A^2), with all real/imaginary cross terms. This includes
// the noncircular bins of finite windows and the effects of detrending.
fn degrees<T: Float>(a: &[T], b: &[T], hop: usize, count: usize) -> f64 {
    let trace = a.iter().zip(b).fold(0.0, |sum, (a, b)| {
        sum + a.to_f64() * a.to_f64() + b.to_f64() * b.to_f64()
    });
    if trace == 0.0 {
        return 0.0;
    }
    let mut square_trace = 0.0;
    let last = (count - 1).min((a.len() - 1) / hop);
    for lag in 0..=last {
        let offset = lag * hop;
        let mut aa = 0.0;
        let mut ab = 0.0;
        let mut ba = 0.0;
        let mut bb = 0.0;
        for ((a1, b1), (a2, b2)) in a.iter().zip(b).skip(offset).zip(a.iter().zip(b)) {
            aa += a1.to_f64() * a2.to_f64();
            ab += a1.to_f64() * b2.to_f64();
            ba += b1.to_f64() * a2.to_f64();
            bb += b1.to_f64() * b2.to_f64();
        }
        let pairs = real(count - lag) * if lag == 0 { 1.0 } else { 2.0 };
        square_trace += pairs * (aa * aa + ab * ab + ba * ba + bb * bb);
    }
    real(count) * real(count) * trace * trace / square_trace
}

fn sigma<T: Float>(std_dev: &[T], i: usize) -> f64 {
    std_dev
        .get(i)
        .or_else(|| std_dev.first())
        .map_or(0.0, |s| s.to_f64())
}

struct NoiseBin<'a, T> {
    x: &'a [T],
    std_dev: &'a [T],
    window: &'a [T],
    options: WelchOptions,
    a: &'a [T],
    b: &'a [T],
    table: &'a [T],
}

impl<T: Float> NoiseBin<'_, T> {
    fn moments(&self, k: usize, gradient: &mut [T]) -> Result<(f64, f64), Error> {
        gradient.fill(T::ZERO);
        let hop = self.window.len() - self.options.overlap;
        let mut bias = 0.0;
        for (segment, frame) in self.x.windows(self.window.len()).step_by(hop).enumerate() {
            let start = segment * hop;
            let mean = segment_mean(frame, self.options.detrend);
            let (re, im) = transform(frame, self.window, mean, self.table, k);
            let found = gradient.len();
            let shared = gradient
                .get_mut(start..start + self.window.len())
                .ok_or(length("scratch", self.x.len(), found))?;
            for (j, ((a, b), derivative)) in self.a.iter().zip(self.b).zip(shared).enumerate() {
                let a = a.to_f64();
                let b = b.to_f64();
                *derivative = finite(derivative.to_f64() + 2.0 * (re * a + im * b))?;
                let std_dev = sigma(self.std_dev, start + j);
                bias += std_dev * std_dev * (a * a + b * b);
            }
        }
        let variance = gradient.iter().enumerate().fold(0.0, |sum, (i, d)| {
            let v = d.to_f64() * sigma(self.std_dev, i);
            sum + v * v
        });
        Ok((libm::sqrt(variance), bias))
    }
}

fn validate_noise<T: Float>(
    x: &[T],
    std_dev: &[T],
    bins: usize,
    output: &WelchUncertainty<'_, T>,
) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != x.len() {
        return Err(length("std_dev", x.len(), std_dev.len()));
    }
    if !std_dev.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
        return Err(invalid(
            "std_dev",
            "each value must be finite and nonnegative",
        ));
    }
    buffer("uncertainty.std_dev", bins, output.std_dev.len())?;
    buffer("uncertainty.bias", bins, output.bias.len())?;
    buffer(
        "uncertainty.degrees_of_freedom",
        bins,
        output.degrees_of_freedom.len(),
    )
}

/// Gives the Welch power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.
///
/// Welch power, its first-derivative standard uncertainty, noise bias, and degrees of freedom.
///
/// `std_dev` contains one standard uncertainty per sample, or one for all samples.
/// Sample errors are independent. Power is quadratic, so the standard uncertainty
/// is a first-order approximation. Derivatives of shared samples are added across
/// segments before their squares are summed. The bias is the exact expected power
/// of the noise alone, including constant detrending. It is returned, not subtracted.
/// Degrees of freedom are `tr(A)^2 / tr(A*A)` for the quadratic power matrix `A`.
/// They describe independent white Gaussian input samples, including overlap and
/// finite-window real/imaginary correlations. A zero filter returns zero degrees.
/// They do not estimate the spectrum's uncertainty for arbitrary colored input.
///
/// Power has the same bits as [`welch`]. Zero `std_dev` gives zero uncertainty and
/// bias. Each output needs `n/2 + 1` entries. `scratch` needs `x.len() + 2*n` entries and the table of sine and cosine values: `2 * n` more for `f64`, `6 * n` more for `f32`.
/// Extra output and scratch entries are unchanged. Frequencies and segments follow
/// [`welch`]. The direct Fourier method uses no allocation.
///
/// # How it fits
/// It is the error-carrying form of [`welch`](fn@crate::welch). For the same idea with tapers, see [`multitaper_u`](fn@crate::multitaper_u). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The input errors of [`welch`] apply. Invalid `std_dev` length, negative values,
/// or non-finite values name `std_dev`. Short uncertainty buffers name their field.
/// A short workspace names `scratch`. Input errors leave outputs unchanged.
/// Size arithmetic or a non-finite result gives [`Error::Overflow`]; outputs may
/// then be partial. At most `u32::MAX` complete segments are supported.
///
/// Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{welch_u, WelchOptions, WelchUncertainty, Detrend};
/// let mut power = [0.0; 2];
/// let mut uncertainty = [0.0; 2];
/// let mut bias = [0.0; 2];
/// let mut degrees = [0.0; 2];
/// welch_u(&[1.0; 2], &[0.1], 1.0, &[1.0; 2],
///     WelchOptions { detrend: Detrend::None, ..WelchOptions::default() }, &mut power,
///     WelchUncertainty { std_dev: &mut uncertainty, bias: &mut bias, degrees_of_freedom: &mut degrees },
///     &mut [0.0; 16])?;
/// assert!((bias[0] - 0.01_f64).abs() < 1e-15);
/// assert_eq!(degrees, [1.0; 2]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `welch`; see its references.
/// - Gap: same as `welch`, which has a gap
pub fn welch_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    rate: T,
    window: &[T],
    options: WelchOptions,
    power: &mut [T],
    uncertainty: WelchUncertainty<'_, T>,
    scratch: &mut [T],
) -> Result<(), Error> {
    let denominator = normalization(rate, window, options)?;
    buffer("x", window.len(), x.len())?;
    samples(x)?;
    let n = window.len();
    let bins = n / 2 + 1;
    let count = 1 + (x.len() - n) / (n - options.overlap);
    u32::try_from(count).map_err(|_| overflow())?;
    buffer("power", bins, power.len())?;
    validate_noise(x, std_dev, bins, &uncertainty)?;
    let needed = n
        .checked_mul(2)
        .and_then(|v| v.checked_add(x.len()))
        .and_then(|v| v.checked_add(table_len::<T>(n)?))
        .ok_or_else(overflow)?;
    buffer("scratch", needed, scratch.len())?;
    welch(x, rate, window, options, power, scratch)?;
    let found = scratch.len();
    let used = scratch
        .get_mut(..needed)
        .ok_or(length("scratch", needed, found))?;
    let (gradient, kernels_work) = used.split_at_mut(x.len());
    let (a, rest) = kernels_work.split_at_mut(n);
    let (b, table) = rest.split_at_mut(n);
    fill(table, n);
    for (k, ((u, bias), degrees_out)) in uncertainty
        .std_dev
        .iter_mut()
        .zip(uncertainty.bias)
        .zip(uncertainty.degrees_of_freedom)
        .take(bins)
        .enumerate()
    {
        kernels(window, options.detrend, k, table, a, b)?;
        let noise = NoiseBin {
            x,
            std_dev,
            window,
            options,
            a,
            b,
            table,
        };
        let (std, expected) = noise.moments(k, gradient)?;
        let scale = side(k, n) / denominator / real(count);
        *u = finite(std * scale)?;
        *bias = finite(expected * scale)?;
        *degrees_out = finite(degrees(a, b, n - options.overlap, count))?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/welch.rs"]
mod forms;
pub use forms::*;

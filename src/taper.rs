//! Kaiser and Slepian tapers, and window figures.

use crate::{Error, Float};

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn length(name: &'static str, expected: usize, found: usize) -> Error {
    Error::Length {
        name,
        expected,
        found,
    }
}

// Error-free sum of two numbers: the result is (sum, rounding error).
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let v = s - a;
    (s, (a - (s - v)) + (b - v))
}

// Product of two double-double numbers, as (high, low).
fn dd_mul(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let p = a.0 * b.0;
    let e = libm::fma(a.0, b.0, -p) + (a.0 * b.1 + a.1 * b.0);
    two_sum(p, e)
}

// Double-double number divided by a float.
fn dd_div(a: (f64, f64), d: f64) -> (f64, f64) {
    let q1 = a.0 / d;
    let r = libm::fma(-q1, d, a.0) + a.1;
    two_sum(q1, r / d)
}

// I0(x) for x up to 600 by its positive series. It has no cancellation.
// Terms and sum are in double-double, so the rounding error does not grow with the term count.
fn i0_series(x: (f64, f64)) -> f64 {
    let square = dd_mul(x, x);
    let quarter = (square.0 * 0.25, square.1 * 0.25);
    let mut term = (1.0, 0.0);
    let mut sum = (1.0, 0.0);
    for k in 1..1024_u32 {
        let kk = f64::from(k) * f64::from(k);
        term = dd_div(dd_mul(term, quarter), kk);
        let (hi, err) = two_sum(sum.0, term.0);
        sum = two_sum(hi, err + sum.1 + term.1);
        if term.0 <= f64::EPSILON * sum.0 * 1e-4 {
            break;
        }
    }
    sum.0 + sum.1
}

// Log of exp(-x) I0(x) for x above 600.
fn log_scaled_i0(x: f64) -> f64 {
    if x <= 600.0 {
        libm::log(i0_series((x, 0.0))) - x
    } else {
        // The large-argument expansion avoids overflow in the series.
        let mut term = 1.0;
        let mut sum = 1.0;
        for k in 1..17_u32 {
            let odd = f64::from(2 * k - 1);
            term *= (odd / x) * (odd / (8.0 * f64::from(k)));
            sum += term;
        }
        -0.5 * (libm::log(core::f64::consts::TAU) + libm::log(x)) + libm::log(sum)
    }
}

/// Fills a buffer with a Kaiser window, a window that you tune with one number. A larger `beta` gives lower side lobes and a wider main peak.
///
/// Writes the symmetric Kaiser window `I0(beta sqrt(1-r*r))/I0(beta)`.
/// Here `r = 2*i/(n-1)-1`. A one-point window is 1.
///
/// # How it fits
/// It gives the `window` argument of [`welch`](fn@crate::welch) and [`stft`](fn@crate::stft), like [`cosine_window`](fn@crate::cosine_window). Measure it with [`noise_bandwidth`](fn@crate::noise_bandwidth) and [`coherent_gain`](fn@crate::coherent_gain). The shape is the [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window).
///
/// # Errors
/// Returns an error naming `beta` unless it is finite and nonnegative.
/// Returns an error naming `out` unless its length is in `1..=u32::MAX`.
/// On an input error, `out` is unchanged.
///
/// Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::kaiser;
/// let mut w = [0.0; 3];
/// kaiser(0.0, &mut w)?;
/// assert_eq!(w, [1.0; 3]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Harris 1978 (formula; not read)
/// - Method: `docs/methods/taper.md#kaiser`
/// - Gap: Harris 1978 was not read; no source for the Bessel function series was read
pub fn kaiser<T: Float>(beta: T, out: &mut [T]) -> Result<(), Error> {
    let beta = beta.to_f64();
    if !beta.is_finite() || beta < 0.0 {
        return Err(invalid("beta", "must be finite and nonnegative"));
    }
    let n = out.len();
    if n == 0 || u32::try_from(n).is_err() {
        return Err(length("out", 1, n));
    }
    let direct = beta <= 600.0;
    let denominator = if direct {
        i0_series((beta, 0.0))
    } else {
        log_scaled_i0(beta)
    };
    for (i, value) in out.iter_mut().enumerate() {
        // 1 - r*r = 4 i (n-1-i) / (n-1)^2 with integers, so r has no rounding error.
        let span = real((n - 1).max(1));
        let product = real(i) * real(n - 1 - i);
        let sqrt_hi = libm::sqrt(product);
        let sqrt_lo = if sqrt_hi > 0.0 {
            libm::fma(-sqrt_hi, sqrt_hi, product) / (2.0 * sqrt_hi)
        } else {
            0.0
        };
        let root_dd = dd_div((2.0 * sqrt_hi, 2.0 * sqrt_lo), span);
        let root = root_dd.0;
        // Below 600 the ratio of two series keeps a relative error of a few eps.
        let ratio = if direct {
            i0_series(dd_mul((beta, 0.0), root_dd)) / denominator
        } else {
            libm::exp(beta * (root - 1.0) + log_scaled_i0(beta * root) - denominator)
        };
        *value = T::from_f64(if n == 1 { 1.0 } else { ratio.min(1.0) });
    }
    Ok(())
}

// Scale each sample before summation to avoid overflow in the window figures.
fn window_sums<T: Float>(window: &[T]) -> Result<(f64, f64, f64), Error> {
    if window.is_empty() || u32::try_from(window.len()).is_err() {
        return Err(length("window", 1, window.len()));
    }
    let mut scale: f64 = 0.0;
    for x in window {
        if !x.is_finite() {
            return Err(invalid("window", "each value must be finite"));
        }
        scale = scale.max(x.to_f64().abs());
    }
    let mut sum = 0.0;
    let mut squares = 0.0;
    if scale != 0.0 {
        for x in window {
            let y = x.to_f64() / scale;
            sum += y;
            squares += y * y;
        }
    }
    Ok((scale, sum, squares))
}

/// Gives the mean value of a window. It tells you how much the window lowers the height of a steady wave.
///
/// Returns the mean of the window samples, `sum(window)/n`.
///
/// # How it fits
/// Use it with [`noise_bandwidth`](fn@crate::noise_bandwidth) when you read a peak from [`welch`](fn@crate::welch) or [`multitaper`](fn@crate::multitaper). Make the window with [`cosine_window`](fn@crate::cosine_window) or [`kaiser`](fn@crate::kaiser). See also the [window function](https://en.wikipedia.org/wiki/Window_function) article.
///
/// # Errors
/// Returns an error naming `window` if it is empty, longer than `u32::MAX`,
/// or has a nonfinite sample.
///
/// Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::coherent_gain;
/// assert_eq!(coherent_gain(&[0.0, 1.0, 1.0, 0.0])?, 0.5);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/taper.md#coherent_gain`
pub fn coherent_gain<T: Float>(window: &[T]) -> Result<T, Error> {
    let (scale, sum, _) = window_sums(window)?;
    Ok(T::from_f64(scale * (sum / real(window.len()))))
}

/// Gives the width of a window for noise, in bins. Use it to compare windows, or to turn a power in one bin into a power density.
///
/// Returns the equivalent noise bandwidth in bins, `n*sum(w*w)/sum(w)^2`.
///
/// # How it fits
/// Use it with [`coherent_gain`](fn@crate::coherent_gain). Make the window with [`cosine_window`](fn@crate::cosine_window) or [`kaiser`](fn@crate::kaiser). The measure is the [equivalent noise bandwidth](https://en.wikipedia.org/wiki/Equivalent_noise_bandwidth).
///
/// # Errors
/// Returns an error naming `window` if it is empty, longer than `u32::MAX`,
/// has a nonfinite sample, or has a zero sum. Returns [`Error::Overflow`]
/// if the result does not fit in `T`.
///
/// Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::noise_bandwidth;
/// assert_eq!(noise_bandwidth(&[1.0; 4])?, 1.0);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/taper.md#noise_bandwidth`
pub fn noise_bandwidth<T: Float>(window: &[T]) -> Result<T, Error> {
    let (_, sum, squares) = window_sums(window)?;
    if sum == 0.0 {
        return Err(invalid("window", "sum must be nonzero"));
    }
    let result = T::from_f64((squares / sum) * (real(window.len()) / sum));
    if !result.is_finite() {
        return Err(Error::Overflow {
            function: "noise_bandwidth",
        });
    }
    Ok(result)
}

struct Tridiagonal {
    n: usize,
    cosine: f64,
}

impl Tridiagonal {
    fn diagonal(&self, i: usize) -> f64 {
        let x = (real(self.n - 1) - 2.0 * real(i)) / real(self.n);
        0.25 * x * x * self.cosine
    }

    // Entry between rows i-1 and i. The endpoints are zero.
    fn off(&self, i: usize) -> f64 {
        0.5 * (real(i) / real(self.n)) * (real(self.n - i) / real(self.n))
    }

    fn eigenvalue(&self, rank: usize) -> f64 {
        let mut lower = -1.0;
        let mut upper = 1.0;
        for _ in 0..64 {
            let mid = f64::midpoint(lower, upper);
            if mid <= lower || mid >= upper {
                break;
            }
            let mut pivot = 0.0;
            let mut below = 0;
            for i in 0..self.n {
                pivot = self.diagonal(i)
                    - mid
                    - if i == 0 {
                        0.0
                    } else {
                        self.off(i) * self.off(i) / pivot
                    };
                if pivot.abs() < 1e-30 {
                    pivot = -1e-30;
                }
                if pivot < 0.0 {
                    below += 1;
                }
            }
            if below <= rank {
                lower = mid;
            } else {
                upper = mid;
            }
        }
        f64::midpoint(lower, upper)
    }

    fn factor(&self, eigenvalue: f64, pivots: &mut [f64], upper: &mut [f64]) {
        let mut previous_upper = 0.0;
        for (i, (pivot, to_upper)) in pivots.iter_mut().zip(upper).enumerate() {
            let p = self.diagonal(i) - eigenvalue - self.off(i) * previous_upper;
            *pivot = if p.abs() < 1e-18 { 1e-18 } else { p };
            *to_upper = self.off(i + 1) / *pivot;
            previous_upper = *to_upper;
        }
    }

    fn solve(&self, vector: &mut [f64], pivots: &[f64], upper: &[f64]) {
        let mut previous = 0.0;
        for (i, (x, pivot)) in vector.iter_mut().zip(pivots).enumerate() {
            *x = (*x - self.off(i) * previous) / pivot;
            previous = *x;
        }
        let mut next = 0.0;
        for (x, u) in vector.iter_mut().zip(upper).rev() {
            *x -= u * next;
            next = *x;
        }
    }
}

fn orthogonalize<T: Float>(vector: &mut [f64], previous: &[T], n: usize) {
    for _ in 0..2 {
        for other in previous.chunks_exact(n) {
            let dot: f64 = vector.iter().zip(other).map(|(x, y)| x * y.to_f64()).sum();
            for (x, y) in vector.iter_mut().zip(other) {
                *x -= dot * y.to_f64();
            }
        }
    }
}

fn parity(vector: &mut [f64], odd: bool) {
    let n = vector.len();
    let (left, right) = vector.split_at_mut(n / 2);
    let sign = if odd { -1.0 } else { 1.0 };
    for (a, b) in left.iter_mut().zip(right.iter_mut().rev()) {
        let mean = f64::midpoint(*a, sign * *b);
        *a = mean;
        *b = sign * mean;
    }
    if odd && n % 2 == 1 {
        if let Some(center) = right.first_mut() {
            *center = 0.0;
        }
    }
}

fn concentration(vector: &[f64], bandwidth: f64) -> f64 {
    let mut result = 2.0 * bandwidth;
    for lag in 1..vector.len() {
        let corr: f64 = vector
            .iter()
            .zip(vector.iter().skip(lag))
            .map(|(a, b)| a * b)
            .sum();
        let angle = core::f64::consts::TAU * bandwidth * real(lag);
        result += 2.0 * libm::sin(angle) / (core::f64::consts::PI * real(lag)) * corr;
    }
    result.clamp(0.0, 1.0)
}

/// Makes the special windows (tapers) that the multitaper functions use. Each taper keeps as much of its energy as it can inside a chosen frequency band.
///
/// Writes `count` unit-norm discrete prolate spheroidal sequences, in order.
/// The length `n` is `out.len()/count`. `half_bandwidth` is the time-bandwidth
/// product `n*W`. The tapers occupy consecutive blocks of `n` samples.
/// The first `count` entries of `ratios` receive their band concentration.
/// Even tapers have a positive sum. Odd tapers have a positive first lobe.
/// Uses tridiagonal bisection and inverse iteration. Work takes `3*n` f64 values,
/// for both output types. The concentration calculation takes O(count*n*n) time.
///
/// # How it fits
/// [`multitaper`](fn@crate::multitaper), [`multitaper_adaptive`](fn@crate::multitaper_adaptive), [`multitaper_f_test`](fn@crate::multitaper_f_test) and [`multitaper_u`](fn@crate::multitaper_u) call this function inside, so you rarely call it yourself. The sequences are the [discrete prolate spheroidal sequences](https://en.wikipedia.org/wiki/Window_function#DPSS_or_Slepian_window).
///
/// # Errors
/// Returns a named input error unless `1 <= count <= n <= u32::MAX`,
/// `out.len()` is divisible by `count`, and `0 < half_bandwidth < n/2` is finite.
/// Returns a length error naming `ratios` or `work` if either buffer is short.
/// Input errors leave `out`, `ratios`, and `work` unchanged.
/// Returns [`Error::Overflow`] if iteration cannot produce a finite norm;
/// in this case the buffers can contain partial results.
///
/// Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::dpss;
/// let mut tapers = [0.0; 16];
/// let mut ratios = [0.0; 2];
/// dpss(2.0, 2, &mut tapers, &mut ratios, &mut [0.0; 24])?;
/// assert!(ratios[0] > ratios[1]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Percival and Walden 1993 (algorithm; not read)
/// - Thomson 1982 (see-also; not read)
/// - Method: `docs/methods/taper.md#dpss`
/// - Gap: Percival and Walden 1993 and Thomson 1982 were not read
pub fn dpss<T: Float>(
    half_bandwidth: T,
    count: usize,
    out: &mut [T],
    ratios: &mut [T],
    work: &mut [f64],
) -> Result<(), Error> {
    if count == 0 {
        return Err(invalid("count", "must be positive"));
    }
    let n = out.len() / count;
    if n == 0 || out.len() % count != 0 || u32::try_from(n).is_err() {
        return Err(invalid(
            "out",
            "length must be count times a positive u32 length",
        ));
    }
    if count > n {
        return Err(invalid("count", "must not exceed the taper length"));
    }
    let half = half_bandwidth.to_f64();
    if !half.is_finite() || half <= 0.0 || half >= real(n) / 2.0 {
        return Err(invalid("half_bandwidth", "must be finite and in (0, n/2)"));
    }
    if ratios.len() < count {
        return Err(length("ratios", count, ratios.len()));
    }
    let needed = n
        .checked_mul(3)
        .ok_or(Error::Overflow { function: "dpss" })?;
    if work.len() < needed {
        return Err(length("work", needed, work.len()));
    }
    let (vector, rest) = work.split_at_mut(n);
    let (pivots, rest) = rest.split_at_mut(n);
    let (upper, _) = rest.split_at_mut(n);
    let matrix = Tridiagonal {
        n,
        cosine: libm::cos(core::f64::consts::TAU * half / real(n)),
    };
    for (k, ratio) in ratios.iter_mut().take(count).enumerate() {
        let eigenvalue = matrix.eigenvalue(n - 1 - k);
        matrix.factor(eigenvalue, pivots, upper);
        for (i, x) in vector.iter_mut().enumerate() {
            *x = libm::sin(core::f64::consts::PI * (real(i) + 0.5) * (real(k) + 1.0) / real(n));
        }
        let (previous, rest) = out.split_at_mut(k * n);
        let (target, _) = rest.split_at_mut(n);
        for _ in 0..8 {
            matrix.solve(vector, pivots, upper);
            parity(vector, k % 2 == 1);
            orthogonalize(vector, previous, n);
            let norm = libm::sqrt(vector.iter().map(|x| x * x).sum());
            if !norm.is_finite() || norm == 0.0 {
                return Err(Error::Overflow { function: "dpss" });
            }
            for x in vector.iter_mut() {
                *x /= norm;
            }
        }
        let sign_test = if k % 2 == 0 {
            vector.iter().sum()
        } else {
            vector.first().copied().unwrap_or(0.0)
        };
        let sign = if sign_test < 0.0 { -1.0 } else { 1.0 };
        for (to, x) in target.iter_mut().zip(vector.iter()) {
            *to = T::from_f64(sign * x);
        }
        *ratio = T::from_f64(concentration(vector, half / real(n)));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/taper.rs"]
mod forms;
pub use forms::*;

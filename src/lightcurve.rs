//! Statistics of light curves: structure function and correlation functions of series with uneven times.
//!
//! The module is public and is not re-exported at the crate root. All sums use `f64`.
//! Times and samples must be finite. A lag has the unit of the times.
//!
//! - [`structure_function`]: the first-order structure function with the noise taken out. The
//!   observed and the noise-corrected structure function follow Kozlowski 2016, arXiv:1604.05858,
//!   Eq. 7 and Eq. 9 (`read: direct`). The mean-absolute estimator is derived: for a zero-mean
//!   Gaussian difference `d`, `(pi/2) mean(|d|)^2` is the variance.
//! - [`interpolated_cross_correlation`]: derived from the definition of the Pearson coefficient
//!   and of linear interpolation (`read: none`, `locator: missing`).
//! - [`correlation_interval`]: Fisher z errors, Alexander 2013, arXiv:1302.1508, Eq. 5 to 8 (`read: direct`).
//! - [`discrete_correlation`]: derived from the definition of the covariance, without
//!   interpolation (`read: none`, `locator: missing`).

use num_core::measured::{Measured, MeasuredFloat, Uncertain};

use crate::{Error, Float};

/// The estimator of [`structure_function`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StructureEstimator {
    /// `mean(d^2) - mean(n)`: the square of Kozlowski 2016, Eq. 7 and Eq. 9.
    RootMeanSquare,
    /// `(pi/2) mean(|d|)^2 - mean(n)`: gives less weight to outliers.
    MeanAbsolute,
}

/// The passes that [`interpolated_cross_correlation`] uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Interpolate {
    /// Pass 1: the values of `b` with the interpolated values of `a`.
    First,
    /// Pass 2: the values of `a` with the interpolated values of `b`.
    Second,
    /// The mean of the two passes.
    Both,
}

/// An overflow can make a value NaN. That is an error: no function gives NaN with no error.
fn no_nan<T: Float>(function: &'static str, values: &[T]) -> Result<(), Error> {
    if values.iter().any(|v| v.to_f64().is_nan()) {
        Err(Error::Overflow { function })
    } else {
        Ok(())
    }
}

/// The `f64` nearest to `n`: the high word is exact, so the sum rounds once, as a cast does.
fn count_f64(n: u64) -> f64 {
    f64::from(u32::try_from(n >> 32).unwrap_or(u32::MAX)) * 4_294_967_296.0
        + f64::from(u32::try_from(n & 0xFFFF_FFFF).unwrap_or(u32::MAX))
}

fn len_f64(n: usize) -> f64 {
    count_f64(u64::try_from(n).unwrap_or(u64::MAX))
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn all_finite<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each value must be finite"))
    }
}

fn same_length(name: &'static str, expected: usize, found: usize) -> Result<(), Error> {
    if expected == found {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

/// The deviation of sample `i`: one value for all, or one for each sample.
fn sigma<T: Float>(s: &[T], i: usize) -> f64 {
    let v = if s.len() == 1 { s.first() } else { s.get(i) };
    v.map_or(0.0, |x| x.to_f64())
}

fn check_std_dev<T: Float>(name: &'static str, s: &[T], n: usize) -> Result<(), Error> {
    if s.len() != 1 && s.len() != n {
        return Err(Error::Length {
            name,
            expected: n,
            found: s.len(),
        });
    }
    if !s.iter().all(|x| x.is_finite() && *x >= T::ZERO) {
        return Err(invalid(name, "each value must be finite and 0 or more"));
    }
    Ok(())
}

fn check_edges<T: Float>(edges: &[T], allow_negative: bool) -> Result<(), Error> {
    if edges.len() < 2 {
        return Err(invalid("lag_edges", "at least 2 edges are needed"));
    }
    if !edges.iter().all(|e| e.is_finite()) {
        return Err(invalid("lag_edges", "each edge must be finite"));
    }
    if !allow_negative && edges.first().is_some_and(|e| *e < T::ZERO) {
        return Err(invalid("lag_edges", "each edge must be 0 or more"));
    }
    if !edges.windows(2).all(|w| matches!(w, [a, b] if a < b)) {
        return Err(invalid("lag_edges", "the edges must increase strictly"));
    }
    Ok(())
}

/// The index of the bin that holds `lag`, if any.
fn bin_of<T: Float>(edges: &[T], lag: f64) -> Option<usize> {
    let p = edges.partition_point(|e| e.to_f64() <= lag);
    if p == 0 || p >= edges.len() {
        None
    } else {
        Some(p - 1)
    }
}

/// The first-order structure function of a light curve, with the noise taken out.
///
/// For each pair `i < j` the lag is `|t_j - t_i|`, `d = y_j - y_i` and the noise is
/// `n = std_dev_i^2 + std_dev_j^2`. The bin `k` holds the lags with
/// `lag_edges[k] <= lag < lag_edges[k+1]`; other pairs are not used. `pairs[k]` is the number of
/// pairs of bin `k` and `squared[k]` is the square of the structure function of the bin:
///
/// - [`StructureEstimator::RootMeanSquare`]: `mean(d^2) - mean(n)` (Kozlowski 2016, Eq. 7 and 9).
/// - [`StructureEstimator::MeanAbsolute`]: `(pi/2) mean(|d|)^2 - mean(n)`.
///
/// The result is a square and not a root, because noise can make it negative. With
/// `std_dev = [0.0]` the function is the observed one. A bin with no pair gets 0 in both outputs.
/// No error is given, because the pairs of a bin are not independent.
///
/// Units: `t` and `lag_edges` in one unit of time; `y` and `std_dev` in one unit; `squared` in the
/// square of the unit of `y`.
///
/// # Errors
/// - `t`, `y`: the lengths differ, there are fewer than 2 samples, or a value is not finite.
/// - `std_dev`: it has neither 1 nor `t.len()` values, or a value is negative or not finite.
/// - `lag_edges`: fewer than 2 edges, a negative or not finite edge, or the edges do not increase strictly.
/// - `squared`, `pairs`: the length is not `lag_edges.len() - 1`. `work`: shorter than 3 times that.
///
/// On an error the outputs do not change, except after `Overflow`: then they are not defined.
///
/// Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::lightcurve::{StructureEstimator, structure_function};
/// let t = [0.0, 1.0, 2.0, 3.0];
/// let y = [0.0, 1.0, 2.0, 3.0];
/// let (mut sq, mut pairs, mut work) = ([0.0f64; 1], [0u64; 1], [0.0; 3]);
/// structure_function(&t, &y, &[0.0], &[0.5, 1.5], StructureEstimator::RootMeanSquare, &mut sq, &mut pairs, &mut work).unwrap();
/// assert_eq!(pairs[0], 3);
/// assert!((sq[0] - 1.0).abs() < 1e-12);
/// ```
///
/// # References
/// - Kozlowski 2016, Eq. 7 and Eq. 9 (formula; read directly)
/// - Method: `docs/methods/lightcurve.md#structure_function`
pub fn structure_function<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    lag_edges: &[T],
    estimator: StructureEstimator,
    squared: &mut [T],
    pairs: &mut [u64],
    work: &mut [f64],
) -> Result<(), Error> {
    same_length("y", t.len(), y.len())?;
    if t.len() < 2 {
        return Err(invalid("t", "at least 2 samples are needed"));
    }
    all_finite("t", t)?;
    all_finite("y", y)?;
    check_std_dev("std_dev", std_dev, t.len())?;
    check_edges(lag_edges, false)?;
    let m = lag_edges.len() - 1;
    same_length("squared", m, squared.len())?;
    same_length("pairs", m, pairs.len())?;
    if work.len() < 3 * m {
        return Err(Error::Length {
            name: "work",
            expected: 3 * m,
            found: work.len(),
        });
    }
    let work = work.get_mut(..3 * m).ok_or(invalid("work", "too short"))?;
    work.fill(0.0);
    pairs.fill(0);
    for (i, (ti, yi)) in t.iter().zip(y).enumerate() {
        let si = sigma(std_dev, i);
        for (j, (tj, yj)) in t.iter().zip(y).enumerate().skip(i + 1) {
            let lag = (tj.to_f64() - ti.to_f64()).abs();
            let Some(k) = bin_of(lag_edges, lag) else {
                continue;
            };
            let d = yj.to_f64() - yi.to_f64();
            let sj = sigma(std_dev, j);
            if let (Some(p), Some(c)) = (pairs.get_mut(k), work.get_mut(3 * k..3 * k + 3)) {
                *p += 1;
                if let [sd2, sabs, sn] = c {
                    *sd2 += d * d;
                    *sabs += d.abs();
                    *sn += si * si + sj * sj;
                }
            }
        }
    }
    for ((out, p), c) in squared.iter_mut().zip(pairs.iter()).zip(work.chunks(3)) {
        *out = T::ZERO;
        if *p == 0 {
            continue;
        }
        let count = count_f64(*p);
        if let [sd2, sabs, sn] = c {
            let noise = sn / count;
            let v = match estimator {
                StructureEstimator::RootMeanSquare => sd2 / count - noise,
                StructureEstimator::MeanAbsolute => {
                    let a = sabs / count;
                    core::f64::consts::FRAC_PI_2 * a * a - noise
                }
            };
            *out = T::from_f64(v);
        }
    }
    no_nan("structure_function", squared)?;
    Ok(())
}

fn check_series<T: Float>(
    tn: &'static str,
    t: &[T],
    yn: &'static str,
    y: &[T],
) -> Result<(), Error> {
    same_length(yn, t.len(), y.len())?;
    if t.len() < 2 {
        return Err(invalid(tn, "at least 2 samples are needed"));
    }
    all_finite(tn, t)?;
    all_finite(yn, y)
}

/// The correlation of two series with uneven times by linear interpolation.
///
/// For each lag, the correlation of `b` with `a` earlier by that lag. A positive lag means that
/// `b` follows `a`. Pass 1 pairs `b[j]` with the value of `a` at `t_b[j] - lag`, when that time
/// is in `[t_a[0], t_a[last]]`. Pass 2 pairs `a[i]` with the value of `b` at `t_a[i] + lag`, when
/// that time is in the range of `t_b`. There is no extrapolation. The value of a pass is the
/// Pearson coefficient of its own pairs. `mode` chooses pass 1, pass 2 or the mean of both.
/// `pairs[k]` is the number of pairs (the smaller one for `Both`).
///
/// When a pass that the mode uses has fewer than `min_pairs` pairs, or one of its sums of squares
/// is 0, the lag has no value: `correlation[k]` and `pairs[k]` are 0. The caller finds the peak
/// and the centroid. The error of a lag needs repeated runs on changed data.
///
/// Units: `t_a`, `t_b` and `lags` in one unit of time; the result has no unit.
///
/// # Errors
/// - A series has a different length for times and samples, fewer than 2 samples, a value that is not finite, or times that do not increase strictly.
/// - `lags`: a value is not finite. `min_pairs` is below 3.
/// - `correlation` or `pairs` has not the length of `lags`.
///
/// On an error the outputs do not change, except after `Overflow`: then they are not defined.
///
/// Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::lightcurve::{Interpolate, interpolated_cross_correlation};
/// let t = [0.0, 1.0, 2.5, 3.0, 4.0];
/// let a = [1.0, 3.0, 2.0, 5.0, 4.0];
/// let (mut r, mut n) = ([0.0f64], [0usize]);
/// interpolated_cross_correlation(&t, &a, &t, &a, &[0.0], Interpolate::Both, 3, &mut r, &mut n).unwrap();
/// assert!((r[0] - 1.0).abs() < 1e-12);
/// ```
///
/// # References
/// - Gaskell and Peterson 1987 (see-also; not read)
/// - Method: `docs/methods/lightcurve.md#interpolated_cross_correlation`
/// - Gap: Gaskell and Peterson 1987 was not read; the procedure is defined in the section only
#[expect(
    clippy::too_many_arguments,
    reason = "the public API requires nine separate arguments and must keep its signature"
)]
pub fn interpolated_cross_correlation<T: Float>(
    t_a: &[T],
    a: &[T],
    t_b: &[T],
    b: &[T],
    lags: &[T],
    mode: Interpolate,
    min_pairs: usize,
    correlation: &mut [T],
    pairs: &mut [usize],
) -> Result<(), Error> {
    check_series("t_a", t_a, "a", a)?;
    check_series("t_b", t_b, "b", b)?;
    for (name, t) in [("t_a", t_a), ("t_b", t_b)] {
        if !t.windows(2).all(|w| matches!(w, [p, q] if p < q)) {
            return Err(invalid(name, "the times must increase strictly"));
        }
    }
    all_finite("lags", lags)?;
    if min_pairs < 3 {
        return Err(invalid("min_pairs", "must be 3 or more"));
    }
    same_length("correlation", lags.len(), correlation.len())?;
    same_length("pairs", lags.len(), pairs.len())?;
    let (ta, ya) = (Series(t_a), Series(a));
    let (tb, yb) = (Series(t_b), Series(b));
    for ((c, p), lag) in correlation.iter_mut().zip(pairs.iter_mut()).zip(lags) {
        let lag = lag.to_f64();
        let one = |first: bool| {
            if first {
                pass_generic(&ta, &ya, &tb, &yb, -lag, min_pairs)
            } else {
                pass_generic(&tb, &yb, &ta, &ya, lag, min_pairs)
            }
        };
        let result = match mode {
            Interpolate::First => one(true),
            Interpolate::Second => one(false),
            Interpolate::Both => match (one(true), one(false)) {
                (Some((r1, n1)), Some((r2, n2))) => Some((f64::midpoint(r1, r2), n1.min(n2))),
                _ => None,
            },
        };
        let (r, n) = result.unwrap_or((0.0, 0));
        *c = T::from_f64(r);
        *p = n;
    }
    no_nan("interpolated_cross_correlation", correlation)?;
    Ok(())
}

/// A slice of floats read as `f64`.
struct Series<'a, T>(&'a [T]);

fn pass_generic<T: Float>(
    ts: &Series<'_, T>,
    ys: &Series<'_, T>,
    tq: &Series<'_, T>,
    yq: &Series<'_, T>,
    shift: f64,
    min_pairs: usize,
) -> Option<(f64, usize)> {
    let pairs = || {
        tq.0.iter().zip(yq.0).filter_map(|(tk, vk)| {
            interpolate_generic(ts.0, ys.0, tk.to_f64() + shift).map(|u| (u, vk.to_f64()))
        })
    };
    let (mut n, mut su, mut sv) = (0usize, 0.0, 0.0);
    for (u, v) in pairs() {
        n += 1;
        su += u;
        sv += v;
    }
    if n < min_pairs {
        return None;
    }
    let (mu, mv) = (su / len_f64(n), sv / len_f64(n));
    let (mut suu, mut svv, mut suv) = (0.0, 0.0, 0.0);
    for (u, v) in pairs() {
        suu += (u - mu) * (u - mu);
        svv += (v - mv) * (v - mv);
        suv += (u - mu) * (v - mv);
    }
    if suu <= 0.0 || svv <= 0.0 {
        return None;
    }
    Some((suv / libm::sqrt(suu * svv), n))
}

fn interpolate_generic<T: Float>(ts: &[T], ys: &[T], x: f64) -> Option<f64> {
    let first = ts.first()?.to_f64();
    let last = ts.last()?.to_f64();
    if x < first || x > last {
        return None;
    }
    let p = ts.partition_point(|v| v.to_f64() <= x);
    if p >= ts.len() {
        return ys.last().map(|v| v.to_f64());
    }
    let i = p.checked_sub(1)?;
    let (t0, t1) = (ts.get(i)?.to_f64(), ts.get(p)?.to_f64());
    let (y0, y1) = (ys.get(i)?.to_f64(), ys.get(p)?.to_f64());
    Some(y0 + (y1 - y0) * ((x - t0) / (t1 - t0)))
}

/// The mean and the variance (divisor `N`) of a series, and the mean of the noise variance.
fn series_moments<T: Float>(name: &'static str, y: &[T], s: &[T]) -> Result<(f64, f64), Error> {
    let n = len_f64(y.len());
    let mean = y.iter().map(|v| v.to_f64()).sum::<f64>() / n;
    let var = y
        .iter()
        .map(|v| (v.to_f64() - mean) * (v.to_f64() - mean))
        .sum::<f64>()
        / n;
    let noise = (0..y.len()).map(|i| sigma(s, i) * sigma(s, i)).sum::<f64>() / n;
    let net = var - noise;
    if net > 0.0 {
        Ok((mean, libm::sqrt(net)))
    } else {
        Err(invalid(
            name,
            "the variance minus the noise variance must be above 0",
        ))
    }
}

/// The discrete correlation function of two series with uneven times, with no interpolation.
///
/// For each pair `(i, j)` of a sample of `a` and a sample of `b`, the lag is `t_b[j] - t_a[i]`
/// (positive: `b` follows `a`) and
/// `u = (a_i - abar)(b_j - bbar) / sqrt((va - ea)(vb - eb))`. `abar` and `va` are the mean and the
/// variance (divisor `N`) of the whole series `a`, `ea` is the mean of `std_dev_a^2`; the same for
/// `b`. The bin `k` holds the lags with `lag_edges[k] <= lag < lag_edges[k+1]`; the edges can be
/// negative. In a bin with `M` pairs, `correlation = mean(u)` and
/// `std_err = sqrt(sum (u - mean)^2 / (M (M - 1)))`. A bin with fewer than 2 pairs gets 0 in both
/// outputs, and `pairs` holds `M` (0 or 1).
///
/// A value can be outside -1 to 1. `std_err` treats the pairs as independent. This is not true:
/// the pairs of a bin share samples.
///
/// Units: times and lags in one unit of time; the result has no unit.
///
/// # Errors
/// - A series has different lengths, fewer than 2 samples, or a value that is not finite.
/// - `std_dev_a` or `std_dev_b` has neither 1 nor `N` values, or a value that is negative or not finite.
/// - `lag_edges` has fewer than 2 values, a value that is not finite, or does not increase strictly.
/// - `va - ea` or `vb - eb` is not above 0: the error names the series (`a` or `b`).
/// - An output or `work` has the wrong length: `correlation`, `std_err` and `pairs` need
///   `lag_edges.len() - 1` values, `work` needs twice that.
///
/// On an error the outputs do not change, except after `Overflow`: then they are not defined.
///
/// Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::lightcurve::discrete_correlation;
/// let t = [0.0, 1.0, 2.0, 3.0];
/// let a = [1.0, 3.0, 2.0, 5.0];
/// let (mut r, mut e, mut n, mut w) = ([0.0], [0.0], [0u64], [0.0; 2]);
/// discrete_correlation(&t, &a, &[0.0], &t, &a, &[0.0], &[-0.5, 0.5], &mut r, &mut e, &mut n, &mut w).unwrap();
/// assert_eq!(n[0], 4);
/// ```
///
/// # References
/// - Edelson and Krolik 1988 (see-also; not read)
/// - Method: `docs/methods/lightcurve.md#discrete_correlation`
/// - Gap: Edelson and Krolik 1988 was not read; the procedure is defined in the section only
#[expect(
    clippy::too_many_arguments,
    reason = "the public API requires eleven separate arguments and must keep its signature"
)]
pub fn discrete_correlation<T: Float>(
    t_a: &[T],
    a: &[T],
    std_dev_a: &[T],
    t_b: &[T],
    b: &[T],
    std_dev_b: &[T],
    lag_edges: &[T],
    correlation: &mut [T],
    std_err: &mut [T],
    pairs: &mut [u64],
    work: &mut [f64],
) -> Result<(), Error> {
    check_series("t_a", t_a, "a", a)?;
    check_series("t_b", t_b, "b", b)?;
    check_std_dev("std_dev_a", std_dev_a, a.len())?;
    check_std_dev("std_dev_b", std_dev_b, b.len())?;
    check_edges(lag_edges, true)?;
    let m = lag_edges.len() - 1;
    same_length("correlation", m, correlation.len())?;
    same_length("std_err", m, std_err.len())?;
    same_length("pairs", m, pairs.len())?;
    if work.len() < 2 * m {
        return Err(Error::Length {
            name: "work",
            expected: 2 * m,
            found: work.len(),
        });
    }
    let (abar, da) = series_moments("a", a, std_dev_a)?;
    let (bbar, db) = series_moments("b", b, std_dev_b)?;
    let scale = da * db;
    let work = work.get_mut(..2 * m).ok_or(invalid("work", "too short"))?;
    work.fill(0.0);
    pairs.fill(0);
    for (ti, ai) in t_a.iter().zip(a) {
        let x = ai.to_f64() - abar;
        for (tj, bj) in t_b.iter().zip(b) {
            let lag = tj.to_f64() - ti.to_f64();
            let Some(k) = bin_of(lag_edges, lag) else {
                continue;
            };
            let u = x * (bj.to_f64() - bbar) / scale;
            if let (Some(p), Some(w)) = (pairs.get_mut(k), work.get_mut(2 * k..2 * k + 2)) {
                *p += 1;
                let count = count_f64(*p);
                if let [mean, m2] = w {
                    // Welford update of the mean and of the sum of squares about the mean.
                    let delta = u - *mean;
                    *mean += delta / count;
                    *m2 += delta * (u - *mean);
                }
            }
        }
    }
    for (((c, e), p), w) in correlation
        .iter_mut()
        .zip(std_err.iter_mut())
        .zip(pairs.iter())
        .zip(work.chunks(2))
    {
        *c = T::ZERO;
        *e = T::ZERO;
        if *p < 2 {
            continue;
        }
        let count = count_f64(*p);
        if let [mean, m2] = w {
            *c = T::from_f64(*mean);
            *e = T::from_f64(libm::sqrt(m2 / (count * (count - 1.0))));
        }
    }
    no_nan("discrete_correlation", correlation)?;
    no_nan("discrete_correlation", std_err)?;
    Ok(())
}

/// The result of [`excess_variance`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExcessVariance<T: Float> {
    /// The mean of the samples, in the unit of `y`.
    pub mean: T,
    /// The sample variance `S^2` (divisor `N - 1`), in the square of the unit of `y`.
    pub variance: T,
    /// The mean of `std_dev^2`, in the square of the unit of `y`.
    pub noise_variance: T,
    /// `S^2 - noise_variance`. It can be negative.
    pub excess_variance: T,
    /// `excess_variance / mean^2`. It can be negative.
    pub normalized: T,
    /// The error of `normalized` from the measurement errors only (Eq. 11).
    pub normalized_std_err: T,
    /// `sqrt(normalized)`, or `None` when the excess variance is not above 0.
    pub fractional_variability: Option<T>,
    /// The error of `fractional_variability` (Eq. B2), or `None` when that is `None`.
    pub fractional_variability_std_err: Option<T>,
}

/// The excess variance, the normalised excess variance and the fractional variability amplitude.
///
/// Follows Vaughan, Edelson, Warwick & Uttley 2003, arXiv:astro-ph/0307420, Eq. 6, 8, 9, 10
/// (the variances and `F_var`) and Eq. 11, B2 (the errors) (`read: direct`). `S^2` has the
/// divisor `N - 1`. Where the paper divides by the mean, this function uses `|mean|`.
///
/// In Eq. 11, `F_var^2 = max(normalized, 0)` is used. So the error is also given for a negative
/// result: its second term is then 0. This is a choice of this library. The errors come from the
/// measurement errors only: the random scatter of a red-noise process is not in them.
///
/// Units: `y` and `std_dev` in one unit; `normalized` and `fractional_variability` have no unit.
///
/// # Errors
/// - `y`: fewer than 2 samples, a value not finite, or a mean equal to 0.
/// - `std_dev`: it has neither 1 nor `y.len()` values, or a value is negative or not finite.
///
/// Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::lightcurve::excess_variance;
/// let r = excess_variance(&[1.0f64, 3.0, 2.0, 4.0], &[0.1]).unwrap();
/// assert!((r.mean - 2.5).abs() < 1e-12);
/// assert!(r.fractional_variability.is_some());
/// ```
///
/// # References
/// - Vaughan et al. 2003, Eq. 6, 8, 9, 10, 11 and B2 (formula; read directly)
/// - Method: `docs/methods/lightcurve.md#excess_variance`
pub fn excess_variance<T: Float>(y: &[T], std_dev: &[T]) -> Result<ExcessVariance<T>, Error> {
    let len = y.len();
    if len < 2 {
        return Err(invalid("y", "at least 2 samples are needed"));
    }
    all_finite("y", y)?;
    check_std_dev("std_dev", std_dev, len)?;
    let n = len_f64(len);
    let mean = y.iter().map(|v| v.to_f64()).sum::<f64>() / n;
    if mean == 0.0 {
        return Err(invalid("y", "the mean must not be 0"));
    }
    let var = y
        .iter()
        .map(|v| (v.to_f64() - mean) * (v.to_f64() - mean))
        .sum::<f64>()
        / (n - 1.0);
    let msq = (0..len)
        .map(|i| sigma(std_dev, i) * sigma(std_dev, i))
        .sum::<f64>()
        / n;
    let excess = var - msq;
    let m2 = mean * mean;
    let norm = excess / m2;
    let f2 = norm.max(0.0);
    let q1 = libm::sqrt(2.0 / n) * msq / m2;
    let q2 = libm::sqrt(msq / n) * 2.0 * libm::sqrt(f2) / mean.abs();
    let norm_err = libm::sqrt(q1 * q1 + q2 * q2);
    let (fvar, fvar_err) = if excess > 0.0 {
        let f = libm::sqrt(norm);
        let a = libm::sqrt(1.0 / (2.0 * n)) * msq / (m2 * f);
        let b = libm::sqrt(msq / n) / mean.abs();
        (
            Some(T::from_f64(f)),
            Some(T::from_f64(libm::sqrt(a * a + b * b))),
        )
    } else {
        (None, None)
    };
    no_nan(
        "excess_variance",
        &[
            T::from_f64(var),
            T::from_f64(norm),
            T::from_f64(norm_err),
            T::from_f64(excess),
        ],
    )?;
    Ok(ExcessVariance {
        mean: T::from_f64(mean),
        variance: T::from_f64(var),
        noise_variance: T::from_f64(msq),
        excess_variance: T::from_f64(excess),
        normalized: T::from_f64(norm),
        normalized_std_err: T::from_f64(norm_err),
        fractional_variability: fvar,
        fractional_variability_std_err: fvar_err,
    })
}

/// The result of [`correlation_interval`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorrelationInterval<T: Float> {
    /// `|tanh(zbar - s_z) - r|`, no unit.
    pub lower_error: T,
    /// `|tanh(zbar + s_z) - r|`, no unit.
    pub upper_error: T,
}

/// The errors of a correlation coefficient from `pairs` independent pairs, by the Fisher z transform.
///
/// Follows Alexander 2013, arXiv:1302.1508 (method of Alexander 1997), Eq. 5 to 8
/// (`read: direct`), with `rho = r` and the series cut after the printed terms:
/// `zbar = z + r/(2(n-1)) [1 + (5+r^2)/(4(n-1)) + (11+2r^2+3r^4)/(8(n-1)^2)]`,
/// `s_z^2 = 1/(n-1) [1 + (4-r^2)/(2(n-1)) + (22-6r^2-3r^4)/(6(n-1)^2)]`, `z = atanh(r)`,
/// `lower_error = |tanh(zbar - s_z) - r|`, `upper_error = |tanh(zbar + s_z) - r|`.
///
/// Units: `r` has no unit. The bins of [`discrete_correlation`] in general share samples, so
/// their pairs are not independent: the result is then only a guide.
///
/// # Errors
/// - `r`: not finite or `|r| >= 1`.
/// - `pairs`: below 4.
///
/// Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::lightcurve::correlation_interval;
/// let e = correlation_interval(0.0f64, 11).unwrap();
/// assert!((e.lower_error - e.upper_error).abs() < 1e-12);
/// ```
///
/// # References
/// - Alexander 2013, Eq. 5 to 8 (formula; read directly)
/// - Method: `docs/methods/lightcurve.md#correlation_interval`
pub fn correlation_interval<T: Float>(r: T, pairs: usize) -> Result<CorrelationInterval<T>, Error> {
    let r = r.to_f64();
    if !r.is_finite() || r.abs() >= 1.0 {
        return Err(invalid("r", "|r| must be finite and below 1"));
    }
    if pairs < 4 {
        return Err(invalid("pairs", "at least 4 pairs are needed"));
    }
    let m = len_f64(pairs) - 1.0;
    let r2 = r * r;
    let z = 0.5 * libm::log((1.0 + r) / (1.0 - r));
    let zbar = z + r / (2.0 * m)
        * (1.0 + (5.0 + r2) / (4.0 * m) + (11.0 + 2.0 * r2 + 3.0 * r2 * r2) / (8.0 * m * m));
    let sz2 = 1.0 / m
        * (1.0 + (4.0 - r2) / (2.0 * m) + (22.0 - 6.0 * r2 - 3.0 * r2 * r2) / (6.0 * m * m));
    let sz = libm::sqrt(sz2);
    Ok(CorrelationInterval {
        lower_error: T::from_f64((libm::tanh(zbar - sz) - r).abs()),
        upper_error: T::from_f64((libm::tanh(zbar + sz) - r).abs()),
    })
}

/// [`correlation_interval`] with first-order uncertainty from independent measured `r`.
/// Returns the lower and upper error fields, in that order.
///
/// Precision: slopes use checked central differences in `f64`. The value fields
/// have the same bits as the plain function. This is a local approximation.
/// For `f32`, input rounding is retained and the standard deviation is rounded to `f32`.
///
/// # Errors
/// Returns the plain input error, or `Error::InvalidInput` for `uncertainty`
/// if no finite slope exists or the standard deviation overflows.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_spectral_est::lightcurve::correlation_interval_u;
/// let result = correlation_interval_u(Measured::new(0.5_f64, 0.001)?, 20)?;
/// assert!(result[0].std_dev > 0.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # References
/// Same method as `correlation_interval`; see its references.
pub fn correlation_interval_u<T: Float + MeasuredFloat>(
    r: Measured<T>,
    pairs: usize,
) -> Result<[Uncertain<T>; 2], Error> {
    let plain = correlation_interval(r.value(), pairs)?;
    let f = |x: &[f64; 1]| {
        let [r] = *x;
        correlation_interval(r, pairs)
            .ok()
            .map(|p| [p.lower_error, p.upper_error])
    };
    let ([lower, upper], warning) =
        crate::numeric_slope::std_devs(f, &["r"], &[r.value().to_f64()], &[r.std_dev().to_f64()])
            .map_err(|_| invalid("uncertainty", "no single finite slope at this input"))?;
    let (lower, upper) = (T::from_f64(lower), T::from_f64(upper));
    if !(lower.is_finite() && upper.is_finite()) {
        return Err(invalid("uncertainty", "standard deviation is not finite"));
    }
    Ok([
        Uncertain {
            value: plain.lower_error,
            std_dev: lower,
            warning,
        },
        Uncertain {
            value: plain.upper_error,
            std_dev: upper,
            warning,
        },
    ])
}

#[rustfmt::skip]
#[path = "generated/lightcurve.rs"]
mod forms;
pub use forms::*;

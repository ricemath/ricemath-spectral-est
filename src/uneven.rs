//! Lomb-Scargle power for samples at uneven times.
//!
//! At each frequency `f` the model is an optional constant plus `terms` harmonics,
//! `cos(2 pi j f t)` and `sin(2 pi j f t)` for `j = 1 ..= terms`. The fit is weighted least
//! squares with the weights `1 / std_dev^2`. The power is `1 - chi2(waves) / chi2(no waves)`,
//! where "no waves" is the weighted mean (when `fit_mean` is true) or zero.
//! The errors of two samples are independent.

use crate::{Error, Float, spread};
use core::f64::consts::TAU;

/// The most harmonics that the functions accept.
const MAX_TERMS: usize = 4;
/// The most wave columns of the model.
const MAX_COLS: usize = 2 * MAX_TERMS;
/// The most harmonic multiples of the frequency in the Gram matrix.
const MAX_MULTIPLES: usize = 2 * MAX_TERMS;
/// A pivot below this part of its diagonal marks a column that depends on the others.
const PIVOT: f64 = 1e-12;

/// The model of the fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LombScargle {
    /// The number of harmonics, from 1 to 4. One term is the classical method.
    pub terms: usize,
    /// True to fit a constant (the weighted mean) in both models.
    pub fit_mean: bool,
}

/// Caller-owned uncertainty outputs of [`lomb_scargle_u`]. Each slice needs one entry for each frequency.
#[derive(Debug)]
pub struct LombScargleUncertainty<'a, T> {
    /// Standard uncertainty of the power from the first derivative.
    pub std_dev: &'a mut [T],
    /// Expected power of pure noise: the number of fitted wave columns over the degrees of freedom.
    pub bias: &'a mut [T],
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn overflow() -> Error {
    Error::Overflow {
        function: "lomb_scargle",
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

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

fn put(v: &mut [f64], i: usize, x: f64) {
    if let Some(p) = v.get_mut(i) {
        *p = x;
    }
}

fn add(v: &mut [f64], i: usize, x: f64) {
    if let Some(p) = v.get_mut(i) {
        *p += x;
    }
}

fn sigma<T: Float>(std_dev: &[T], j: usize) -> f64 {
    std_dev
        .get(j)
        .or_else(|| std_dev.first())
        .map_or(f64::NAN, |s| s.to_f64())
}

fn weight<T: Float>(std_dev: &[T], j: usize) -> f64 {
    let s = sigma(std_dev, j);
    1.0 / (s * s)
}

fn value<T: Float>(v: &[T], j: usize) -> f64 {
    v.get(j).map_or(f64::NAN, |x| x.to_f64())
}

/// The checked inputs and the sums that do not depend on the frequency.
struct Prep {
    /// The weighted mean of `y`, or 0.
    ybar: f64,
    /// `chi2` without waves.
    base: f64,
    /// The sum of the weights.
    total: f64,
}

fn check_options(options: LombScargle) -> Result<(), Error> {
    if (1..=MAX_TERMS).contains(&options.terms) {
        Ok(())
    } else {
        Err(invalid("options", "terms must be from 1 to 4"))
    }
}

fn mean_columns(options: LombScargle) -> usize {
    usize::from(options.fit_mean)
}

fn prepare<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
) -> Result<Prep, Error> {
    check_options(options)?;
    let n = t.len();
    if y.len() != n {
        return Err(Error::Length {
            name: "y",
            expected: n,
            found: y.len(),
        });
    }
    let needed = 2 * options.terms + mean_columns(options) + 1;
    if n < needed {
        return Err(Error::Length {
            name: "t",
            expected: needed,
            found: n,
        });
    }
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    if !std_dev.iter().all(|s| s.is_finite() && *s > T::ZERO) {
        return Err(invalid("std_dev", "each value must be finite and above 0"));
    }
    if !t.iter().all(|v| v.is_finite()) {
        return Err(invalid("t", "each time must be finite"));
    }
    if !y.iter().all(|v| v.is_finite()) {
        return Err(invalid("y", "each value must be finite"));
    }
    if !frequencies.iter().all(|f| f.is_finite() && *f >= T::ZERO) {
        return Err(invalid(
            "frequencies",
            "each frequency must be finite and not negative",
        ));
    }
    let mut total = 0.0;
    let mut weighted = 0.0;
    for j in 0..n {
        let w = weight(std_dev, j);
        total += w;
        weighted += w * value(y, j);
    }
    if !(total.is_finite() && total > 0.0 && weighted.is_finite()) {
        return Err(invalid("std_dev", "the weights do not fit in f64"));
    }
    let ybar = if options.fit_mean {
        weighted / total
    } else {
        0.0
    };
    let mut base = 0.0;
    for j in 0..n {
        let d = value(y, j) - ybar;
        base += weight(std_dev, j) * d * d;
    }
    if !(base.is_finite() && base > 0.0) {
        return Err(invalid("y", "the samples have no variance to explain"));
    }
    Ok(Prep { ybar, base, total })
}

fn check_power_len(name: &'static str, needed: usize, found: usize) -> Result<(), Error> {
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

/// Weighted sums at one frequency, by harmonic multiple.
struct Sums {
    /// `sum w cos(2 pi m f t)`; entry 0 is the sum of the weights.
    c: [f64; MAX_MULTIPLES + 1],
    /// `sum w sin(2 pi m f t)`; entry 0 is 0.
    s: [f64; MAX_MULTIPLES + 1],
    /// `sum w yc cos(2 pi j f t)` with `yc = y - mean`.
    yc: [f64; MAX_TERMS + 1],
    /// `sum w yc sin(2 pi j f t)`.
    ys: [f64; MAX_TERMS + 1],
}

impl Sums {
    fn new(total: f64) -> Self {
        let mut c = [0.0; MAX_MULTIPLES + 1];
        put(&mut c, 0, total);
        Self {
            c,
            s: [0.0; MAX_MULTIPLES + 1],
            yc: [0.0; MAX_TERMS + 1],
            ys: [0.0; MAX_TERMS + 1],
        }
    }

    /// The sum of the weights times the column `a` (even: cosine, odd: sine).
    fn column(&self, a: usize) -> f64 {
        let j = a / 2 + 1;
        if a % 2 == 0 {
            at(&self.c, j)
        } else {
            at(&self.s, j)
        }
    }

    /// The sum of the weights times the column `a` times `yc`.
    fn cross(&self, a: usize) -> f64 {
        let j = a / 2 + 1;
        if a % 2 == 0 {
            at(&self.yc, j)
        } else {
            at(&self.ys, j)
        }
    }

    /// The sum of the weights times the columns `a` and `b`, by the product-to-sum rules.
    fn gram(&self, a: usize, b: usize) -> f64 {
        let (ja, jb) = (a / 2 + 1, b / 2 + 1);
        let sum = ja + jb;
        let diff = ja.abs_diff(jb);
        let signed = if ja >= jb {
            at(&self.s, diff)
        } else {
            -at(&self.s, diff)
        };
        let cd = at(&self.c, diff);
        let cs = at(&self.c, sum);
        let ss = at(&self.s, sum);
        match (a % 2 == 1, b % 2 == 1) {
            (false, false) => f64::midpoint(cd, cs),
            (true, true) => 0.5 * (cd - cs),
            (true, false) => f64::midpoint(ss, signed),
            (false, true) => 0.5 * (ss - signed),
        }
    }
}

/// The result of the weighted fit at one frequency.
struct Fit {
    power: f64,
    explained: f64,
    base: f64,
    /// The coefficients of the centred wave columns.
    beta: [f64; MAX_COLS],
    /// The weighted mean of each wave column (0 without a fitted mean).
    centre: [f64; MAX_COLS],
    /// The number of wave columns that the fit keeps.
    rank: usize,
}

fn fit(sums: &Sums, base: f64, options: LombScargle) -> Fit {
    let q = 2 * options.terms;
    let w = at(&sums.c, 0);
    let mut centre = [0.0; MAX_COLS];
    if options.fit_mean {
        for (a, m) in centre.iter_mut().enumerate().take(q) {
            *m = sums.column(a) / w;
        }
    }
    let mut gram = [0.0; MAX_COLS * MAX_COLS];
    for a in 0..q {
        for b in 0..q {
            let g = sums.gram(a, b) - w * at(&centre, a) * at(&centre, b);
            put(&mut gram, a * MAX_COLS + b, g);
        }
    }
    let mut l = [0.0; MAX_COLS * MAX_COLS];
    let mut dropped = [false; MAX_COLS];
    for i in 0..q {
        for j in 0..=i {
            let mut s = at(&gram, i * MAX_COLS + j);
            for k in 0..j {
                s -= at(&l, i * MAX_COLS + k) * at(&l, j * MAX_COLS + k);
            }
            if i == j {
                let diag = at(&gram, i * MAX_COLS + i);
                if s > PIVOT * diag && diag > 0.0 {
                    put(&mut l, i * MAX_COLS + i, libm::sqrt(s));
                } else {
                    put(&mut l, i * MAX_COLS + i, 1.0);
                    if let Some(d) = dropped.get_mut(i) {
                        *d = true;
                    }
                    for k in 0..i {
                        put(&mut l, i * MAX_COLS + k, 0.0);
                    }
                }
            } else if dropped.get(j).copied().unwrap_or(true) {
                put(&mut l, i * MAX_COLS + j, 0.0);
            } else {
                let v = s / at(&l, j * MAX_COLS + j);
                put(&mut l, i * MAX_COLS + j, v);
            }
        }
    }
    let mut z = [0.0; MAX_COLS];
    let mut explained = 0.0;
    let mut rank = 0;
    for i in 0..q {
        if dropped.get(i).copied().unwrap_or(true) {
            continue;
        }
        rank += 1;
        let mut s = sums.cross(i);
        for k in 0..i {
            s -= at(&l, i * MAX_COLS + k) * at(&z, k);
        }
        let zi = s / at(&l, i * MAX_COLS + i);
        put(&mut z, i, zi);
        explained += zi * zi;
    }
    let mut beta = [0.0; MAX_COLS];
    for i in (0..q).rev() {
        if dropped.get(i).copied().unwrap_or(true) {
            continue;
        }
        let mut s = at(&z, i);
        for k in (i + 1)..q {
            s -= at(&l, k * MAX_COLS + i) * at(&beta, k);
        }
        let v = s / at(&l, i * MAX_COLS + i);
        put(&mut beta, i, v);
    }
    Fit {
        power: (explained / base).clamp(0.0, 1.0),
        explained,
        base,
        beta,
        centre,
        rank,
    }
}

fn direct_sums<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    prep: &Prep,
    f: f64,
    terms: usize,
) -> Sums {
    let mut sums = Sums::new(0.0);
    for (j, tj) in t.iter().enumerate() {
        let w = weight(std_dev, j);
        let d = value(y, j) - prep.ybar;
        let tj = tj.to_f64();
        add(&mut sums.c, 0, w);
        for m in 1..=2 * terms {
            let (s, c) = libm::sincos(TAU * real(m) * f * tj);
            add(&mut sums.c, m, w * c);
            add(&mut sums.s, m, w * s);
            if m <= terms {
                add(&mut sums.yc, m, w * d * c);
                add(&mut sums.ys, m, w * d * s);
            }
        }
    }
    sums
}

/// Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.
///
/// The Lomb-Scargle power at each frequency, by weighted least squares.
///
/// `t` are the times, `y` the values and `std_dev` the standard uncertainty of each value
/// (one per sample, or one for all; each finite and above 0). The weights are `1 / std_dev^2`.
/// The model is described in the module text; the power is
/// `1 - chi2(waves) / chi2(no waves)`, from 0 to 1. `frequencies` are in cycles per unit of
/// `t`, finite and not negative, in any order. `power` has at least one entry for each frequency.
/// The sums use `f64` inside, so `f32` input costs no accuracy in the method. A column of the
/// model that the data cannot tell from the others (for example `cos` at frequency 0 with a
/// fitted mean) adds nothing to the power.
///
/// # How it fits
/// For many evenly spaced frequencies, [`lomb_scargle_fast`](fn@crate::lomb_scargle_fast) is faster. Judge a peak with [`false_alarm_probability`](fn@crate::false_alarm_probability). For errors, use [`lomb_scargle_u`](fn@crate::lomb_scargle_u). The method is [least-squares spectral analysis](https://en.wikipedia.org/wiki/Least-squares_spectral_analysis).
///
/// # Errors
/// An error names the argument: `options` (terms not from 1 to 4), `t`, `y` or `std_dev`
/// (wrong length, or fewer than `2 * terms + fit_mean + 1` samples), `std_dev` (a value that is
/// not finite or not above 0), `t`, `y` or `frequencies` (a value that is not finite, or a
/// negative frequency), `y` (no variance to explain) and `power` (too short). On an error
/// `power` is unchanged. No input makes the function panic.
///
/// Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{lomb_scargle, LombScargle};
/// let t: Vec<f64> = (0..20).map(|i| f64::from(i) * 0.37 + f64::from(i % 3) * 0.05).collect();
/// let y: Vec<f64> = t.iter().map(|v| 1.0 + (6.283185307179586 * 0.5 * v).sin()).collect();
/// let mut p = [0.0; 2];
/// lomb_scargle(&t, &y, &[0.1], &[0.5, 1.3], LombScargle { terms: 1, fit_mean: true }, &mut p)?;
/// assert!(p[0] > 0.99 && p[1] < p[0]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Lomb 1976 (formula; not read)
/// - Scargle 1982 (see-also; not read)
/// - Zechmeister and Kuerster 2009 (algorithm; not read)
/// - Method: `docs/methods/uneven.md#lomb_scargle`
/// - Gap: Lomb 1976, Scargle 1982 and Zechmeister and Kuerster 2009 were not read
pub fn lomb_scargle<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
    power: &mut [T],
) -> Result<(), Error> {
    let prep = prepare(t, y, std_dev, frequencies, options)?;
    check_power_len("power", frequencies.len(), power.len())?;
    // Check every result before the first write: an error leaves `power` unchanged.
    for f in frequencies {
        let sums = direct_sums(t, y, std_dev, &prep, f.to_f64(), options.terms);
        finite::<T>(fit(&sums, prep.base, options).power)?;
    }
    for (f, p) in frequencies.iter().zip(power.iter_mut()) {
        let sums = direct_sums(t, y, std_dev, &prep, f.to_f64(), options.terms);
        *p = finite(fit(&sums, prep.base, options).power)?;
    }
    Ok(())
}

/// Tells you how big the `scratch` buffer for [`lomb_scargle_fast`](fn@crate::lomb_scargle_fast) must be.
///
/// The workspace length, in `f64`, that [`lomb_scargle_fast`] needs for `count` frequencies.
///
/// # How it fits
/// Call it before [`lomb_scargle_fast`](fn@crate::lomb_scargle_fast) and give a buffer of that length.
///
/// # Errors
/// `frequencies` when `count` is below 2; `Overflow` when the length does not fit.
///
/// The result counts `f64` entries for either output type. This function does integer size arithmetic only.
/// The workspace size is the same for f32 and f64; no float result is rounded.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{fast_scratch_len, LombScargle};
/// let n = fast_scratch_len(10, LombScargle { terms: 1, fit_mean: true })?;
/// assert_eq!(n, 2 * 512 + 6 * 10);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/uneven.md#fast_scratch_len`
pub fn fast_scratch_len(count: usize, options: LombScargle) -> Result<usize, Error> {
    check_options(options)?;
    if count < 2 {
        return Err(invalid(
            "frequencies",
            "the fast method needs 2 frequencies",
        ));
    }
    let grid = spread::grid_len(count)?;
    count
        .checked_mul(6 * options.terms)
        .and_then(|blocks| blocks.checked_add(2 * grid))
        .ok_or_else(overflow)
}

/// The grid of the frequencies: the first one and the step.
fn even_grid<T: Float>(frequencies: &[T]) -> Result<(f64, f64), Error> {
    let k = frequencies.len();
    let first = frequencies.first().map_or(0.0, |f| f.to_f64());
    let last = frequencies.last().map_or(0.0, |f| f.to_f64());
    let step = (last - first) / real(k.saturating_sub(1).max(1));
    if !(step.is_finite() && step > 0.0) {
        return Err(invalid(
            "frequencies",
            "the frequencies must rise by an equal step",
        ));
    }
    let limit = 16.0 * T::EPSILON.to_f64() * step.max(last);
    for (i, f) in frequencies.iter().enumerate() {
        if (f.to_f64() - (first + real(i) * step)).abs() > limit {
            return Err(invalid(
                "frequencies",
                "the frequencies must rise by an equal step",
            ));
        }
    }
    Ok((first, step))
}

/// Gives the same result as [`lomb_scargle`](fn@crate::lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.
///
/// The Lomb-Scargle power by a fast method for evenly spaced frequencies.
///
/// The f64 result agrees with [`lomb_scargle`] to about `1e-10` for well-posed input. The method
/// spreads the weighted samples on a periodic grid with its own private code, applies an FFT,
/// and builds the least-squares sums of every harmonic from them. `frequencies` must rise by
/// an equal step (to 16 times the machine epsilon of the type, relative to the larger of the step and the last one), at least 2 of them. `scratch` needs
/// [`fast_scratch_len`] entries; its content on return is not defined. The cost is
/// `O(samples + frequencies * log frequencies)` for each harmonic, against
/// `O(samples * frequencies)` for the direct method.
///
/// # How it fits
/// Get the buffer size from [`fast_scratch_len`](fn@crate::fast_scratch_len). The direct method [`lomb_scargle`](fn@crate::lomb_scargle) accepts any list of frequencies. The method is a [non-uniform fast Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform).
///
/// # Errors
/// The errors of [`lomb_scargle`]; `frequencies` when they are not evenly spaced; `scratch`
/// when it is too short. On an error `power` is unchanged.
///
/// Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{fast_scratch_len, lomb_scargle_fast, LombScargle};
/// let t: Vec<f64> = (0..20).map(|i| f64::from(i) * 0.37 + f64::from(i % 3) * 0.05).collect();
/// let y: Vec<f64> = t.iter().map(|v| 1.0 + (6.283185307179586 * 0.5 * v).sin()).collect();
/// let freqs = [0.25, 0.5, 0.75, 1.0];
/// let o = LombScargle { terms: 1, fit_mean: true };
/// let mut p = [0.0; 4];
/// let mut scratch = vec![0.0; fast_scratch_len(4, o)?];
/// lomb_scargle_fast(&t, &y, &[0.1], &freqs, o, &mut p, &mut scratch)?;
/// assert!(p[1] > 0.99);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Zechmeister and Kuerster 2009 (algorithm; not read)
/// - Method: `docs/methods/uneven.md#lomb_scargle_fast`
/// - Gap: Zechmeister and Kuerster 2009 was not read; the spreading method has no source that was read
pub fn lomb_scargle_fast<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
    power: &mut [T],
    scratch: &mut [f64],
) -> Result<(), Error> {
    let prep = prepare(t, y, std_dev, frequencies, options)?;
    let count = frequencies.len();
    let needed = fast_scratch_len(count, options)?;
    check_power_len("power", count, power.len())?;
    let (first, step) = even_grid(frequencies)?;
    check_power_len("scratch", needed, scratch.len())?;
    let grid = spread::grid_len(count)?;
    let (grids, rest) = scratch.split_at_mut(2 * grid);
    let (gre, gim) = grids.split_at_mut(grid);
    let t0 = t.iter().map(|v| v.to_f64()).fold(f64::INFINITY, f64::min);
    let terms = options.terms;
    for block in 0..3 * terms {
        let chunk = rest
            .get_mut(block * 2 * count..(block + 1) * 2 * count)
            .ok_or_else(overflow)?;
        let (ore, oim) = chunk.split_at_mut(count);
        let multiple = if block < 2 * terms {
            block + 1
        } else {
            block - 2 * terms + 1
        };
        let with_y = block >= 2 * terms;
        let coeff = |j: usize| {
            let w = weight(std_dev, j);
            if with_y {
                w * (value(y, j) - prep.ybar)
            } else {
                w
            }
        };
        let m = real(multiple);
        spread::transform(
            t,
            t0,
            coeff,
            (m * first, m * step),
            (&mut *gre, &mut *gim),
            (ore, oim),
        );
    }
    for k in 0..count {
        finite::<T>(fit(&fast_sums(rest, count, k, &prep, terms), prep.base, options).power)?;
    }
    for (k, p) in power.iter_mut().enumerate().take(count) {
        *p = finite(fit(&fast_sums(rest, count, k, &prep, terms), prep.base, options).power)?;
    }
    Ok(())
}

/// The sums at frequency number `k` from the transforms that [`lomb_scargle_fast`] made.
fn fast_sums(rest: &[f64], count: usize, k: usize, prep: &Prep, terms: usize) -> Sums {
    let mut sums = Sums::new(prep.total);
    for m in 1..=2 * terms {
        let base = (m - 1) * 2 * count;
        put(&mut sums.c, m, at(rest, base + k));
        put(&mut sums.s, m, at(rest, base + count + k));
    }
    for j in 1..=terms {
        let base = (2 * terms + j - 1) * 2 * count;
        put(&mut sums.yc, j, at(rest, base + k));
        put(&mut sums.ys, j, at(rest, base + count + k));
    }
    sums
}

/// The first-derivative standard uncertainty of the power at one frequency.
fn derivative_std<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    prep: &Prep,
    f: f64,
    options: LombScargle,
    result: &Fit,
) -> f64 {
    let q = 2 * options.terms;
    let residual = (result.base - result.explained).max(0.0);
    let mut variance = 0.0;
    for (j, tj) in t.iter().enumerate() {
        let s = sigma(std_dev, j);
        let w = 1.0 / (s * s);
        let yc = value(y, j) - prep.ybar;
        let tj = tj.to_f64();
        let mut model = 0.0;
        for a in 0..q {
            let (sin, cos) = libm::sincos(TAU * real(a / 2 + 1) * f * tj);
            let phi = if a % 2 == 0 { cos } else { sin };
            model += at(&result.beta, a) * (phi - at(&result.centre, a));
        }
        let d_residual = 2.0 * w * (yc - model);
        let d_base = 2.0 * w * yc;
        let slope = (residual * d_base - result.base * d_residual) / (result.base * result.base);
        variance += slope * slope * s * s;
    }
    libm::sqrt(variance)
}

/// Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.
///
/// The Lomb-Scargle power with its uncertainty and its noise bias.
///
/// `std_dev` gives both the weights (as in [`lomb_scargle`], so each value is above 0) and the
/// independent standard uncertainty of each sample. The power is not linear in `y`, so the
/// uncertainty is a first-order result: the derivative of `1 - chi2(waves) / chi2(no waves)`
/// with respect to each `y`, with the weights and the model columns held, which is exact for
/// the least-squares minimum. A power near 0 has no symmetric uncertainty: the power is never
/// below 0, so the interval `power +- std_dev` is not valid there. The bias is the mean power
/// of pure noise, `rank / (samples - fit_mean)`, where `rank` is the number of wave columns
/// that the fit keeps. It is returned and not subtracted. The power has the same bits as
/// [`lomb_scargle`].
///
/// # How it fits
/// It is the error-carrying form of [`lomb_scargle`](fn@crate::lomb_scargle). Test a peak with [`false_alarm_probability`](fn@crate::false_alarm_probability). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`lomb_scargle`]; `uncertainty.std_dev` or `uncertainty.bias` when too short.
/// After an `Overflow` error the outputs are not defined.
///
/// Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{lomb_scargle_u, LombScargle, LombScargleUncertainty};
/// let t: Vec<f64> = (0..20).map(|i| f64::from(i) * 0.37 + f64::from(i % 3) * 0.05).collect();
/// let y: Vec<f64> = t.iter().map(|v| 1.0 + (6.283185307179586 * 0.5 * v).sin()).collect();
/// let (mut p, mut u, mut b) = ([0.0], [0.0], [0.0]);
/// let o = LombScargle { terms: 1, fit_mean: true };
/// lomb_scargle_u(&t, &y, &[0.5], &[0.5], o, &mut p,
///     LombScargleUncertainty { std_dev: &mut u, bias: &mut b })?;
/// assert!(u[0] > 0.0 && (b[0] - 2.0 / 19.0).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `lomb_scargle`; see its references.
/// - Gap: same as `lomb_scargle`, which has a gap
pub fn lomb_scargle_u<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    frequencies: &[T],
    options: LombScargle,
    power: &mut [T],
    uncertainty: LombScargleUncertainty<'_, T>,
) -> Result<(), Error> {
    let prep = prepare(t, y, std_dev, frequencies, options)?;
    let count = frequencies.len();
    check_power_len("power", count, power.len())?;
    let LombScargleUncertainty {
        std_dev: ustd,
        bias,
    } = uncertainty;
    check_power_len("uncertainty.std_dev", count, ustd.len())?;
    check_power_len("uncertainty.bias", count, bias.len())?;
    let dof = real(t.len()) - real(mean_columns(options));
    let outputs = power.iter_mut().zip(ustd.iter_mut()).zip(bias.iter_mut());
    for (f, ((p, u), b)) in frequencies.iter().zip(outputs) {
        let f = f.to_f64();
        let sums = direct_sums(t, y, std_dev, &prep, f, options.terms);
        let result = fit(&sums, prep.base, options);
        let spread = derivative_std(t, y, std_dev, &prep, f, options, &result);
        *p = finite(result.power)?;
        *u = finite(spread)?;
        *b = finite(real(result.rank) / dof)?;
    }
    Ok(())
}

/// The regularised incomplete beta function `I_x(a, b)` for `a, b > 0` and `0 <= x <= 1`.
fn inc_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let front = libm::exp(
        libm::lgamma(a + b) - libm::lgamma(a) - libm::lgamma(b)
            + a * libm::log(x)
            + b * libm::log(1.0 - x),
    );
    if x < (a + 1.0) / (a + b + 2.0) {
        front * beta_fraction(x, a, b) / a
    } else {
        1.0 - front * beta_fraction(1.0 - x, b, a) / b
    }
}

/// The continued fraction of the incomplete beta function (modified Lentz method).
fn beta_fraction(x: f64, a: f64, b: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let guard = |v: f64| if v.abs() < TINY { TINY } else { v };
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 / guard(1.0 - qab * x / qap);
    let mut h = d;
    for i in 1..=500_u32 {
        let m = f64::from(i);
        let m2 = 2.0 * m;
        let even = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 / guard(1.0 + even * d);
        c = guard(1.0 + even / c);
        h *= d * c;
        let odd = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 / guard(1.0 + odd * d);
        c = guard(1.0 + odd / c);
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 1e-16 {
            break;
        }
    }
    h
}

/// Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.
///
/// The probability that noise alone gives a power at one frequency of `power` or more.
///
/// For Gaussian noise the power at one fixed frequency follows a beta distribution with
/// `terms` and `(samples - fit_mean - 2 * terms) / 2` as its shape numbers. The result is the
/// upper tail of that distribution. It is for one frequency chosen before the data are seen.
/// To search a band, count the independent frequencies `M`, about the band width times the time
/// span `max(t) - min(t)` (at least 1), and use `1 - (1 - p)^M`, which is `M p` for small `p`.
///
/// # How it fits
/// Use it on a peak from [`lomb_scargle`](fn@crate::lomb_scargle) or [`lomb_scargle_fast`](fn@crate::lomb_scargle_fast). The result is a [p-value](https://en.wikipedia.org/wiki/P-value) from a [beta distribution](https://en.wikipedia.org/wiki/Beta_distribution).
///
/// # Errors
/// `power` when it is not finite or not in 0 to 1; `options` when `terms` is not from 1 to 4;
/// `samples` when it is not above `2 * terms + fit_mean`.
///
/// Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{false_alarm_probability, LombScargle};
/// let o = LombScargle { terms: 1, fit_mean: true };
/// // One term: the tail is (1 - power)^((samples - 3) / 2).
/// let p = false_alarm_probability(0.5_f64, 11, o)?;
/// assert!((p - 0.5_f64.powi(4)).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Method: `docs/methods/uneven.md#false_alarm_probability`
/// - Gap: no source was read and no full derivation is written
pub fn false_alarm_probability<T: Float>(
    power: T,
    samples: usize,
    options: LombScargle,
) -> Result<T, Error> {
    check_options(options)?;
    let p = power.to_f64();
    if !(power.is_finite() && (0.0..=1.0).contains(&p)) {
        return Err(invalid("power", "the power must be from 0 to 1"));
    }
    let used = 2 * options.terms + mean_columns(options);
    if samples <= used {
        return Err(Error::Length {
            name: "samples",
            expected: used + 1,
            found: samples,
        });
    }
    let a = real(options.terms);
    let b = (real(samples) - real(used)) / 2.0;
    finite(inc_beta(1.0 - p, b, a))
}

#[rustfmt::skip]
#[path = "generated/uneven.rs"]
mod forms;
pub use forms::*;

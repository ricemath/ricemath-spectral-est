//! Batch calls: one call for a whole table of lags or frequencies.
//!
//! Each `_batch` function takes one slice of inputs and writes into a result slice of the caller.
//! It does not allocate. Each element has the bits of the plain function: the plain function is the
//! definition of the result. An element with an invalid input gets NaN; the call goes on and
//! returns the first such index with the error of the plain function.

use crate::Error;
use crate::drw::{DampedRandomWalk, drw_covariance, drw_power, drw_structure_function};

/// The first element that failed: its index and the error of the plain function.
pub type FirstFailure = Option<(usize, Error)>;

fn run(
    name: &'static str,
    x: &[f64],
    out: &mut [f64],
    f: impl Fn(f64) -> Result<f64, Error>,
) -> Result<FirstFailure, Error> {
    if out.len() != x.len() {
        return Err(Error::Length {
            name,
            expected: x.len(),
            found: out.len(),
        });
    }
    let mut first = None;
    for (i, (slot, &v)) in out.iter_mut().zip(x).enumerate() {
        match f(v) {
            Ok(r) => *slot = r,
            Err(e) => {
                *slot = f64::NAN;
                if first.is_none() {
                    first = Some((i, e));
                }
            }
        }
    }
    Ok(first)
}

/// [`drw_covariance`] for each lag of `lags`, written to `out`.
///
/// # Errors
/// [`Error::Length`] when `out` and `lags` differ in length. An invalid element gives NaN in `out`
/// and the first such index with its error in the `Ok` value.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::batch::drw_covariance_batch;
/// use ricemath_spectral_est::drw::DampedRandomWalk;
/// let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
/// let mut out = [0.0; 2];
/// let bad = drw_covariance_batch(&[0.0, f64::NAN], walk, &mut out)?;
/// assert_eq!(out[0], 4.0);
/// assert!(out[1].is_nan());
/// assert_eq!(bad.map(|b| b.0), Some(1));
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `drw_covariance`; see its references.
/// - Method: `docs/methods/batch.md#drw_covariance_batch`
pub fn drw_covariance_batch(
    lags: &[f64],
    walk: DampedRandomWalk<f64>,
    out: &mut [f64],
) -> Result<FirstFailure, Error> {
    run("out", lags, out, |l| drw_covariance(l, walk))
}

/// [`drw_structure_function`] for each lag of `lags`, written to `out`.
///
/// # Errors
/// As [`drw_covariance_batch`].
///
/// # Examples
/// ```
/// use ricemath_spectral_est::batch::drw_structure_function_batch;
/// use ricemath_spectral_est::drw::DampedRandomWalk;
/// let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
/// let mut out = [1.0; 1];
/// assert!(drw_structure_function_batch(&[0.0], walk, &mut out)?.is_none());
/// assert_eq!(out[0], 0.0);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `drw_structure_function`; see its references.
/// - Method: `docs/methods/batch.md#drw_structure_function_batch`
pub fn drw_structure_function_batch(
    lags: &[f64],
    walk: DampedRandomWalk<f64>,
    out: &mut [f64],
) -> Result<FirstFailure, Error> {
    run("out", lags, out, |l| drw_structure_function(l, walk))
}

/// [`drw_power`] for each frequency of `frequencies`, written to `out`.
///
/// # Errors
/// As [`drw_covariance_batch`].
///
/// # Examples
/// ```
/// use ricemath_spectral_est::batch::drw_power_batch;
/// use ricemath_spectral_est::drw::DampedRandomWalk;
/// let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
/// let mut out = [0.0; 1];
/// assert!(drw_power_batch(&[0.1], walk, &mut out)?.is_none());
/// assert!(out[0] > 0.0);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `drw_power`; see its references.
/// - Method: `docs/methods/batch.md#drw_power_batch`
pub fn drw_power_batch(
    frequencies: &[f64],
    walk: DampedRandomWalk<f64>,
    out: &mut [f64],
) -> Result<FirstFailure, Error> {
    run("out", frequencies, out, |f| drw_power(f, walk))
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;

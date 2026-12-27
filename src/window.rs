//! Windows that are a short sum of cosines.

use crate::{Error, Float};

/// A window that is a sum of at most five cosines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CosineWindow {
    /// All values are 1.
    Rectangular,
    /// 0.5, 0.5.
    Hann,
    /// 0.54, 0.46.
    Hamming,
    /// 0.42, 0.5, 0.08.
    Blackman,
    /// The four-term window of Harris with side lobes below -92 dB.
    BlackmanHarris,
    /// The five-term window with a flat top, for the reading of amplitudes.
    FlatTop,
}

/// The two forms of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symmetry {
    /// The first and the last value are equal: for the design of filters.
    Symmetric,
    /// The symmetric window of one more point without its last value: for spectra.
    Periodic,
}

impl CosineWindow {
    /// The size of each cosine term; the signs change from term to term.
    const fn terms(self) -> &'static [f64] {
        match self {
            Self::Rectangular => &[1.0],
            Self::Hann => &[0.5, 0.5],
            Self::Hamming => &[0.54, 0.46],
            Self::Blackman => &[0.42, 0.5, 0.08],
            Self::BlackmanHarris => &[0.35875, 0.48829, 0.14128, 0.01168],
            Self::FlatTop => &[
                0.215_578_95,
                0.416_631_58,
                0.277_263_158,
                0.083_578_947,
                0.006_947_368,
            ],
        }
    }
}

/// Fills a buffer with a window made from a short sum of cosines, such as the Hann or the Hamming window. Use it to get the `window` argument of [`welch`](fn@crate::welch) or [`stft`](fn@crate::stft).
///
/// Writes the window with `out.len()` points: `sum over j of (-1)^j a_j cos(2 pi j i / m)`, where
/// `m` is `out.len() - 1` for the symmetric form and `out.len()` for the periodic form.
///
/// A window of one point is 1. The two halves of a symmetric window have the same bits.
///
/// # How it fits
/// Measure the window with [`coherent_gain`](fn@crate::coherent_gain) and [`noise_bandwidth`](fn@crate::noise_bandwidth). For a window with a tunable side-lobe level, use [`kaiser`](fn@crate::kaiser). See also the [window function](https://en.wikipedia.org/wiki/Window_function) article.
///
/// # Errors
/// [`Error::Length`] when `out` is empty or has more than `2^32 - 1` items.
///
/// Window weights have no unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{CosineWindow, Symmetry, cosine_window};
/// let mut w = [0.0; 4];
/// cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut w)?;
/// assert_eq!(w, [0.0, 0.5, 1.0, 0.5]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Harris 1978 (constants; not read)
/// - Method: `docs/methods/window.md#cosine_window`
/// - Gap: Harris 1978 was not read; the coefficients have no source that was read
pub fn cosine_window<T: Float>(
    window: CosineWindow,
    symmetry: Symmetry,
    out: &mut [T],
) -> Result<(), Error> {
    let n = out.len();
    if n == 0 || u32::try_from(n).is_err() {
        return Err(Error::Length {
            name: "out",
            expected: 1,
            found: n,
        });
    }
    let period = match symmetry {
        Symmetry::Symmetric => n - 1,
        Symmetry::Periodic => n,
    };
    let real = |i: usize| f64::from(u32::try_from(i).unwrap_or(u32::MAX));
    for (i, to) in out.iter_mut().enumerate() {
        // The distance from the middle keeps both halves equal and the angle small.
        let from_middle = (2 * i).abs_diff(period);
        let turns = real(from_middle) / (2.0 * real(period.max(1)));
        let mut sum = 0.0;
        for (j, a) in window.terms().iter().enumerate() {
            sum += a * libm::cos(core::f64::consts::TAU * real(j) * turns);
        }
        *to = T::from_f64(if n == 1 { 1.0 } else { sum });
    }
    Ok(())
}

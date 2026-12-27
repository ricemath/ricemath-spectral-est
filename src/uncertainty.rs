//! The uncertainty of a complex output, and the step from there to amplitude and phase.

use crate::{Complex, Error, Float};

/// The variances of the two parts of a complex value, and their covariance.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct ComplexVariance<T> {
    /// The variance of the real part.
    pub re: T,
    /// The variance of the imaginary part.
    pub im: T,
    /// The covariance of the real and the imaginary part.
    pub covariance: T,
}

impl<T: Float> ComplexVariance<T> {
    /// No uncertainty.
    pub const ZERO: Self = Self {
        re: T::ZERO,
        im: T::ZERO,
        covariance: T::ZERO,
    };
}

/// Amplitude and phase with their standard uncertainties.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Polar<T> {
    /// The absolute value.
    pub amplitude: T,
    /// The standard uncertainty of `amplitude`.
    pub amplitude_std_dev: T,
    /// The angle in radians, from `-pi` to `pi`.
    pub phase: T,
    /// The standard uncertainty of `phase` in radians.
    pub phase_std_dev: T,
}

/// Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.
///
/// The amplitude and the phase of `value` with their standard uncertainties, by the first
/// derivative.
///
/// # How it fits
/// Take the value and the variance from [`stft_u`](fn@crate::stft_u) or [`analytic_signal_u`](fn@crate::analytic_signal_u). The method is [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// [`Error::InvalidInput`] when `value` or `variance` is not finite, when a variance is
/// negative, and when `value` is zero within its uncertainty: its squared amplitude is not above
/// the largest variance in any direction, so the phase has no meaning.
///
/// Amplitude and its standard uncertainty have the sample unit. Phase and its standard uncertainty are in radians.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{Complex, ComplexVariance, polar};
/// let variance = ComplexVariance { re: 0.01, im: 0.01, covariance: 0.0 };
/// let p = polar(Complex::new(3.0, 4.0), variance)?;
/// assert_eq!((p.amplitude, p.amplitude_std_dev), (5.0, 0.1));
/// assert!(polar(Complex::new(0.01, 0.0), variance).is_err());
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The derived is written in the method section.
/// - Method: `docs/methods/uncertainty.md#polar`
pub fn polar<T: Float>(value: Complex<T>, variance: ComplexVariance<T>) -> Result<Polar<T>, Error> {
    let ComplexVariance { re, im, covariance } = variance;
    if !(value.re.is_finite() && value.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "value",
            reason: "must be finite",
        });
    }
    let sizes = [re, im];
    if !(sizes.iter().all(|v| v.is_finite() && *v >= T::ZERO) && covariance.is_finite()) {
        return Err(Error::InvalidInput {
            name: "variance",
            reason: "must be finite and not negative",
        });
    }
    let half = T::from_f64(0.5);
    let largest = (re + im) * half + ((re - im) * half).hypot(covariance);
    let amplitude = value.re.hypot(value.im);
    if amplitude * amplitude <= largest {
        return Err(Error::InvalidInput {
            name: "value",
            reason: "is zero within its uncertainty",
        });
    }
    let (cos, sin) = (value.re / amplitude, value.im / amplitude);
    let cross = cos * sin * covariance * T::from_f64(2.0);
    let along = cos * cos * re + sin * sin * im + cross;
    let across = sin * sin * re + cos * cos * im - cross;
    let root = |v: T| if v > T::ZERO { v.sqrt() } else { T::ZERO };
    Ok(Polar {
        amplitude,
        amplitude_std_dev: root(along),
        phase: value.im.atan2(value.re),
        phase_std_dev: root(across) / amplitude,
    })
}

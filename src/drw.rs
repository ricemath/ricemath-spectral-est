//! The damped random walk (the CAR(1) process): covariance, structure function, power spectrum,
//! the exact likelihood of an uneven light curve, the best mean and an exact simulation.
//!
//! All functions compute in `f64` and return `T`. Each parameter is an argument. Times and lags
//! have one unit (`t_unit`); frequencies are in cycles for each `t_unit`; values `y` have the unit
//! of the process.
//!
//! # The three amplitudes
//! Papers use three amplitudes for the same process. `std_dev` is the long-term standard
//! deviation `sigma`. Convert with the two constructors.
//!
//! | Name | Symbol | Unit | Relation to `std_dev` | Constructor |
//! |---|---|---|---|---|
//! | long-term standard deviation | `sigma` | `y` | `sigma` | `DampedRandomWalk { std_dev, tau }` |
//! | driving amplitude | `sigma_hat` | `y` / sqrt(`t_unit`) | `sigma_hat sqrt(tau / 2)` | [`DampedRandomWalk::from_driving_amplitude`] |
//! | structure function at infinity | `SF_inf` | `y` | `SF_inf / sqrt(2)` | [`DampedRandomWalk::from_sf_infinity`] |
//!
//! # Sources
//! The covariance `sigma^2 exp(-|lag| / tau)` and the power `2 sigma_hat^2 tau^2 / (1 + (2 pi tau f)^2)`
//! are Eq. 1 and 2 of Kelly, Bechtold & Siemiginowska 2009 (arXiv:0903.5315, `read: direct`);
//! with `sigma^2 = tau sigma_hat^2 / 2` this is the one-sided density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`.
//! The likelihood recursion is Eq. 6 to 12 of the same paper. The exact simulation step and
//! `SF_inf = sqrt(2) sigma` are in Section 2.6 of Kozlowski 2016 (arXiv:1604.05858, `read: direct`).
//! The bending and the broken power law are derived from their definitions (`read: none`,
//! `locator: missing`).

use num_core::measured::{Measured, MeasuredFloat, Uncertain};

use crate::{Error, Float};

/// A damped random walk with the long-term standard deviation `std_dev` and the damping time
/// `tau`. Both must be finite and above 0; each function checks them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DampedRandomWalk<T> {
    /// The long-term standard deviation `sigma`, in the unit of `y`.
    pub std_dev: T,
    /// The damping time, in the unit of the sample times.
    pub tau: T,
}

/// The best constant mean of a light curve for a given walk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrwMean<T> {
    /// The generalized least-squares mean `1^T C^-1 y / 1^T C^-1 1`.
    pub mean: T,
    /// The standard error of `mean`, `1 / sqrt(1^T C^-1 1)`.
    pub std_err: T,
    /// The log-likelihood at `mean`.
    pub log_likelihood: T,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The value, or the overflow error of `function` when an exact overflow made it NaN.
fn not_nan(function: &'static str, value: f64) -> Result<f64, Error> {
    if value.is_nan() {
        Err(Error::Overflow { function })
    } else {
        Ok(value)
    }
}

fn positive(name: &'static str, v: f64) -> Result<f64, Error> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite and above 0"))
    }
}

fn non_negative(name: &'static str, v: f64) -> Result<f64, Error> {
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite and not negative"))
    }
}

impl<T: Float> DampedRandomWalk<T> {
    /// The walk from the driving amplitude `sigma_hat` (Kelly et al. 2009): `std_dev = sigma_hat
    /// sqrt(tau / 2)`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] when `sigma_hat` or `tau` is not finite and above 0.
    ///
    /// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
    ///
    /// For f32, input rounding is retained and outputs are rounded to f32.
    /// The f64 form retains f64 precision. Buffer sizes follow the rules above.
    ///
    /// # Examples
    /// ```
    /// use ricemath_spectral_est::drw::DampedRandomWalk;
    /// let walk = DampedRandomWalk::from_driving_amplitude(0.5f64, 8.0)?;
    /// assert!((walk.std_dev - 1.0).abs() < 1e-15);
    /// assert!(DampedRandomWalk::from_driving_amplitude(0.0f64, 8.0).is_err());
    /// # Ok::<(), ricemath_spectral_est::Error>(())
    /// ```
    ///
    /// # References
    /// - Kelly et al. 2009, Eq. 1 and 2 (formula; read directly)
    /// - Method: `docs/methods/drw.md#dampedrandomwalkfrom_driving_amplitude`
    pub fn from_driving_amplitude(sigma_hat: T, tau: T) -> Result<Self, Error> {
        let s = positive("sigma_hat", sigma_hat.to_f64())?;
        let tau64 = positive("tau", tau.to_f64())?;
        Ok(Self {
            std_dev: T::from_f64(s * libm::sqrt(tau64 / 2.0)),
            tau,
        })
    }

    /// The walk from the structure function at infinity: `std_dev = sf_infinity / sqrt(2)`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] when `sf_infinity` or `tau` is not finite and above 0.
    ///
    /// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
    ///
    /// For f32, input rounding is retained and outputs are rounded to f32.
    /// The f64 form retains f64 precision. Buffer sizes follow the rules above.
    ///
    /// # Examples
    /// ```
    /// use ricemath_spectral_est::drw::DampedRandomWalk;
    /// let walk = DampedRandomWalk::from_sf_infinity(2.0f64, 3.0)?;
    /// assert!((walk.std_dev - 2.0f64.sqrt()).abs() < 1e-15);
    /// assert!(DampedRandomWalk::from_sf_infinity(1.0f64, -1.0).is_err());
    /// # Ok::<(), ricemath_spectral_est::Error>(())
    /// ```
    ///
    /// # References
    /// - Kozlowski 2016, Section 2.6 (formula; read directly)
    /// - Method: `docs/methods/drw.md#dampedrandomwalkfrom_sf_infinity`
    pub fn from_sf_infinity(sf_infinity: T, tau: T) -> Result<Self, Error> {
        let s = positive("sf_infinity", sf_infinity.to_f64())?;
        positive("tau", tau.to_f64())?;
        Ok(Self {
            std_dev: T::from_f64(s / core::f64::consts::SQRT_2),
            tau,
        })
    }

    fn parts(&self) -> Result<(f64, f64), Error> {
        Ok((
            positive("walk.std_dev", self.std_dev.to_f64())?,
            positive("walk.tau", self.tau.to_f64())?,
        ))
    }
}

fn lag_of<T: Float>(lag: T) -> Result<f64, Error> {
    let l = lag.to_f64();
    if l.is_finite() {
        Ok(libm::fabs(l))
    } else {
        Err(invalid("lag", "must be finite"))
    }
}

fn freq_of<T: Float>(frequency: T) -> Result<f64, Error> {
    non_negative("frequency", frequency.to_f64())
}

/// The covariance `sigma^2 exp(-|lag| / tau)` of the walk (Kelly et al. 2009, Eq. 1).
///
/// Unit: the square of the unit of `y`. `lag` is in the unit of the sample times.
///
/// # Errors
/// [`Error::InvalidInput`] when `lag` is not finite, or the walk is not valid.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_covariance};
/// let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
/// assert_eq!(drw_covariance(0.0, walk)?, 4.0);
/// assert!((drw_covariance(10.0, walk)? - 4.0 / core::f64::consts::E).abs() < 1e-15);
/// assert!(drw_covariance(f64::NAN, walk).is_err());
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Kelly et al. 2009, Eq. 1 (formula; read directly)
/// - Method: `docs/methods/drw.md#drw_covariance`
pub fn drw_covariance<T: Float>(lag: T, walk: DampedRandomWalk<T>) -> Result<T, Error> {
    let l = lag_of(lag)?;
    let (s, tau) = walk.parts()?;
    Ok(T::from_f64(not_nan(
        "drw_covariance",
        s * s * libm::exp(-l / tau),
    )?))
}

/// [`drw_covariance`] with the first-order standard uncertainty from those of `std_dev` and
/// `tau` (independent, 0 or more). Returns `(value, standard uncertainty)`.
///
/// # Errors
/// As [`drw_covariance`]; also when an uncertainty is negative or not finite.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_covariance_u};
/// let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
/// let (c, u) = drw_covariance_u(0.0, walk, 0.1, 1.0)?;
/// assert_eq!(c, 4.0);
/// assert!((u - 0.4).abs() < 1e-15);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `drw_covariance`; see its references.
pub fn drw_covariance_u<T: Float>(
    lag: T,
    walk: DampedRandomWalk<T>,
    std_dev_u: T,
    tau_u: T,
) -> Result<(T, T), Error> {
    let l = lag_of(lag)?;
    let (s, tau) = walk.parts()?;
    let (us, ut) = uncertainties(std_dev_u, tau_u)?;
    let e = libm::exp(-l / tau);
    let ds = 2.0 * s * e;
    let dt = s * s * e * l / (tau * tau);
    Ok((
        T::from_f64(s * s * e),
        T::from_f64(libm::hypot(ds * us, dt * ut)),
    ))
}

fn uncertainties<T: Float>(std_dev_u: T, tau_u: T) -> Result<(f64, f64), Error> {
    Ok((
        non_negative("std_dev_u", std_dev_u.to_f64())?,
        non_negative("tau_u", tau_u.to_f64())?,
    ))
}

/// The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))` of the walk.
///
/// It is the root of the noise-free result of
/// [`structure_function`](crate::lightcurve::structure_function). The factor `1 - exp(-x)` uses
/// `expm1`, so a short lag keeps its accuracy. Unit: the unit of `y`.
///
/// # Errors
/// [`Error::InvalidInput`] when `lag` is not finite, or the walk is not valid.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_structure_function};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 5.0 };
/// assert_eq!(drw_structure_function(0.0, walk)?, 0.0);
/// assert!((drw_structure_function(1e9, walk)? - 2.0f64.sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Kelly et al. 2009, Eq. 1 (formula; read directly)
/// - Kozlowski 2016, Section 2.6 (see-also; read directly)
/// - Method: `docs/methods/drw.md#drw_structure_function`
pub fn drw_structure_function<T: Float>(lag: T, walk: DampedRandomWalk<T>) -> Result<T, Error> {
    let l = lag_of(lag)?;
    let (s, tau) = walk.parts()?;
    Ok(T::from_f64(not_nan(
        "drw_structure_function",
        core::f64::consts::SQRT_2 * s * libm::sqrt(-libm::expm1(-l / tau)),
    )?))
}

/// [`drw_structure_function`] with the first-order standard uncertainty from those of `std_dev`
/// and `tau` (independent, 0 or more). At lag 0 the value and the uncertainty are 0.
///
/// # Errors
/// As [`drw_structure_function`]; also when an uncertainty is negative or not finite.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_structure_function_u};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 5.0 };
/// assert_eq!(drw_structure_function_u(0.0, walk, 0.1, 0.5)?, (0.0, 0.0));
/// let (v, u) = drw_structure_function_u(5.0, walk, 0.1, 0.0)?;
/// assert!((u / v - 0.1).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `drw_structure_function`; see its references.
pub fn drw_structure_function_u<T: Float>(
    lag: T,
    walk: DampedRandomWalk<T>,
    std_dev_u: T,
    tau_u: T,
) -> Result<(T, T), Error> {
    let l = lag_of(lag)?;
    let (s, tau) = walk.parts()?;
    let (us, ut) = uncertainties(std_dev_u, tau_u)?;
    let u = -libm::expm1(-l / tau);
    if u == 0.0 {
        return Ok((T::ZERO, T::ZERO));
    }
    let root = libm::sqrt(u);
    let r2 = core::f64::consts::SQRT_2;
    let ds = r2 * root;
    let dt = -r2 * s * libm::exp(-l / tau) * l / (tau * tau) / (2.0 * root);
    Ok((
        T::from_f64(r2 * s * root),
        T::from_f64(libm::hypot(ds * us, dt * ut)),
    ))
}

/// The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)` of the walk
/// (Kelly et al. 2009, Eq. 2).
///
/// `frequency` is 0 or more, in cycles for each time unit. The unit is `y^2` times the time
/// unit. It has the scaling of [`Scaling::Density`](crate::Scaling::Density): its integral over
/// all positive frequencies is `sigma^2`.
///
/// # Errors
/// [`Error::InvalidInput`] when `frequency` is negative or not finite, or the walk is not valid.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_power};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 2.0 };
/// assert_eq!(drw_power(0.0, walk)?, 8.0);
/// assert!(drw_power(-1.0, walk).is_err());
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Kelly et al. 2009, Eq. 2 (formula; read directly)
/// - Method: `docs/methods/drw.md#drw_power`
pub fn drw_power<T: Float>(frequency: T, walk: DampedRandomWalk<T>) -> Result<T, Error> {
    let f = freq_of(frequency)?;
    let (s, tau) = walk.parts()?;
    let a = core::f64::consts::TAU * tau * f;
    Ok(T::from_f64(not_nan(
        "drw_power",
        4.0 * s * s * tau / (1.0 + a * a),
    )?))
}

/// [`drw_power`] with the first-order standard uncertainty from those of `std_dev` and `tau`
/// (independent, 0 or more).
///
/// # Errors
/// As [`drw_power`]; also when an uncertainty is negative or not finite.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_power_u};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 2.0 };
/// let (p, u) = drw_power_u(0.0, walk, 0.1, 0.0)?;
/// assert_eq!(p, 8.0);
/// assert!((u - 1.6).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `drw_power`; see its references.
pub fn drw_power_u<T: Float>(
    frequency: T,
    walk: DampedRandomWalk<T>,
    std_dev_u: T,
    tau_u: T,
) -> Result<(T, T), Error> {
    let f = freq_of(frequency)?;
    let (s, tau) = walk.parts()?;
    let (us, ut) = uncertainties(std_dev_u, tau_u)?;
    let a = core::f64::consts::TAU * tau * f;
    let d = 1.0 + a * a;
    let ds = 8.0 * s * tau / d;
    let dt = 4.0 * s * s * (1.0 - a * a) / (d * d);
    Ok((
        T::from_f64(4.0 * s * s * tau / d),
        T::from_f64(libm::hypot(ds * us, dt * ut)),
    ))
}

fn power_law_args(
    frequency: f64,
    amplitude: f64,
    bend: f64,
    slopes: (f64, f64),
) -> Result<f64, Error> {
    positive("frequency", frequency)?;
    positive("amplitude", amplitude)?;
    positive("bend_frequency", bend)?;
    if !(slopes.0.is_finite() && slopes.1.is_finite()) {
        return Err(invalid("slope", "must be finite"));
    }
    Ok(frequency / bend)
}

/// The bending power law `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with
/// `x = frequency / bend_frequency`.
///
/// At the bend the value is `amplitude / 2`. A positive slope is a falling spectrum.
/// `slope_high` must be above `slope_low`. The unit is the unit of `amplitude`.
///
/// # Errors
/// [`Error::InvalidInput`] when `frequency`, `amplitude` or `bend_frequency` is not finite and
/// above 0, a slope is not finite, or `slope_high` is not above `slope_low`.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::bending_power_law;
/// assert_eq!(bending_power_law(1.0f64, 3.0, 1.0, 0.0, 2.0)?, 1.5);
/// assert!(bending_power_law(1.0f64, 3.0, 1.0, 2.0, 2.0).is_err());
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/drw.md#bending_power_law`
pub fn bending_power_law<T: Float>(
    frequency: T,
    amplitude: T,
    bend_frequency: T,
    slope_low: T,
    slope_high: T,
) -> Result<T, Error> {
    let (lo, hi) = (slope_low.to_f64(), slope_high.to_f64());
    let x = power_law_args(
        frequency.to_f64(),
        amplitude.to_f64(),
        bend_frequency.to_f64(),
        (lo, hi),
    )?;
    if hi <= lo {
        return Err(invalid("slope_high", "must be above slope_low"));
    }
    Ok(T::from_f64(not_nan(
        "bending_power_law",
        amplitude.to_f64() * libm::pow(x, -lo) / (1.0 + libm::pow(x, hi - lo)),
    )?))
}

/// The broken power law: `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)`
/// above, with `x = frequency / break_frequency`.
///
/// The two slopes can have any order. A positive slope is a falling spectrum. The unit is the
/// unit of `amplitude`.
///
/// # Errors
/// [`Error::InvalidInput`] when `frequency`, `amplitude` or `break_frequency` is not finite and
/// above 0, or a slope is not finite.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::broken_power_law;
/// assert_eq!(broken_power_law(2.0f64, 3.0, 1.0, 0.0, 1.0)?, 1.5);
/// assert_eq!(broken_power_law(0.5f64, 3.0, 1.0, 0.0, 1.0)?, 3.0);
/// assert!(broken_power_law(0.0f64, 3.0, 1.0, 0.0, 1.0).is_err());
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/drw.md#broken_power_law`
pub fn broken_power_law<T: Float>(
    frequency: T,
    amplitude: T,
    break_frequency: T,
    slope_low: T,
    slope_high: T,
) -> Result<T, Error> {
    let (lo, hi) = (slope_low.to_f64(), slope_high.to_f64());
    let x = power_law_args(
        frequency.to_f64(),
        amplitude.to_f64(),
        break_frequency.to_f64(),
        (lo, hi),
    )?;
    let slope = if x <= 1.0 { lo } else { hi };
    Ok(T::from_f64(not_nan(
        "broken_power_law",
        amplitude.to_f64() * libm::pow(x, -slope),
    )?))
}

/// [`bending_power_law`] with first-order uncertainty for independent measured inputs.
/// The standard deviation is `sqrt(sum((df/dx_i * s_i)^2))`.
///
/// Precision: slopes use checked central differences in `f64`. The value has
/// the same bits as the plain function. This is a local approximation.
/// For `f32`, input rounding is retained and the standard deviation is rounded to `f32`.
///
/// # Errors
/// Returns the plain input error, or `Error::InvalidInput` for `uncertainty`
/// if no finite slope exists or the standard deviation overflows.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_spectral_est::drw::bending_power_law_u;
/// let result = bending_power_law_u(
///     Measured::exact(2.0_f64), Measured::new(3.0, 0.03)?,
///     Measured::exact(1.0), Measured::exact(0.0), Measured::exact(2.0))?;
/// assert!(result.std_dev > 0.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # References
/// Same method as `bending_power_law`; see its references.
pub fn bending_power_law_u<T: Float + MeasuredFloat>(
    frequency: Measured<T>,
    amplitude: Measured<T>,
    bend_frequency: Measured<T>,
    slope_low: Measured<T>,
    slope_high: Measured<T>,
) -> Result<Uncertain<T>, Error> {
    let inputs = [frequency, amplitude, bend_frequency, slope_low, slope_high];
    let value = bending_power_law(
        frequency.value(),
        amplitude.value(),
        bend_frequency.value(),
        slope_low.value(),
        slope_high.value(),
    )?;
    let f = |x: &[f64; 5]| {
        let [frequency, amplitude, pivot, low, high] = *x;
        bending_power_law(frequency, amplitude, pivot, low, high)
            .ok()
            .map(|v| [v])
    };
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        f,
        &[
            "frequency",
            "amplitude",
            "bend_frequency",
            "slope_low",
            "slope_high",
        ],
        &inputs.map(|v| v.value().to_f64()),
        &inputs.map(|v| v.std_dev().to_f64()),
    )
    .map_err(|_| invalid("uncertainty", "no single finite slope at this input"))?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(invalid("uncertainty", "standard deviation is not finite"));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// [`broken_power_law`] with first-order uncertainty for independent measured inputs.
/// The standard deviation is `sqrt(sum((df/dx_i * s_i)^2))`.
///
/// Precision: slopes use checked central differences in `f64`. The value has
/// the same bits as the plain function. This is a local approximation.
/// For `f32`, input rounding is retained and the standard deviation is rounded to `f32`.
///
/// # Errors
/// Returns the plain input error, or `Error::InvalidInput` for `uncertainty`
/// if no finite slope exists or the standard deviation overflows.
/// At a break with unequal slopes, uncertain frequency or break position can fail.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_spectral_est::drw::broken_power_law_u;
/// let result = broken_power_law_u(
///     Measured::exact(2.0_f64), Measured::new(3.0, 0.03)?,
///     Measured::exact(1.0), Measured::exact(0.0), Measured::exact(2.0))?;
/// assert!(result.std_dev > 0.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # References
/// Same method as `broken_power_law`; see its references.
pub fn broken_power_law_u<T: Float + MeasuredFloat>(
    frequency: Measured<T>,
    amplitude: Measured<T>,
    break_frequency: Measured<T>,
    slope_low: Measured<T>,
    slope_high: Measured<T>,
) -> Result<Uncertain<T>, Error> {
    let inputs = [frequency, amplitude, break_frequency, slope_low, slope_high];
    let value = broken_power_law(
        frequency.value(),
        amplitude.value(),
        break_frequency.value(),
        slope_low.value(),
        slope_high.value(),
    )?;
    let f = |x: &[f64; 5]| {
        let [frequency, amplitude, pivot, low, high] = *x;
        broken_power_law(frequency, amplitude, pivot, low, high)
            .ok()
            .map(|v| [v])
    };
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        f,
        &[
            "frequency",
            "amplitude",
            "break_frequency",
            "slope_low",
            "slope_high",
        ],
        &inputs.map(|v| v.value().to_f64()),
        &inputs.map(|v| v.std_dev().to_f64()),
    )
    .map_err(|_| invalid("uncertainty", "no single finite slope at this input"))?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(invalid("uncertainty", "standard deviation is not finite"));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Checked samples: times, values and the standard deviation of each value.
struct Samples<'a, T> {
    t: &'a [T],
    y: &'a [T],
    s: &'a [T],
}

impl<T: Float> Samples<'_, T> {
    fn new<'a>(t: &'a [T], y: &'a [T], s: &'a [T], need_y: bool) -> Result<Samples<'a, T>, Error> {
        let n = t.len();
        if n == 0 {
            return Err(invalid("t", "needs at least 1 sample"));
        }
        if need_y && y.len() != n {
            return Err(Error::Length {
                name: "y",
                expected: n,
                found: y.len(),
            });
        }
        if s.len() != 1 && s.len() != n {
            return Err(Error::Length {
                name: "std_dev",
                expected: n,
                found: s.len(),
            });
        }
        if !t.iter().all(|v| v.is_finite()) || !t.iter().zip(t.iter().skip(1)).all(|(a, b)| *a < *b)
        {
            return Err(invalid("t", "must be finite and strictly increasing"));
        }
        if !y.iter().all(|v| v.is_finite()) {
            return Err(invalid("y", "must be finite"));
        }
        if !s.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
            return Err(invalid(
                "std_dev",
                "each value must be finite and not negative",
            ));
        }
        Ok(Samples { t, y, s })
    }

    fn time(&self, i: usize) -> f64 {
        self.t.get(i).map_or(0.0, |v| v.to_f64())
    }

    fn value(&self, i: usize) -> f64 {
        self.y.get(i).map_or(0.0, |v| v.to_f64())
    }

    fn sigma(&self, i: usize) -> f64 {
        let k = if self.s.len() == 1 { 0 } else { i };
        self.s.get(k).map_or(0.0, |v| v.to_f64())
    }

    fn dt(&self, i: usize) -> f64 {
        self.time(i + 1) - self.time(i)
    }
}

/// One step of the covariance: `(r, P_next)` from `P`, `F` and the noise variance `s2`.
fn step_state(p: f64, f: f64, s2: f64, sigma2: f64, dt: f64, tau: f64) -> (f64, f64) {
    let r = libm::exp(-dt / tau);
    let one_minus_r2 = -libm::expm1(-2.0 * dt / tau);
    (r, sigma2 * one_minus_r2 + r * r * p * s2 / f)
}

fn check_f(f: f64) -> Result<f64, Error> {
    if f.is_finite() && f > 0.0 {
        Ok(f)
    } else {
        Err(Error::Overflow {
            function: "drw_log_likelihood",
        })
    }
}

fn likelihood64<T: Float>(
    d: &Samples<'_, T>,
    mean: f64,
    sigma: f64,
    tau: f64,
) -> Result<f64, Error> {
    let sigma2 = sigma * sigma;
    let (mut h, mut p, mut sum) = (0.0, sigma2, 0.0);
    for i in 0..d.t.len() {
        let s = d.sigma(i);
        let f = check_f(p + s * s)?;
        let z = d.value(i) - mean;
        let v = z - h;
        sum -= f64::midpoint(libm::log(core::f64::consts::TAU * f), v * v / f);
        if i + 1 < d.t.len() {
            let (r, pn) = step_state(p, f, s * s, sigma2, d.dt(i), tau);
            h = r * (h + p / f * v);
            p = pn;
        }
    }
    Ok(sum)
}

fn mean_arg<T: Float>(mean: T) -> Result<f64, Error> {
    let m = mean.to_f64();
    if m.is_finite() {
        Ok(m)
    } else {
        Err(invalid("mean", "must be finite"))
    }
}

/// The exact natural logarithm of the Gaussian likelihood of samples `y` at the strictly
/// increasing times `t`, with independent errors `std_dev` (Kelly et al. 2009, Eq. 6 to 12).
///
/// It takes O(n) time and constant memory. `std_dev` has one value or one for each sample, each 0
/// or more. With `z = y - mean`, the first sample has `h = 0` and `P = sigma^2`; for each sample
/// `F = P + s^2` adds `-(ln(2 pi F) + (z - h)^2 / F) / 2`; the step to the next sample uses
/// `r = exp(-dt / tau)`, `h = r (h + P (z - h) / F)` and
/// `P = sigma^2 (1 - r^2) + r^2 P s^2 / F`, with `1 - r^2` from `expm1`. The result is the dense
/// `-(n ln(2 pi) + ln det C + z^T C^-1 z) / 2` with `C_ij = sigma^2 exp(-|t_i - t_j| / tau)`
/// plus `s_i^2` on the diagonal.
///
/// # Errors
/// [`Error::Length`] when `y` or `std_dev` has the wrong length. [`Error::InvalidInput`] when `t`
/// is empty, not finite or not strictly increasing, `y` or `mean` is not finite, a `std_dev` is
/// negative or not finite, or the walk is not valid. [`Error::Overflow`] when `F` is 0 or not
/// finite.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_log_likelihood};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 4.0 };
/// let ll = drw_log_likelihood(&[0.0], &[0.0], &[0.0], 0.0, walk)?;
/// assert!((ll + 0.5 * (2.0 * core::f64::consts::PI).ln()).abs() < 1e-14);
/// assert!(drw_log_likelihood(&[1.0, 1.0], &[0.0, 0.0], &[0.0], 0.0, walk).is_err());
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Kelly et al. 2009, Eq. 6 to 12 (algorithm; read directly)
/// - Method: `docs/methods/drw.md#drw_log_likelihood`
pub fn drw_log_likelihood<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    mean: T,
    walk: DampedRandomWalk<T>,
) -> Result<T, Error> {
    let d = Samples::new(t, y, std_dev, true)?;
    let m = mean_arg(mean)?;
    let (sigma, tau) = walk.parts()?;
    Ok(T::from_f64(not_nan(
        "drw_log_likelihood",
        likelihood64(&d, m, sigma, tau)?,
    )?))
}

/// The best constant mean of the light curve for a given walk: the generalized least-squares
/// mean `1^T C^-1 y / 1^T C^-1 1`, its standard error and the log-likelihood there.
///
/// It takes O(n) time. The recursion of [`drw_log_likelihood`] runs on `y` and on a series of ones
/// with the same `P` and `F`. With the innovations `v` and `w`, `A = sum w^2 / F`,
/// `mean = (sum w v / F) / A` and `std_err = 1 / sqrt(A)`.
///
/// # Errors
/// As [`drw_log_likelihood`], without the `mean` argument.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_fit_mean};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 4.0 };
/// let fit = drw_fit_mean(&[0.0, 1.0, 2.0], &[3.0, 3.0, 3.0], &[0.1], walk)?;
/// assert!((fit.mean - 3.0).abs() < 1e-12 && fit.std_err > 0.0);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Kelly et al. 2009, Eq. 6 to 12 (see-also; read directly)
/// - Method: `docs/methods/drw.md#drw_fit_mean`
/// - Gap: no full derivation of the generalized least-squares mean is written, and no source was read
pub fn drw_fit_mean<T: Float>(
    t: &[T],
    y: &[T],
    std_dev: &[T],
    walk: DampedRandomWalk<T>,
) -> Result<DrwMean<T>, Error> {
    let d = Samples::new(t, y, std_dev, true)?;
    let (sigma, tau) = walk.parts()?;
    let sigma2 = sigma * sigma;
    let (mut hy, mut hw, mut p) = (0.0, 0.0, sigma2);
    let (mut a, mut b) = (0.0, 0.0);
    for i in 0..d.t.len() {
        let s = d.sigma(i);
        let f = check_f(p + s * s)?;
        let v = d.value(i) - hy;
        let w = 1.0 - hw;
        a += w * w / f;
        b += w * v / f;
        if i + 1 < d.t.len() {
            let (r, pn) = step_state(p, f, s * s, sigma2, d.dt(i), tau);
            hy = r * (hy + p / f * v);
            hw = r * (hw + p / f * w);
            p = pn;
        }
    }
    let mean = b / a;
    let ll = likelihood64(&d, mean, sigma, tau)?;
    let std_err = 1.0 / libm::sqrt(a);
    not_nan("drw_fit_mean", mean + std_err + ll)?;
    Ok(DrwMean {
        mean: T::from_f64(mean),
        std_err: T::from_f64(std_err),
        log_likelihood: T::from_f64(ll),
    })
}

/// The value of an integer below 2^54 as `f64` (exact).
fn exact(x: u64) -> f64 {
    let high = u32::try_from(x >> 32).unwrap_or(0);
    let low = u32::try_from(x & 0xFFFF_FFFF).unwrap_or(0);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// The `SplitMix64` generator. It is part of the definition of [`drw_simulate`]. It is not for
/// security.
struct Generator(u64);

impl Generator {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A standard normal number by the Box-Muller method; it uses two values.
    fn normal(&mut self) -> f64 {
        let (w1, w2) = (self.next(), self.next());
        let scale = 1.0 / 9_007_199_254_740_992.0;
        let u1 = exact((w1 >> 11) + 1) * scale;
        let u2 = exact(w2 >> 11) * scale;
        libm::sqrt(-2.0 * libm::log(u1)) * libm::cos(core::f64::consts::TAU * u2)
    }
}

/// One light curve of the walk at the strictly increasing times `t`, by the exact step of
/// Kozlowski 2016, Section 2.6: `q_1 = sigma g_1`, `q_i = r q_(i-1) + sigma sqrt(1 - r^2) g_i`,
/// `out[i] = mean + q_i + s_i e_i`.
///
/// `std_dev` is as in [`drw_log_likelihood`]; `[0.0]` gives a curve without measurement noise.
/// The generator is `SplitMix64` with Box-Muller normal numbers: the state starts at `seed`; each
/// sample draws `g_i` and then `e_i` (also when `s_i` is 0), so one seed gives the same process
/// with and without noise. The first value for seed 0 is `0xE220A8397B1DCDAF`. The generator is
/// not for security. The same seed gives the same bits on every platform.
///
/// # Errors
/// [`Error::Length`] when `out` or `std_dev` has the wrong length. [`Error::InvalidInput`] when
/// `t` is empty, not finite or not strictly increasing, `mean` is not finite, a `std_dev` is
/// negative or not finite, or the walk is not valid.
///
/// Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::drw::{DampedRandomWalk, drw_simulate};
/// let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 4.0 };
/// let (mut a, mut b) = ([0.0; 3], [0.0; 3]);
/// drw_simulate(&[0.0, 1.0, 2.5], &[0.0], 10.0, walk, 7, &mut a)?;
/// drw_simulate(&[0.0, 1.0, 2.5], &[0.0], 10.0, walk, 7, &mut b)?;
/// assert_eq!(a, b);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Kozlowski 2016, Section 2.6 (see-also; read directly)
/// - Method: `docs/methods/drw.md#drw_simulate`
/// - Gap: the `SplitMix64` generator and the Box-Muller step have no source that was read
pub fn drw_simulate<T: Float>(
    t: &[T],
    std_dev: &[T],
    mean: T,
    walk: DampedRandomWalk<T>,
    seed: u64,
    out: &mut [T],
) -> Result<(), Error> {
    let d = Samples::new(t, &[], std_dev, false)?;
    if out.len() != t.len() {
        return Err(Error::Length {
            name: "out",
            expected: t.len(),
            found: out.len(),
        });
    }
    let m = mean_arg(mean)?;
    let (sigma, tau) = walk.parts()?;
    let mut rng = Generator(seed);
    let mut q = 0.0;
    for (i, o) in out.iter_mut().enumerate() {
        let g = rng.normal();
        let e = rng.normal();
        if i == 0 {
            q = sigma * g;
        } else {
            let dt = d.dt(i - 1);
            let r = libm::exp(-dt / tau);
            q = r * q + sigma * libm::sqrt(-libm::expm1(-2.0 * dt / tau)) * g;
        }
        *o = T::from_f64(not_nan("drw_simulate", m + q + d.sigma(i) * e)?);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/drw.rs"]
mod forms;
pub use forms::*;

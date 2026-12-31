//! Checked scalar conversion for the C number forms.
use crate::boundary::Failure;
use ricemath_spectral_est::{ExactNumber, Fraction};

/// A signed ratio. The denominator must be nonzero.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Ratio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator.
    pub den: i64,
}

pub(crate) fn ratio_real(value: Ratio, name: &'static str) -> Result<f64, Failure> {
    let invalid = || {
        Failure::new(
            1,
            name,
            "zero denominator or integer not held exactly by double",
        )
    };
    let fraction =
        Fraction::new(i128::from(value.num), i128::from(value.den)).ok_or_else(invalid)?;
    if fraction.denom() == 1 {
        let integer = i64::try_from(fraction.numer()).map_err(|_| invalid())?;
        integer.to_f64().ok_or_else(invalid)
    } else {
        fraction.to_f64().ok_or_else(invalid)
    }
}

pub(crate) fn integer_real(value: i64, name: &'static str) -> Result<f64, Failure> {
    value.to_f64().ok_or(Failure::new(
        1,
        name,
        "integer must be held exactly by double",
    ))
}

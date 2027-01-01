//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//! All elementary functions go through `libm`: the results have the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// The methods accept all primitive values. They return primitive floating-point
/// results, including NaN or infinity for a domain error or overflow. They do not
/// return [`crate::Error`]. Conversions round to the destination type; conversion
/// from `f32` to `f64` is exact. Angles use radians; logarithms use no unit.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::Float;
/// assert_eq!(<f32 as Float>::from_f64(2.0), 2.0_f32);
/// assert_eq!(<f32 as Float>::to_f64(2.0), 2.0_f64);
/// assert!(!<f64 as Float>::is_finite(f64::INFINITY));
/// assert_eq!(<f64 as Float>::round(-1.5), -2.0);
/// assert_eq!(<f64 as Float>::sqrt(4.0), 2.0);
/// assert_eq!(<f64 as Float>::cos(0.0), 1.0);
/// assert_eq!(<f64 as Float>::ln(1.0), 0.0);
/// assert_eq!(<f64 as Float>::exp(0.0), 1.0);
/// assert_eq!(<f64 as Float>::sin_cos(0.0), (0.0, 1.0));
/// assert_eq!(<f64 as Float>::atan2(0.0, 1.0), 0.0);
/// assert_eq!(<f64 as Float>::hypot(3.0, 4.0), 5.0);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// The machine epsilon.
    const EPSILON: Self;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
    /// The nearest integer, a tie away from 0.
    #[must_use]
    fn round(self) -> Self;
    /// The square root.
    #[must_use]
    fn sqrt(self) -> Self;
    /// The cosine of an angle in radians.
    #[must_use]
    fn cos(self) -> Self;
    /// The natural logarithm.
    #[must_use]
    fn ln(self) -> Self;
    /// The exponential function.
    #[must_use]
    fn exp(self) -> Self;
    /// The sine and the cosine.
    #[must_use]
    fn sin_cos(self) -> (Self, Self);
    /// The angle of the point (`x`, self).
    #[must_use]
    fn atan2(self, x: Self) -> Self;
    /// The square root of `self * self + y * y`.
    #[must_use]
    fn hypot(self, y: Self) -> Self;
}

macro_rules! impl_float {
    ($t:ty, $from:path, $to:path, $round:path, $sqrt:path, $cos:path, $ln:path, $exp:path, $sin_cos:path, $atan2:path, $hypot:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn round(self) -> Self {
                $round(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn sin_cos(self) -> (Self, Self) {
                $sin_cos(self)
            }
            #[inline]
            fn atan2(self, x: Self) -> Self {
                $atan2(self, x)
            }
            #[inline]
            fn hypot(self, y: Self) -> Self {
                $hypot(self, y)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the narrowing to f32 is the purpose of this function"
)]
pub(crate) const fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    f32_from_f64,
    f64::from,
    libm::roundf,
    libm::sqrtf,
    libm::cosf,
    libm::logf,
    libm::expf,
    libm::sincosf,
    libm::atan2f,
    libm::hypotf
);
impl_float!(
    f64,
    f64_from_f64,
    f64_from_f64,
    libm::round,
    libm::sqrt,
    libm::cos,
    libm::log,
    libm::exp,
    libm::sincos,
    libm::atan2,
    libm::hypot
);

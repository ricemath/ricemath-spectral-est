//! The complex number of the crate: two floats, real part first.

use core::ops::{Add, Mul, Sub};

use crate::Float;

/// A complex number. The layout is that of a C struct with the real part first.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// 0.
    pub const ZERO: Self = Self {
        re: T::ZERO,
        im: T::ZERO,
    };

    /// The number `re + i im`.
    ///
    /// Both parts have the same unit. Every `f32` or `f64` value is accepted,
    /// including NaN and infinity. The fields keep the input bits.
    /// This constructor does no arithmetic and returns no error.
    ///
    /// # Example
    /// ```
    /// use ricemath_spectral_est::Complex;
    /// let z = Complex::new(1.0_f64, -2.0);
    /// assert_eq!(z.re, 1.0);
    /// assert_eq!(z.im, -2.0);
    /// ```
    ///
    /// # References
    /// - The definition is written in the method section.
    /// - Method: `docs/methods/complex.md#complexnew`
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.re + b.re, self.im + b.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.re - b.re, self.im - b.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self::new(
            self.re * b.re - self.im * b.im,
            self.re * b.im + self.im * b.re,
        )
    }
}

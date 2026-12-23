//! Spectrum estimation for f32 and f64 with stated statistics: windows, Welch, short-time Fourier transform, multitaper with F-test, Lomb-Scargle for uneven samples and precise frequency finding, each with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `cosine_window`, `polar`, types `Complex`, `ComplexVariance`, `CosineWindow` and `Symmetry`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod frames;
mod multitaper;
mod spread;
mod taper;
mod tone;
mod uncertainty;
mod uneven;
mod welch;
mod window;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use frames::{analytic_signal, analytic_signal_u, istft, stft, stft_u};
pub use multitaper::{
    MultitaperUncertainty, Tapers, Weighting, multitaper, multitaper_adaptive, multitaper_f_test,
    multitaper_u,
};
pub use taper::{coherent_gain, dpss, kaiser, noise_bandwidth};
pub use tone::{naff, tone_frequency, tone_frequency_u};
pub use uncertainty::{ComplexVariance, Polar, polar};
pub use uneven::{
    LombScargle, LombScargleUncertainty, false_alarm_probability, fast_scratch_len, lomb_scargle,
    lomb_scargle_fast, lomb_scargle_u,
};
pub use welch::{Detrend, Scaling, Welch, WelchOptions, WelchUncertainty, welch, welch_u};
pub use window::{CosineWindow, Symmetry, cosine_window};

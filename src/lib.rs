//! Spectrum estimation for f32 and f64 with stated statistics: windows, Welch, short-time Fourier transform, multitaper with F-test, Lomb-Scargle for uneven samples and precise frequency finding, each with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! In plain words: this crate tells you which frequencies are in a signal and how much power each one carries. It works on evenly timed samples and on unevenly timed samples, and it gives the uncertainty of each answer.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! # How it fits
//! - Windows: [`cosine_window`](fn@crate::cosine_window), [`kaiser`](fn@crate::kaiser), [`dpss`](fn@crate::dpss), [`coherent_gain`](fn@crate::coherent_gain) and [`noise_bandwidth`](fn@crate::noise_bandwidth).
//! - Averaged power spectrum: [`welch`](fn@crate::welch), [`Welch`] and [`welch_u`](fn@crate::welch_u).
//! - Two signals (module `cross`): [`periodogram`](fn@crate::cross::periodogram), [`cross_spectrum`](fn@crate::cross::cross_spectrum), [`coherence`](fn@crate::cross::coherence), [`transfer_h1`](fn@crate::cross::transfer_h1) and [`transfer_h2`](fn@crate::cross::transfer_h2).
//! - Frames and phase: [`stft`](fn@crate::stft), [`istft`](fn@crate::istft), [`analytic_signal`](fn@crate::analytic_signal), [`stft_u`](fn@crate::stft_u) and [`analytic_signal_u`](fn@crate::analytic_signal_u).
//! - Few samples, low leakage: [`multitaper`](fn@crate::multitaper), [`multitaper_adaptive`](fn@crate::multitaper_adaptive), [`multitaper_f_test`](fn@crate::multitaper_f_test) and [`multitaper_u`](fn@crate::multitaper_u).
//! - Uneven times: [`lomb_scargle`](fn@crate::lomb_scargle), [`lomb_scargle_fast`](fn@crate::lomb_scargle_fast), [`lomb_scargle_u`](fn@crate::lomb_scargle_u) and [`false_alarm_probability`](fn@crate::false_alarm_probability).
//! - Exact tone frequency: [`tone_frequency`](fn@crate::tone_frequency), [`tone_frequency_u`](fn@crate::tone_frequency_u) and [`naff`](fn@crate::naff).
//! - Amplitude and phase with uncertainty: [`polar`](fn@crate::polar).
//!
//! The seed has `cosine_window`, `polar`, types `Complex`, `ComplexVariance`, `CosineWindow` and `Symmetry`. `PLAN.md` lists the functions that follow.
//!
//! # Cargo features
//!
//! To use this crate without default features, add this line to `Cargo.toml`:
//!
//! ```toml
//! ricemath-spectral-est = { version = "0.1.0", default-features = false }
//! ```
//!
//! The `std` feature is an empty compatibility feature; this crate remains `no_std` with or without it. The `python-replay` feature enables the Python replay test.
#![no_std]
#![forbid(unsafe_code)]

pub mod batch;
mod complex;
pub mod cross;
pub mod drw;
mod error;
mod float;
mod frames;
pub mod lightcurve;
mod multitaper;
mod number;
mod numeric_slope;
mod phase;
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
pub use frames::{
    analytic_signal, analytic_signal_ratio, analytic_signal_u, istft, istft_ratio, stft,
    stft_ratio, stft_u,
};
pub use multitaper::{
    MultitaperUncertainty, Tapers, Weighting, multitaper, multitaper_adaptive,
    multitaper_adaptive_ratio, multitaper_f_test, multitaper_f_test_ratio, multitaper_ratio,
    multitaper_u,
};
pub use number::{ExactNumber, Fraction};
pub use taper::{
    coherent_gain, coherent_gain_ratio, dpss, dpss_ratio, kaiser, kaiser_ratio, noise_bandwidth,
    noise_bandwidth_ratio,
};
pub use tone::{naff, tone_frequency, tone_frequency_u};
pub use uncertainty::{ComplexVariance, Polar, polar};
pub use uneven::{
    LombScargle, LombScargleUncertainty, false_alarm_probability, false_alarm_probability_ratio,
    fast_scratch_len, lomb_scargle, lomb_scargle_fast, lomb_scargle_fast_ratio, lomb_scargle_ratio,
    lomb_scargle_u,
};
pub use welch::{
    Detrend, Scaling, Welch, WelchOptions, WelchUncertainty, welch, welch_ratio, welch_u,
};
pub use window::{CosineWindow, Symmetry, cosine_window};

//! Replay the Rust acceptance suite through C and compare each call exactly.
extern crate ricemath_spectral_est as rust;
extern crate self as ricemath_spectral_est;
#[cfg(test)]
#[path = "support/mod.rs"]
mod shim;
pub(crate) use shim::*;
#[cfg(test)]
#[path = "../../tests/frames.rs"]
mod frames;
#[cfg(test)]
#[path = "../../tests/multitaper.rs"]
mod multitaper;
#[cfg(test)]
#[path = "../../tests/polar.rs"]
mod polar;
#[cfg(test)]
#[path = "../../tests/taper.rs"]
mod taper;
#[cfg(test)]
#[path = "../../tests/tone.rs"]
mod tone;
#[cfg(test)]
#[path = "../../tests/uneven.rs"]
mod uneven;
#[cfg(test)]
#[path = "../../tests/welch.rs"]
mod welch;
#[cfg(test)]
#[path = "../../tests/window.rs"]
mod window;

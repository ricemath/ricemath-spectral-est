//! Replay the Rust acceptance suite through C and compare each call exactly.
#[cfg(test)]
#[path = "support/frames.rs"]
mod frames;
#[cfg(test)]
#[path = "support/multitaper.rs"]
mod multitaper;
#[cfg(test)]
#[path = "support/polar.rs"]
mod polar;
#[cfg(test)]
#[path = "support/mod.rs"]
mod shim;
#[cfg(test)]
#[path = "support/taper.rs"]
mod taper;
#[cfg(test)]
#[path = "support/tone.rs"]
mod tone;
#[cfg(test)]
#[path = "support/uneven.rs"]
mod uneven;
#[cfg(test)]
#[path = "support/welch.rs"]
mod welch;
#[cfg(test)]
#[path = "support/window.rs"]
mod window;

#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

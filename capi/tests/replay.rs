//! Replay the Rust acceptance suite through C and compare each call exactly.
extern crate ricemath_spectral_est as rust;
#[cfg(test)]
#[path = "support/mod.rs"]
mod shim;
#[cfg(test)]
mod frames {
    include!(concat!(env!("OUT_DIR"), "/frames.rs"));
}
#[cfg(test)]
mod multitaper {
    include!(concat!(env!("OUT_DIR"), "/multitaper.rs"));
}
#[cfg(test)]
mod polar {
    include!(concat!(env!("OUT_DIR"), "/polar.rs"));
}
#[cfg(test)]
mod taper {
    include!(concat!(env!("OUT_DIR"), "/taper.rs"));
}
#[cfg(test)]
mod tone {
    include!(concat!(env!("OUT_DIR"), "/tone.rs"));
}
#[cfg(test)]
mod uneven {
    include!(concat!(env!("OUT_DIR"), "/uneven.rs"));
}
#[cfg(test)]
mod welch {
    include!(concat!(env!("OUT_DIR"), "/welch.rs"));
}
#[cfg(test)]
mod window {
    include!(concat!(env!("OUT_DIR"), "/window.rs"));
}

#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

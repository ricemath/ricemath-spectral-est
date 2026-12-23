//! Reuse the Rust acceptance suite with the C comparison adapter.
use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output"));
    let tests = root.join("../tests").canonicalize().expect("Rust tests");
    for name in [
        "frames",
        "multitaper",
        "polar",
        "taper",
        "tone",
        "uneven",
        "welch",
        "window",
    ] {
        let path = tests.join(format!("{name}.rs"));
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read_to_string(path).expect("acceptance source");
        let source = source
            .replace("//!", "//")
            .replace("ricemath_spectral_est::", "crate::shim::")
            .replace(
                "mod common;",
                &format!("#[path = {:?}] mod common;", tests.join("common/mod.rs")),
            );
        let imports = if matches!(name, "taper" | "uneven") {
            "use rust::Float as _;\n"
        } else {
            ""
        };
        fs::write(
            output.join(format!("{name}.rs")),
            format!("{imports}{source}"),
        )
        .expect("test adapter source");
    }
}

//! Reuse the Rust acceptance suite with the C comparison adapter.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let root =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("manifest directory is missing")?);
    let output = PathBuf::from(env::var_os("OUT_DIR").ok_or("build output is missing")?);
    let tests = root.join("../tests").canonicalize()?;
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
        writeln!(io::stdout(), "cargo:rerun-if-changed={}", path.display())?;
        let source = fs::read_to_string(path)?;
        let common = tests.join("common/mod.rs").display().to_string();
        let source = source
            .replace("//!", "//")
            .replace("ricemath_spectral_est::", "crate::shim::")
            .replace("mod common;", &format!("#[path = {common:?}] mod common;"));
        let imports = if matches!(name, "taper" | "uneven") {
            "use rust::Float as _;\n"
        } else {
            ""
        };
        fs::write(
            output.join(format!("{name}.rs")),
            format!("{imports}{source}"),
        )?;
    }
    Ok(())
}

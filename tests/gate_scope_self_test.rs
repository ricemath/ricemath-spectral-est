//! Runs the self-test of the review gate scope program, `tools/gate_scope.py`.
//! The test starts python3 and reads the gate file, so Cargo.toml keeps it out of the package.

#![cfg(test)]

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    // Given the gate scope program and python3, when its self-test runs,
    // then it exits with success. When python3 or the file is missing, the test says so and passes.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("SKIPPED: tools/gate_scope.py is not in this package");
        return;
    }
    // The self-test reads tools/gate.sh; a package unpacked without tools/ has no gate to read.
    if !root.join("tools/gate.sh").is_file() {
        println!("SKIPPED: tools/gate.sh is not in this package");
        return;
    }
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
    else {
        println!("SKIPPED: python3 is not installed on this host");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "gate_scope self-test failed ({}):\n{text}\n{err}",
        out.status
    );
}

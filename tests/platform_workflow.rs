//! Checks the platform workflow: the Alpine step that finds the .crate file, and the emulator steps.
//! The test reads the workflow file and starts sh, so Cargo.toml keeps it out of the package.

#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIND_LINE: &str = "package_root=\"${CARGO_TARGET_DIR:-target}/package\"";
const UNPACK_LINE: &str = "mkdir -p /tmp/unpacked";

fn workflow_text() -> String {
    // Given the platform workflow file, when it is read, then its text is returned.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(".github/workflows/platform-tests.yml")).unwrap()
}

/// The Alpine lines from the `package_root` line up to the unpack line, run with star expansion
/// off at the start, as the job has it after it splits `EXTRA_ARGS`. The block must turn it on again.
fn alpine_find_script(text: &str) -> String {
    // Given the workflow lines, when the find part is cut out, then it runs after set -f.
    let lines: Vec<&str> = text.lines().collect();
    let find = lines.iter().position(|l| l.trim() == FIND_LINE).unwrap();
    let end = lines[find..]
        .iter()
        .position(|l| l.trim() == UNPACK_LINE)
        .unwrap()
        + find;
    let mut script = String::from("set -eu\nset -f\n");
    for line in &lines[find..end] {
        script.push_str(line);
        script.push('\n');
    }
    script.push_str("echo FOUND \"$1\"\n");
    script
}

fn scratch_dir(name: &str) -> PathBuf {
    // Given a new empty folder under the temporary folder, when it is made, then it has target/package.
    let dir = std::env::temp_dir().join(format!("platform-workflow-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("target/package")).unwrap();
    dir
}

fn run_find(dir: &Path, script: &str) -> Output {
    // When sh runs the find part in the folder with CRATE_NAME set, then the output is returned.
    Command::new("sh")
        .arg("-c")
        .arg(script)
        .current_dir(dir)
        .env("CRATE_NAME", "demo")
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap()
}

#[test]
fn alpine_finds_the_one_crate_file_with_star_expansion() {
    // Given one .crate file in target/package, when the Alpine find part runs, then it exits 0.
    let script = alpine_find_script(&workflow_text());
    let dir = scratch_dir("one");
    std::fs::write(dir.join("target/package/demo-0.1.0.crate"), b"x").unwrap();
    let out = run_find(&dir, &script);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("FOUND target/package/demo-0.1.0.crate"));
}

#[test]
fn alpine_fails_with_no_crate_file() {
    // Given no .crate file in target/package, when the Alpine find part runs, then it exits 1 with the reason.
    let script = alpine_find_script(&workflow_text());
    let dir = scratch_dir("none");
    let out = run_find(&dir, &script);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout.contains("expected exactly one .crate file"));
}

#[test]
fn alpine_fails_with_two_crate_files() {
    // Given two .crate files in target/package, when the Alpine find part runs, then it exits 1 with the reason.
    let script = alpine_find_script(&workflow_text());
    let dir = scratch_dir("two");
    std::fs::write(dir.join("target/package/demo-0.1.0.crate"), b"x").unwrap();
    std::fs::write(dir.join("target/package/demo-0.2.0.crate"), b"x").unwrap();
    let out = run_find(&dir, &script);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout.contains("expected exactly one .crate file"));
}

#[test]
fn emulator_steps_run_before_the_cross_tests() {
    // Given the workflow text, when the step positions are read, then the binfmt install comes first,
    // then the version check, then the cross test step.
    let text = workflow_text();
    let install = text
        .find("docker run --privileged --rm tonistiigi/binfmt --install all")
        .unwrap();
    let version = text
        .find("docker run --rm --privileged tonistiigi/binfmt --version")
        .unwrap();
    let cross_step = text
        .find("name: Test the unpacked crate package under cross and QEMU")
        .unwrap();
    assert!(install < version);
    assert!(version < cross_step);
    assert!(text.contains("-lt 8"));
}

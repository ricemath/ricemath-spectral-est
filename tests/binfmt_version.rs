//! Runs the binfmt version step of the platform workflow with a `docker` stand-in.
//! The version may come on standard error, so the step must read both streams.
//! The test starts bash and reads the workflow file, so Cargo.toml keeps it out of the package.

#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;

const STEP_START: &str = "- name: Check the binfmt version for s390x and powerpc64le";
const STEP_END: &str = "- name: Test the unpacked crate package under cross and QEMU";

/// The shell lines of the binfmt version step, without the YAML indentation.
fn step_script() -> String {
    // Given the platform workflow file, when the binfmt version step is cut out,
    // then its run block is returned as shell text.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join(".github/workflows/platform-tests.yml")).unwrap();
    let start = text.find(STEP_START).unwrap();
    let rest = &text[start..];
    let end = rest.find(STEP_END).unwrap();
    let block = &rest[..end];
    let run = block.find("run: |").unwrap() + "run: |".len();
    let mut script = String::new();
    for line in block[run..].lines().filter(|l| !l.trim().is_empty()) {
        script.push_str(line.trim_start());
        script.push('\n');
    }
    script
}

fn scratch_dir(name: &str) -> PathBuf {
    // Given a test name, when a scratch folder is made, then it is empty and unique to this process.
    let dir = std::env::temp_dir().join(format!("binfmt-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes a `docker` stand-in that runs `body` and returns the path of its folder.
fn docker_stand_in(name: &str, body: &str) -> PathBuf {
    // Given a body of shell text, when the stand-in is written, then it is an executable named docker.
    let dir = scratch_dir(name);
    let path = dir.join("docker");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    let status = Command::new("chmod").arg("+x").arg(&path).status().unwrap();
    assert!(status.success());
    dir
}

fn run_step(stand_in_dir: &Path) -> std::process::Output {
    // Given the step script and a folder with a docker stand-in first on PATH,
    // when bash runs the step, then the process output is returned.
    let script = step_script();
    let path = format!(
        "{}:{}",
        stand_in_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Command::new("bash")
        .arg("-c")
        .arg(&script)
        .env("PATH", path)
        .env("TARGET", "s390x-unknown-linux-gnu")
        .output()
        .unwrap()
}

#[test]
fn version_on_standard_error_is_read() {
    // Given a docker stand-in that writes the version to standard error only,
    // when the step runs, then it succeeds.
    let dir = docker_stand_in("stderr", "echo 'binfmt version 9.0.1' 1>&2");
    let out = run_step(&dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn no_version_text_fails_the_step() {
    // Given a docker stand-in that writes nothing,
    // when the step runs, then it fails.
    let dir = docker_stand_in("empty", "true");
    let out = run_step(&dir);
    assert!(!out.status.success());
}

#[test]
fn a_major_version_below_eight_fails_the_step() {
    // Given a docker stand-in that reports version 7.9,
    // when the step runs, then it fails.
    let dir = docker_stand_in("old", "echo 'binfmt version 7.9' 1>&2");
    let out = run_step(&dir);
    assert!(!out.status.success());
}

//! tools/lint.sh: the choice of the languages, the exit code, and a missing tool.
//! It runs in a temporary git repository with a small PATH and false linters, so it needs no real tool.
//! The crate file has no tools/ folder: then the test prints a message and passes.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BASE_TOOLS: &[&str] = &[
    "git", "sh", "sort", "grep", "cut", "mktemp", "dirname", "rm", "cat", "touch", "tee", "sed",
    "env",
];
const LINTERS: &[&str] = &["cc", "c++", "node", "tsc"];

fn find_tool(name: &str) -> Option<PathBuf> {
    ["/usr/bin", "/bin", "/usr/local/bin"]
        .iter()
        .map(|d| Path::new(d).join(name))
        .find(|p| p.exists())
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed");
}

struct Fixture {
    root: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn new(script: &Path, name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("lint-script-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let repo = root.join("repo");
        let bin = root.join("bin");
        fs::create_dir_all(repo.join("tools")).expect("tools folder");
        fs::create_dir_all(repo.join("capi")).expect("capi folder");
        fs::create_dir_all(repo.join("wasm")).expect("wasm folder");
        fs::create_dir_all(&bin).expect("bin folder");
        fs::copy(script, repo.join("tools/lint.sh")).expect("copy script");
        fs::write(repo.join("capi/a.c"), "int a;\n").expect("write");
        fs::write(repo.join("wasm/a.js"), "let a;\n").expect("write");
        for tool in BASE_TOOLS {
            let found =
                find_tool(tool).unwrap_or_else(|| panic!("tool {tool} is not on this computer"));
            symlink(found, bin.join(tool)).expect("link");
        }
        for tool in LINTERS {
            let path = bin.join(tool);
            fs::write(&path, "#!/bin/sh\n[ \"${FAKE_LINT_RC:-0}\" = 0 ]\n").expect("fake");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("mode");
        }
        git(&repo, &["init", "-q"]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "start"]);
        git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        Self { root, bin }
    }

    fn run(&self, args: &[&str], rc: &str) -> Output {
        Command::new(self.bin.join("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(self.root.join("repo"))
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", &self.root)
            .env("RICEMATH_JS_TOOLS", self.root.join("none"))
            .env("FAKE_LINT_RC", rc)
            .output()
            .expect("script runs")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn script() -> Option<PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    let git_runs = Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !git_runs {
        println!("git is not available (crate file test): test skipped");
        None
    } else if path.exists() {
        Some(path)
    } else {
        println!("tools/lint.sh is not in this tree (crate file): test skipped");
        None
    }
}

#[test]
fn clean_branch_names_no_language() {
    let Some(s) = script() else { return };
    let f = Fixture::new(&s, "clean");
    let out = f.run(&[], "0");
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint:"), "{}", text(&out));
}

#[test]
fn new_untracked_file_lints_only_its_language() {
    let Some(s) = script() else { return };
    let f = Fixture::new(&s, "one");
    fs::write(f.root.join("repo/wasm/new.js"), "let b;\n").expect("write");
    let out = f.run(&[], "0");
    let t = text(&out);
    assert!(out.status.success(), "{t}");
    assert!(t.contains("lint: wasm is done"), "{t}");
    assert!(!t.contains("capi"), "{t}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(s) = script() else { return };
    let f = Fixture::new(&s, "finding");
    let out = f.run(&["capi"], "1");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: capi has findings"),
        "{}",
        text(&out)
    );
}

#[test]
fn missing_tool_fails() {
    let Some(s) = script() else { return };
    let f = Fixture::new(&s, "missing");
    fs::remove_file(f.bin.join("node")).expect("remove");
    let out = f.run(&["wasm"], "0");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: wasm has findings"),
        "{}",
        text(&out)
    );
}

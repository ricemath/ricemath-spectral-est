//! tools/gate.sh --check-tools: a PATH without one tool of the list stops the gate and names the tool.
//! The crate file has no tools/ folder: then the test prints a message and passes.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

const BASE_TOOLS: &[&str] = &["bash", "dirname", "sh", "env"];

#[cfg(test)]
fn find_tool(name: &str) -> Option<PathBuf> {
    // Package tests remove shell utilities from PATH. Only the test harness uses these fallbacks.
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain([PathBuf::from("/bin"), PathBuf::from("/usr/bin")])
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

#[cfg(test)]
fn gate_tools(script: &str) -> Vec<String> {
    let start = script.find("GATE_TOOLS=\"").expect("GATE_TOOLS") + "GATE_TOOLS=\"".len();
    let end = start + script[start..].find('"').expect("closing quote");
    script[start..end]
        .split_whitespace()
        .map(String::from)
        .collect()
}

#[cfg(test)]
fn run(script: &Path, bin: &Path, home: &Path, js_tools: Option<&Path>) -> (Option<i32>, String) {
    let mut command = Command::new(find_tool("bash").expect("bash"));
    command
        .arg(script)
        .arg("--check-tools")
        .env_clear()
        .env("PATH", bin)
        .env("HOME", home);
    if let Some(path) = js_tools {
        command.env("RICEMATH_JS_TOOLS", path);
    }
    let out = command.output().expect("run gate");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn missing_tool_stops_the_gate_and_is_named() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !script.is_file() {
        assert_ne!(std::env::var("RICEMATH_REPO_TESTS").as_deref(), Ok("1"));
        println!("tools/gate.sh is not in this tree (crate file): test skipped");
        return;
    }
    let text = fs::read_to_string(&script).expect("read gate");
    let tools = gate_tools(&text);
    assert!(tools.len() > 5);
    let tmp = std::env::temp_dir().join(format!("gate-missing-tool-{}", std::process::id()));
    let bin = tmp.join("bin");
    fs::create_dir_all(&bin).expect("mkdir");
    // Every tool of the list is a stub, then one is taken away.
    for t in BASE_TOOLS {
        symlink(find_tool(t).expect("base tool"), bin.join(t)).expect("link");
    }
    for t in &tools {
        symlink(find_tool("true").expect("true"), bin.join(t)).ok();
    }
    let (code, _) = run(&script, &bin, &tmp, None);
    assert_eq!(code, Some(0));
    let gone = &tools[tools.len() / 2];
    let other = &tools[0];
    fs::remove_file(bin.join(gone)).expect("remove");
    fs::remove_file(bin.join(other)).expect("remove");
    let (code, out) = run(&script, &bin, &tmp, None);
    fs::remove_dir_all(&tmp).ok();
    assert_eq!(code, Some(1));
    assert!(out.contains(&format!("MISSING TOOL: {gone}")), "{out}");
    assert!(out.contains(&format!("MISSING TOOL: {other}")), "{out}");
}

#[test]
fn language_tool_paths_are_ready_before_preflight() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !script.is_file() {
        assert_ne!(std::env::var("RICEMATH_REPO_TESTS").as_deref(), Ok("1"));
        return;
    }
    let tools = gate_tools(&fs::read_to_string(&script).expect("read gate"));
    let tmp = std::env::temp_dir().join(format!("gate-tool-paths-{}", std::process::id()));
    let bin = tmp.join("bin");
    fs::create_dir_all(&bin).expect("mkdir");
    for tool in BASE_TOOLS {
        symlink(find_tool(tool).expect("base tool"), bin.join(tool)).expect("link");
    }
    for tool in &tools {
        let folder = match tool.as_str() {
            "prettier" | "eslint" | "tsc" => {
                tmp.join(".local/share/ricemath-js-tools/node_modules/.bin")
            }
            "perlcritic" | "perltidy" => tmp.join("perl5/bin"),
            "gofumpt" | "goimports" | "staticcheck" | "golangci-lint" => tmp.join("go/bin"),
            "go" => tmp.join(".local/go/bin"),
            "gnatcheck" => tmp.join(".local/opt/gnatcheck/gate-bin"),
            _ => bin.clone(),
        };
        fs::create_dir_all(&folder).expect("mkdir tool folder");
        symlink(find_tool("true").expect("true"), folder.join(tool)).expect("link tool");
    }
    let (code, out) = run(&script, &bin, &tmp, None);
    assert_eq!(code, Some(0), "{out}");
    let default_js = tmp.join(".local/share/ricemath-js-tools");
    let custom_js = tmp.join("custom-js-tools");
    fs::rename(&default_js, &custom_js).expect("move JavaScript tools");
    let (code, out) = run(&script, &bin, &tmp, Some(&custom_js));
    assert_eq!(code, Some(0), "{out}");
    fs::remove_file(custom_js.join("node_modules/.bin/prettier")).expect("remove prettier");
    let (code, out) = run(&script, &bin, &tmp, Some(&custom_js));
    fs::remove_dir_all(&tmp).expect("cleanup");
    assert_eq!(code, Some(1));
    assert_eq!(out.trim(), "MISSING TOOL: prettier");
}

#[test]
fn preflight_tests_work_with_package_path() {
    let out = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--skip", "preflight_tests_work_with_package_path"])
        .env("PATH", "")
        .output()
        .expect("run tests without shell utilities on PATH");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

//! tools/gate.sh --check-tools: a PATH without one tool of the list stops the gate and names the tool.
//! The crate file has no tools/ folder: then the test prints a message and passes.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

const BASE_TOOLS: &[&str] = &["bash", "dirname", "sh", "env"];

fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

fn gate_tools(script: &str) -> Vec<String> {
    let start = script.find("GATE_TOOLS=\"").expect("GATE_TOOLS") + "GATE_TOOLS=\"".len();
    let end = start + script[start..].find('"').expect("closing quote");
    script[start..end]
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn run(script: &Path, bin: &Path, home: &Path) -> (Option<i32>, String) {
    let out = Command::new(find_tool("bash").expect("bash"))
        .arg(script)
        .arg("--check-tools")
        .env_clear()
        .env("PATH", bin)
        .env("HOME", home)
        .output()
        .expect("run gate");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn missing_tool_stops_the_gate_and_is_named() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !script.is_file() {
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
    let (code, _) = run(&script, &bin, &tmp);
    assert_eq!(code, Some(0));
    let gone = &tools[tools.len() / 2];
    let other = &tools[0];
    fs::remove_file(bin.join(gone)).expect("remove");
    fs::remove_file(bin.join(other)).expect("remove");
    let (code, out) = run(&script, &bin, &tmp);
    fs::remove_dir_all(&tmp).ok();
    assert_eq!(code, Some(1));
    assert!(out.contains(&format!("MISSING TOOL: {gone}")), "{out}");
    assert!(out.contains(&format!("MISSING TOOL: {other}")), "{out}");
}

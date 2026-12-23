//! The program `wasm/examples/fixture_results.rs` prints one line for every fixture row.
use std::process::Command;

const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");
const PROGRAM: &str = include_str!("../examples/fixture_results.rs");

/// The fixture functions that the program lists as exceptions. It lists none.
const EXPECTED_EXCEPTIONS: &str = "const EXCEPTIONS: [(&str, &str); 0] = [];";

#[cfg(test)]
fn run() -> String {
    let out = Command::new(env!("CARGO"))
        .args([
            "run",
            "--offline",
            "--locked",
            "--quiet",
            "-p",
            "ricemath-spectral-est-wasm",
            "--example",
            "fixture_results",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo is needed to run the example");
    assert!(
        out.status.success(),
        "the program failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn one_line_per_fixture_row_and_the_exceptions_are_listed() {
    assert!(PROGRAM.contains(EXPECTED_EXCEPTIONS));
    let rows = FIXTURES.lines().skip(2).count();
    let text = run();
    let r_lines = text.lines().filter(|l| l.starts_with("R\t")).count();
    assert_eq!(r_lines, rows);
    assert_eq!(text.lines().last(), Some(format!("END {r_lines}").as_str()));
}

#[test]
fn each_line_has_eight_fields_and_two_runs_are_equal() {
    let first = run();
    for line in first.lines().filter(|l| l.starts_with("R\t")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 8, "{line}");
        assert!(matches!(fields[1], "f64" | "f32" | "text"), "{line}");
        assert!(fields[2].parse::<usize>().is_ok(), "{line}");
        assert!(fields[3].contains(':'), "{line}");
        assert_eq!(fields[6], "0", "{line}");
        assert!(fields[7] == "-", "{line}");
    }
    assert_eq!(first, run());
}

//! Checks that every test file of capi/tests/ runs in the platform workflow, or is named as an
//! exception there with a reason. The check reads the workflow and the folder; it runs no cargo.

#![cfg(test)]

use std::collections::BTreeSet;
use std::path::Path;

const MARKER_BEGIN: &str = "# C-TEST-EXCEPTIONS-BEGIN";
const MARKER_END: &str = "# C-TEST-EXCEPTIONS-END";
const PACKAGE_ARG: &str = "-p \"$C_LIBRARY_PACKAGE\"";

/// The stems of the Rust files directly in `dir`, for example `cross` for `cross.rs`.
fn test_stems(dir: &Path) -> BTreeSet<String> {
    // Given a folder of test files, when its names are read, then each .rs file gives its stem.
    let mut stems = BTreeSet::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            stems.insert(path.file_stem().unwrap().to_string_lossy().into_owned());
        }
    }
    stems
}

/// The exceptions named between the markers: each `# stem: reason` line gives its stem.
fn exception_stems(text: &str) -> BTreeSet<String> {
    // Given the workflow text, when the marked list is read, then each stem with a reason is returned.
    let mut stems = BTreeSet::new();
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line == MARKER_BEGIN {
            inside = true;
        } else if line == MARKER_END {
            inside = false;
        } else if inside {
            if let Some(body) = line.strip_prefix('#') {
                if let Some((stem, reason)) = body.split_once(':') {
                    let stem = stem.trim();
                    if !stem.is_empty() && !stem.starts_with('(') && !reason.trim().is_empty() {
                        stems.insert(stem.trim().to_string());
                    }
                }
            }
        }
    }
    stems
}

/// The files that no job runs. A job that runs the whole package covers every file. A job that
/// names files with `--test` covers only those names.
fn files_not_run(text: &str, stems: &BTreeSet<String>) -> Vec<String> {
    // Given the workflow text and the file stems, when the C package test lines are read, then the stems
    // that no line runs and no exception names are returned.
    let mut covered: BTreeSet<String> = exception_stems(text);
    let mut whole_package = false;
    for line in text.lines() {
        if !(line.contains("test") && line.contains(PACKAGE_ARG)) {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        if !words.contains(&"--test") {
            whole_package = true;
        }
        for pair in words.windows(2) {
            if pair[0] == "--test" {
                covered.insert(pair[1].to_string());
            }
        }
    }
    if whole_package {
        return Vec::new();
    }
    stems
        .iter()
        .filter(|stem| !covered.contains(*stem))
        .cloned()
        .collect()
}

fn workflow_text() -> String {
    // Given the platform workflow file, when it is read, then its text is returned.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(".github/workflows/platform-tests.yml")).unwrap()
}

#[test]
fn every_capi_test_file_runs_in_the_platform_workflow_or_is_an_exception() {
    // Given the test files of capi/tests/ and the platform workflow, when the files are compared,
    // then no file is missing from the jobs and no file is missing from the exception list.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let stems = test_stems(&root.join("capi/tests"));
    assert!(stems.contains("coverage") && stems.contains("package_workflow"));
    let missing = files_not_run(&workflow_text(), &stems);
    assert!(missing.is_empty(), "not run by any job: {missing:?}");
}

#[test]
fn the_old_workflow_leaves_out_two_files() {
    // Given the test lines of the old workflow, when the files are compared, then coverage and
    // package_workflow are reported as not run.
    let old = "          cargo test --release --locked -j 2 -p \"$C_LIBRARY_PACKAGE\" --test boundary --test cross --test lightcurve --test replay --test stream \"${extra[@]}\"\n";
    let stems: BTreeSet<String> = [
        "boundary",
        "coverage",
        "cross",
        "lightcurve",
        "package_workflow",
        "replay",
        "stream",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let missing = files_not_run(old, &stems);
    assert_eq!(
        missing,
        vec!["coverage".to_string(), "package_workflow".to_string()]
    );
}

#[test]
fn a_new_file_in_no_job_and_no_exception_is_reported() {
    // Given a new test file that no job names and the workflow has no exception for it, when the files are
    // compared, then the new file is reported.
    let text = workflow_text();
    let mut stems = BTreeSet::new();
    stems.insert("brand_new_test".to_string());
    let text_without_whole_run = text.replace(PACKAGE_ARG, "-p demo --test other");
    let missing = files_not_run(&text_without_whole_run, &stems);
    assert_eq!(missing, vec!["brand_new_test".to_string()]);
}

#[test]
fn an_exception_needs_a_reason() {
    // Given exception lines with and without a reason, when the marked list is read, then only the line with a reason counts.
    let text = format!(
        "{MARKER_BEGIN}\n# alpha: needs the foreign tool\n# beta:\n# (none): nothing\n{MARKER_END}\n"
    );
    let stems = exception_stems(&text);
    assert_eq!(
        stems.into_iter().collect::<Vec<_>>(),
        vec!["alpha".to_string()]
    );
}

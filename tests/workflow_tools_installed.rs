//! Checks that each workflow installs the programs it calls and defines the names it uses.

use std::path::Path;

/// Reads the workflows; `None` when the folder is absent (unpacked crate file).
fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here: check skipped");
        return None;
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    Some(out)
}

/// Splits a workflow into (job name, job text) pieces; the part before `jobs:` is the header.
fn split_jobs(text: &str) -> (String, Vec<(String, String)>) {
    let mut header = String::new();
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
        } else if !in_jobs {
            header.push_str(line);
            header.push('\n');
        } else if line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            jobs.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = jobs.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    (header, jobs)
}

fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with('#'))
}

fn lib_names(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4].iter().collect::<String>() == "LIB_" {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            found.push(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

/// Returns the problems found in one workflow file.
fn problems(file: &str, text: &str) -> Vec<String> {
    let (header, jobs) = split_jobs(text);
    let mut bad = Vec::new();
    for name in lib_names(&code_lines(text).collect::<Vec<_>>().join("\n")) {
        let key = format!("{name}:");
        if !text.lines().any(|l| l.trim_start().starts_with(&key)) {
            bad.push(format!("{file}: ${name} is used but not defined"));
        }
    }
    let _ = header;
    for (job, body) in &jobs {
        let lines: Vec<&str> = code_lines(body).collect();
        let first = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
        let setup_java = first(&|l| l.contains("uses: actions/setup-java@"));
        let calls = |l: &str, word: &str| {
            l.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '/'))
                .any(|w| w == word)
        };
        for tool in ["javac", "java", "mvn"] {
            if let Some(at) = first(&|l| {
                !l.contains("--enable-native-access") && calls(l, tool)
                    || (tool == "java" && calls(l, "java"))
            }) {
                if setup_java.is_none_or(|s| s > at) {
                    bad.push(format!(
                        "{file}: job {job} calls {tool} with no earlier setup-java step"
                    ));
                }
            }
        }
        for l in &lines {
            if l.contains("JAVA_HOME_") {
                bad.push(format!(
                    "{file}: job {job} names a machine Java: {}",
                    l.trim()
                ));
            }
        }
        for tool in ["cpanm", "pytest"] {
            let Some(at) = first(&|l| {
                let t = l.trim_start();
                !t.starts_with("- name:")
                    && !t.contains("install pytest")
                    && !t.contains("install -y cpanminus")
                    && calls(l, tool)
            }) else {
                continue;
            };
            let install = first(&|l| {
                let t = l.trim();
                (tool == "cpanm" && t.contains("install -y cpanminus"))
                    || (tool == "pytest" && t.contains("install") && t.contains("pytest"))
            });
            if install.is_none_or(|s| s >= at) {
                bad.push(format!(
                    "{file}: job {job} calls {tool} with no earlier install step"
                ));
            }
            if tool == "cpanm" {
                let env_at = first(&|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
                if env_at.is_none_or(|s| s >= at) {
                    bad.push(format!(
                        "{file}: job {job} calls cpanm with no earlier PERL5LIB in GITHUB_ENV"
                    ));
                }
            }
        }
    }
    bad
}

#[test]
fn every_workflow_installs_what_it_calls() {
    // Given each workflow, when it is read, then every program it calls is installed in the same job.
    let Some(all) = workflows() else { return };
    assert!(!all.is_empty(), "the folder has no workflow file");
    let bad: Vec<String> = all.iter().flat_map(|(f, t)| problems(f, t)).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    // Given a workflow with an undefined `$LIB_` name, when the test runs, then it fails and names it.
    let text = "name: x\nenv:\n  LIB_A: 1\njobs:\n  b:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let bad = problems("x.yml", text);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("LIB_MISSING"));
}

#[test]
fn missing_install_and_setup_steps_fail() {
    // Given jobs with cpanm, pytest and java calls and no install step, then each is named.
    let text = "jobs:\n  a:\n    steps:\n      - run: cpanm X\n      - run: pytest\n      - run: mvn package\n";
    let bad = problems("x.yml", text);
    assert_eq!(bad.len(), 4, "{bad:?}");
}

//! Tests for install page registry-absence checks.

#[cfg(test)]
use std::path::Path;

#[cfg(test)]
fn find_registry_absence(path: &str, text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let absences = ["not on", "not yet on", "not in"];
    let registries = [
        "nuget",
        "maven central",
        "npm",
        "cpan",
        "pypi",
        "crates.io",
    ];
    for line in lower.lines() {
        let has_absence = absences.iter().any(|a| line.contains(a));
        let has_registry = registries.iter().any(|r| line.contains(r));
        if has_absence && has_registry {
            return Some(format!("{path}: claims package is absent from registry"));
        }
    }
    None
}

#[test]
fn rejects_nuget_absence_and_names_page() {
    let err = find_registry_absence(
        "csharp/README.md",
        "The package is not on NuGet yet.",
    );
    let msg = err.expect("expected failure for NuGet absence sentence");
    assert!(msg.contains("csharp/README.md"), "got: {msg}");
}

#[test]
fn user_pages_have_no_registry_absence_claims() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = [
        "README.md",
        "csharp/README.md",
        "java/README.md",
        "docs/perl.md",
        "vb/README.md",
        "wasm/js/README.md",
    ];
    let mut checked = 0usize;
    for rel in pages {
        let full = root.join(rel);
        if !full.is_file() {
            continue;
        }
        checked += 1;
        let text = std::fs::read_to_string(&full).expect("read user page");
        if let Some(err) = find_registry_absence(rel, &text) {
            panic!("{err}");
        }
    }
    if checked == 0 {
        eprintln!("SKIPPED: language folders and user pages are absent in unpacked crate");
    }
}

//! Checks the install section of `python/README.md`: the `PyPI` install line comes first,
//! the source build is a second part, and the page does not say the package is unpublished.

use std::path::Path;

/// The page, or `None` when the file is not in this tree (the unpacked crate has no `python/`).
fn page() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("python/README.md");
    std::fs::read_to_string(path).ok()
}

/// The text from `## Install` up to the next level-2 heading.
fn install_section(text: &str) -> &str {
    let start = text
        .find("## Install")
        .expect("the page has an Install section");
    let rest = &text[start + "## Install".len()..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

/// True when a fenced block of the section holds the `PyPI` install line as its own line.
fn has_pypi_install_line(section: &str) -> bool {
    section
        .lines()
        .any(|line| line.trim() == "pip install pyrmathspectralest")
}

fn says_unpublished(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("not published") || lower.contains("not yet published")
}

#[test]
fn install_section_starts_with_the_pypi_install_line() {
    // Given the Python page, when its Install section is read,
    // then a block holds `pip install pyrmathspectralest` before the source build.
    let Some(text) = page() else {
        return;
    };
    let section = install_section(&text);
    let line_at = section
        .find("pip install pyrmathspectralest")
        .expect("the install line is in the Install section");
    let build_at = section
        .find("### Build from the source")
        .expect("the source build is a second part");
    assert!(
        line_at < build_at,
        "the PyPI install comes before the source build"
    );
    assert!(has_pypi_install_line(section));
}

#[test]
fn page_does_not_say_the_python_package_is_unpublished() {
    // Given the Python page, when it is read,
    // then no sentence says that the package is not published.
    let Some(text) = page() else {
        return;
    };
    assert!(
        !says_unpublished(&text),
        "the page must not say the package is not published"
    );
}

#[test]
fn source_build_commands_are_in_the_documented_order() {
    // Given the source build part, when its commands are read,
    // then the cargo build comes before the Python import check.
    let Some(text) = page() else {
        return;
    };
    let section = install_section(&text);
    let build_at = section
        .find("### Build from the source")
        .expect("source build part");
    let rest = &section[build_at..];
    let cargo_at = rest.find("cargo build --release -p ricemath-spectral-est-capi");
    let import_at = rest.find("PYTHONPATH=python python3 -c \"import pyrmathspectralest\"");
    match (cargo_at, import_at) {
        (Some(c), Some(i)) => assert!(c < i, "the library is built before the import check"),
        _ => panic!("the source build part holds both commands"),
    }
}

#[test]
fn a_section_without_the_install_line_fails_the_check() {
    // Given a page whose install block lacks the PyPI line,
    // when the same check runs,
    // then it reports the missing line.
    let without = "## Install\n\n```text\ncargo build --release\n```\n\n## Example\n";
    let section = install_section(without);
    assert!(!has_pypi_install_line(section));
}

#[test]
fn the_unpublished_check_catches_the_sentence() {
    // Given a sentence that says the package is not published,
    // when the check runs, then it reports it.
    assert!(says_unpublished("The Python package is not published yet."));
    assert!(!says_unpublished(
        "The release on PyPI can have fewer functions."
    ));
}

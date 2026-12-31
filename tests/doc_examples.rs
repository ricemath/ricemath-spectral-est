//! Run the Rust examples printed in the task guides.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
fn guides() -> Option<Vec<PathBuf>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    if !folder.is_dir() {
        println!("SKIP: docs/guide is absent from this package");
        return None;
    }
    let index = std::fs::read_to_string(folder.join("index.md")).unwrap();
    assert!(index.contains("](numbers-with-an-uncertainty.md)"));
    let mut pages: Vec<_> = index
        .lines()
        .filter(|line| line.starts_with("- ["))
        .filter_map(|line| line.split_once("](").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split_once(')').map(|(name, _)| name))
        .filter(|name| *name != "numbers-with-an-uncertainty.md")
        .map(|name| folder.join(name))
        .collect();
    pages.sort();
    pages.dedup();
    assert!(
        pages.len() >= 4,
        "the index needs at least four task guides"
    );
    Some(pages)
}

#[cfg(test)]
fn block<'a>(page: &'a str, language: &str) -> &'a str {
    let marker = format!("```{language}\n");
    let blocks: Vec<_> = page.split(&marker).skip(1).collect();
    assert_eq!(blocks.len(), 1, "expected one {language} block");
    blocks[0].split_once("```").unwrap().0
}

#[test]
fn index_links_complete_guides() {
    // Given the index, when each task guide is read, then both examples and the input rules exist.
    let Some(pages) = guides() else { return };
    for path in pages {
        let page = std::fs::read_to_string(&path).unwrap();
        for language in ["rust", "python", "output"] {
            assert!(!block(&page, language).is_empty(), "{}", path.display());
        }
        for section in ["## Inputs", "## Errors", "## Pitfalls", "## Related"] {
            assert!(page.contains(section), "{}: {section}", path.display());
        }
    }
}

#[cfg(test)]
fn collect_libraries(folder: &Path, depth: usize, libraries: &mut Vec<PathBuf>) {
    if depth > 4 {
        return;
    }
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "rlib") {
            libraries.push(path);
        } else if path.is_dir()
            && path.file_name().is_some_and(|name| {
                name != "incremental" && name != ".fingerprint" && name != "examples"
            })
        {
            collect_libraries(&path, depth + 1, libraries);
        }
    }
}

#[cfg(test)]
fn run_rust(page: &str, name: &str) -> String {
    let executable = std::env::current_exe().unwrap();
    let profile = executable
        .ancestors()
        .find(|path| path.join("build").is_dir())
        .unwrap();
    let mut libraries = Vec::new();
    collect_libraries(profile, 0, &mut libraries);
    let library = libraries
        .iter()
        .find(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("libricemath_spectral_est-")
        })
        .unwrap();
    let work = std::env::temp_dir().join(format!("guide-examples-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let source = work.join("example.rs");
    let binary = work.join(format!("example{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&source, block(page, "rust")).unwrap();
    let mut compiler = Command::new("rustc");
    for path in &libraries {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", path.parent().unwrap().display()));
    }
    let built = compiler
        .arg("--edition=2024")
        .arg(&source)
        .arg("--extern")
        .arg(format!("ricemath_spectral_est={}", library.display()))
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let output = Command::new(binary).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::remove_dir_all(work).unwrap();
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn rust_guide_examples_match_the_page_results() {
    // Given each guide, when its Rust block runs, then its output equals the printed result.
    let Some(pages) = guides() else { return };
    for path in pages {
        let page = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            run_rust(&page, path.file_stem().unwrap().to_str().unwrap()),
            block(&page, "output"),
            "{}",
            path.display()
        );
    }
}

#[test]
fn wrong_guide_result_is_rejected() {
    // Given a wrong result, when the example runs, then comparison rejects the changed page.
    let Some(pages) = guides() else { return };
    let page = std::fs::read_to_string(&pages[0]).unwrap();
    let expected = block(&page, "output");
    let wrong_number = expected.replacen('0', "9", 1);
    assert_ne!(expected, wrong_number);
    let wrong = page.replace(expected, &wrong_number);
    assert_ne!(run_rust(&wrong, "wrong-result"), block(&wrong, "output"));
}

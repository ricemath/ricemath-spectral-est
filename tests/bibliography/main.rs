//! Tests of `tools/bibliography.py --check`: each failure on a small sample tree.

#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::process::Command;
#[cfg(test)]
use std::sync::Once;

#[cfg(test)]
const SRC: &str = "pub struct Complex<T> {\n    pub re: T,\n}\n\nimpl<T> Complex<T> {\n    /// Make one.\n    pub const fn new(re: T) -> Self {\n        Self { re }\n    }\n}\n\n/// Plain.\npub fn alpha() {}\n";
#[cfg(test)]
const WORKS: &str = "[smith1999]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"T\"\nyear = 1999\nchecked = \"no\"\n";
#[cfg(test)]
const FUNCS: &str = "[\"Complex::new\"]\nkind = \"definition\"\nmethod = \"docs/methods/complex.md#complexnew\"\n\n[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/complex.md#alpha\"\nrefs = [{ work = \"smith1999\", locator = \"Eq. 1\", read = \"direct\" }]\n";
#[cfg(test)]
const METHODS: &str = "# Methods\n\n## Complex::new\n\nText.\n\n## alpha\n\nText.\n";

#[cfg(test)]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(test)]
fn tools_available() -> bool {
    static NOTICE: Once = Once::new();
    let available = root().join("tools").is_dir();
    if !available {
        NOTICE.call_once(|| println!("bibliography tests skipped: tools/ is absent"));
    }
    available
}

#[cfg(test)]
fn put(dir: &Path, file: &str, text: &str) {
    let path = dir.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[cfg(test)]
fn run(dir: &Path, mode: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/bibliography.py"))
        .arg(mode)
        .arg("--root")
        .arg(dir)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A good sample tree in its own folder; `--write` has been run, so `--check` passes.
#[cfg(test)]
fn sample(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bibliography")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    put(&dir, "src/complex.rs", SRC);
    put(&dir, "docs/bibliography/works.toml", WORKS);
    put(&dir, "docs/bibliography/functions.toml", FUNCS);
    put(&dir, "docs/bibliography/first-gaps.txt", "");
    put(&dir, "docs/missing-citations.txt", "");
    put(&dir, "docs/methods/complex.md", METHODS);
    assert!(run(&dir, "--write").0);
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "{text}");
    dir
}

/// Change one input of a good sample, run the check, and demand a failure that names `needle`.
#[cfg(test)]
fn fails(name: &str, file: &str, from: &str, to: &str, needle: &str) {
    let dir = sample(name);
    let path = dir.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} has no {from:?}");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
    let (ok, text) = run(&dir, "--check");
    assert!(!ok, "the check passed: {text}");
    assert!(text.contains(needle), "{needle:?} not in: {text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_public_function_with_no_entry_fails_and_is_named() {
        if !tools_available() {
            return;
        }
        // Given a public function with no entry, when the check runs, then it fails and names it.
        fails(
            "no_entry",
            "src/complex.rs",
            "pub fn alpha() {}",
            "pub fn alpha() {}\npub fn beta() {}",
            "beta: no entry",
        );
    }

    #[test]
    fn an_incomplete_function_must_be_in_the_gap_list() {
        if !tools_available() {
            return;
        }
        // Given a ref with read none, when the check runs, then the function must be in the gap list.
        fails(
            "not_in_gap",
            "docs/bibliography/functions.toml",
            "read = \"direct\"",
            "read = \"none\"",
            "alpha: not complete",
        );
    }

    #[test]
    fn a_gap_name_that_is_not_in_first_gaps_fails() {
        if !tools_available() {
            return;
        }
        // Given a gap line with a name that is not in first-gaps.txt, when the check runs, then it fails.
        let dir = sample("not_first");
        fs::write(
            dir.join("docs/bibliography/functions.toml"),
            FUNCS.replace("read = \"direct\"", "read = \"none\""),
        )
        .unwrap();
        fs::write(dir.join("docs/missing-citations.txt"), "alpha\tnot read\n").unwrap();
        let (ok, text) = run(&dir, "--check");
        assert!(
            !ok && text.contains("alpha: not in docs/bibliography/first-gaps.txt"),
            "{text}"
        );
        fs::write(dir.join("docs/bibliography/first-gaps.txt"), "alpha\n").unwrap();
        assert!(run(&dir, "--write").0);
        assert!(run(&dir, "--check").0, "a listed gap passes");
    }

    #[test]
    fn a_complete_function_in_the_gap_list_fails() {
        if !tools_available() {
            return;
        }
        // Given a complete function with a gap line, when the check runs, then it fails.
        let dir = sample("complete_gap");
        fs::write(dir.join("docs/missing-citations.txt"), "alpha\tnot read\n").unwrap();
        fs::write(dir.join("docs/bibliography/first-gaps.txt"), "alpha\n").unwrap();
        let (ok, text) = run(&dir, "--check");
        assert!(
            !ok && text.contains("alpha: the function is complete"),
            "{text}"
        );
    }

    #[test]
    fn an_entry_for_a_name_that_is_not_in_src_fails() {
        if !tools_available() {
            return;
        }
        fails(
            "no_fn",
            "docs/bibliography/functions.toml",
            "[\"alpha\"]",
            "[\"gamma\"]",
            "gamma: the function is not in src/",
        );
    }

    #[test]
    fn a_ref_that_names_no_work_fails() {
        if !tools_available() {
            return;
        }
        fails(
            "no_work",
            "docs/bibliography/functions.toml",
            "work = \"smith1999\"",
            "work = \"jones2000\"",
            "ref names the work 'jones2000'",
        );
    }

    #[test]
    fn a_missing_via_or_heading_fails() {
        if !tools_available() {
            return;
        }
        fails(
            "via",
            "docs/bibliography/functions.toml",
            "read = \"direct\"",
            "read = \"via\"",
            "read via needs `via`",
        );
        fails(
            "heading",
            "docs/methods/complex.md",
            "## alpha",
            "## other",
            "alpha: write the section",
        );
    }

    #[test]
    fn a_direct_ref_with_no_locator_fails() {
        if !tools_available() {
            return;
        }
        fails(
            "locator",
            "docs/bibliography/functions.toml",
            "locator = \"Eq. 1\"",
            "locator = \"missing\"",
            "a direct ref needs a locator",
        );
    }

    #[test]
    fn a_doc_comment_that_differs_from_write_fails() {
        if !tools_available() {
            return;
        }
        fails(
            "differs",
            "src/complex.rs",
            "/// Plain.\n",
            "/// Plain.\n///\n/// # References\n///\n/// - Wrong.\n",
            "src/complex.rs: differs from the generated text",
        );
    }

    #[test]
    fn check_writes_the_files_that_are_not_in_git_and_does_not_compare_them() {
        if !tools_available() {
            return;
        }
        // Given an old works.bib, when the check runs, then it passes and writes the file again.
        let dir = sample("not_compared");
        let path = dir.join("docs/bibliography/works.bib");
        let good = fs::read_to_string(&path).unwrap();
        fs::write(&path, "old\n").unwrap();
        let (ok, text) = run(&dir, "--check");
        assert!(ok, "{text}");
        assert_eq!(fs::read_to_string(&path).unwrap(), good);
    }

    #[test]
    fn the_real_repository_passes() {
        if !tools_available() {
            return;
        }
        // Given the library, when the check runs on it, then it passes.
        let (ok, text) = run(&root(), "--check");
        assert!(ok, "{text}");
    }
}

#[cfg(not(test))]
fn main() {}

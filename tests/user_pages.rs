//! Checks the form of the user pages with `tools/check_pages.py`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn run(script: &Path, args: &[&str]) -> Option<(bool, String)> {
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .args(args)
        .output()
        .ok()?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Some((out.status.success(), text))
}

#[test]
fn every_user_page_has_the_mark_the_language_line_and_the_footer() {
    // Given the repository, when the page check runs, then it exits 0 and counts the pages.
    let Some((ok, text)) = run(&root().join("tools/check_pages.py"), &[]) else {
        return;
    };
    assert!(ok, "{text}");
    assert!(text.contains("user pages: ok"), "{text}");
}

#[test]
fn a_page_without_the_footer_fails_and_is_named() {
    // Given a folder with a README.md that has no footer, when the check runs, then it fails and names README.md.
    let dir: PathBuf = std::env::temp_dir().join(format!("user-pages-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tools")).unwrap();
    std::fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .unwrap();
    std::fs::write(
        dir.join("README.md"),
        "# t\n\n**Languages:** x\n\n## Release notes\n\n<!-- user-page -->\n",
    )
    .unwrap();
    let result = run(&dir.join("tools/check_pages.py"), &[]);
    std::fs::remove_dir_all(&dir).unwrap();
    let Some((ok, text)) = result else {
        return;
    };
    assert!(!ok, "{text}");
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
}

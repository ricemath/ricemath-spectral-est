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

#[test]
fn six_function_sections_have_short_distinct_paragraphs() {
    // Given the six named functions, when the page is read, then each has a short, distinct text.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    let expected = [
        "Complex::new",
        "DampedRandomWalk::from_sf_infinity",
        "DampedRandomWalk::from_driving_amplitude",
        "Welch::new",
        "Welch::finish",
        "Welch::push",
    ];
    let mut texts = Vec::new();
    let sections: Vec<_> = page.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), expected.len());
    for (section, name) in sections.iter().zip(expected) {
        let (heading, body) = section.split_once('\n').unwrap();
        assert_eq!(heading, name);
        let text = body.trim().strip_prefix("**In plain words:** ").unwrap();
        assert!(!text.contains('\n'), "{name}: use one paragraph");
        assert!(text.split_whitespace().count() <= 45, "{name}");
        assert!((1..=3).contains(&text.matches('.').count()), "{name}");
        assert!(
            text.starts_with("Gives ") || text.starts_with("Adds "),
            "{name}: start with a verb"
        );
        assert!(text.contains(". Use it "), "{name}: give a use");
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || " ,.;'".contains(c)),
            "{name}: plain words only"
        );
        assert!(!texts.contains(&text), "{name}: repeated text");
        texts.push(text);
    }
}

#[test]
fn checker_rejects_bad_texts_and_accepts_function_pages() {
    // Given fault cases and the pages, when the checker runs, then its self-test and page check pass.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_plain_words.py"))
        .output()
        .expect("python3 must be installed");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("check_plain_words: ok,"));
}

#[test]
fn gate_runs_the_plain_words_check_before_success() {
    // Given the gate part, when the gate runs, then it loads the part before its success line.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let command = "python3 -I tools/check_plain_words.py";
    let part = std::fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh")).unwrap();
    assert!(part.lines().any(|line| line == command));
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    let check = gate
        .find("for part in tools/gate.d/[0-9][0-9]-*.sh; do")
        .expect("gate must load numbered parts");
    assert!(gate[check..].contains("(. \"./$part\")"));
    let success = gate.rfind("GATE GREEN").expect("gate must name success");
    assert!(check < success);
}

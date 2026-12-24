//! Checks the release workflows and the release document.

fn read(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn workflows_publish_only_for_their_own_tag_without_a_stored_token() {
    // Given the three workflows, when they are read, then each has its own tag, a pinned action and no registry secret.
    for (file, tag) in [
        ("release.yml", "refs/tags/v"),
        ("npm.yml", "npm-v"),
        ("cpan.yml", "perl-v"),
    ] {
        let text = read(&format!(".github/workflows/{file}"));
        assert!(text.contains("workflow_dispatch:"), "{file}");
        assert!(text.contains(tag), "{file}");
        assert!(!text.contains("NPM_TOKEN"), "{file}");
        assert!(
            !text.contains("CARGO_REGISTRY_TOKEN: ${{ secrets."),
            "{file}"
        );
        for line in text
            .lines()
            .filter(|l| l.contains("uses:") && l.contains('@'))
        {
            let id = line
                .split('@')
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap();
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{line}"
            );
        }
    }
    let cpan = read(".github/workflows/cpan.yml");
    assert!(cpan.contains("secrets.PAUSE_USER") && cpan.contains("environment: cpan"));
    assert!(cpan.contains("Math-RiceMath-SpectralEst"));
    assert!(read(".github/workflows/release.yml").contains("id-token: write"));
}

#[test]
fn workflows_are_valid_yaml_by_shape_and_use_files_that_exist() {
    // Given the workflows, when their scripts are named, then each script exists in the repository.
    for file in ["release.yml", "npm.yml", "cpan.yml"] {
        let text = read(&format!(".github/workflows/{file}"));
        assert!(!text.contains('\t'), "{file} has a tab");
        assert!(text.contains("\njobs:\n"), "{file}");
    }
    let npm = read(".github/workflows/npm.yml");
    for script in ["wasm/build-npm.sh", "wasm/tests/package.mjs"] {
        assert!(npm.contains(script));
        read(script);
    }
    read("perl/Makefile.PL");
}

#[test]
fn go_has_licence_files_and_the_release_document_names_each_registry() {
    // Given go/ and docs/release-first.md, when they are read, then the files and the path are there.
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(read(&format!("go/{name}")), read(name), "{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/spectral-est\n"));
    let doc = read("docs/release-first.md");
    for want in [
        "## crates.io",
        "`v<version>`",
        "## npm",
        "`npm-v<version>`",
        "## CPAN",
        "`perl-v<version>`",
        "## Go",
        "`go/v<version>`",
        "Check:",
    ] {
        assert!(doc.contains(want), "{want}");
    }
}

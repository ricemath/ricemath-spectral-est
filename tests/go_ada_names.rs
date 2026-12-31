//! Checks the final names and fields of the Go module and the Ada crate.
//! The folders may be absent in an unpacked crate file; then the test passes.

use std::path::Path;

#[cfg(test)]
fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn go_module_and_ada_crate_have_their_final_names_and_fields() {
    // Given the Go module and the Ada crate file, when the check runs, then the names and fields are there.
    let root_path = std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let root = Path::new(&root_path);
    if !root.join("go").is_dir() || !root.join("ada").is_dir() {
        eprintln!("SKIPPED: go/ or ada/ is not in this copy of the crate");
        return;
    }
    let gomod = read(root, "go/go.mod");
    assert_eq!(
        gomod.lines().next(),
        Some("module ricemath.com/spectral-est"),
        "go/go.mod module path"
    );
    let doc = read(root, "go/doc.go");
    assert!(doc.contains("\npackage spectralest\n"), "go/doc.go package");
    assert!(doc.contains("Example:"), "go/doc.go example");
    assert!(doc.contains("docs/go.md"), "go/doc.go list of functions");
    let readme = read(root, "go/README.md");
    assert!(
        readme.contains("ricemath.com/spectral-est"),
        "go/README.md module path"
    );

    let alire = read(root, "ada/alire.toml");
    for line in [
        "name = \"ricemath_spectral_est\"",
        "licenses = \"MIT OR Apache-2.0\"",
        "website = \"https://ricemath.com/spectral-est\"",
        "authors = [\"Kevin J. Rice\"]",
    ] {
        assert!(alire.lines().any(|l| l == line), "ada/alire.toml: {line}");
    }
    let cargo = read(root, "Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|v| v.strip_suffix('"'))
        .expect("Cargo.toml version");
    assert!(
        alire
            .lines()
            .any(|l| l == format!("version = \"{version}\"")),
        "ada/alire.toml version differs from Cargo.toml"
    );
}

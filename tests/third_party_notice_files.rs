//! Checks that each compiled package carries the licence files and NOTICE of the root.

fn read(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn go_and_notice_copies_equal_the_root_notice() {
    // Given the root NOTICE, when go/NOTICE is read, then the two files are equal (NOTICE, go/NOTICE).
    assert_eq!(read("NOTICE"), read("go/NOTICE"));
}

#[test]
fn notice_names_libm_as_mit_only_and_points_to_its_section() {
    // Given the first part of NOTICE, when libm is read, then its licence is MIT and the section exists.
    let notice = read("NOTICE");
    assert!(notice.contains("which is licensed under MIT only"));
    assert!(!notice.contains("libm 0.2.16 (MIT OR Apache"));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    assert_eq!(notice.matches("==== Licence texts of the code").count(), 1);
}

#[test]
fn wheel_npm_and_c_archive_copy_notice_with_the_licences() {
    // Given the packaging files, when they are read, then each copies NOTICE with LICENSE-MIT and LICENSE-APACHE.
    let wheels = read(".github/workflows/platform-wheels.yml");
    assert!(wheels.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
    assert!(!wheels.contains("cp LICENSE-MIT LICENSE-APACHE python/"));
    assert!(
        read("python/pyproject.toml")
            .contains("license-files = [\"LICENSE-MIT\", \"LICENSE-APACHE\", \"NOTICE\"]")
    );
    assert!(read("wasm/build-npm.sh").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    let package = read("wasm/js/package.json");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(package.contains(&format!("\"{name}\"")), "{name}");
    }
    assert!(
        read(".github/workflows/c-release.yml").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE")
    );
}

#[test]
fn gate_checks_the_notices_and_copies_the_licences_into_python() {
    // Given the gate, when it is read, then it runs the notices check and copies the three files into python/.
    let gate = read("tools/gate.sh");
    assert!(gate.contains("python3 -I tools/third_party_notices.py\n"));
    assert!(gate.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}

#[test]
fn copies_of_the_licence_files_are_kept_out_of_git() {
    // Given .gitignore, when it is read, then the python and npm copies are ignored.
    let ignore = read(".gitignore");
    for path in ["python/NOTICE", "python/LICENSE-MIT", "wasm/js/NOTICE"] {
        assert!(ignore.lines().any(|l| l == path), "{path}");
    }
}

//! Checks the C archive workflow.

fn text() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(".github/workflows/c-release.yml")).unwrap()
}

#[test]
fn actions_have_full_commit_ids_and_no_retired_runner() {
    // Given c-release.yml, when it is read, then each action has a full commit id and no runner is retired.
    let text = text();
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let reference = line.split('@').nth(1).unwrap();
        let id = reference.split_whitespace().next().unwrap();
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
        count += 1;
    }
    assert!(count >= 4);
    assert!(!text.contains("macos-13") && !text.contains("macos-14"));
    assert!(!text.contains("uses: ricemath/"));
}

#[test]
fn only_a_tag_publishes_and_names_match_cargo() {
    // Given c-release.yml, when it is read, then only a tag publishes and the names are those of Cargo.toml.
    let text = text();
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')"));
    for name in [
        "LIB_CAPI_PACKAGE: ricemath-spectral-est-capi",
        "LIB_CAPI_FILE: ricemath_spectral_est_capi",
        "LIB_HEADER: ricemath_spectral_est.h",
    ] {
        assert!(text.contains(name), "{name}");
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let capi = std::fs::read_to_string(root.join("capi/Cargo.toml")).unwrap();
    assert!(capi.contains("name = \"ricemath-spectral-est-capi\""));
    assert!(capi.contains("name = \"ricemath_spectral_est_capi\""));
    assert!(root.join("capi/include/ricemath_spectral_est.h").is_file());
}

#[test]
fn six_targets_in_both_lists_and_one_checksum_file() {
    // Given c-release.yml, when it is read, then six targets are in the matrix and the publish list (ten archives with the levels), and the file is SHA256SUMS.
    let text = text();
    let targets = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ];
    let (build, release) = text.split_once("  release:\n").unwrap();
    for t in targets {
        assert!(build.contains(&format!("- target: {t}")), "{t}");
        assert!(release.contains(t), "{t}");
    }
    assert!(build.contains("windows-11-arm") && build.contains("vsarch: arm64"));
    assert!(release.contains("-eq 10"));
    assert!(release.contains("> SHA256SUMS\n"));
    assert!(!text.contains("SHA256SUMS.txt"));
}

#[test]
fn windows_arm_and_x86_64_levels_are_in_the_matrix() {
    // Given the matrix of c-release.yml, when it is read, then Windows on ARM and the levels v3 and v4 are there and the baseline names are unchanged.
    let text = text();
    let (build, release) = text.split_once("  release:\n").unwrap();
    assert!(build.contains("- target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert_eq!(build.matches("level: baseline").count(), 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("- target: {target}\n");
            let found = build.match_indices(&entry).any(|(at, _)| {
                let block: String = build[at..].lines().take(8).collect::<Vec<_>>().join("\n");
                block.contains(&format!("level: {level}\n"))
                    && block.contains(&format!(
                        "rustflags: -C target-cpu={level} -C target-feature=-fma"
                    ))
            });
            assert!(found, "{target} {level}");
        }
    }
    assert_eq!(build.matches("rustflags: ").count(), 4);
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("package=\"${package}-${LEVEL}\""));
    assert!(build.contains("package=\"${LIB_CAPI_PACKAGE}-${version}-${TARGET}\""));
    assert!(release.contains("-eq 10"));
    assert!(release.contains("x86-64-v3 x86-64-v4"));
}

//! Checks the shared workflow calls and checkout attributes.

#[test]
fn build_and_test_jobs_call_pinned_shared_workflows_without_publish() {
    // Given the package manifests, when the workflow calls are read, then they use these packages.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pin = "cf8d8115f098bbce09c3b430c688cb653932723a";
    for (file, shared) in [
        ("release-ci.yml", "platform-tests"),
        ("wheels.yml", "platform-wheels"),
    ] {
        let text = std::fs::read_to_string(root.join(".github/workflows").join(file)).unwrap();
        assert!(text.contains(&format!(
            "uses: ricemath/ricemath-beams/.github/workflows/{shared}.yml@{pin}"
        )));
        let tags = if file == "wheels.yml" {
            "tags: ['py-v*']"
        } else {
            "tags: ['v*']"
        };
        assert!(text.contains(tags));
        assert!(text.contains("workflow_dispatch:"));
        assert!(text.contains("c-library-package: ricemath-spectral-est-capi"));
        if file != "wheels.yml" {
            assert!(!text.contains("runs-on:"));
        }
        if file == "wheels.yml" {
            assert!(text.contains("environment: pypi"));
            assert!(text.contains("id-token: write"));
            assert!(text.contains("needs: wheels"));
            assert!(text.contains("startsWith(github.ref, 'refs/tags/py-v')"));
        } else {
            assert!(!text.contains("publish:"));
            assert!(!text.contains("id-token: write"));
        }
    }
    let release = std::fs::read_to_string(root.join(".github/workflows/release-ci.yml")).unwrap();
    assert!(release.contains("crate-name: ricemath-spectral-est\n"));
    assert!(release.contains("wasm-package: ricemath-spectral-est-wasm\n"));
    let wheels = std::fs::read_to_string(root.join(".github/workflows/wheels.yml")).unwrap();
    for input in [
        "python-package: pyrmathspectralest",
        "package-kind: ctypes",
        "library-stem: ricemath_spectral_est_capi",
        "c-library-dir: capi",
        "replay-package: ricemath-spectral-est",
        "replay-results-variable: PYRMATHSPECTRALEST_EXPECTED",
        "test-command: python -m unittest discover -s python/tests -t python/tests -v",
    ] {
        assert!(wheels.contains(input), "missing input: {input}");
    }
}

#[test]
fn text_checkout_uses_lf_and_binary_assets_stay_binary() {
    // Given checkout attributes, when Git reads them, then text uses LF and binary assets stay binary.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let attributes = std::fs::read_to_string(root.join(".gitattributes")).unwrap();
    assert!(attributes.lines().any(|line| line == "* text=auto eol=lf"));
    for pattern in [
        "*.wasm", "*.png", "*.jpg", "*.jpeg", "*.gif", "*.ico", "*.pdf", "*.so", "*.dylib",
        "*.dll", "*.a", "*.lib", "*.whl",
    ] {
        assert!(
            attributes
                .lines()
                .any(|line| line == format!("{pattern} binary"))
        );
    }
}

#[test]
fn git_resolves_lf_with_windows_checkout_settings() {
    // Given Windows checkout settings, when Git resolves attributes, then text has LF line ends.
    let output = std::process::Command::new("git")
        .args([
            "-c",
            "core.autocrlf=true",
            "check-attr",
            "text",
            "eol",
            "diff",
            "--",
            "README.md",
            "wasm/js/ricemath_spectral_est.wasm",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("SKIPPED: git is not installed; cannot check repository checkout attributes");
            return;
        }
        Err(error) => panic!("could not run git: {error}"),
    };
    assert!(output.status.success(), "git check-attr failed: {output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    for attribute in [
        "README.md: text: auto",
        "README.md: eol: lf",
        "wasm/js/ricemath_spectral_est.wasm: text: unset",
        "wasm/js/ricemath_spectral_est.wasm: diff: unset",
    ] {
        assert!(text.contains(attribute), "missing attribute: {attribute}");
    }
}

#[test]
fn python_replay_is_required_by_gate_and_opt_in_elsewhere() {
    // Given no Python, when ordinary Cargo tests run, then the binding replay is excluded.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("python-replay = []"));
    assert!(
        manifest.contains(
            "[[test]]\nname = \"python_replay\"\nrequired-features = [\"python-replay\"]"
        )
    );
    // Given the gate, when it runs, then the binding replay remains mandatory.
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(gate.contains(
        "cargo test --offline --locked $J --features python-replay --test python_replay\n"
    ));
}

#[test]
fn maven_workflow_publishes_only_on_version_tags_with_pinned_actions() {
    // Given maven.yml, when it is read, then only a `v*` tag publishes, each action has a full commit id,
    // and no `uses:` line names a workflow of another repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join(".github/workflows/maven.yml")).unwrap();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: maven-central"));
    assert!(text.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(!text.contains("uses: ricemath/"));
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let (_, id) = spec.split_once('@').unwrap();
        let id = id.split_whitespace().next().unwrap();
        assert!(
            id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()),
            "{line}"
        );
    }
}

#[test]
fn nuget_workflow_publishes_only_on_version_tags_with_pinned_actions() {
    // Given nuget.yml, when it is read, then only a `v*` tag publishes, each action has a full commit id,
    // and no `uses:` line names a workflow of another repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join(".github/workflows/nuget.yml")).unwrap();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: nuget"));
    assert!(text.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(!text.contains("uses: ricemath/"));
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let (_, id) = spec.split_once('@').unwrap();
        let id = id.split_whitespace().next().unwrap();
        assert!(
            id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()),
            "{line}"
        );
    }
}

#[test]
fn repository_checkout_check_skips_with_a_reason_without_git() {
    // Given no Git, when the repository check runs, then it reports why it skips.
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "git_resolves_lf_with_windows_checkout_settings",
            "--nocapture",
        ])
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "repository check failed: {output:?}"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("SKIPPED: git is not installed"));
}

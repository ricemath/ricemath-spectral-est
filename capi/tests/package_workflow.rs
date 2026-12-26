//! The platform workflow tests the unpacked crate package in each of its three jobs.
fn workflow() -> String {
    std::fs::read_to_string("../.github/workflows/platform-tests.yml").unwrap()
}

fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    let rest = &text[start + 1..];
    let end = rest[1..].find("\n  ").map_or(rest.len(), |_| {
        rest.match_indices("\n\n  ")
            .nth(0)
            .map_or(rest.len(), |(i, _)| i)
    });
    rest[..end].to_string()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given the platform workflow, when each job is read, then it unpacks the crate and tests there.
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("package-test"), "{name}");
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    // Given the native and Alpine jobs, when read, then each rejects zero or many .crate files.
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    // Given the native job, when it runs on Windows, then the folder path is converted by cygpath.
    assert!(job(&workflow(), "native").contains("cygpath -u"));
}

#[test]
fn emulated_job_uses_a_cross_config_with_native_runners() {
    // Given the emulated job, when it runs, then CROSS_CONFIG names the file with the two native runners.
    assert!(
        job(&workflow(), "emulated")
            .contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\"")
    );
    let config = std::fs::read_to_string("../.github/cross.toml").unwrap();
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = config.find(&format!("[target.{target}]")).unwrap();
        assert!(
            config[at..]
                .lines()
                .nth(1)
                .unwrap()
                .contains("runner = \"native\"")
        );
    }
}

//! Export coverage and header checks.
#[test]
fn every_public_function_has_both_precisions() {
    let exports = include_str!("../include/ricemath_spectral_est.h");
    for module in [
        "window",
        "uncertainty",
        "taper",
        "welch",
        "frames",
        "multitaper",
        "uneven",
        "tone",
    ] {
        let source = std::fs::read_to_string(format!("../src/{module}.rs")).unwrap();
        for line in source.lines().filter(|line| line.starts_with("pub fn ")) {
            let name = line
                .trim_start_matches("pub fn ")
                .split(['<', '('])
                .next()
                .unwrap();
            assert!(
                exports.contains(&format!("int32_t rm_spectralest_{name}(")),
                "{name}"
            );
            assert!(
                exports.contains(&format!("int32_t rm_spectralest_{name}_f32(")),
                "{name}_f32"
            );
        }
    }
}

#[test]
fn streaming_methods_have_both_precisions() {
    let exports = include_str!("../include/ricemath_spectral_est.h");
    for method in ["new", "push", "finish"] {
        for suffix in ["", "_f32"] {
            assert!(exports.contains(&format!("int32_t rm_spectralest_welch_{method}{suffix}(")));
        }
    }
}

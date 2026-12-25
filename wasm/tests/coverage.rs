//! Each public function of the Rust crate has a JavaScript function and a type.
use std::fs;

fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.push(c.to_ascii_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn every_public_function_has_a_javascript_function_and_a_type() {
    let types = fs::read_to_string("js/index.d.ts").unwrap();
    let code = fs::read_to_string("js/index.js").unwrap();
    let mut seen = 0;
    for module in [
        "window",
        "uncertainty",
        "taper",
        "welch",
        "frames",
        "multitaper",
        "uneven",
        "tone",
        "cross",
    ] {
        let source = fs::read_to_string(format!("../src/{module}.rs")).unwrap();
        for line in source.lines().filter(|l| l.starts_with("pub fn ")) {
            let name = line
                .trim_start_matches("pub fn ")
                .split(['<', '('])
                .next()
                .unwrap();
            // A function `f_u` is the function `f` with the `stdDev` option in JavaScript.
            let (base, uncertain) = name.strip_suffix("_u").map_or((name, false), |b| (b, true));
            let js = camel(base);
            assert!(
                code.contains(&format!("export function {js}(")),
                "{js} in index.js"
            );
            assert!(
                types.contains(&format!("export function {js}(")),
                "{js} in index.d.ts"
            );
            if uncertain {
                let overload = types.lines().any(|l| {
                    l.contains(&format!("export function {js}("))
                        && (l.contains("stdDev: ") || l.contains("OptionsU"))
                });
                assert!(overload, "{js} has no stdDev overload in index.d.ts");
            }
            seen += 1;
        }
    }
    assert!(seen >= 30, "only {seen} functions found");
}

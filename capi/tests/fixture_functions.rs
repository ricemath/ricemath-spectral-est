//! D5.4: every fixture function has a C export in both precisions, and the row counts are known.
const HEADER: &str = include_str!("../include/ricemath_spectral_est.h");
const TABLES: [(&str, &str); 3] = [
    ("values", include_str!("../../tests/fixtures/values.tsv")),
    ("cross", include_str!("../../tests/fixtures/cross.tsv")),
    ("drw", include_str!("../../tests/fixtures/drw.tsv")),
];

/// The C export names that a fixture function name stands for. `None` means the row is not a call.
fn exports(table: &str, function: &str) -> Option<Vec<String>> {
    let names: &[&str] = match (table, function) {
        ("values", "dpss_ratios") => &["dpss"],
        ("values", "tone") => &["tone_frequency"],
        ("cross", "cross") => &["cross_spectrum"],
        ("cross", "h1") => &["transfer_h1"],
        ("cross", "h2") => &["transfer_h2"],
        ("drw", "covariance") => &["drw_covariance"],
        ("drw", "power") => &["drw_power"],
        ("drw", "structure_function") => &["drw_structure_function"],
        ("drw", "log_likelihood") => &["drw_log_likelihood"],
        ("drw", "fit_mean") => &["drw_fit_mean"],
        ("drw", "simulate") => &["drw_simulate"],
        ("drw", "splitmix") | (_, "function") => return None,
        (_, other) => return Some(vec![other.to_string()]),
    };
    Some(names.iter().map(ToString::to_string).collect())
}

#[test]
fn every_fixture_function_has_both_c_precisions_and_the_counts_are_reported() {
    let mut total = 0;
    for (table, text) in TABLES {
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            total += 1;
            let function = line.split('\t').next().unwrap();
            let Some(names) = exports(table, function) else {
                continue;
            };
            for name in names {
                for suffix in ["", "_f32"] {
                    let want = format!("int32_t rm_spectralest_{name}{suffix}(");
                    assert!(HEADER.contains(&want), "{table}: {function} has no {want}");
                }
            }
        }
    }
    // The three tables hold 317 lines in all, with their header lines.
    assert!(total > 200, "only {total} fixture lines");
    println!("fixture lines checked against the C header: {total}");
}

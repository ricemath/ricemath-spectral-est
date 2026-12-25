//! Each documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT`.

/// The report text.
const REPORT: &str = include_str!("../docs/validation-report.json");
/// The function pages.
const PAGES: &str = include_str!("../docs/pages/functions.md");

/// A documented function that the report shows under the name of its fixture function.
const ALIASES: [(&str, &str); 4] = [
    ("cross_spectrum", "cross"),
    ("transfer_h1", "h1"),
    ("transfer_h2", "h2"),
    ("tone_frequency", "tone"),
];

/// Documented functions with no reference rows, each with the reason.
const NOT_IN_REPORT: [(&str, &str); 23] = [
    (
        "coherent_gain",
        "no reference rows: closed-form window sums in tests/taper.rs",
    ),
    (
        "noise_bandwidth",
        "no reference rows: closed-form window sums in tests/taper.rs",
    ),
    (
        "welch_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
    (
        "periodogram",
        "no reference rows: checked as a one-segment Welch run in tests/cross.rs",
    ),
    (
        "cross_spectrum_scratch_len",
        "helper: gives a buffer size, no reference rows",
    ),
    (
        "istft",
        "no reference rows: checked by the round trip with stft in tests/frames.rs",
    ),
    (
        "stft_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
    (
        "analytic_signal_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
    (
        "multitaper_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
    (
        "lomb_scargle_fast",
        "no reference rows: checked against lomb_scargle in tests/uneven.rs",
    ),
    (
        "fast_scratch_len",
        "helper: gives a buffer size, no reference rows",
    ),
    (
        "lomb_scargle_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
    (
        "false_alarm_probability",
        "no reference rows: checked by closed-form properties in tests/uneven.rs",
    ),
    (
        "tone_frequency_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
    (
        "naff",
        "no reference rows: checked by property tests in tests/tone.rs",
    ),
    (
        "structure_function",
        "no reference rows: checked by constructed series in tests/lightcurve.rs",
    ),
    (
        "interpolated_cross_correlation",
        "no reference rows: checked by constructed series in tests/lightcurve.rs",
    ),
    (
        "discrete_correlation",
        "no reference rows: checked by constructed series in tests/lightcurve.rs",
    ),
    (
        "excess_variance",
        "no reference rows: checked by constructed series in tests/lightcurve.rs",
    ),
    (
        "correlation_interval",
        "no reference rows: checked by closed-form values in tests/lightcurve.rs",
    ),
    (
        "bending_power_law",
        "no reference rows: checked against drw_power and closed forms in tests/drw.rs",
    ),
    (
        "broken_power_law",
        "no reference rows: checked against closed forms in tests/drw.rs",
    ),
    (
        "drw_power_u",
        "no reference rows: uncertainty form, checked against finite differences",
    ),
];

/// The names that the report holds.
fn reported() -> Vec<&'static str> {
    let mut found: Vec<&str> = REPORT
        .split("\"name\":\"")
        .skip(1)
        .filter_map(|p| p.split('"').next())
        .collect();
    found.dedup();
    found
}

/// The function names of the headings of `docs/pages/functions.md`.
fn documented() -> Vec<&'static str> {
    let mut found = Vec::new();
    for line in PAGES.lines() {
        let Some(title) = line.strip_prefix("### ") else {
            continue;
        };
        let names: Vec<&str> = title.split(" and ").collect();
        let plain = |n: &&str| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit())
        };
        if names.iter().all(plain) {
            found.extend(names);
        }
    }
    found
}

/// The name that holds the numbers of a function in the report.
fn report_name(function: &str) -> &str {
    ALIASES
        .iter()
        .find(|(f, _)| *f == function)
        .map_or(function, |(_, r)| *r)
}

#[test]
fn every_documented_function_is_in_the_report_or_in_the_list() {
    let (report, listed) = (reported(), NOT_IN_REPORT);
    let docs = documented();
    assert!(docs.len() >= 30, "the page headings were not read");
    for function in docs {
        let in_report = report.contains(&report_name(function));
        let in_list = listed.iter().any(|(n, _)| *n == function);
        assert!(
            in_report || in_list,
            "{function} is neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_listed_function_is_not_in_the_report_and_has_a_reason() {
    let report = reported();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(&report_name(name)),
            "{name} is in the report"
        );
        assert!(reason.len() > 10, "{name} has no reason");
    }
}

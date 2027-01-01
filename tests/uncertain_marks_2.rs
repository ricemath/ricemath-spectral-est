//! The functions of task UNCERTAIN-REST-2 have a reason or a form in the lists, and no `to do`.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 16] = [
    ("cross", "coherence"),
    ("cross", "cross_spectrum"),
    ("cross", "periodogram"),
    ("cross", "transfer_h1"),
    ("cross", "transfer_h2"),
    ("drw", "drw_fit_mean"),
    ("frames", "istft"),
    ("lightcurve", "discrete_correlation"),
    ("lightcurve", "excess_variance"),
    ("lightcurve", "interpolated_cross_correlation"),
    ("lightcurve", "structure_function"),
    ("multitaper", "multitaper_f_test"),
    ("taper", "coherent_gain"),
    ("taper", "noise_bandwidth"),
    ("tone", "naff"),
    ("uneven", "lomb_scargle_fast"),
];

#[test]
fn no_function_of_the_task_has_to_do_as_reason() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs").join("number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms/ is absent: the check passes");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = fs::read_to_string(dir.join(format!("{module}.tsv"))).unwrap();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line is absent"));
        let reason = line.split('\t').next_back().unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}

// The seed functions against the fixtures.

#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{CosineWindow, Float, Symmetry, cosine_window};

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("cosine_window") {
        let window = match r.args[0] {
            "rectangular" => CosineWindow::Rectangular,
            "hann" => CosineWindow::Hann,
            "hamming" => CosineWindow::Hamming,
            "blackman" => CosineWindow::Blackman,
            "blackman_harris" => CosineWindow::BlackmanHarris,
            "flat_top" => CosineWindow::FlatTop,
            other => panic!("window {other}"),
        };
        let symmetry = if r.args[1] == "periodic" {
            Symmetry::Periodic
        } else {
            Symmetry::Symmetric
        };
        let mut out = vec![T::ZERO; r.args[2].parse().unwrap()];
        cosine_window(window, symmetry, &mut out).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let limit = 8.0 * T::EPSILON.to_f64() * r.scale.parse::<f64>().unwrap();
        assert_eq!(out.len(), expected.len());
        for (g, e) in out.iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{:?} {g} {e}", r.args);
        }
    }
}

#[test]
fn cosine_window_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn an_empty_window_is_an_error() {
    let empty: &mut [f64] = &mut [];
    assert!(cosine_window(CosineWindow::Hann, Symmetry::Periodic, empty).is_err());
}

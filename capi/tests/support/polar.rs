// The step from a complex value to amplitude and phase.

#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{Complex, ComplexVariance, polar};

#[test]
fn polar_replays_the_fixtures() {
    let rows = common::rows("polar");
    assert_eq!(rows.len(), 12);
    for r in rows {
        let v: Vec<f64> = r.args.iter().map(|a| a.parse().unwrap()).collect();
        let variance = ComplexVariance {
            re: v[2],
            im: v[3],
            covariance: v[4],
        };
        let p = polar(Complex::new(v[0], v[1]), variance).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev];
        for (g, e) in got.into_iter().zip(expected) {
            assert!((g - e).abs() <= 1e-14 * (1.0 + e.abs()), "{g} {e}");
        }
    }
}

#[test]
fn a_value_that_is_zero_within_its_uncertainty_is_an_error() {
    let one = ComplexVariance {
        re: 1.0,
        im: 1.0,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(0.5, 0.5), one).is_err());
    assert!(polar(Complex::ZERO, ComplexVariance::<f64>::ZERO).is_err());
    assert!(polar(Complex::new(f64::NAN, 0.0), one).is_err());
    let bad = ComplexVariance { re: -1.0, ..one };
    assert!(polar(Complex::new(5.0, 0.0), bad).is_err());
}

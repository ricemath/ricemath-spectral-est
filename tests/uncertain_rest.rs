//! Tests for the remaining scalar forms with uncertainty.
use num_core::measured::Measured;
use ricemath_spectral_est::{drw, lightcurve};

#[test]
fn power_laws_match_amplitude_derivative_and_plain_bits() {
    // Given uncertain amplitude, when either law runs, then df/dA = f/A and the value bits agree.
    let exact = Measured::exact;
    let amplitude = Measured::new(3.0_f64, 0.03).unwrap();
    for frequency in [0.5, 1.0, 2.0] {
        let bent = drw::bending_power_law_u(
            exact(frequency),
            amplitude,
            exact(1.0),
            exact(0.0),
            exact(2.0),
        )
        .unwrap();
        let broken = drw::broken_power_law_u(
            exact(frequency),
            amplitude,
            exact(1.0),
            exact(0.0),
            exact(2.0),
        )
        .unwrap();
        for (result, plain) in [
            (
                bent,
                drw::bending_power_law(frequency, 3.0, 1.0, 0.0, 2.0).unwrap(),
            ),
            (
                broken,
                drw::broken_power_law(frequency, 3.0, 1.0, 0.0, 2.0).unwrap(),
            ),
        ] {
            assert_eq!(result.value.to_bits(), plain.to_bits());
            assert!((result.std_dev / (plain * 0.01) - 1.0).abs() < 1e-6);
        }
    }
}

#[test]
fn broken_law_rejects_uncertain_corner_but_accepts_exact_corner() {
    // Given unequal slopes at the break, when frequency varies, then there is no single slope.
    let exact = Measured::exact;
    assert!(
        drw::broken_power_law_u(
            Measured::new(1.0_f64, 0.01).unwrap(),
            exact(3.0),
            exact(1.0),
            exact(0.0),
            exact(2.0)
        )
        .is_err()
    );
    let result = drw::broken_power_law_u(
        exact(1.0_f64),
        exact(3.0),
        exact(1.0),
        exact(0.0),
        exact(2.0),
    )
    .unwrap();
    assert_eq!(result.std_dev.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn correlation_interval_preserves_both_fields_and_matches_derivative() {
    // Given measured r, when its interval propagates, then each field follows its local derivative.
    for r in [-0.5_f64, 0.0, 0.5] {
        let result =
            lightcurve::correlation_interval_u(Measured::new(r, 0.001).unwrap(), 20).unwrap();
        let plain = lightcurve::correlation_interval(r, 20).unwrap();
        let left = lightcurve::correlation_interval(r - 1e-5, 20).unwrap();
        let right = lightcurve::correlation_interval(r + 1e-5, 20).unwrap();
        for (output, value, a, b) in [
            (
                result[0],
                plain.lower_error,
                left.lower_error,
                right.lower_error,
            ),
            (
                result[1],
                plain.upper_error,
                left.upper_error,
                right.upper_error,
            ),
        ] {
            assert_eq!(output.value.to_bits(), value.to_bits());
            let expected = ((b - a) / 2e-5 * 0.001).abs();
            assert!((output.std_dev / expected - 1.0).abs() < 1e-6);
        }
    }
}

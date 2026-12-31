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
        // Differentiate the z transform, bias and variance formulas of the plain function.
        let m = 19.0;
        let r2 = r * r;
        let zbar = libm::atanh(r)
            + r / (2.0 * m)
                * (1.0
                    + (5.0 + r2) / (4.0 * m)
                    + (11.0 + 2.0 * r2 + 3.0 * r2 * r2) / (8.0 * m * m));
        let dz = 1.0 / (1.0 - r2)
            + (1.0
                + (5.0 + 3.0 * r2) / (4.0 * m)
                + (11.0 + 6.0 * r2 + 15.0 * r2 * r2) / (8.0 * m * m))
                / (2.0 * m);
        let variance =
            (1.0 + (4.0 - r2) / (2.0 * m) + (22.0 - 6.0 * r2 - 3.0 * r2 * r2) / (6.0 * m * m)) / m;
        let sz = libm::sqrt(variance);
        let ds = (-r / m - (2.0 * r + 2.0 * r * r2) / (m * m)) / (2.0 * m * sz);
        for (output, value, side) in [
            (result[0], plain.lower_error, -1.0),
            (result[1], plain.upper_error, 1.0),
        ] {
            assert_eq!(output.value.to_bits(), value.to_bits());
            let t = libm::tanh(zbar + side * sz);
            let expected = ((1.0 - t * t) * (dz + side * ds) - 1.0).abs() * 0.001;
            assert!((output.std_dev / expected - 1.0).abs() < 1e-6);
        }
    }
}

#[test]
fn all_power_law_inputs_match_analytic_partials() {
    // Given independent errors on all five inputs, when propagated, then their variances add.
    for frequency in [0.5_f64, 2.0] {
        let x = [frequency, 3.0, 1.0, 0.5, 2.0];
        for varied in 0..5 {
            let mut input = x.map(Measured::exact);
            input[varied] = Measured::new(x[varied], 0.001).unwrap();
            let [f, a, b, lo, hi] = input;
            let bent = drw::bending_power_law_u(f, a, b, lo, hi).unwrap();
            let broken = drw::broken_power_law_u(f, a, b, lo, hi).unwrap();
            let q = libm::pow(frequency, 1.5);
            let w = q / (1.0 + q);
            let log = libm::log(frequency);
            let bending = [
                (-0.5 - 1.5 * w) / frequency,
                1.0 / 3.0,
                0.5 + 1.5 * w,
                -(1.0 - w) * log,
                -w * log,
            ];
            let active = if frequency < 1.0 { 0.5 } else { 2.0 };
            let breaking = [
                -active / frequency,
                1.0 / 3.0,
                active,
                if frequency < 1.0 { -log } else { 0.0 },
                if frequency > 1.0 { -log } else { 0.0 },
            ];
            for (result, derivative) in [(bent, bending[varied]), (broken, breaking[varied])] {
                let expected = (result.value * derivative * 0.001).abs();
                if expected == 0.0 {
                    assert_eq!(result.std_dev.to_bits(), 0.0_f64.to_bits());
                } else {
                    assert!((result.std_dev / expected - 1.0).abs() < 1e-6);
                }
            }
        }
        let [f, a, b, lo, hi] = x.map(|v| Measured::new(v, 0.001).unwrap());
        let all = drw::bending_power_law_u(f, a, b, lo, hi).unwrap();
        let mut expected = 0.0;
        for varied in 0..5 {
            let mut input = x.map(Measured::exact);
            input[varied] = Measured::new(x[varied], 0.001).unwrap();
            let [f, a, b, lo, hi] = input;
            expected = libm::hypot(
                expected,
                drw::bending_power_law_u(f, a, b, lo, hi).unwrap().std_dev,
            );
        }
        assert!((all.std_dev / expected - 1.0).abs() < 1e-12);
    }
}

#[test]
fn domains_warnings_and_single_precision_are_checked() {
    // Given invalid domains or nearby limits, when propagated, then errors and warnings are explicit.
    let exact = Measured::exact;
    assert!(
        drw::bending_power_law_u(
            exact(-1.0_f64),
            exact(3.0),
            exact(1.0),
            exact(0.0),
            exact(2.0)
        )
        .is_err()
    );
    assert!(lightcurve::correlation_interval_u(exact(1.0_f64), 20).is_err());
    assert!(lightcurve::correlation_interval_u(exact(0.0_f64), 3).is_err());
    let interval =
        lightcurve::correlation_interval_u(Measured::new(0.99_f64, 0.01).unwrap(), 20).unwrap();
    assert_eq!(interval[0].warning.unwrap().input, "r");
    let bent = drw::bending_power_law_u(
        Measured::exact(2.0_f32),
        Measured::new(3.0_f32, 0.03).unwrap(),
        Measured::exact(1.0_f32),
        Measured::exact(0.0_f32),
        Measured::exact(2.0_f32),
    )
    .unwrap();
    assert_eq!(
        bent.value.to_bits(),
        drw::bending_power_law(2.0_f32, 3.0, 1.0, 0.0, 2.0)
            .unwrap()
            .to_bits()
    );
    let zero = lightcurve::correlation_interval_u(Measured::exact(0.5_f32), 20).unwrap();
    let plain = lightcurve::correlation_interval(0.5_f32, 20).unwrap();
    assert_eq!(zero[0].value.to_bits(), plain.lower_error.to_bits());
    assert_eq!(zero[1].value.to_bits(), plain.upper_error.to_bits());
    assert_eq!(zero[0].std_dev.to_bits(), 0.0_f32.to_bits());
}

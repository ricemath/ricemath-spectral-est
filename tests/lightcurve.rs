//! Identity, edge and error checks for the light-curve statistics (structure function, interpolated and discrete correlation).
use ricemath_spectral_est::Error;
use ricemath_spectral_est::lightcurve::{
    Interpolate, StructureEstimator, discrete_correlation, interpolated_cross_correlation,
    structure_function,
};

type Sf = Result<(Vec<f64>, Vec<u64>), Error>;

fn sf(t: &[f64], y: &[f64], s: &[f64], edges: &[f64], e: StructureEstimator) -> Sf {
    let m = edges.len() - 1;
    let (mut sq, mut p, mut w) = (vec![9.0; m], vec![9u64; m], vec![0.0; 3 * m]);
    structure_function(t, y, s, edges, e, &mut sq, &mut p, &mut w)?;
    Ok((sq, p))
}

const RMS: StructureEstimator = StructureEstimator::RootMeanSquare;

#[test]
fn constant_series_gives_minus_two_noise_variance() {
    let t = [0.3, 0.1, 2.2, 1.0, 3.7];
    let y = [4.0; 5];
    let (sq, p) = sf(&t, &y, &[0.5], &[0.0, 1.0, 2.0, 10.0], RMS).unwrap();
    for (v, n) in sq.iter().zip(&p) {
        assert!(*n > 0);
        assert!((v + 0.5).abs() < 1e-12);
    }
}

#[test]
fn ramp_on_even_grid_gives_lag_squared() {
    let t: Vec<f64> = (0..8).map(f64::from).collect();
    let (sq, p) = sf(&t, &t, &[0.0], &[2.5, 3.5], RMS).unwrap();
    assert_eq!(p[0], 5);
    assert!((sq[0] - 9.0).abs() < 1e-12);
    let (sq, _) = sf(
        &t,
        &t,
        &[0.0],
        &[2.5, 3.5],
        StructureEstimator::MeanAbsolute,
    )
    .unwrap();
    assert!((sq[0] - 9.0 * core::f64::consts::FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn empty_bin_is_zero_and_unordered_times_work() {
    let t = [5.0, 0.0, 1.0];
    let y = [5.0, 0.0, 1.0];
    let (sq, p) = sf(&t, &y, &[0.0], &[0.0, 0.5, 20.0, 30.0], RMS).unwrap();
    assert_eq!(p[0], 0);
    assert_eq!(sq[0], 0.0);
    assert_eq!(p[1], 3);
    assert_eq!(p[2], 0);
    assert_eq!(sq[2], 0.0);
    assert!((sq[1] - (1.0 + 25.0 + 16.0) / 3.0).abs() < 1e-12);
}

#[test]
fn structure_function_errors_leave_outputs() {
    let t = [0.0, 1.0, 2.0];
    let mut sq = [7.0];
    let mut p = [7u64];
    let mut w = [0.0; 3];
    let mut call = |t: &[f64], y: &[f64], s: &[f64], ed: &[f64]| {
        structure_function(t, y, s, ed, RMS, &mut sq, &mut p, &mut w)
    };
    assert!(call(&t, &[0.0, 1.0], &[0.0], &[0.0, 1.0]).is_err());
    assert!(call(&t, &t, &[0.0, 1.0], &[0.0, 1.0]).is_err());
    assert!(call(&t, &t, &[-1.0], &[0.0, 1.0]).is_err());
    assert!(call(&t, &t, &[0.0], &[1.0, 1.0]).is_err());
    assert!(call(&t, &t, &[0.0], &[-1.0, 1.0]).is_err());
    assert!(call(&t, &[0.0, f64::NAN, 1.0], &[0.0], &[0.0, 1.0]).is_err());
    assert!(call(&t[..1], &t[..1], &[0.0], &[0.0, 1.0]).is_err());
    assert_eq!((sq[0], p[0]), (7.0, 7));
}

#[test]
fn interpolated_self_correlation_and_shift() {
    let ta = [0.0, 1.0, 2.5, 3.0, 4.0, 6.0, 7.0];
    let a = [1.0, 3.0, 2.0, 5.0, 4.0, 0.5, 2.0];
    let (mut r, mut n) = ([0.0f64; 1], [0usize; 1]);
    let both = Interpolate::Both;
    interpolated_cross_correlation(&ta, &a, &ta, &a, &[0.0], both, 3, &mut r, &mut n).unwrap();
    assert!((r[0] - 1.0).abs() < 1e-12);
    assert_eq!(n[0], 7);
    // b is a later by 2 on a shifted grid: correlation 1 at lag 2.
    let tb: Vec<f64> = ta.iter().map(|v| v + 2.0).collect();
    interpolated_cross_correlation(&ta, &a, &tb, &a, &[2.0], both, 3, &mut r, &mut n).unwrap();
    assert!((r[0] - 1.0).abs() < 1e-12);
    // A swap of the series with the opposite lag swaps the two passes.
    let (mut r1, mut n1) = ([0.0], [0usize]);
    let b = [2.0, 1.0, 4.0, 3.0, 6.0, 1.0, 0.0];
    let first = Interpolate::First;
    interpolated_cross_correlation(&ta, &a, &tb, &b, &[1.3], first, 3, &mut r, &mut n).unwrap();
    let second = Interpolate::Second;
    interpolated_cross_correlation(&tb, &b, &ta, &a, &[-1.3], second, 3, &mut r1, &mut n1).unwrap();
    assert!((r[0] - r1[0]).abs() < 1e-12);
    assert_eq!(n[0], n1[0]);
}

#[test]
fn interpolated_no_value_cases_and_errors() {
    let t = [0.0, 1.0, 2.0, 3.0];
    let a = [1.0, 2.0, 0.0, 1.0];
    let (mut r, mut n) = ([5.0], [5usize]);
    let both = Interpolate::Both;
    // Too few pairs at a large lag.
    let first = Interpolate::First;
    interpolated_cross_correlation(&t, &a, &t, &a, &[2.5], first, 3, &mut r, &mut n).unwrap();
    assert_eq!((r[0], n[0]), (0.0, 0));
    // Constant series: a sum of squares is 0.
    r[0] = 5.0;
    interpolated_cross_correlation(&t, &[1.0; 4], &t, &a, &[0.0], both, 3, &mut r, &mut n).unwrap();
    assert_eq!((r[0], n[0]), (0.0, 0));
    r[0] = 5.0;
    n[0] = 5;
    let rev = [0.0, 2.0, 1.0, 3.0];
    let mut call = |tb: &[f64], lag: f64, min: usize| {
        interpolated_cross_correlation(&t, &a, tb, &a, &[lag], both, min, &mut r, &mut n)
    };
    assert!(call(&rev, 0.0, 3).is_err());
    assert!(call(&t, 0.0, 2).is_err());
    assert!(call(&t, f64::NAN, 3).is_err());
    assert!(call(&t[..1], 0.0, 3).is_err());
    assert_eq!((r[0], n[0]), (5.0, 5));
}

type Dcf = Result<(Vec<f64>, Vec<f64>, Vec<u64>), Error>;

fn dcf(ta: &[f64], a: &[f64], sa: &[f64], tb: &[f64], b: &[f64], sb: &[f64], ed: &[f64]) -> Dcf {
    let m = ed.len() - 1;
    let (mut c, mut e) = (vec![9.0; m], vec![9.0; m]);
    let (mut p, mut w) = (vec![9u64; m], vec![0.0; 2 * m]);
    discrete_correlation(ta, a, sa, tb, b, sb, ed, &mut c, &mut e, &mut p, &mut w)?;
    Ok((c, e, p))
}

#[test]
fn discrete_self_correlation_is_mirrored_by_swap() {
    let t = [0.0, 1.0, 2.5, 3.0, 4.5, 6.0];
    let a = [1.0, 3.0, 2.0, 5.0, 4.0, 0.5];
    let b = [2.0, 1.0, 4.0, 3.0, 6.0, 1.0];
    let (c, _, p) = dcf(&t, &a, &[0.0], &t, &a, &[0.0], &[-0.1, 0.1]).unwrap();
    assert_eq!(p[0], 6);
    assert!((c[0] - 1.0).abs() < 1e-12);
    let edges = [-2.2, -0.7, 0.7, 1.7, 2.2];
    let mirrored = [-2.2, -1.7, -0.7, 0.7, 2.2];
    let (c1, e1, p1) = dcf(&t, &a, &[0.0], &t, &b, &[0.0], &edges).unwrap();
    let (c2, e2, p2) = dcf(&t, &b, &[0.0], &t, &a, &[0.0], &mirrored).unwrap();
    for k in 0..4 {
        assert!((c1[k] - c2[3 - k]).abs() < 1e-12);
        assert!((e1[k] - e2[3 - k]).abs() < 1e-12);
        assert_eq!(p1[k], p2[3 - k]);
    }
}

#[test]
fn discrete_small_bins_and_errors() {
    let t = [0.0, 1.0, 2.0];
    let a = [1.0, 2.0, 0.0];
    let (c, e, p) = dcf(&t, &a, &[0.0], &t, &a, &[0.0], &[10.0, 11.0]).unwrap();
    assert_eq!((c[0], e[0], p[0]), (0.0, 0.0, 0));
    // One pair in the bin: both outputs 0, pairs holds 1.
    let (c, e, p) = dcf(&t, &a, &[0.0], &t, &a, &[0.0], &[1.5, 2.5]).unwrap();
    assert_eq!((c[0], e[0], p[0]), (0.0, 0.0, 1));
    // Noise above the variance: an error that names the series.
    let err = dcf(&t, &a, &[0.0], &t, &a, &[5.0], &[-1.0, 1.0]).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "b", .. }));
    let err = dcf(&t, &a, &[5.0], &t, &a, &[0.0], &[-1.0, 1.0]).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "a", .. }));
    assert!(dcf(&t, &a, &[0.0], &t, &a, &[0.0], &[1.0, 1.0]).is_err());
    assert!(dcf(&t, &a, &[0.0, 0.0], &t, &a, &[0.0], &[-1.0, 1.0]).is_err());
}

mod excess {
    use ricemath_spectral_est::lightcurve::excess_variance;

    #[test]
    fn scale_invariance_and_error_relation() {
        let y = [3.0, 5.0, 4.0, 8.0, 6.0];
        let s = [0.5, 0.4, 0.6, 0.3, 0.5];
        let a = excess_variance(&y, &s).unwrap();
        let y2: Vec<f64> = y.iter().map(|v| v * 7.0).collect();
        let s2: Vec<f64> = s.iter().map(|v| v * 7.0).collect();
        let b = excess_variance(&y2, &s2).unwrap();
        assert!((a.normalized - b.normalized).abs() < 1e-12);
        assert!((a.normalized_std_err - b.normalized_std_err).abs() < 1e-12);
        let f = a.fractional_variability.unwrap();
        let fe = a.fractional_variability_std_err.unwrap();
        assert!((a.normalized_std_err - 2.0 * f * fe).abs() < 1e-12);
    }

    #[test]
    fn zero_noise_gives_std_over_mean() {
        let y = [1.0, 2.0, 3.0, 4.0];
        let r = excess_variance(&y, &[0.0]).unwrap();
        let f = r.fractional_variability.unwrap();
        assert!((f - (5.0f64 / 3.0).sqrt() / 2.5).abs() < 1e-12);
        assert!((r.variance - 5.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn negative_excess_gives_none_and_first_term_error() {
        let y = [10.0, 10.1, 9.9, 10.0];
        let r = excess_variance(&y, &[1.0]).unwrap();
        assert!(r.excess_variance < 0.0 && r.normalized < 0.0);
        assert!(r.fractional_variability.is_none());
        assert!(r.fractional_variability_std_err.is_none());
        let want = (2.0f64 / 4.0).sqrt() * 1.0 / 100.0;
        assert!((r.normalized_std_err - want).abs() < 1e-12);
    }

    #[test]
    fn invalid_inputs() {
        assert!(excess_variance(&[1.0f64], &[0.0]).is_err());
        assert!(excess_variance(&[1.0f64, -1.0], &[0.0]).is_err());
        assert!(excess_variance(&[1.0f64, f64::NAN], &[0.0]).is_err());
        assert!(excess_variance(&[1.0f64, 2.0], &[0.0, 0.0, 0.0]).is_err());
        assert!(excess_variance(&[1.0f64, 2.0], &[-1.0]).is_err());
    }
}

mod interval {
    use ricemath_spectral_est::lightcurve::correlation_interval;

    #[test]
    fn zero_r_gives_equal_errors() {
        let e = correlation_interval(0.0f64, 11).unwrap();
        assert!((e.lower_error - e.upper_error).abs() < 1e-14);
        // n = 11: s_z^2 = 0.1 (1 + 0.2 + 22/600), zbar = 0
        let sz = (0.1f64 * (1.0 + 0.2 + 22.0 / 600.0)).sqrt();
        assert!((e.lower_error - sz.tanh()).abs() < 1e-14);
    }

    #[test]
    fn sign_swaps_errors_and_more_pairs_shrink() {
        let a = correlation_interval(0.6f64, 11).unwrap();
        let b = correlation_interval(-0.6f64, 11).unwrap();
        assert!((a.lower_error - b.upper_error).abs() < 1e-14);
        assert!((a.upper_error - b.lower_error).abs() < 1e-14);
        let c = correlation_interval(0.6f64, 50).unwrap();
        assert!(c.lower_error < a.lower_error && c.upper_error < a.upper_error);
    }

    #[test]
    fn invalid_inputs() {
        assert!(correlation_interval(1.0f64, 10).is_err());
        assert!(correlation_interval(f64::NAN, 10).is_err());
        assert!(correlation_interval(0.5f64, 3).is_err());
    }
}

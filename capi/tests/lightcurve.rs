//! The C light-curve and damped-random-walk exports replay the reference file and reject invalid input.
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_simulate};
use ricemath_spectral_est::lightcurve::{
    Interpolate, StructureEstimator, correlation_interval, discrete_correlation, excess_variance,
    interpolated_cross_correlation, structure_function,
};
use ricemath_spectral_est_capi::{
    Buffer, CorrelationIntervalArgs, Detail, DiscreteCorrelationArgs, DrwFitMeanArgs,
    DrwLikelihoodArgs, DrwModelArgs, DrwModelArgsF32, DrwSimulateArgs, DrwWalkArgs,
    ExcessVarianceArgs, InterpolatedCorrelationArgs, PowerLawArgs, StructureFunctionArgs, View,
    rm_spectralest_bending_power_law, rm_spectralest_correlation_interval,
    rm_spectralest_discrete_correlation, rm_spectralest_drw_covariance,
    rm_spectralest_drw_covariance_f32, rm_spectralest_drw_fit_mean,
    rm_spectralest_drw_from_driving_amplitude, rm_spectralest_drw_log_likelihood,
    rm_spectralest_drw_power, rm_spectralest_drw_simulate, rm_spectralest_drw_structure_function,
    rm_spectralest_excess_variance, rm_spectralest_interpolated_cross_correlation,
    rm_spectralest_structure_function,
};

fn call<A>(export: unsafe extern "C" fn(A, *mut Detail) -> i32, args: A) -> i32 {
    let mut d = Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    };
    // SAFETY: each test passes valid, aligned and disjoint arrays that live for the call.
    unsafe { export(args, &raw mut d) }
}

fn view<T>(v: &[T]) -> View<T> {
    View {
        data: v.as_ptr(),
        len: v.len(),
    }
}

fn buffer<T>(out: &mut [T], staging: &mut [T]) -> Buffer<T> {
    Buffer {
        data: out.as_mut_ptr(),
        len: out.len(),
        staging: staging.as_mut_ptr(),
    }
}

fn num<T: core::str::FromStr + Default>(t: &str) -> T {
    t.parse().unwrap_or_default()
}

fn at<T: Copy + Default>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or_default()
}

fn list(t: &str) -> Vec<f64> {
    t.split(',').map(num).collect()
}

fn close(got: f64, want: f64, scale: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * scale.max(1.0),
        "{got} != {want}"
    );
}

fn rows(name: &str) -> Vec<(Vec<&'static str>, &'static str, f64)> {
    let mut found = Vec::new();
    for line in include_str!("../../tests/fixtures/drw.tsv").lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if at(&c, 0) == name {
            found.push((at(&c, 1).split(';').collect(), at(&c, 3), num(at(&c, 4))));
        }
    }
    found
}

type ModelFn = unsafe extern "C" fn(DrwModelArgs, *mut Detail) -> i32;

#[test]
fn drw_model_exports_equal_the_oracle() {
    let calls: [(&str, ModelFn); 3] = [
        ("covariance", rm_spectralest_drw_covariance),
        ("structure_function", rm_spectralest_drw_structure_function),
        ("power", rm_spectralest_drw_power),
    ];
    let mut seen = 0;
    for (name, export) in calls {
        for (a, want, scale) in rows(name) {
            seen += 1;
            let (mut out, mut stage) = ([0.0], [0.0]);
            let request = DrwModelArgs {
                x: num(at(&a, 0)),
                std_dev: num(at(&a, 1)),
                tau: num(at(&a, 2)),
                out: buffer(&mut out, &mut stage),
            };
            assert_eq!(call(export, request), 0);
            close(at(&out, 0), num(want), scale, 1e-14);
        }
    }
    assert!(seen > 0);
}

#[test]
fn drw_likelihood_equals_the_oracle() {
    let mut seen = 0;
    for (a, want, scale) in rows("log_likelihood") {
        seen += 1;
        let (t, y, s) = (list(at(&a, 0)), list(at(&a, 1)), list(at(&a, 2)));
        let (mut out, mut stage) = ([0.0], [0.0]);
        let request = DrwLikelihoodArgs {
            t: view(&t),
            y: view(&y),
            std_dev: view(&s),
            mean: num(at(&a, 3)),
            walk_std_dev: num(at(&a, 4)),
            tau: num(at(&a, 5)),
            out: buffer(&mut out, &mut stage),
        };
        assert_eq!(call(rm_spectralest_drw_log_likelihood, request), 0);
        close(at(&out, 0), num(want), scale, 1e-11);
    }
    assert!(seen > 0);
}

#[test]
fn drw_best_mean_equals_the_oracle() {
    let mut seen = 0;
    for (a, want, scale) in rows("fit_mean") {
        seen += 1;
        let (t, y, s) = (list(at(&a, 0)), list(at(&a, 1)), list(at(&a, 2)));
        let (mut out, mut stage) = ([0.0; 3], [0.0; 3]);
        let request = DrwFitMeanArgs {
            t: view(&t),
            y: view(&y),
            std_dev: view(&s),
            walk_std_dev: num(at(&a, 3)),
            tau: num(at(&a, 4)),
            out: buffer(&mut out, &mut stage),
        };
        assert_eq!(call(rm_spectralest_drw_fit_mean, request), 0);
        for (got, w) in out.iter().zip(list(want)) {
            close(*got, w, scale, 1e-10);
        }
    }
    assert!(seen > 0);
}

#[test]
fn drw_simulation_equals_the_oracle_and_the_rust_function() {
    let mut found = 0;
    for (a, want, _) in rows("simulate") {
        found += 1;
        let (t, s) = (list(at(&a, 0)), list(at(&a, 1)));
        let (mean, sd, tau): (f64, f64, f64) = (num(at(&a, 2)), num(at(&a, 3)), num(at(&a, 4)));
        let seed: u64 = num(at(&a, 5));
        let (mut out, mut stage) = (vec![0.0; t.len()], vec![0.0; t.len()]);
        let request = DrwSimulateArgs {
            t: view(&t),
            std_dev: view(&s),
            mean,
            walk_std_dev: sd,
            tau,
            seed,
            out: buffer(&mut out, &mut stage),
        };
        assert_eq!(call(rm_spectralest_drw_simulate, request), 0);
        let mut direct = vec![0.0; t.len()];
        let walk = DampedRandomWalk { std_dev: sd, tau };
        assert!(drw_simulate(&t, &s, mean, walk, seed, &mut direct).is_ok());
        assert_eq!(out, direct);
        for (got, w) in out.iter().zip(list(want)) {
            close(*got, w, 1.0, 1e-12);
        }
    }
    assert!(found > 0);
}

#[test]
fn drw_exports_reject_invalid_input_and_keep_the_output() {
    let (mut out, mut stage) = ([7.0], [0.0]);
    let request = DrwModelArgs {
        x: 1.0,
        std_dev: -1.0,
        tau: 1.0,
        out: buffer(&mut out, &mut stage),
    };
    assert_eq!(call(rm_spectralest_drw_covariance, request), 1);
    assert_eq!(out, [7.0]);
    let (mut walk, mut walk_stage) = ([0.0; 2], [0.0; 2]);
    let request = DrwModelArgs {
        std_dev: 2.0,
        out: buffer(&mut walk, &mut walk_stage),
        ..request
    };
    assert_eq!(call(rm_spectralest_drw_covariance, request), 2);
    let (mut w, mut w_stage) = ([0.0; 2], [0.0; 2]);
    let request = DrwWalkArgs {
        amplitude: 0.0,
        tau: 1.0,
        out: buffer(&mut w, &mut w_stage),
    };
    assert_eq!(call(rm_spectralest_drw_from_driving_amplitude, request), 1);
}

#[test]
fn drw_single_precision_and_power_law_exports_work() {
    let (mut out32, mut stage32) = ([7.0f32], [0.0f32]);
    let request = DrwModelArgsF32 {
        x: 1.0,
        std_dev: 2.0,
        tau: 1.0,
        out: buffer(&mut out32, &mut stage32),
    };
    assert_eq!(call(rm_spectralest_drw_covariance_f32, request), 0);
    assert!((at(&out32, 0) - 4.0 * (-1.0f32).exp()).abs() < 1e-5);
    let (mut bad, mut bad_stage) = ([0.0; 1], [0.0; 1]);
    let request = PowerLawArgs {
        frequency: 1.0,
        amplitude: 3.0,
        knee_frequency: 1.0,
        slope_low: 2.0,
        slope_high: 2.0,
        out: buffer(&mut bad, &mut bad_stage),
    };
    assert_eq!(call(rm_spectralest_bending_power_law, request), 1);
    let request = PowerLawArgs {
        slope_low: 0.0,
        out: buffer(&mut bad, &mut bad_stage),
        ..request
    };
    assert_eq!(call(rm_spectralest_bending_power_law, request), 0);
    assert!(at(&bad, 0) > 0.0);
}

fn curve() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let t: Vec<f64> = (0..12)
        .map(|i| f64::from(i) + 0.1 * f64::from(i % 3))
        .collect();
    let y = t.iter().map(|v| (v * 0.7).sin() + 0.1 * v).collect();
    (t, y, vec![0.1; 12])
}

#[test]
fn excess_variance_export_equals_the_rust_function() {
    let (_, y, s) = curve();
    let (mut out, mut stage) = ([0.0; 8], [0.0; 8]);
    let request = ExcessVarianceArgs {
        y: view(&y),
        std_dev: view(&s),
        out: buffer(&mut out, &mut stage),
    };
    assert_eq!(call(rm_spectralest_excess_variance, request), 0);
    let v = excess_variance(&y, &s).unwrap();
    assert_eq!(
        out.get(..4),
        Some(&[v.mean, v.variance, v.noise_variance, v.excess_variance][..])
    );
    let (mut short, mut short_stage) = ([0.0; 3], [0.0; 3]);
    let request = ExcessVarianceArgs {
        out: buffer(&mut short, &mut short_stage),
        ..request
    };
    assert_eq!(call(rm_spectralest_excess_variance, request), 2);
}

#[test]
fn structure_function_export_equals_the_rust_function() {
    let (t, y, s) = curve();
    let edges = [0.0, 2.0, 4.0, 8.0];
    let (mut sq, mut sq_s) = ([0.0; 3], [0.0; 3]);
    let (mut pairs, mut pairs_s) = ([0u64; 3], [0u64; 3]);
    let (mut work, mut work_s) = ([0.0; 9], [0.0; 9]);
    let request = StructureFunctionArgs {
        t: view(&t),
        y: view(&y),
        std_dev: view(&s),
        lag_edges: view(&edges),
        estimator: 1,
        squared: buffer(&mut sq, &mut sq_s),
        pairs: buffer(&mut pairs, &mut pairs_s),
        work: buffer(&mut work, &mut work_s),
    };
    assert_eq!(call(rm_spectralest_structure_function, request), 0);
    let (mut sq2, mut pairs2, mut work2) = ([0.0; 3], [0u64; 3], [0.0; 9]);
    let estimator = StructureEstimator::MeanAbsolute;
    assert!(
        structure_function(
            &t,
            &y,
            &s,
            &edges,
            estimator,
            &mut sq2,
            &mut pairs2,
            &mut work2
        )
        .is_ok()
    );
    assert_eq!((sq, pairs), (sq2, pairs2));
    let request = StructureFunctionArgs {
        estimator: 9,
        squared: buffer(&mut sq, &mut sq_s),
        pairs: buffer(&mut pairs, &mut pairs_s),
        work: buffer(&mut work, &mut work_s),
        ..request
    };
    assert_eq!(call(rm_spectralest_structure_function, request), 1);
}

#[test]
fn interpolated_correlation_export_equals_the_rust_function() {
    let (t, y, _) = curve();
    let lags = [-1.0, 0.0, 1.0];
    let (mut c, mut c_s) = ([0.0; 3], [0.0; 3]);
    let (mut p, mut p_s) = ([0usize; 3], [0usize; 3]);
    let request = InterpolatedCorrelationArgs {
        t_a: view(&t),
        a: view(&y),
        t_b: view(&t),
        b: view(&y),
        lags: view(&lags),
        mode: 2,
        min_pairs: 3,
        correlation: buffer(&mut c, &mut c_s),
        pairs: buffer(&mut p, &mut p_s),
    };
    assert_eq!(
        call(rm_spectralest_interpolated_cross_correlation, request),
        0
    );
    let (mut c2, mut p2) = ([0.0; 3], [0usize; 3]);
    let both = Interpolate::Both;
    assert!(
        interpolated_cross_correlation(&t, &y, &t, &y, &lags, both, 3, &mut c2, &mut p2).is_ok()
    );
    assert_eq!((c, p), (c2, p2));
    let request = InterpolatedCorrelationArgs {
        min_pairs: 2,
        correlation: buffer(&mut c, &mut c_s),
        pairs: buffer(&mut p, &mut p_s),
        ..request
    };
    assert_eq!(
        call(rm_spectralest_interpolated_cross_correlation, request),
        1
    );
}

#[test]
fn discrete_correlation_export_equals_the_rust_function() {
    let (t, y, s) = curve();
    let edges = [0.0, 2.0, 4.0, 8.0];
    let (mut corr, mut corr_stage) = ([0.0; 3], [0.0; 3]);
    let (mut err, mut err_stage) = ([0.0; 3], [0.0; 3]);
    let (mut count, mut count_stage) = ([0u64; 3], [0u64; 3]);
    let (mut sums, mut sums_stage) = ([0.0; 6], [0.0; 6]);
    let request = DiscreteCorrelationArgs {
        t_a: view(&t),
        a: view(&y),
        std_dev_a: view(&s),
        t_b: view(&t),
        b: view(&y),
        std_dev_b: view(&s),
        lag_edges: view(&edges),
        correlation: buffer(&mut corr, &mut corr_stage),
        std_err: buffer(&mut err, &mut err_stage),
        pairs: buffer(&mut count, &mut count_stage),
        work: buffer(&mut sums, &mut sums_stage),
    };
    assert_eq!(call(rm_spectralest_discrete_correlation, request), 0);
    let (mut want_corr, mut want_err) = ([0.0; 3], [0.0; 3]);
    let (mut want_count, mut want_sums) = ([0u64; 3], [0.0; 6]);
    assert!(
        discrete_correlation(
            &t,
            &y,
            &s,
            &t,
            &y,
            &s,
            &edges,
            &mut want_corr,
            &mut want_err,
            &mut want_count,
            &mut want_sums
        )
        .is_ok()
    );
    assert_eq!((corr, err, count), (want_corr, want_err, want_count));
    let short = [0.0, 1.0];
    let request = DiscreteCorrelationArgs {
        lag_edges: view(&short),
        ..request
    };
    assert_eq!(call(rm_spectralest_discrete_correlation, request), 2);
}

#[test]
fn correlation_interval_export_equals_the_rust_function() {
    let (mut ci, mut ci_s) = ([0.0; 2], [0.0; 2]);
    let request = CorrelationIntervalArgs {
        r: 0.5,
        pairs: 20,
        out: buffer(&mut ci, &mut ci_s),
    };
    assert_eq!(call(rm_spectralest_correlation_interval, request), 0);
    let want = correlation_interval(0.5, 20).unwrap();
    assert_eq!(ci, [want.lower_error, want.upper_error]);
    let request = CorrelationIntervalArgs {
        r: 1.5,
        out: buffer(&mut ci, &mut ci_s),
        ..request
    };
    assert_eq!(call(rm_spectralest_correlation_interval, request), 1);
}

#[cfg(test)]
mod batch_calls {
    use ricemath_spectral_est::drw::{
        DampedRandomWalk, drw_covariance, drw_power, drw_structure_function,
    };
    use ricemath_spectral_est_capi::{
        Buffer, Detail, DrwBatchArgs, View, rm_spectralest_drw_covariance_batch,
        rm_spectralest_drw_power_batch, rm_spectralest_drw_structure_function_batch,
    };

    type Plain = fn(f64, DampedRandomWalk<f64>) -> Result<f64, ricemath_spectral_est::Error>;
    type Export = unsafe extern "C" fn(DrwBatchArgs, *mut Detail) -> i32;

    #[cfg(test)]
    fn buffer<T>(out: &mut [T], staging: &mut [T]) -> Buffer<T> {
        Buffer {
            data: out.as_mut_ptr(),
            len: out.len(),
            staging: staging.as_mut_ptr(),
        }
    }

    #[cfg(test)]
    fn detail() -> Detail {
        Detail {
            kind: 0,
            argument: [0; 64],
            reason: [0; 256],
        }
    }

    #[cfg(test)]
    fn invoke(export: Export, x: &[f64], out: &mut [f64]) -> (i32, usize, Detail) {
        let mut staging = vec![0.0; out.len()];
        let (mut first, mut first_stage) = ([0], [0]);
        let (mut error, mut error_stage) = ([detail()], [detail()]);
        let args = DrwBatchArgs {
            x: View {
                data: x.as_ptr(),
                len: x.len(),
            },
            std_dev: 1.5,
            tau: 7.0,
            out: buffer(out, &mut staging),
            first: buffer(&mut first, &mut first_stage),
            error: buffer(&mut error, &mut error_stage),
        };
        // SAFETY: All buffers are initialized, disjoint and live for the call.
        let status = unsafe { export(args, core::ptr::null_mut()) };
        (status, first[0], error[0])
    }

    #[test]
    fn exports_match_scalar_bits_and_isolate_errors() {
        let cases: [(Plain, Export); 3] = [
            (drw_covariance, rm_spectralest_drw_covariance_batch),
            (
                drw_structure_function,
                rm_spectralest_drw_structure_function_batch,
            ),
            (drw_power, rm_spectralest_drw_power_batch),
        ];
        let walk = DampedRandomWalk {
            std_dev: 1.5,
            tau: 7.0,
        };
        for (plain, export) in cases {
            for n in [0, 1, 63, 64, 65, 200] {
                for bad in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-1.0)] {
                    let mut x = vec![0.25; n];
                    if let Some(value) = bad {
                        if let Some(slot) = x.get_mut(n / 2) {
                            *slot = value;
                        }
                    }
                    let mut out = vec![0.0; n];
                    let (status, first, error) = invoke(export, &x, &mut out);
                    assert_eq!(status, 0);
                    let mut expected = usize::MAX;
                    for (i, (&value, &got)) in x.iter().zip(&out).enumerate() {
                        if let Ok(want) = plain(value, walk) {
                            assert_eq!(got.to_bits(), want.to_bits());
                        } else {
                            assert!(got.is_nan());
                            expected = expected.min(i);
                        }
                    }
                    assert_eq!(first, expected);
                    assert_eq!(error.kind, i32::from(expected != usize::MAX));
                }
            }
            for len in [1, 3] {
                let mut out = vec![42.0; len];
                assert_eq!(invoke(export, &[0.0, 1.0], &mut out).0, 2);
                assert!(out.iter().all(|&v| v.to_bits() == 42.0f64.to_bits()));
            }
        }
    }
    #[test]
    fn metadata_lengths_are_checked_before_outputs_commit() {
        for (first_len, error_len) in [(0, 1), (2, 1), (1, 0), (1, 2)] {
            let x = [0.25];
            let (mut out, mut stage) = ([42.0], [0.0]);
            let (mut first, mut first_stage) = ([99; 2], [0; 2]);
            let (mut error, mut error_stage) = ([detail(); 2], [detail(); 2]);
            let args = DrwBatchArgs {
                x: View {
                    data: x.as_ptr(),
                    len: 1,
                },
                std_dev: 1.5,
                tau: 7.0,
                out: buffer(&mut out, &mut stage),
                first: buffer(&mut first[..first_len], &mut first_stage[..first_len]),
                error: buffer(&mut error[..error_len], &mut error_stage[..error_len]),
            };
            // SAFETY: Buffers are initialized, disjoint and valid for the declared lengths.
            let status = unsafe { rm_spectralest_drw_power_batch(args, core::ptr::null_mut()) };
            assert_eq!(status, 2);
            assert_eq!(out[0].to_bits(), 42.0f64.to_bits());
            assert_eq!(first, [99; 2]);
        }
    }
}

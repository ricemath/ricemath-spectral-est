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

fn detail() -> Detail {
    Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    }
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

fn list(t: &str) -> Vec<f64> {
    t.split(',')
        .map(|v| v.parse().unwrap_or_default())
        .collect()
}

fn num(t: &str) -> f64 {
    t.parse().unwrap_or_default()
}

fn close(got: f64, want: f64, scale: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * scale.max(1.0),
        "{got} != {want}"
    );
}

fn rows(name: &str) -> Vec<(Vec<&'static str>, &'static str, f64)> {
    include_str!("../../tests/fixtures/drw.tsv")
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c.first() == Some(&name)).then(|| (c[1].split(';').collect(), c[3], num(c[4])))
        })
        .collect()
}

#[test]
fn drw_model_exports_equal_the_oracle() {
    type Call = unsafe extern "C" fn(DrwModelArgs, *mut Detail) -> i32;
    let calls: [(&str, Call); 3] = [
        ("covariance", rm_spectralest_drw_covariance),
        ("structure_function", rm_spectralest_drw_structure_function),
        ("power", rm_spectralest_drw_power),
    ];
    for (name, call) in calls {
        let found = rows(name);
        assert!(!found.is_empty());
        for (a, want, scale) in found {
            let (mut out, mut stage) = ([0.0], [0.0]);
            let mut d = detail();
            let request = DrwModelArgs {
                x: num(a[0]),
                std_dev: num(a[1]),
                tau: num(a[2]),
                out: buffer(&mut out, &mut stage),
            };
            // SAFETY: the buffers are disjoint and live for the call.
            assert_eq!(unsafe { call(request, &raw mut d) }, 0);
            close(out[0], num(want), scale, 1e-14);
        }
    }
}

#[test]
fn drw_likelihood_and_best_mean_equal_the_oracle() {
    for (a, want, scale) in rows("log_likelihood") {
        let (t, y, s) = (list(a[0]), list(a[1]), list(a[2]));
        let (mut out, mut stage) = ([0.0], [0.0]);
        let mut d = detail();
        let request = DrwLikelihoodArgs {
            t: view(&t),
            y: view(&y),
            std_dev: view(&s),
            mean: num(a[3]),
            walk_std_dev: num(a[4]),
            tau: num(a[5]),
            out: buffer(&mut out, &mut stage),
        };
        // SAFETY: the buffers are disjoint and live for the call.
        assert_eq!(
            unsafe { rm_spectralest_drw_log_likelihood(request, &raw mut d) },
            0
        );
        close(out[0], num(want), scale, 1e-11);
    }
    for (a, want, scale) in rows("fit_mean") {
        let (t, y, s) = (list(a[0]), list(a[1]), list(a[2]));
        let (mut out, mut stage) = ([0.0; 3], [0.0; 3]);
        let mut d = detail();
        let request = DrwFitMeanArgs {
            t: view(&t),
            y: view(&y),
            std_dev: view(&s),
            walk_std_dev: num(a[3]),
            tau: num(a[4]),
            out: buffer(&mut out, &mut stage),
        };
        // SAFETY: the buffers are disjoint and live for the call.
        assert_eq!(
            unsafe { rm_spectralest_drw_fit_mean(request, &raw mut d) },
            0
        );
        for (got, w) in out.iter().zip(list(want)) {
            close(*got, w, scale, 1e-10);
        }
    }
}

#[test]
fn drw_simulation_equals_the_oracle_and_the_rust_function() {
    for (a, want, _) in rows("simulate") {
        let (t, s) = (list(a[0]), list(a[1]));
        let (mean, sd, tau, seed) = (num(a[2]), num(a[3]), num(a[4]), num(a[5]) as u64);
        let (mut out, mut stage) = (vec![0.0; t.len()], vec![0.0; t.len()]);
        let mut d = detail();
        let request = DrwSimulateArgs {
            t: view(&t),
            std_dev: view(&s),
            mean,
            walk_std_dev: sd,
            tau,
            seed,
            out: buffer(&mut out, &mut stage),
        };
        // SAFETY: the buffers are disjoint and live for the call.
        assert_eq!(
            unsafe { rm_spectralest_drw_simulate(request, &raw mut d) },
            0
        );
        let mut direct = vec![0.0; t.len()];
        let walk = DampedRandomWalk { std_dev: sd, tau };
        assert!(drw_simulate(&t, &s, mean, walk, seed, &mut direct).is_ok());
        assert_eq!(out, direct);
        for (got, w) in out.iter().zip(list(want)) {
            close(*got, w, 1.0, 1e-12);
        }
    }
}

#[test]
fn drw_exports_reject_invalid_input_and_keep_the_output() {
    let (mut out, mut stage) = ([7.0], [0.0]);
    let mut d = detail();
    let request = DrwModelArgs {
        x: 1.0,
        std_dev: -1.0,
        tau: 1.0,
        out: buffer(&mut out, &mut stage),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_drw_covariance(request, &raw mut d) },
        1
    );
    assert_eq!(d.kind, 1);
    assert_eq!(out, [7.0]);
    let (mut out32, mut stage32) = ([7.0f32], [0.0f32]);
    let request = DrwModelArgsF32 {
        x: 1.0,
        std_dev: 2.0,
        tau: 1.0,
        out: buffer(&mut out32, &mut stage32),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_drw_covariance_f32(request, &raw mut d) },
        0
    );
    assert!((out32[0] - 4.0 * (-1.0f32).exp()).abs() < 1e-5);
    let (mut bad, mut bad_stage) = ([0.0; 2], [0.0; 2]);
    let request = PowerLawArgs {
        frequency: 1.0,
        amplitude: 3.0,
        knee_frequency: 1.0,
        slope_low: 2.0,
        slope_high: 2.0,
        out: buffer(&mut bad, &mut bad_stage),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_bending_power_law(request, &raw mut d) },
        1
    );
    let request = PowerLawArgs {
        slope_low: 0.0,
        slope_high: 2.0,
        out: buffer(&mut bad, &mut bad_stage),
        ..request
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_bending_power_law(request, &raw mut d) },
        2
    );
    let (mut w, mut w_stage) = ([0.0; 2], [0.0; 2]);
    let request = DrwWalkArgs {
        amplitude: 0.0,
        tau: 1.0,
        out: buffer(&mut w, &mut w_stage),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_drw_from_driving_amplitude(request, &raw mut d) },
        1
    );
}

#[test]
fn light_curve_exports_equal_the_rust_functions() {
    let t: Vec<f64> = (0..12)
        .map(|i| f64::from(i) + 0.1 * f64::from(i % 3))
        .collect();
    let y: Vec<f64> = t.iter().map(|v| (v * 0.7).sin() + 0.1 * v).collect();
    let s = vec![0.1; 12];
    let edges = [0.0, 2.0, 4.0, 8.0];
    let mut d = detail();

    let (mut out, mut stage) = ([0.0; 8], [0.0; 8]);
    let request = ExcessVarianceArgs {
        y: view(&y),
        std_dev: view(&s),
        out: buffer(&mut out, &mut stage),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_excess_variance(request, &raw mut d) },
        0
    );
    let v = excess_variance(&y, &s).unwrap();
    assert_eq!(
        out[..4],
        [v.mean, v.variance, v.noise_variance, v.excess_variance]
    );

    let (mut sq, mut sq_s) = ([0.0; 3], [0.0; 3]);
    let (mut pairs, mut pairs_s) = ([0u64; 3], [0u64; 3]);
    let (mut work, mut work_s) = ([0.0; 9], [0.0; 9]);
    let request = StructureFunctionArgs {
        t: view(&t),
        y: view(&y),
        std_dev: view(&s),
        lag_edges: view(&edges),
        estimator: 0,
        squared: buffer(&mut sq, &mut sq_s),
        pairs: buffer(&mut pairs, &mut pairs_s),
        work: buffer(&mut work, &mut work_s),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_structure_function(request, &raw mut d) },
        0
    );
    let (mut sq2, mut pairs2, mut work2) = ([0.0; 3], [0u64; 3], [0.0; 9]);
    structure_function(
        &t,
        &y,
        &s,
        &edges,
        StructureEstimator::RootMeanSquare,
        &mut sq2,
        &mut pairs2,
        &mut work2,
    )
    .unwrap();
    assert_eq!((sq, pairs), (sq2, pairs2));
    let request = StructureFunctionArgs {
        estimator: 9,
        squared: buffer(&mut sq, &mut sq_s),
        pairs: buffer(&mut pairs, &mut pairs_s),
        work: buffer(&mut work, &mut work_s),
        t: view(&t),
        y: view(&y),
        std_dev: view(&s),
        lag_edges: view(&edges),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_structure_function(request, &raw mut d) },
        1
    );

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
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_interpolated_cross_correlation(request, &raw mut d) },
        0
    );
    let (mut c2, mut p2) = ([0.0; 3], [0usize; 3]);
    interpolated_cross_correlation(
        &t,
        &y,
        &t,
        &y,
        &lags,
        Interpolate::Both,
        3,
        &mut c2,
        &mut p2,
    )
    .unwrap();
    assert_eq!((c, p), (c2, p2));

    let (mut dc, mut dc_s, mut se, mut se_s) = ([0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
    let (mut dp, mut dp_s) = ([0u64; 3], [0u64; 3]);
    let (mut dw, mut dw_s) = ([0.0; 6], [0.0; 6]);
    let request = DiscreteCorrelationArgs {
        t_a: view(&t),
        a: view(&y),
        std_dev_a: view(&s),
        t_b: view(&t),
        b: view(&y),
        std_dev_b: view(&s),
        lag_edges: view(&edges),
        correlation: buffer(&mut dc, &mut dc_s),
        std_err: buffer(&mut se, &mut se_s),
        pairs: buffer(&mut dp, &mut dp_s),
        work: buffer(&mut dw, &mut dw_s),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_discrete_correlation(request, &raw mut d) },
        0
    );
    let (mut dc2, mut se2, mut dp2, mut dw2) = ([0.0; 3], [0.0; 3], [0u64; 3], [0.0; 6]);
    discrete_correlation(
        &t, &y, &s, &t, &y, &s, &edges, &mut dc2, &mut se2, &mut dp2, &mut dw2,
    )
    .unwrap();
    assert_eq!((dc, se, dp), (dc2, se2, dp2));

    let (mut ci, mut ci_s) = ([0.0; 2], [0.0; 2]);
    let request = CorrelationIntervalArgs {
        r: 0.5,
        pairs: 20,
        out: buffer(&mut ci, &mut ci_s),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_correlation_interval(request, &raw mut d) },
        0
    );
    let want = correlation_interval(0.5, 20).unwrap();
    assert_eq!(ci, [want.lower_error, want.upper_error]);
    let request = CorrelationIntervalArgs {
        r: 1.5,
        pairs: 20,
        out: buffer(&mut ci, &mut ci_s),
    };
    // SAFETY: the buffers are disjoint and live for the call.
    assert_eq!(
        unsafe { rm_spectralest_correlation_interval(request, &raw mut d) },
        1
    );
}

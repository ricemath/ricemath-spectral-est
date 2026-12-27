//! D5.15: the C exports answer one shared fresh point per function, in both precisions.
//! The points are the first rows of `tests/sverif/generated/fresh_points.tsv` whose inputs fit f32.
use ricemath_spectral_est::{Complex, ComplexVariance};
use ricemath_spectral_est_capi::{
    Buffer, Detail, DrwModelArgs, DrwModelArgsF32, FalseAlarmProbabilityArgs,
    FalseAlarmProbabilityArgsF32, KaiserArgs, KaiserArgsF32, PolarArgs, PolarArgsF32,
    rm_spectralest_drw_power, rm_spectralest_drw_power_f32, rm_spectralest_false_alarm_probability,
    rm_spectralest_false_alarm_probability_f32, rm_spectralest_kaiser, rm_spectralest_kaiser_f32,
    rm_spectralest_polar, rm_spectralest_polar_f32,
};

const TABLE: &str = include_str!("../../tests/sverif/generated/fresh_points.tsv");
/// The larger route tolerance of the four functions, relative to the value scale.
const TOL64: f64 = 1e-12;
const TOL32: f64 = 2e-5;

fn detail() -> Detail {
    Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    }
}

/// The first row of `name` whose input cells survive a round trip through f32.
fn point(name: &str) -> (Vec<f64>, Vec<f64>) {
    for line in TABLE.lines().filter(|l| l.starts_with(&format!("{name}\t"))) {
        let c: Vec<&str> = line.split('\t').collect();
        let want: Vec<f64> = c[c.len() - 2]
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect();
        let inputs: Vec<f64> = c[1..c.len() - 2].iter().map(|v| v.parse().unwrap()).collect();
        if inputs.iter().all(|v| f64::from(*v as f32) == *v) {
            return (inputs, want);
        }
    }
    panic!("no f32 exact row for {name}");
}

fn agree(got: &[f64], want: &[f64], tol: f64, label: &str) {
    assert_eq!(got.len(), want.len(), "{label}");
    let scale = want.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * scale, "{label}: {g} != {w}");
    }
}

macro_rules! precision {
    ($name:ident, $real:ty, $tol:expr, $Kaiser:ident, $Polar:ident, $Fap:ident, $Drw:ident,
     $kaiser:ident, $polar:ident, $fap:ident, $drw:ident) => {
        #[test]
        fn $name() {
            let mut d = detail();
            let (a, want) = point("kaiser");
            let n = a[1] as usize;
            let (mut out, mut stage) = (vec![0.0 as $real; n], vec![0.0 as $real; n]);
            let buffer = Buffer {
                data: out.as_mut_ptr(),
                len: n,
                staging: stage.as_mut_ptr(),
            };
            // SAFETY: the buffers outlive the call and do not overlap.
            let s = unsafe { $kaiser($Kaiser { beta: a[0] as $real, out: buffer }, &mut d) };
            assert_eq!(s, 0);
            let got: Vec<f64> = out.iter().map(|v| f64::from(*v)).collect();
            agree(&got, &want, $tol, "kaiser");

            let (a, want) = point("polar");
            let (mut r, mut stage) = ([Default::default()], [Default::default()]);
            let buffer = Buffer { data: r.as_mut_ptr(), len: 1, staging: stage.as_mut_ptr() };
            let request = $Polar {
                value: Complex::new(a[0] as $real, a[1] as $real),
                variance: ComplexVariance {
                    re: a[2] as $real,
                    im: a[3] as $real,
                    covariance: a[4] as $real,
                },
                result: buffer,
            };
            // SAFETY: the buffers outlive the call and do not overlap.
            assert_eq!(unsafe { $polar(request, &mut d) }, 0);
            let p = r[0];
            let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev].map(f64::from);
            agree(&got, &want, $tol, "polar");

            let (a, want) = point("false_alarm_probability");
            let (mut r, mut stage) = ([0.0 as $real], [0.0 as $real]);
            let buffer = Buffer { data: r.as_mut_ptr(), len: 1, staging: stage.as_mut_ptr() };
            let request = $Fap {
                power: a[0] as $real,
                samples: a[1] as usize,
                terms: a[2] as usize,
                fit_mean: a[3] as u32,
                result: buffer,
            };
            // SAFETY: the buffers outlive the call and do not overlap.
            assert_eq!(unsafe { $fap(request, &mut d) }, 0);
            agree(&[f64::from(r[0])], &want, $tol, "false_alarm_probability");

            let (a, want) = point("drw_power");
            let (mut r, mut stage) = ([0.0 as $real], [0.0 as $real]);
            let buffer = Buffer { data: r.as_mut_ptr(), len: 1, staging: stage.as_mut_ptr() };
            let request = $Drw {
                x: a[0] as $real,
                std_dev: a[1] as $real,
                tau: a[2] as $real,
                out: buffer,
            };
            // SAFETY: the buffers outlive the call and do not overlap.
            assert_eq!(unsafe { $drw(request, &mut d) }, 0);
            agree(&[f64::from(r[0])], &want, $tol, "drw_power");
        }
    };
}

precision!(
    shared_fresh_points_f64, f64, TOL64, KaiserArgs, PolarArgs, FalseAlarmProbabilityArgs,
    DrwModelArgs, rm_spectralest_kaiser, rm_spectralest_polar,
    rm_spectralest_false_alarm_probability, rm_spectralest_drw_power
);
precision!(
    shared_fresh_points_f32, f32, TOL32, KaiserArgsF32, PolarArgsF32,
    FalseAlarmProbabilityArgsF32, DrwModelArgsF32, rm_spectralest_kaiser_f32,
    rm_spectralest_polar_f32, rm_spectralest_false_alarm_probability_f32,
    rm_spectralest_drw_power_f32
);

//! D5.15: the C exports answer one shared fresh point per function, in both precisions.
//! The points are the first rows of `tests/sverif/generated/fresh_points.tsv` whose inputs fit f32.
use ricemath_spectral_est::{Complex, ComplexVariance, Float, Polar};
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

#[cfg(test)]
fn detail() -> Detail {
    Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    }
}

/// The first row of `name` whose input cells survive a round trip through f32.
#[cfg(test)]
fn point(name: &str) -> (Vec<f64>, Vec<f64>) {
    for line in TABLE
        .lines()
        .filter(|l| l.starts_with(&format!("{name}\t")))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let want: Vec<f64> = c[c.len() - 2]
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect();
        let inputs: Vec<f64> = c[1..c.len() - 2]
            .iter()
            .map(|v| v.parse().unwrap())
            .collect();
        if inputs
            .iter()
            .all(|v| <f32 as Float>::from_f64(*v).to_f64().to_bits() == v.to_bits())
        {
            return (inputs, want);
        }
    }
    panic!("no f32 exact row for {name}");
}

#[cfg(test)]
fn agree(got: &[f64], want: &[f64], tol: f64, label: &str) {
    assert_eq!(got.len(), want.len(), "{label}");
    let scale = want.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * scale, "{label}: {g} != {w}");
    }
}

#[cfg(test)]
fn whole(v: f64) -> usize {
    format!("{v}").parse().unwrap()
}

macro_rules! precision {
    ($m:ident, $real:ty, $tol:expr, $Kaiser:ident, $Polar:ident, $Fap:ident, $Drw:ident,
     $kaiser:ident, $polar:ident, $fap:ident, $drw:ident) => {
        #[cfg(test)]
        mod $m {
            use super::*;

            fn r(v: f64) -> $real {
                <$real as Float>::from_f64(v)
            }

            fn one() -> (Vec<$real>, Vec<$real>) {
                (vec![r(0.0)], vec![r(0.0)])
            }

            #[test]
            fn kaiser() {
                let (a, want) = point("kaiser");
                let n = whole(a[1]);
                let (mut out, mut stage) = (vec![r(0.0); n], vec![r(0.0); n]);
                let buffer = Buffer {
                    data: out.as_mut_ptr(),
                    len: n,
                    staging: stage.as_mut_ptr(),
                };
                let request = $Kaiser {
                    beta: r(a[0]),
                    out: buffer,
                };
                // SAFETY: the buffers outlive the call and do not overlap.
                assert_eq!(unsafe { $kaiser(request, &mut detail()) }, 0);
                let got: Vec<f64> = out.iter().map(|v| v.to_f64()).collect();
                agree(&got, &want, $tol, "kaiser");
            }

            #[test]
            fn polar() {
                let (a, want) = point("polar");
                let zero = Polar::<$real> {
                    amplitude: r(0.0),
                    amplitude_std_dev: r(0.0),
                    phase: r(0.0),
                    phase_std_dev: r(0.0),
                };
                let (mut out, mut stage) = ([zero], [zero]);
                let buffer = Buffer {
                    data: out.as_mut_ptr(),
                    len: 1,
                    staging: stage.as_mut_ptr(),
                };
                let request = $Polar {
                    value: Complex::new(r(a[0]), r(a[1])),
                    variance: ComplexVariance {
                        re: r(a[2]),
                        im: r(a[3]),
                        covariance: r(a[4]),
                    },
                    result: buffer,
                };
                // SAFETY: the buffers outlive the call and do not overlap.
                assert_eq!(unsafe { $polar(request, &mut detail()) }, 0);
                let p = out[0];
                let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev]
                    .map(|v| v.to_f64());
                agree(&got, &want, $tol, "polar");
            }

            #[test]
            fn false_alarm_probability() {
                let (a, want) = point("false_alarm_probability");
                let (mut out, mut stage) = one();
                let buffer = Buffer {
                    data: out.as_mut_ptr(),
                    len: 1,
                    staging: stage.as_mut_ptr(),
                };
                let request = $Fap {
                    power: r(a[0]),
                    samples: whole(a[1]),
                    terms: whole(a[2]),
                    fit_mean: u32::try_from(whole(a[3])).unwrap(),
                    result: buffer,
                };
                // SAFETY: the buffers outlive the call and do not overlap.
                assert_eq!(unsafe { $fap(request, &mut detail()) }, 0);
                agree(&[out[0].to_f64()], &want, $tol, "false_alarm_probability");
            }

            #[test]
            fn drw_power() {
                let (a, want) = point("drw_power");
                let (mut out, mut stage) = one();
                let buffer = Buffer {
                    data: out.as_mut_ptr(),
                    len: 1,
                    staging: stage.as_mut_ptr(),
                };
                let request = $Drw {
                    x: r(a[0]),
                    std_dev: r(a[1]),
                    tau: r(a[2]),
                    out: buffer,
                };
                // SAFETY: the buffers outlive the call and do not overlap.
                assert_eq!(unsafe { $drw(request, &mut detail()) }, 0);
                agree(&[out[0].to_f64()], &want, $tol, "drw_power");
            }
        }
    };
}

precision!(
    shared_fresh_points_f64,
    f64,
    TOL64,
    KaiserArgs,
    PolarArgs,
    FalseAlarmProbabilityArgs,
    DrwModelArgs,
    rm_spectralest_kaiser,
    rm_spectralest_polar,
    rm_spectralest_false_alarm_probability,
    rm_spectralest_drw_power
);
precision!(
    shared_fresh_points_f32,
    f32,
    TOL32,
    KaiserArgsF32,
    PolarArgsF32,
    FalseAlarmProbabilityArgsF32,
    DrwModelArgsF32,
    rm_spectralest_kaiser_f32,
    rm_spectralest_polar_f32,
    rm_spectralest_false_alarm_probability_f32,
    rm_spectralest_drw_power_f32
);

#[cfg(test)]
mod f32_fixture_replay {
    include!("generated/sverif_f32.rs");
}

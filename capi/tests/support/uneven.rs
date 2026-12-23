use ricemath_spectral_est::Float as _;
// Fixture, property, error and uncertainty checks for the Lomb-Scargle functions.
#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::shim::{
    Error, Float, LombScargle, LombScargleUncertainty, false_alarm_probability, fast_scratch_len,
    lomb_scargle, lomb_scargle_fast, lomb_scargle_u,
};

#[cfg(test)]
fn options(terms: usize, mean: bool) -> LombScargle {
    LombScargle {
        terms,
        fit_mean: mean,
    }
}

#[cfg(test)]
fn convert<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("lomb_scargle") {
        let o = options(row.args[0].parse().unwrap(), row.args[1] == "1");
        let (t, y, s, f) = (
            convert::<T>(row.args[2]),
            convert::<T>(row.args[3]),
            convert::<T>(row.args[4]),
            convert::<T>(row.args[5]),
        );
        let mut p = vec![T::ZERO; f.len()];
        lomb_scargle(&t, &y, &s, &f, o, &mut p).unwrap();
        let expected = common::list::<f64>(row.value);
        assert_eq!(expected.len(), p.len());
        let limit = 64.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (k, (got, want)) in p.iter().zip(&expected).enumerate() {
            assert!(
                (got.to_f64() - want).abs() <= limit,
                "frequency {k}: {got} != {want}"
            );
        }
    }
}

#[test]
fn fixtures_f64() {
    replay::<f64>();
}

#[test]
fn fixtures_f32() {
    replay::<f32>();
}

/// A small generator with a fixed seed.
#[cfg(test)]
struct Chance(u64);

#[cfg(test)]
impl Chance {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 40).unwrap()) / 16_777_216.0
    }

    fn below(&mut self, n: u64) -> usize {
        self.uniform();
        usize::try_from((self.0 >> 33) % n).unwrap()
    }

    fn gauss(&mut self) -> f64 {
        let (a, b) = (self.uniform().max(1e-12), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

#[cfg(test)]
fn series(chance: &mut Chance, n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut t: Vec<f64> = (0..n).map(|_| 50.0 * chance.uniform()).collect();
    t.sort_by(f64::total_cmp);
    let y = t
        .iter()
        .map(|v| 2.0 + (core::f64::consts::TAU * 0.21 * v).sin() + 0.4 * chance.gauss())
        .collect();
    (t, y)
}

#[test]
fn fast_agrees_with_direct() {
    let mut chance = Chance(11);
    for (n, count, terms, mean) in [
        (12, 8, 1, true),
        (40, 50, 1, false),
        (60, 64, 2, true),
        (200, 100, 3, true),
        (300, 33, 4, false),
    ] {
        let (t, y) = series(&mut chance, n);
        let s: Vec<f64> = (0..n).map(|_| 0.2 + chance.uniform()).collect();
        let step = 0.013;
        let f: Vec<f64> = (0..count).map(|k| 0.02 + step * f64::from(k)).collect();
        let o = options(terms, mean);
        let mut direct = vec![0.0; f.len()];
        let mut fast = vec![0.0; f.len()];
        lomb_scargle(&t, &y, &s, &f, o, &mut direct).unwrap();
        let mut scratch = vec![0.0; fast_scratch_len(f.len(), o).unwrap()];
        lomb_scargle_fast(&t, &y, &s, &f, o, &mut fast, &mut scratch).unwrap();
        for (k, (a, b)) in direct.iter().zip(&fast).enumerate() {
            assert!((a - b).abs() < 1e-8, "n {n} terms {terms} k {k}: {a} {b}");
        }
    }
}

#[test]
fn fast_f32_runs() {
    let mut chance = Chance(3);
    let (t, y) = series(&mut chance, 30);
    let (t, y): (Vec<f32>, Vec<f32>) = (
        t.iter().map(|v| f32::from_f64(*v)).collect(),
        y.iter().map(|v| f32::from_f64(*v)).collect(),
    );
    let f: Vec<f32> = (1..9_u8).map(|k| 0.05 * f32::from(k)).collect();
    let o = options(1, true);
    let (mut a, mut b) = (vec![0.0_f32; 8], vec![0.0_f32; 8]);
    let mut scratch = vec![0.0; fast_scratch_len(8, o).unwrap()];
    lomb_scargle(&t, &y, &[0.3], &f, o, &mut a).unwrap();
    lomb_scargle_fast(&t, &y, &[0.3], &f, o, &mut b, &mut scratch).unwrap();
    assert!(a.iter().zip(&b).all(|(x, z)| (x - z).abs() < 1e-3));
}

#[test]
fn errors_name_the_argument() {
    let t = [0.0, 1.0, 2.5, 3.0, 4.2, 5.0];
    let y = [1.0, 2.0, 0.5, 1.5, 2.5, 0.2];
    let o = options(1, true);
    let mut p = [7.0; 2];
    let name = |r: Result<(), Error>| match r.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        e => panic!("{e}"),
    };
    let run = |t: &[f64], y: &[f64], s: &[f64], f: &[f64], o, p: &mut [f64]| {
        lomb_scargle(t, y, s, f, o, p)
    };
    assert_eq!(name(run(&t, &y[..5], &[1.0], &[0.1], o, &mut p)), "y");
    assert_eq!(name(run(&t[..3], &y[..3], &[1.0], &[0.1], o, &mut p)), "t");
    assert_eq!(name(run(&[], &[], &[1.0], &[0.1], o, &mut p)), "t");
    assert_eq!(
        name(run(&t, &y, &[1.0], &[0.1], options(0, true), &mut p)),
        "options"
    );
    assert_eq!(
        name(run(&t, &y, &[1.0], &[0.1], options(5, true), &mut p)),
        "options"
    );
    assert_eq!(
        name(run(&t, &y, &[1.0], &[0.1, 0.2, 0.3], o, &mut p)),
        "power"
    );
    assert_eq!(name(run(&t, &y, &[1.0], &[-0.1], o, &mut p)), "frequencies");
    assert_eq!(
        name(run(&t, &y, &[1.0], &[f64::NAN], o, &mut p)),
        "frequencies"
    );
    let mut bad_t = t;
    bad_t[2] = f64::INFINITY;
    assert_eq!(name(run(&bad_t, &y, &[1.0], &[0.1], o, &mut p)), "t");
    let mut bad_y = y;
    bad_y[1] = f64::NAN;
    assert_eq!(name(run(&t, &bad_y, &[1.0], &[0.1], o, &mut p)), "y");
    assert_eq!(name(run(&t, &[3.0; 6], &[1.0], &[0.1], o, &mut p)), "y");
    assert_eq!(p, [7.0; 2]);
    let mut scratch = [0.0; 10];
    let fast = |f: &[f64], scratch: &mut [f64]| {
        name(lomb_scargle_fast(
            &t,
            &y,
            &[1.0],
            f,
            o,
            &mut [0.0; 4],
            scratch,
        ))
    };
    assert_eq!(fast(&[0.1, 0.2, 0.31], &mut scratch), "frequencies");
    assert_eq!(fast(&[0.1], &mut scratch), "frequencies");
    assert_eq!(fast(&[0.1, 0.2], &mut scratch), "scratch");
    assert_eq!(fast(&[0.2, 0.1], &mut scratch), "frequencies");
    assert_eq!(fast(&[0.0, 0.0], &mut scratch), "frequencies");
    let mut u = ([0.0; 1], [0.0; 1]);
    let unc = LombScargleUncertainty {
        std_dev: &mut u.0,
        bias: &mut u.1,
    };
    let mut one = [0.0];
    let r = lomb_scargle_u(&t, &y, &[1.0], &[0.1, 0.2], o, &mut one, unc);
    assert_eq!(name(r), "power");
}

#[test]
fn std_dev_errors_name_std_dev() {
    let t = [0.0, 1.0, 2.5, 3.0, 4.2, 5.0];
    let y = [1.0, 2.0, 0.5, 1.5, 2.5, 0.2];
    let o = options(1, false);
    let mut p = [0.0];
    for bad in [
        vec![-1.0],
        vec![0.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![1.0, 1.0],
        vec![1.0; 7],
        vec![],
        vec![1.0, 1.0, f64::NAN, 1.0, 1.0, 1.0],
    ] {
        let e = lomb_scargle(&t, &y, &bad, &[0.2], o, &mut p).unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                } | Error::Length {
                    name: "std_dev",
                    ..
                }
            ),
            "{bad:?}: {e}"
        );
        let mut scratch = vec![0.0; 2000];
        let e = lomb_scargle_fast(&t, &y, &bad, &[0.2, 0.3], o, &mut [0.0; 2], &mut scratch)
            .unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                } | Error::Length {
                    name: "std_dev",
                    ..
                }
            ),
            "{bad:?}: {e}"
        );
        let (mut u, mut b) = ([0.0], [0.0]);
        let unc = LombScargleUncertainty {
            std_dev: &mut u,
            bias: &mut b,
        };
        let e = lomb_scargle_u(&t, &y, &bad, &[0.2], o, &mut p, unc).unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                } | Error::Length {
                    name: "std_dev",
                    ..
                }
            ),
            "{bad:?}: {e}"
        );
    }
}

#[test]
fn no_input_panics() {
    let mut chance = Chance(5);
    for _ in 0..200 {
        let n = 1 + chance.below(12);
        let pick = |c: &mut Chance| match c.below(8) {
            0 => f64::NAN,
            1 => f64::INFINITY,
            2 => -1.0,
            3 => 0.0,
            4 => 1e300,
            _ => c.uniform() * 10.0,
        };
        let t: Vec<f64> = (0..n).map(|_| pick(&mut chance)).collect();
        let y: Vec<f64> = (0..n).map(|_| pick(&mut chance)).collect();
        let s: Vec<f64> = (0..=n % 3).map(|_| pick(&mut chance)).collect();
        let f: Vec<f64> = (0..3).map(|_| pick(&mut chance)).collect();
        let o = options(chance.below(6), chance.uniform() > 0.5);
        let mut p = [0.0; 3];
        let mut scratch = vec![0.0; 4000];
        let _ = lomb_scargle(&t, &y, &s, &f, o, &mut p);
        let _ = lomb_scargle_fast(&t, &y, &s, &f, o, &mut p, &mut scratch);
        let _ = false_alarm_probability(pick(&mut chance), n * 3, o);
    }
}

#[test]
fn uncertainty_value_bits_and_scatter() {
    let n = 40;
    let mut chance = Chance(21);
    let t: Vec<f64> = (0..n)
        .map(|i| f64::from(i) * 1.1 + chance.uniform())
        .collect();
    let truth: Vec<f64> = t
        .iter()
        .map(|v| 2.0 + 1.5 * (core::f64::consts::TAU * 0.13 * v).sin() + 0.8 * chance.gauss())
        .collect();
    let s: Vec<f64> = (0..n).map(|_| 0.15 + 0.2 * chance.uniform()).collect();
    let f = [0.13, 0.2];
    let o = options(1, true);
    let (mut p, mut q, mut u, mut b) = ([0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]);
    let unc = LombScargleUncertainty {
        std_dev: &mut u,
        bias: &mut b,
    };
    lomb_scargle_u(&t, &truth, &s, &f, o, &mut p, unc).unwrap();
    lomb_scargle(&t, &truth, &s, &f, o, &mut q).unwrap();
    assert!(p.iter().zip(&q).all(|(a, c)| a.to_bits() == c.to_bits()));
    assert!((b[0] - 2.0 / 39.0).abs() < 1e-12);
    // Monte Carlo with a fixed seed: the scatter of the power under the stated errors.
    let runs = 4000;
    let mut sum = [0.0; 2];
    let mut sum_sq = [0.0; 2];
    for _ in 0..runs {
        let noisy: Vec<f64> = truth
            .iter()
            .zip(&s)
            .map(|(v, e)| v + e * chance.gauss())
            .collect();
        let mut r = [0.0; 2];
        lomb_scargle(&t, &noisy, &s, &f, o, &mut r).unwrap();
        for k in 0..2 {
            sum[k] += r[k];
            sum_sq[k] += r[k] * r[k];
        }
    }
    let count = f64::from(runs);
    for k in 0..2 {
        let mean = sum[k] / count;
        let scatter = (sum_sq[k] / count - mean * mean).sqrt();
        let ratio = u[k] / scatter;
        // The sampling error of a standard deviation is 1 / sqrt(2 runs), about 1.1 percent.
        assert!(
            (ratio - 1.0).abs() < 0.06,
            "frequency {k}: {} vs {scatter}",
            u[k]
        );
    }
}

#[test]
fn uncertainty_is_exact_for_small_errors() {
    // With tiny errors the derivative is accurate: compare to a central difference.
    let t: Vec<f64> = (0..15)
        .map(|i| f64::from(i) * 0.9 + 0.1 * f64::from(i % 4))
        .collect();
    let y: Vec<f64> = t
        .iter()
        .map(|v| 1.0 + (0.9 * v).sin() + 0.1 * (3.1 * v).cos())
        .collect();
    for (terms, mean) in [(1, true), (2, false), (2, true)] {
        let o = options(terms, mean);
        let f = [0.15];
        let s = [1e-3];
        let (mut p, mut u, mut b) = ([0.0], [0.0], [0.0]);
        let unc = LombScargleUncertainty {
            std_dev: &mut u,
            bias: &mut b,
        };
        lomb_scargle_u(&t, &y, &s, &f, o, &mut p, unc).unwrap();
        let mut variance = 0.0;
        for j in 0..y.len() {
            let h = 1e-6;
            let (mut a, mut c) = (y.clone(), y.clone());
            a[j] += h;
            c[j] -= h;
            let (mut pa, mut pc) = ([0.0], [0.0]);
            lomb_scargle(&t, &a, &s, &f, o, &mut pa).unwrap();
            lomb_scargle(&t, &c, &s, &f, o, &mut pc).unwrap();
            let d = (pa[0] - pc[0]) / (2.0 * h);
            variance += d * d * 1e-6;
        }
        assert!(
            (u[0] - variance.sqrt()).abs() < 1e-6 * u[0].max(1e-3) + 1e-9,
            "{terms} {mean}: {} {}",
            u[0],
            variance.sqrt()
        );
    }
}

#[test]
fn false_alarm_closed_forms() {
    let o = options(1, true);
    for (power, n) in [(0.0, 20_u8), (0.3, 20), (0.9, 7), (1.0, 12)] {
        let want = (1.0_f64 - power).powf((f64::from(n) - 3.0) / 2.0);
        let got = false_alarm_probability(power, usize::from(n), o).unwrap();
        assert!((got - want).abs() < 1e-12, "{power} {n}: {got} {want}");
    }
    // Two terms without a mean and 6 samples: Beta(2, 1) has the tail 1 - p^2.
    let got = false_alarm_probability(0.4_f64, 6, options(2, false)).unwrap();
    assert!((got - (1.0 - 0.16)).abs() < 1e-12);
    // Two terms with a mean and 7 samples: shape numbers 2 and 1 again.
    let got = false_alarm_probability(0.5_f32, 7, options(2, true)).unwrap();
    assert!((got - 0.75).abs() < 1e-6);
    // The tail falls with the power.
    let mut last = 1.0;
    for k in 0..=20 {
        let v = false_alarm_probability(f64::from(k) / 20.0, 30, options(3, true)).unwrap();
        assert!((0.0..=1.0).contains(&v) && v <= last + 1e-15);
        last = v;
    }
}

#[test]
fn false_alarm_errors() {
    let o = options(1, true);
    for (power, n, name) in [
        (-0.1, 10, "power"),
        (1.1, 10, "power"),
        (f64::NAN, 10, "power"),
        (0.5, 3, "samples"),
        (0.5, 0, "samples"),
    ] {
        match false_alarm_probability(power, n, o).unwrap_err() {
            Error::InvalidInput { name: got, .. } | Error::Length { name: got, .. } => {
                assert_eq!(got, name);
            }
            e => panic!("{e}"),
        }
    }
    let e = false_alarm_probability(0.5_f64, 10, options(9, true)).unwrap_err();
    assert!(matches!(
        e,
        Error::InvalidInput {
            name: "options",
            ..
        }
    ));
}

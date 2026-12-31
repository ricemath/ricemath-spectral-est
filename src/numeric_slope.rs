//! Slopes by central differences, for the forms with uncertainty.
//!
//! The first-order rule is `s^2 = sum (df/dx_i s_i)^2` for independent inputs.
//! Both sides and two step widths must agree before a slope is accepted.

use num_core::measured::{Unavailable, UncertainError, Warning, WarningKind};

/// Largest step as a fraction of the input or its standard deviation.
const STEP: f64 = 1.0 / 1000.0;
/// Number of step widths, each a quarter of the one before.
const TRIES: usize = 8;

const NO_SLOPE: UncertainError = UncertainError::Unavailable(Unavailable {
    reason: "no single finite slope at this input",
});

/// Rounding noise of a difference quotient with step `h`.
fn noise(h: f64, values: [f64; 3]) -> f64 {
    let largest = values.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    256.0 * f64::EPSILON * largest / h
}

/// Slope from both sides, if the points are in the domain and the slopes agree.
fn both_sides(g: &impl Fn(f64) -> Option<f64>, x: f64, f0: f64, h: f64) -> Option<f64> {
    let (right1, left1) = (g(x + h)?, g(x - h)?);
    let (right2, left2) = (g(x + 0.5 * h)?, g(x - 0.5 * h)?);
    let right = (4.0 * right2 - 3.0 * f0 - right1) / h;
    let left = (3.0 * f0 - 4.0 * left2 + left1) / h;
    let wide = (right1 - left1) / (2.0 * h);
    let narrow = (right2 - left2) / h;
    let slope = (4.0 * narrow - wide) / 3.0;
    let bend = (right1 - 2.0 * f0 + left1).abs() / h;
    let limit = (1.0 / 10_000.0) * (right.abs() + left.abs())
        + (1.0 / 1000.0) * bend
        + noise(h, [f0, right1, left1]);
    let agree = (right - left).abs() <= limit && (slope - narrow).abs() <= limit;
    (agree && slope.is_finite()).then_some(slope)
}

/// Slope from one side at the edge of the domain.
fn one_side(g: &impl Fn(f64) -> Option<f64>, x: f64, f0: f64, h: f64, side: f64) -> Option<f64> {
    let (a, b, c) = (
        g(x + side * h)?,
        g(x + side * 0.5 * h)?,
        g(x + side * 0.25 * h)?,
    );
    let wide = (4.0 * b - 3.0 * f0 - a) / h;
    let narrow = (4.0 * c - 3.0 * f0 - b) / (0.5 * h);
    let slope = side * (4.0 * narrow - wide) / 3.0;
    let limit = (1.0 / 1000.0) * narrow.abs() + noise(h, [f0, a, b]);
    ((wide - narrow).abs() <= limit && slope.is_finite()).then_some(slope)
}

/// Slope of `g` at `x`; `u` is a positive standard deviation.
fn slope(g: &impl Fn(f64) -> Option<f64>, x: f64, u: f64) -> Option<f64> {
    let f0 = g(x)?;
    let first = STEP * x.abs().max(u);
    let steps = || core::iter::successors(Some(first), |h| Some(0.25 * h)).take(TRIES);
    if let Some(s) = steps().find_map(|h| both_sides(g, x, f0, h)) {
        return Some(s);
    }
    let last = steps().last()?;
    match (g(x - last), g(x + last)) {
        (None, Some(_)) => steps().find_map(|h| one_side(g, x, f0, h, 1.0)),
        (Some(_), None) => steps().find_map(|h| one_side(g, x, f0, h, -1.0)),
        _ => None,
    }
}

/// Inputs with element `i` changed to `v`.
fn with_input<const N: usize>(x: &[f64; N], i: usize, v: f64) -> [f64; N] {
    let mut y = *x;
    if let Some(c) = y.get_mut(i) {
        *c = v;
    }
    y
}

/// Standard deviations for independent inputs. Exact inputs are not varied.
///
/// # Errors
/// A result has no single finite slope for an uncertain input.
pub(crate) fn std_devs<const N: usize, const M: usize>(
    f: impl Fn(&[f64; N]) -> Option<[f64; M]>,
    names: &[&'static str; N],
    x: &[f64; N],
    u: &[f64; N],
) -> Result<([f64; M], Option<Warning>), UncertainError> {
    let mut out = [0.0_f64; M];
    let mut warning = None;
    for (i, ((xi, ui), name)) in x.iter().zip(u).zip(names).enumerate() {
        if *ui <= 0.0 {
            continue;
        }
        for (j, o) in out.iter_mut().enumerate() {
            let g = |v: f64| {
                f(&with_input(x, i, v))
                    .and_then(|r| r.get(j).copied())
                    .filter(|r| r.is_finite())
            };
            let part = slope(&g, *xi, *ui).ok_or(NO_SLOPE)? * ui;
            *o = libm::hypot(*o, part);
        }
        let outside = |v: f64| f(&with_input(x, i, v)).is_none();
        if warning.is_none() && (outside(xi - 2.0 * ui) || outside(xi + 2.0 * ui)) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    if out.iter().all(|s| s.is_finite()) {
        Ok((out, warning))
    } else {
        Err(NO_SLOPE)
    }
}

#[cfg(test)]
mod tests {
    use super::slope;

    #[test]
    fn smooth_functions_have_the_analytic_slope() {
        let near = |a: Option<f64>, b: f64| {
            assert!(
                (a.unwrap() - b).abs() <= 1e-8 * b.abs().max(1.0),
                "{a:?} {b}"
            );
        };
        near(slope(&|x| Some(libm::sin(x)), 1.2, 0.01), libm::cos(1.2));
        near(slope(&|x| Some(x * x), 0.0, 0.5), 0.0);
        near(slope(&|x| Some(libm::exp(x)), 5.0, 1e-9), libm::exp(5.0));
        near(
            slope(&|x| (x >= 0.0).then(|| libm::pow(x, 1.5)), 4.0, 9.0),
            3.0,
        );
        near(slope(&|x: f64| Some((x - 1.0).abs()), 1.0001, 0.1), 1.0);
    }

    #[test]
    fn an_edge_of_the_domain_uses_one_side() {
        let s = slope(&|x| (x >= 0.0).then(|| libm::sin(x)), 0.0, 0.1).unwrap();
        assert!((s - 1.0).abs() < 1e-7);
        let s = slope(&|x| (x <= 2.0).then_some(x * x), 2.0, 0.1).unwrap();
        assert!((s - 4.0).abs() < 1e-7);
    }

    #[test]
    fn a_corner_a_step_and_an_infinite_slope_have_no_result() {
        assert_eq!(slope(&|x: f64| Some(x.abs()), 0.0, 0.1), None);
        assert_eq!(
            slope(
                &|x: f64| Some(if x < 1.0 { x } else { 1.01 * x - 0.01 }),
                1.0,
                0.1
            ),
            None
        );
        assert_eq!(
            slope(&|x: f64| Some(if x < 3.0 { 0.0 } else { 1.0 }), 3.0, 0.1),
            None
        );
        assert_eq!(
            slope(&|x| (x >= 0.0).then(|| libm::sqrt(x)), 0.0, 0.1),
            None
        );
    }
}

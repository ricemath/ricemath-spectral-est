//! The validation report: replays every fixture row through the crate for `f64` and `f32` and
//! writes, for each fixture function and type, the number of rows, the number of rows that the
//! crate refused, and the worst error `abs(result - expected) / (eps * scale)`.
//!
//! Run: `cargo run --example validation_report -- target/validation-report.json`. Without an
//! argument the JSON list goes to standard output. The fixtures come from `tests/fixtures/`.
//! No result is exact here: every fixture is compared with an error limit.

#[expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "the fixture reader is shared with the tests, where these two lints are allowed"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use common::Row;
use ricemath_spectral_est::cross::{
    coherence, cross_spectrum, cross_spectrum_scratch_len, transfer_h1, transfer_h2,
};
use ricemath_spectral_est::drw::{
    DampedRandomWalk, drw_covariance, drw_fit_mean, drw_log_likelihood, drw_power, drw_simulate,
    drw_structure_function,
};
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, Float, LombScargle, Scaling, Symmetry, Tapers,
    WelchOptions, analytic_signal, cosine_window, dpss, kaiser, lomb_scargle, multitaper,
    multitaper_adaptive, multitaper_f_test, polar, stft, tone_frequency, welch,
};
use std::io::Write;

/// One compared number: the result, the expected value and the size for the error.
struct Pair {
    got: f64,
    want: f64,
    scale: f64,
}

/// The pairs of one row, or `None` when the crate refused the row.
type Rows = Result<Option<Vec<Pair>>, String>;

/// The totals of one fixture function and one type.
struct Record {
    name: String,
    kind: &'static str,
    rows: usize,
    error_rows: usize,
    worst: f64,
}

fn arg<'a>(args: &[&'a str], i: usize) -> Result<&'a str, String> {
    args.get(i)
        .copied()
        .ok_or_else(|| format!("fixture row has no argument {i}"))
}

fn num<N: core::str::FromStr>(text: &str) -> Result<N, String> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn float<T: Float>(text: &str) -> Result<T, String> {
    Ok(T::from_f64(num(text)?))
}

fn floats<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

/// The scale of a row; `None` when the column is empty.
fn scale_of(text: &str) -> Result<Option<f64>, String> {
    if text.is_empty() {
        Ok(None)
    } else {
        num(text).map(Some)
    }
}

/// Pairs the results with the expected values. An empty scale uses `1 + abs(expected)`, the rule
/// of `tests/polar.rs`. A length that differs counts as a refused row.
fn pairs<T: Float>(got: &[T], want: &[f64], scale: Option<f64>) -> Option<Vec<Pair>> {
    (got.len() == want.len()).then(|| {
        got.iter()
            .zip(want)
            .map(|(g, w)| Pair {
                got: g.to_f64(),
                want: *w,
                scale: scale.unwrap_or(1.0 + w.abs()),
            })
            .collect()
    })
}

/// Pairs complex results with the expected real parts and imaginary parts. A pair of zeros in
/// the expected values is skipped when `skip_zero` is set, as the cross tests do.
fn complex_pairs<T: Float>(
    got: &[Complex<T>],
    re: &[f64],
    im: &[f64],
    scale: f64,
    skip_zero: bool,
) -> Option<Vec<Pair>> {
    if got.len() != re.len() || got.len() != im.len() {
        return None;
    }
    let mut found = Vec::new();
    for ((g, r), i) in got.iter().zip(re).zip(im) {
        if skip_zero && *r == 0.0 && *i == 0.0 {
            continue;
        }
        found.push(Pair {
            got: g.re.to_f64(),
            want: *r,
            scale,
        });
        found.push(Pair {
            got: g.im.to_f64(),
            want: *i,
            scale,
        });
    }
    Some(found)
}

fn cosine_row<T: Float>(r: &Row) -> Rows {
    let window = match arg(&r.args, 0)? {
        "rectangular" => CosineWindow::Rectangular,
        "hann" => CosineWindow::Hann,
        "hamming" => CosineWindow::Hamming,
        "blackman" => CosineWindow::Blackman,
        "blackman_harris" => CosineWindow::BlackmanHarris,
        "flat_top" => CosineWindow::FlatTop,
        other => return Err(format!("window {other}")),
    };
    let symmetry = if arg(&r.args, 1)? == "periodic" {
        Symmetry::Periodic
    } else {
        Symmetry::Symmetric
    };
    let mut out = vec![T::ZERO; num(arg(&r.args, 2)?)?];
    if cosine_window(window, symmetry, &mut out).is_err() {
        return Ok(None);
    }
    Ok(pairs(&out, &common::list(r.value), scale_of(r.scale)?))
}

fn kaiser_row<T: Float>(r: &Row) -> Rows {
    let mut out = vec![T::ZERO; num(arg(&r.args, 1)?)?];
    if kaiser(float(arg(&r.args, 0)?)?, &mut out).is_err() {
        return Ok(None);
    }
    Ok(pairs(&out, &common::list(r.value), scale_of(r.scale)?))
}

fn dpss_row<T: Float>(r: &Row, ratios_wanted: bool) -> Rows {
    let n: usize = num(arg(&r.args, 0)?)?;
    let count: usize = num(arg(&r.args, 2)?)?;
    let mut out = vec![T::ZERO; n * count];
    let mut ratios = vec![T::ZERO; count];
    let mut work = vec![0.0; 3 * n];
    if dpss(
        float(arg(&r.args, 1)?)?,
        count,
        &mut out,
        &mut ratios,
        &mut work,
    )
    .is_err()
    {
        return Ok(None);
    }
    let result = if ratios_wanted { ratios } else { out };
    Ok(pairs(&result, &common::list(r.value), scale_of(r.scale)?))
}

fn tone_row<T: Float>(r: &Row) -> Rows {
    let n: usize = num(arg(&r.args, 0)?)?;
    let amplitude: f64 = num(arg(&r.args, 1)?)?;
    let phase: f64 = num(arg(&r.args, 2)?)?;
    let want: f64 = num(r.value)?;
    let mut x = Vec::new();
    let mut j = 0.0_f64;
    for _ in 0..n {
        let a = core::f64::consts::TAU * (want * j + phase);
        x.push(Complex::new(
            T::from_f64(amplitude * a.cos()),
            T::from_f64(amplitude * a.sin()),
        ));
        j += 1.0;
    }
    let mut work = vec![Complex::ZERO; n];
    let Ok(got) = tone_frequency(&x, &mut work) else {
        return Ok(None);
    };
    Ok(pairs(&[got], &[want], scale_of(r.scale)?))
}

fn polar_row<T: Float>(r: &Row) -> Rows {
    let mut v = Vec::new();
    for a in &r.args {
        v.push(float::<T>(a)?);
    }
    let get = |i: usize| {
        v.get(i)
            .copied()
            .ok_or_else(|| "polar: five arguments".to_string())
    };
    let variance = ComplexVariance {
        re: get(2)?,
        im: get(3)?,
        covariance: get(4)?,
    };
    let Ok(p) = polar(Complex::new(get(0)?, get(1)?), variance) else {
        return Ok(None);
    };
    let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev];
    Ok(pairs(&got, &common::list(r.value), scale_of(r.scale)?))
}

fn frames_row<T: Float>(r: &Row, is_stft: bool) -> Rows {
    let input = arg(&r.args, if is_stft { 2 } else { 0 })?;
    let x = floats::<T>(input);
    let want = common::list::<f64>(r.value);
    let mut out = vec![Complex::ZERO; want.len() / 2];
    let done = if is_stft {
        let n: usize = num(arg(&r.args, 0)?)?;
        let mut window = vec![T::ZERO; n];
        if cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window).is_err() {
            return Ok(None);
        }
        let mut scratch = vec![Complex::ZERO; 2 * n];
        stft(&x, &window, num(arg(&r.args, 1)?)?, &mut out, &mut scratch).is_ok()
    } else {
        let mut scratch = vec![Complex::ZERO; 2 * x.len()];
        analytic_signal(&x, &mut out, &mut scratch).is_ok()
    };
    if !done {
        return Ok(None);
    }
    let re: Vec<f64> = want.iter().step_by(2).copied().collect();
    let im: Vec<f64> = want.iter().skip(1).step_by(2).copied().collect();
    let scale = num(r.scale)?;
    Ok(complex_pairs(&out, &re, &im, scale, false))
}

fn multitaper_row<T: Float>(r: &Row, kind: &str) -> Rows {
    let rate = float::<T>(arg(&r.args, 0)?)?;
    let tapers = Tapers {
        half_bandwidth: float::<T>(arg(&r.args, 1)?)?,
        count: num(arg(&r.args, 2)?)?,
    };
    let x = floats::<T>(arg(&r.args, 3)?);
    let n = x.len();
    let mut out = vec![T::ZERO; n / 2 + 1];
    let mut scratch = vec![0.0; tapers.count * (n + 4) + 5 * n];
    let done = match kind {
        "multitaper" => multitaper(&x, rate, tapers, &mut out, &mut scratch),
        "multitaper_adaptive" => multitaper_adaptive(&x, rate, tapers, &mut out, &mut scratch),
        _ => multitaper_f_test(&x, rate, tapers, &mut out, &mut scratch),
    };
    if done.is_err() {
        return Ok(None);
    }
    Ok(pairs(&out, &common::list(r.value), scale_of(r.scale)?))
}

fn lomb_row<T: Float>(r: &Row) -> Rows {
    let options = LombScargle {
        terms: num(arg(&r.args, 0)?)?,
        fit_mean: arg(&r.args, 1)? == "1",
    };
    let t = floats::<T>(arg(&r.args, 2)?);
    let y = floats::<T>(arg(&r.args, 3)?);
    let s = floats::<T>(arg(&r.args, 4)?);
    let f = floats::<T>(arg(&r.args, 5)?);
    let mut p = vec![T::ZERO; f.len()];
    if lomb_scargle(&t, &y, &s, &f, options, &mut p).is_err() {
        return Ok(None);
    }
    Ok(pairs(&p, &common::list(r.value), scale_of(r.scale)?))
}

/// The window and the options of a Welch row or a cross row.
fn welch_setup<T: Float>(args: &[&str]) -> Result<(Vec<T>, WelchOptions), String> {
    let n: usize = num(arg(args, 1)?)?;
    let options = WelchOptions {
        overlap: num(arg(args, 2)?)?,
        detrend: if arg(args, 4)? == "none" {
            Detrend::None
        } else {
            Detrend::Constant
        },
        scaling: if arg(args, 5)? == "density" {
            Scaling::Density
        } else {
            Scaling::Spectrum
        },
    };
    let kind = if arg(args, 3)? == "hann" {
        CosineWindow::Hann
    } else {
        CosineWindow::Rectangular
    };
    let mut window = vec![T::ZERO; n];
    cosine_window(kind, Symmetry::Periodic, &mut window).map_err(|e| e.to_string())?;
    Ok((window, options))
}

fn welch_row<T: Float>(r: &Row) -> Rows {
    let (window, options) = welch_setup::<T>(&r.args)?;
    let n = window.len();
    let x = floats::<T>(arg(&r.args, 6)?);
    let mut power = vec![T::ZERO; n / 2 + 1];
    let rate = float(arg(&r.args, 0)?)?;
    if welch(
        &x,
        rate,
        &window,
        options,
        &mut power,
        &mut vec![T::ZERO; 7 * n],
    )
    .is_err()
    {
        return Ok(None);
    }
    let want = common::list::<f64>(r.value);
    let spectrum = want.get(power.len()..).unwrap_or_default();
    Ok(pairs(&power, spectrum, scale_of(r.scale)?))
}

/// One row of `tests/fixtures/cross.tsv`: the arguments, the value and the scale.
type CrossRow = (Vec<&'static str>, &'static str, &'static str);

fn cross_rows(function: &str) -> Vec<CrossRow> {
    let text = include_str!("../tests/fixtures/cross.tsv");
    let mut found = Vec::new();
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if let (Some(name), Some(args), Some(value), Some(scale)) =
            (c.first(), c.get(1), c.get(3), c.get(4))
        {
            if *name == function {
                found.push((args.split(';').collect(), *value, *scale));
            }
        }
    }
    found
}

fn cross_row<T: Float>(function: &str, row: &CrossRow) -> Rows {
    let (args, value, scale_text) = row;
    let (window, options) = welch_setup::<T>(args)?;
    let n = window.len();
    let x = floats::<T>(arg(args, 6)?);
    let y = floats::<T>(arg(args, 7)?);
    let rate = float(arg(args, 0)?)?;
    let Some(length) = cross_spectrum_scratch_len::<T>(n) else {
        return Ok(None);
    };
    let mut scratch = vec![T::ZERO; length];
    let bins = n / 2 + 1;
    if function == "coherence" {
        let mut out = vec![T::ZERO; bins];
        if coherence(&x, &y, rate, &window, options, &mut out, &mut scratch).is_err() {
            return Ok(None);
        }
        let want: Vec<f64> = common::list(value);
        let kept = out.iter().zip(&want).filter(|(_, w)| **w != 0.0);
        let found = kept.map(|(g, w)| Pair {
            got: g.to_f64(),
            want: *w,
            scale: 1.0,
        });
        return Ok((out.len() == want.len()).then(|| found.collect()));
    }
    let mut out = vec![Complex::ZERO; bins];
    let done = match function {
        "cross" => cross_spectrum(&x, &y, rate, &window, options, &mut out, &mut scratch),
        "h1" => transfer_h1(&x, &y, rate, &window, options, &mut out, &mut scratch),
        _ => transfer_h2(&x, &y, rate, &window, options, &mut out, &mut scratch),
    };
    if done.is_err() {
        return Ok(None);
    }
    let (re, im) = value.split_once('|').ok_or("cross value has no bar")?;
    let scale = num(scale_text)?;
    let skip = function != "cross";
    Ok(complex_pairs(
        &out,
        &common::list(re),
        &common::list(im),
        scale,
        skip,
    ))
}

/// One row of `tests/fixtures/drw.tsv`: the arguments, the value and the scale.
type DrwRow = (Vec<&'static str>, &'static str, f64);

/// The rows of `tests/fixtures/drw.tsv` for one fixture function.
fn drw_rows(fixture: &str) -> Result<Vec<DrwRow>, String> {
    let text = include_str!("../tests/fixtures/drw.tsv");
    let mut found = Vec::new();
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.first() == Some(&fixture) {
            let args = c.get(1).ok_or("drw row has no arguments")?;
            let value = c.get(3).ok_or("drw row has no value")?;
            let scale = c.get(4).ok_or("drw row has no scale")?;
            found.push((args.split(';').collect(), *value, num(scale)?));
        }
    }
    Ok(found)
}

/// One row of a drw function, with the scale of `tests/drw.rs`: the likelihood and the mean
/// use a scale of at least 1.
fn drw_row<T: Float>(function: &str, row: &DrwRow) -> Rows {
    let (a, value, scale) = row;
    let walk_at = |i: usize| -> Result<DampedRandomWalk<T>, String> {
        Ok(DampedRandomWalk {
            std_dev: float(arg(a, i)?)?,
            tau: float(arg(a, i + 1)?)?,
        })
    };
    let series = |i: usize| -> Result<Vec<T>, String> { Ok(floats::<T>(arg(a, i)?)) };
    let big = scale.max(1.0);
    let single = |got: Result<T, ricemath_spectral_est::Error>, scale: f64| -> Rows {
        let Ok(g) = got else { return Ok(None) };
        Ok(pairs(&[g], &[num(value)?], Some(scale)))
    };
    match function {
        "drw_covariance" => single(drw_covariance(float(arg(a, 0)?)?, walk_at(1)?), *scale),
        "drw_structure_function" => single(
            drw_structure_function(float(arg(a, 0)?)?, walk_at(1)?),
            *scale,
        ),
        "drw_power" => single(drw_power(float(arg(a, 0)?)?, walk_at(1)?), *scale),
        "drw_log_likelihood" => {
            let got = drw_log_likelihood(
                &series(0)?,
                &series(1)?,
                &series(2)?,
                float(arg(a, 3)?)?,
                walk_at(4)?,
            );
            single(got, big)
        }
        "drw_fit_mean" => {
            let Ok(fit) = drw_fit_mean(&series(0)?, &series(1)?, &series(2)?, walk_at(3)?) else {
                return Ok(None);
            };
            let got = [fit.mean, fit.std_err, fit.log_likelihood];
            Ok(pairs(&got, &common::list(value), Some(big)))
        }
        _ => {
            let t = series(0)?;
            let mut out = vec![T::ZERO; t.len()];
            let seed: u64 = num(arg(a, 5)?)?;
            let mean = float(arg(a, 2)?)?;
            if drw_simulate(&t, &series(1)?, mean, walk_at(3)?, seed, &mut out).is_err() {
                return Ok(None);
            }
            Ok(pairs(&out, &common::list(value), Some(*scale)))
        }
    }
}

fn fixture_row<T: Float>(name: &str, r: &Row) -> Rows {
    match name {
        "cosine_window" => cosine_row::<T>(r),
        "kaiser" => kaiser_row::<T>(r),
        "dpss" => dpss_row::<T>(r, false),
        "dpss_ratios" => dpss_row::<T>(r, true),
        "tone" => tone_row::<T>(r),
        "polar" => polar_row::<T>(r),
        "stft" => frames_row::<T>(r, true),
        "analytic_signal" => frames_row::<T>(r, false),
        "lomb_scargle" => lomb_row::<T>(r),
        "welch" => welch_row::<T>(r),
        other => multitaper_row::<T>(r, other),
    }
}

/// Adds the pairs of one row to the totals.
fn tally<T: Float>(record: &mut Record, found: Option<Vec<Pair>>) -> Result<(), String> {
    record.rows += 1;
    let Some(found) = found else {
        record.error_rows += 1;
        return Ok(());
    };
    let eps = T::EPSILON.to_f64();
    for p in found {
        let w = (p.got - p.want).abs() / (eps * p.scale);
        if !w.is_finite() {
            return Err(format!("{}: the error is not a number", record.name));
        }
        record.worst = record.worst.max(w);
    }
    Ok(())
}

fn record<T: Float>(name: &str, kind: &'static str, rows: Vec<Rows>) -> Result<Record, String> {
    let mut record = Record {
        name: name.to_string(),
        kind,
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for found in rows {
        tally::<T>(&mut record, found?)?;
    }
    Ok(record)
}

fn drw_types(name: &str, out: &mut Vec<Record>) -> Result<(), String> {
    let fixture = name.strip_prefix("drw_").ok_or("not a drw name")?;
    let rows = drw_rows(fixture)?;
    let first = rows.iter().map(|r| drw_row::<f64>(name, r)).collect();
    let second = rows.iter().map(|r| drw_row::<f32>(name, r)).collect();
    out.push(record::<f64>(name, "f64", first)?);
    out.push(record::<f32>(name, "f32", second)?);
    Ok(())
}

fn both_types(name: &str, out: &mut Vec<Record>) -> Result<(), String> {
    if name.starts_with("drw_") {
        return drw_types(name, out);
    }
    let is_cross = ["cross", "coherence", "h1", "h2"].contains(&name);
    let (f64_rows, f32_rows) = if is_cross {
        let rows = cross_rows(name);
        let first = rows.iter().map(|r| cross_row::<f64>(name, r)).collect();
        (
            first,
            rows.iter().map(|r| cross_row::<f32>(name, r)).collect(),
        )
    } else {
        let rows = common::rows(name);
        let first = rows.iter().map(|r| fixture_row::<f64>(name, r)).collect();
        (
            first,
            rows.iter().map(|r| fixture_row::<f32>(name, r)).collect(),
        )
    };
    out.push(record::<f64>(name, "f64", f64_rows)?);
    out.push(record::<f32>(name, "f32", f32_rows)?);
    Ok(())
}

fn json(records: &[Record]) -> String {
    let lines: Vec<String> = records
        .iter()
        .map(|r| {
            format!(
                "{{\"name\":\"{}\",\"type\":\"{}\",\"rows\":{},\"error_rows\":{},\"worst\":{}}}",
                r.name, r.kind, r.rows, r.error_rows, r.worst
            )
        })
        .collect();
    format!("[\n{}\n]\n", lines.join(",\n"))
}

fn main() -> Result<(), String> {
    let names = [
        "analytic_signal",
        "cosine_window",
        "dpss",
        "dpss_ratios",
        "kaiser",
        "lomb_scargle",
        "multitaper",
        "multitaper_adaptive",
        "multitaper_f_test",
        "polar",
        "stft",
        "tone",
        "welch",
        "cross",
        "coherence",
        "h1",
        "h2",
        "drw_covariance",
        "drw_fit_mean",
        "drw_log_likelihood",
        "drw_power",
        "drw_simulate",
        "drw_structure_function",
    ];
    let mut records = Vec::new();
    for name in names {
        both_types(name, &mut records)?;
    }
    let text = json(&records);
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(&path, text).map_err(|e| format!("{path}: {e}")),
        None => std::io::stdout()
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string()),
    }
}

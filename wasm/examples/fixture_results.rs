//! Prints the result of the Rust core for every row of `tests/fixtures/values.tsv`.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-spectral-est-wasm --example fixture_results`
//!
//! The replay rows of the other languages read this output and compare the result bits.
//!
//! Format of the output. Fields are separated by tabs. Each fixture row gives one line:
//! `R`, type, function number, `name:case`, arguments, results, status, detail.
//! - type: `f64`, `f32`, or `text` for a function with text or integers only.
//! - function number: the position of the function name in the sorted list of the names of
//!   the fixture file, from 0.
//! - `name:case`: the function name, then the line number of the fixture row (the file has
//!   no case names).
//! - arguments and results: lists separated by commas. A floating-point number is its bits
//!   as 16 (f64) or 8 (f32) hexadecimal digits. An integer is `i` and its decimal digits. A
//!   text is `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers
//!   (real part, then imaginary part). A slice argument is `n`, its length, then its
//!   elements. An empty list is `-`.
//! - status: the C status number. 0 is success.
//! - detail: the name of the detail field that the C function sets, or `-`.
//!
//! The last line is `END <number of R lines>`.
//!
//! The program checks each result against the fixture value at the tolerance of the Rust
//! tests for that row. It ends with a failure status when one result does not agree.
//! Every row of the fixture file is a success row, so each status is 0 and each detail is `-`.

use core::fmt::Write as _;
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, LombScargle, Scaling, Symmetry, Tapers,
    WelchOptions, analytic_signal, cosine_window, dpss, kaiser, lomb_scargle, multitaper,
    multitaper_adaptive, multitaper_f_test, polar, stft, tone_frequency, welch,
};
use std::io::Write as _;
use std::process::ExitCode;

/// The fixture file, the same file as in the tests of the core crate.
const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// Fixture rows that no public Rust function can run: exact function name and reason.
/// Each such row gives no `R` line. Every function of the fixture file can run now.
const EXCEPTIONS: [(&str, &str); 0] = [];

type Fail<T> = Result<T, String>;

/// The tolerance of one row.
enum Tolerance {
    /// An absolute limit.
    Absolute(f64),
    /// A limit of the size `1e-14 * (1 + |want|)`.
    Relative,
}

/// What one fixture row gives: the result, the fixture value and the tolerance.
struct Outcome {
    got: Vec<f64>,
    want: Vec<f64>,
    tolerance: Tolerance,
}

fn at<'a>(items: &[&'a str], i: usize) -> Fail<&'a str> {
    items
        .get(i)
        .copied()
        .ok_or_else(|| format!("missing item {i}"))
}

fn number(text: &str) -> Fail<f64> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn count(text: &str) -> Fail<usize> {
    text.parse().map_err(|_| format!("not an integer: {text}"))
}

fn list(text: &str) -> Fail<Vec<f64>> {
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(number)
        .collect()
}

fn failed<E: core::fmt::Debug>(name: &str, error: E) -> String {
    format!("{name}: {error:?}")
}

/// The kinds of the arguments of a function: `t` text, `i` integer, `f` number, `l` list.
fn kinds(name: &str) -> Option<&'static str> {
    Some(match name {
        "cosine_window" => "tti",
        "kaiser" => "fi",
        "dpss" | "dpss_ratios" => "ifi",
        "welch" => "fittttl",
        "stft" => "iil",
        "analytic_signal" => "l",
        "multitaper" | "multitaper_adaptive" | "multitaper_f_test" => "ffil",
        "lomb_scargle" => "iillll",
        "tone" => "iff",
        "polar" => "fffff",
        _ => return None,
    })
}

fn hex(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

fn numbers(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    let items: Vec<String> = values.iter().map(|v| hex(*v)).collect();
    items.join(",")
}

/// The argument field of a row.
fn arguments(kinds: &str, args: &[&str]) -> Fail<String> {
    let mut items: Vec<String> = Vec::new();
    for (i, kind) in kinds.chars().enumerate() {
        let text = at(args, i)?;
        match kind {
            't' => {
                let mut item = String::from("t");
                for byte in text.bytes() {
                    let _ = write!(item, "{byte:02x}");
                }
                items.push(item);
            }
            'i' => items.push(format!("i{}", count(text)?)),
            'f' => items.push(hex(number(text)?)),
            _ => {
                let values = list(text)?;
                items.push(format!("n{}", values.len()));
                items.extend(values.iter().map(|v| hex(*v)));
            }
        }
    }
    Ok(items.join(","))
}

fn flatten(values: &[Complex<f64>]) -> Vec<f64> {
    values.iter().flat_map(|c| [c.re, c.im]).collect()
}

fn eps(factor: f64, scale: &str) -> Fail<Tolerance> {
    Ok(Tolerance::Absolute(factor * f64::EPSILON * number(scale)?))
}

fn window_row(args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    let window = match at(args, 0)? {
        "rectangular" => CosineWindow::Rectangular,
        "hann" => CosineWindow::Hann,
        "hamming" => CosineWindow::Hamming,
        "blackman" => CosineWindow::Blackman,
        "blackman_harris" => CosineWindow::BlackmanHarris,
        "flat_top" => CosineWindow::FlatTop,
        other => return Err(format!("window {other}")),
    };
    let symmetry = if at(args, 1)? == "periodic" {
        Symmetry::Periodic
    } else {
        Symmetry::Symmetric
    };
    let mut out = vec![0.0; count(at(args, 2)?)?];
    cosine_window(window, symmetry, &mut out).map_err(|e| failed("cosine_window", e))?;
    Ok(Outcome {
        got: out,
        want: list(value)?,
        tolerance: eps(8.0, scale)?,
    })
}

fn taper_row(name: &str, args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    if name == "kaiser" {
        let mut out = vec![0.0; count(at(args, 1)?)?];
        kaiser(number(at(args, 0)?)?, &mut out).map_err(|e| failed(name, e))?;
        return Ok(Outcome {
            got: out,
            want: list(value)?,
            tolerance: eps(128.0, scale)?,
        });
    }
    let n = count(at(args, 0)?)?;
    let tapers = count(at(args, 2)?)?;
    let mut out = vec![0.0; n * tapers];
    let mut ratios = vec![0.0; tapers];
    let mut work = vec![0.0; 3 * n];
    dpss(
        number(at(args, 1)?)?,
        tapers,
        &mut out,
        &mut ratios,
        &mut work,
    )
    .map_err(|e| failed(name, e))?;
    Ok(Outcome {
        got: if name == "dpss" { out } else { ratios },
        want: list(value)?,
        tolerance: eps(256.0, scale)?,
    })
}

fn welch_row(args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    let rate = number(at(args, 0)?)?;
    let n = count(at(args, 1)?)?;
    let options = WelchOptions {
        overlap: count(at(args, 2)?)?,
        detrend: if at(args, 4)? == "none" {
            Detrend::None
        } else {
            Detrend::Constant
        },
        scaling: if at(args, 5)? == "density" {
            Scaling::Density
        } else {
            Scaling::Spectrum
        },
    };
    let kind = if at(args, 3)? == "hann" {
        CosineWindow::Hann
    } else {
        CosineWindow::Rectangular
    };
    let mut window = vec![0.0; n];
    cosine_window(kind, Symmetry::Periodic, &mut window).map_err(|e| failed("window", e))?;
    let x = list(at(args, 6)?)?;
    let mut power = vec![0.0; n / 2 + 1];
    welch(
        &x,
        rate,
        &window,
        options,
        &mut power,
        &mut vec![0.0; 3 * n],
    )
    .map_err(|e| failed("welch", e))?;
    // The fixture value is the frequencies, then the power.
    let expected = list(value)?;
    let want = expected.get(power.len()..).unwrap_or(&[]).to_vec();
    Ok(Outcome {
        got: power,
        want,
        tolerance: eps(64.0, scale)?,
    })
}

fn frame_row(name: &str, args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    let want = list(value)?;
    let mut out = vec![Complex::ZERO; want.len() / 2];
    if name == "stft" {
        let n = count(at(args, 0)?)?;
        let hop = count(at(args, 1)?)?;
        let x = list(at(args, 2)?)?;
        let mut window = vec![0.0; n];
        cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window)
            .map_err(|e| failed("window", e))?;
        let mut work = vec![Complex::ZERO; 2 * n];
        stft(&x, &window, hop, &mut out, &mut work).map_err(|e| failed(name, e))?;
    } else {
        let x = list(at(args, 0)?)?;
        let mut work = vec![Complex::ZERO; 2 * x.len()];
        analytic_signal(&x, &mut out, &mut work).map_err(|e| failed(name, e))?;
    }
    Ok(Outcome {
        got: flatten(&out),
        want,
        tolerance: eps(128.0, scale)?,
    })
}

fn multitaper_row(name: &str, args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    let rate = number(at(args, 0)?)?;
    let tapers = Tapers {
        half_bandwidth: number(at(args, 1)?)?,
        count: count(at(args, 2)?)?,
    };
    let x = list(at(args, 3)?)?;
    let n = x.len();
    let mut out = vec![0.0; n / 2 + 1];
    let mut scratch = vec![0.0; tapers.count * (n + 4) + 5 * n];
    let done = match name {
        "multitaper" => multitaper(&x, rate, tapers, &mut out, &mut scratch),
        "multitaper_adaptive" => multitaper_adaptive(&x, rate, tapers, &mut out, &mut scratch),
        _ => multitaper_f_test(&x, rate, tapers, &mut out, &mut scratch),
    };
    done.map_err(|e| failed(name, e))?;
    Ok(Outcome {
        got: out,
        want: list(value)?,
        tolerance: eps(64.0, scale)?,
    })
}

fn lomb_row(args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    let options = LombScargle {
        terms: count(at(args, 0)?)?,
        fit_mean: at(args, 1)? == "1",
    };
    let t = list(at(args, 2)?)?;
    let y = list(at(args, 3)?)?;
    let s = list(at(args, 4)?)?;
    let f = list(at(args, 5)?)?;
    let mut power = vec![0.0; f.len()];
    lomb_scargle(&t, &y, &s, &f, options, &mut power).map_err(|e| failed("lomb_scargle", e))?;
    Ok(Outcome {
        got: power,
        want: list(value)?,
        tolerance: eps(64.0, scale)?,
    })
}

fn tone_row(args: &[&str], value: &str) -> Fail<Outcome> {
    let n = u32::try_from(count(at(args, 0)?)?).map_err(|e| failed("tone", e))?;
    let (amplitude, phase) = (number(at(args, 1)?)?, number(at(args, 2)?)?);
    let want = number(value)?;
    let x: Vec<Complex<f64>> = (0..n)
        .map(|j| {
            let a = core::f64::consts::TAU * (want * f64::from(j) + phase);
            Complex::new(amplitude * a.cos(), amplitude * a.sin())
        })
        .collect();
    let mut work = vec![Complex::ZERO; x.len()];
    let got = tone_frequency(&x, &mut work).map_err(|e| failed("tone", e))?;
    Ok(Outcome {
        got: vec![got],
        want: vec![want],
        tolerance: Tolerance::Absolute(1e-10),
    })
}

fn polar_row(args: &[&str], value: &str) -> Fail<Outcome> {
    let mut v = [0.0; 5];
    for (i, slot) in v.iter_mut().enumerate() {
        *slot = number(at(args, i)?)?;
    }
    let [re, im, var_re, var_im, covariance] = v;
    let variance = ComplexVariance {
        re: var_re,
        im: var_im,
        covariance,
    };
    let p = polar(Complex::new(re, im), variance).map_err(|e| failed("polar", e))?;
    Ok(Outcome {
        got: vec![p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev],
        want: list(value)?,
        tolerance: Tolerance::Relative,
    })
}

fn run_row(name: &str, args: &[&str], scale: &str, value: &str) -> Fail<Outcome> {
    match name {
        "cosine_window" => window_row(args, scale, value),
        "kaiser" | "dpss" | "dpss_ratios" => taper_row(name, args, scale, value),
        "welch" => welch_row(args, scale, value),
        "stft" | "analytic_signal" => frame_row(name, args, scale, value),
        "multitaper" | "multitaper_adaptive" | "multitaper_f_test" => {
            multitaper_row(name, args, scale, value)
        }
        "lomb_scargle" => lomb_row(args, scale, value),
        "tone" => tone_row(args, value),
        "polar" => polar_row(args, value),
        other => Err(format!("no public function for {other}")),
    }
}

/// Checks a result against the fixture value.
fn agrees(outcome: &Outcome) -> bool {
    outcome.got.len() == outcome.want.len()
        && outcome.got.iter().zip(&outcome.want).all(|(g, w)| {
            let limit = match outcome.tolerance {
                Tolerance::Absolute(limit) => limit,
                Tolerance::Relative => 1e-14 * (1.0 + w.abs()),
            };
            (g - w).abs() <= limit
        })
}

/// The whole output text.
fn render() -> Fail<String> {
    let rows: Vec<(usize, Vec<&str>)> = FIXTURES
        .lines()
        .enumerate()
        .skip(2)
        .map(|(i, line)| (i + 1, line.split('\t').collect()))
        .collect();
    let mut names: Vec<&str> = rows
        .iter()
        .filter_map(|(_, c)| c.first().copied())
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut text = String::new();
    let mut lines = 0_usize;
    for (line, c) in &rows {
        let name = at(c, 0)?;
        if EXCEPTIONS.iter().any(|(listed, _)| *listed == name) {
            continue;
        }
        let args: Vec<&str> = at(c, 1)?.split(';').collect();
        let outcome = run_row(name, &args, at(c, 4)?, at(c, 3)?)?;
        if !agrees(&outcome) {
            return Err(format!(
                "{name}:{line}: the result differs from the fixture"
            ));
        }
        let kind = kinds(name).ok_or_else(|| format!("no argument kinds for {name}"))?;
        let number = names.iter().position(|n| *n == name).unwrap_or(0);
        let _ = writeln!(
            text,
            "R\tf64\t{number}\t{name}:{line}\t{}\t{}\t0\t-",
            arguments(kind, &args)?,
            numbers(&outcome.got)
        );
        lines += 1;
    }
    let _ = writeln!(text, "END {lines}");
    Ok(text)
}

fn main() -> ExitCode {
    match render() {
        Ok(text) => {
            let mut out = std::io::stdout().lock();
            if out.write_all(text.as_bytes()).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {message}");
            ExitCode::FAILURE
        }
    }
}

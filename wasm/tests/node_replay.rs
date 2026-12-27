//! Replays the fixtures under Node and compares the uncertainty functions bit by bit.
//! The gate builds `wasm/js/ricemath_spectral_est.wasm` before it runs this test.
use core::fmt::Write as _;
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, Error, LombScargle, LombScargleUncertainty,
    MultitaperUncertainty, Scaling, Symmetry, Tapers, Weighting, WelchOptions, WelchUncertainty,
    analytic_signal_u, cosine_window, lomb_scargle_u, multitaper_u, stft_u, tone_frequency_u,
    welch_u,
};
use std::process::Command;
#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn bits(values: &[f64]) -> String {
    let items: Vec<String> = values
        .iter()
        .map(|v| format!("\"{:016x}\"", v.to_bits()))
        .collect();
    format!("[{}]", items.join(","))
}

fn flat(values: &[Complex<f64>]) -> Vec<f64> {
    values.iter().flat_map(|c| [c.re, c.im]).collect()
}

fn flat_variance(values: &[ComplexVariance<f64>]) -> Vec<f64> {
    values
        .iter()
        .flat_map(|c| [c.re, c.im, c.covariance])
        .collect()
}

fn sample(j: usize) -> f64 {
    let a = core::f64::consts::TAU * 0.13 * f64::from(u32::try_from(j).unwrap_or(0));
    a.sin() + 0.25 * (3.0 * a).cos() + 0.5
}

fn welch_part(json: &mut String, x: &[f64], std: &[f64], window: &[f64]) -> Result<(), Error> {
    let options = WelchOptions {
        overlap: 4,
        detrend: Detrend::Constant,
        scaling: Scaling::Density,
    };
    let (mut p, mut u, mut b, mut d) = ([0.0; 5], [0.0; 5], [0.0; 5], [0.0; 5]);
    let uncertainty = WelchUncertainty {
        std_dev: &mut u,
        bias: &mut b,
        degrees_of_freedom: &mut d,
    };
    welch_u(
        x,
        std,
        2.0,
        window,
        options,
        &mut p,
        uncertainty,
        &mut [0.0; 64],
    )?;
    let _ = write!(
        json,
        "\"welch\":[{},{},{},{}],",
        bits(&p),
        bits(&u),
        bits(&b),
        bits(&d)
    );

    let mut out = vec![Complex::ZERO; 5 * 7];
    let mut var = vec![
        ComplexVariance {
            re: 0.0,
            im: 0.0,
            covariance: 0.0
        };
        5 * 7
    ];
    let frames = stft_u(
        x,
        std,
        window,
        4,
        &mut out,
        &mut var,
        &mut [Complex::ZERO; 16],
    )?;
    assert_eq!(frames, 7);
    let _ = write!(
        json,
        "\"stft\":[{},{}],",
        bits(&flat(&out)),
        bits(&flat_variance(&var))
    );
    Ok(())
}

fn analytic_part(json: &mut String, x: &[f64], std: &[f64]) -> Result<(), Error> {
    let n = x.len();
    let mut out = vec![Complex::ZERO; n];
    let mut var = vec![
        ComplexVariance {
            re: 0.0,
            im: 0.0,
            covariance: 0.0
        };
        n
    ];
    analytic_signal_u(x, std, &mut out, &mut var, &mut vec![Complex::ZERO; 3 * n])?;
    let _ = write!(
        json,
        "\"analytic\":[{},{}],",
        bits(&flat(&out)),
        bits(&flat_variance(&var))
    );
    Ok(())
}

fn multitaper_part(json: &mut String, x: &[f64], std: &[f64]) -> Result<(), Error> {
    let n = x.len();
    let bins = n / 2 + 1;
    let (mut p, mut u, mut b, mut d) = (
        vec![0.0; bins],
        vec![0.0; bins],
        vec![0.0; bins],
        vec![0.0; bins],
    );
    let tapers = Tapers {
        half_bandwidth: 2.5,
        count: 3,
    };
    let uncertainty = MultitaperUncertainty {
        std_dev: &mut u,
        bias: &mut b,
        degrees_of_freedom: &mut d,
    };
    multitaper_u(
        x,
        std,
        1.0,
        tapers,
        Weighting::Adaptive,
        &mut p,
        uncertainty,
        &mut vec![0.0; 3 * (n + 4) + 5 * n],
    )?;
    let _ = write!(
        json,
        "\"multitaper\":[{},{},{},{}],",
        bits(&p),
        bits(&u),
        bits(&b),
        bits(&d)
    );
    // Equal weights, with the optional stdDev path.
    let (mut p, mut u, mut b, mut d) = (
        vec![0.0; bins],
        vec![0.0; bins],
        vec![0.0; bins],
        vec![0.0; bins],
    );
    let uncertainty = MultitaperUncertainty {
        std_dev: &mut u,
        bias: &mut b,
        degrees_of_freedom: &mut d,
    };
    multitaper_u(
        x,
        std,
        1.0,
        tapers,
        Weighting::Equal,
        &mut p,
        uncertainty,
        &mut vec![0.0; 3 * (n + 4) + 5 * n],
    )?;
    let _ = write!(
        json,
        "\"multitaperEqual\":[{},{},{},{}],",
        bits(&p),
        bits(&u),
        bits(&b),
        bits(&d)
    );
    Ok(())
}

#[test]
fn node_replays_fixtures_and_uncertainties() {
    let n = 32;
    let x: Vec<f64> = (0..n).map(sample).collect();
    let std: Vec<f64> = (0..n).map(|j| 0.05 + 0.01 * sample(j).abs()).collect();
    let t: Vec<f64> = (0..n)
        .map(|j| sample(j + 7).abs() + 1.7 * f64::from(u32::try_from(j).unwrap_or(0)))
        .collect();
    let freqs = [0.05, 0.1, 0.2, 0.3];
    let mut window = [0.0; 8];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window).unwrap();
    let mut json = String::from("{");
    let _ = write!(
        json,
        "\"x\":{},\"std\":{},\"t\":{},\"freqs\":{},\"window\":{},",
        bits(&x),
        bits(&std),
        bits(&t),
        bits(&freqs),
        bits(&window)
    );

    welch_part(&mut json, &x, &std, &window).unwrap();
    analytic_part(&mut json, &x, &std).unwrap();
    multitaper_part(&mut json, &x, &std).unwrap();

    let (mut p, mut u, mut b) = ([0.0; 4], [0.0; 4], [0.0; 4]);
    let o = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    let uncertainty = LombScargleUncertainty {
        std_dev: &mut u,
        bias: &mut b,
    };
    lomb_scargle_u(&t, &x, &std, &freqs, o, &mut p, uncertainty).unwrap();
    let _ = write!(json, "\"lomb\":[{},{},{}],", bits(&p), bits(&u), bits(&b));

    let z: Vec<Complex<f64>> = (0..64)
        .map(|j| {
            let a = core::f64::consts::TAU * 0.2 * f64::from(j);
            Complex::new(a.cos(), a.sin())
        })
        .collect();
    let zs = [Complex::new(0.01, 0.02)];
    let (f, s) = tone_frequency_u(&z, &zs, &mut vec![Complex::ZERO; 64]).unwrap();
    let _ = write!(json, "\"tone\":[{},{}]}}", bits(&flat(&z)), bits(&[f, s]));

    let dir = std::env::temp_dir().join("ricemath-spectral-est-wasm-test");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("expected.json");
    std::fs::write(&file, json).unwrap();
    if !tool_present("node", "--version") {
        return;
    }
    let status = Command::new("node")
        .arg("wasm/tests/replay.mjs")
        .arg(&file)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .status()
        .expect("node is needed to run this test");
    assert!(status.success(), "the Node replay failed");
}

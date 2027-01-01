//! Replays the fixtures through the Python package and compares the uncertainty functions bit
//! by bit. This test builds the C library before it runs the Python tests.
use core::fmt::Write as _;
use ricemath_spectral_est::{
    Complex, ComplexVariance, CosineWindow, Detrend, Error, LombScargle, LombScargleUncertainty,
    MultitaperUncertainty, Scaling, Symmetry, Tapers, Weighting, WelchOptions, WelchUncertainty,
    analytic_signal_u, cosine_window, lomb_scargle_u, multitaper_u, stft_u, tone_frequency_u,
    welch_u,
};
use std::process::Command;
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
    Ok(())
}

#[test]
fn python_replays_fixtures_and_uncertainties() {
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

    let dir = std::env::temp_dir().join("ricemath-spectral-est-python-test");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("expected.json");
    std::fs::write(&file, json).unwrap();
    let build = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-spectral-est-capi",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("cargo is needed to build the C library");
    assert!(build.success(), "the C library build failed");
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args([
            "-B",
            "-m",
            "unittest",
            "discover",
            "-s",
            "python/tests",
            "-t",
            "python",
        ])
        .env("PYRMATHSPECTRALEST_EXPECTED", &file)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3 is needed to run this test");
    assert!(status.success(), "the Python tests failed");
}

const BATCH_BUFFERS: &str = r"
from array import array
import ctypes
import math
import struct
import pyrmathspectralest as s

bits = lambda x: struct.pack('d', x)
walk = s.Walk(1.5, 7.0)
for name in ('drw_covariance', 'drw_structure_function', 'drw_power'):
    scalar, batch = getattr(s, name), getattr(s, name + '_batch')
    for n in (0, 1, 63, 64, 65, 200):
        for bad in (None, float('nan'), float('inf'), -1.0):
            values = array('d', [0.25] * n)
            if bad is not None and n:
                values[n // 2] = bad
            for source in (values, memoryview(values), (ctypes.c_double * n)(*values)):
                out = array('d', [0.0] * n)
                failure = batch(source, walk, out)
                expected = None
                for i, x in enumerate(values):
                    try:
                        want = scalar(x, *walk)
                    except s.SpectralEstError as e:
                        assert math.isnan(out[i])
                        if expected is None:
                            expected = i, e
                    else:
                        assert bits(out[i]) == bits(want)
                if expected is None:
                    assert failure is None
                else:
                    i, e = expected
                    assert failure[0] == i
                    assert (failure[1].kind, failure[1].name, failure[1].reason) == (e.kind, e.name, e.reason)
    values = array('d', [0.25, 0.5, 1.0, 2.0])
    output = array('d', [42.0] * 4)
    assert batch(memoryview(values)[::2], walk, memoryview(output)[::2]) is None
    assert output[1::2] == array('d', [42.0, 42.0])
    assert bits(output[0]) == bits(scalar(values[0], *walk))
    assert bits(output[2]) == bits(scalar(values[2], *walk))
    for n in (3, 5):
        out = array('d', [42.0] * n)
        try:
            batch(values, walk, out)
        except s.SpectralEstError as e:
            assert e.kind == 'length'
        else:
            raise AssertionError('length mismatch accepted')
        assert out == array('d', [42.0] * n)
    for bad in (array('f', [1.0]), b'12345678'):
        try:
            batch(bad, walk, array('d', [0.0]))
        except TypeError:
            pass
        else:
            raise AssertionError('non-double input accepted')
    try:
        batch(values, walk, memoryview(bytes(32)).cast('d'))
    except TypeError:
        pass
    else:
        raise AssertionError('read-only output accepted')
print('Python batch buffers: passed')
";

#[test]
fn python_double_buffers_match_scalar_bits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-spectral-est-capi",
        ])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(build.success());
    let result = Command::new("python3")
        .args(["-B", "-c", BATCH_BUFFERS])
        .env("PYTHONPATH", root.join("python"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

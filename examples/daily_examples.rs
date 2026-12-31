//! The examples of docs/pages/examples.md. The gate compares the output with the page.

use core::f64::consts::TAU;
use ricemath_spectral_est::{
    Complex, CosineWindow, Detrend, LombScargle, Symmetry, WelchOptions, cosine_window,
    lomb_scargle, tone_frequency, welch,
};
use std::io::Write;

/// The index of the largest value.
fn argmax(v: &[f64]) -> usize {
    v.iter()
        .enumerate()
        .fold(
            (0, f64::MIN),
            |m, (k, p)| if *p > m.1 { (k, *p) } else { m },
        )
        .0
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();

    // Example 1: a motor sensor, 1024 samples per second, a 64 Hz vibration.
    let rate = 1024.0f64;
    let x: Vec<f64> = (0..1024u32)
        .map(|j| (TAU * 64.0 * f64::from(j) / rate).sin())
        .collect();
    let mut window = [0.0f64; 256];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window)?;
    let options = WelchOptions {
        overlap: 128,
        detrend: Detrend::Constant,
        ..WelchOptions::default()
    };
    let mut power = [0.0f64; 129];
    let mut scratch = [0.0f64; 768];
    welch(&x, rate, &window, options, &mut power, &mut scratch)?;
    let peak = argmax(&power);
    writeln!(
        out,
        "motor peak: {:.2} Hz",
        f64::from(u32::try_from(peak)?) * rate / 256.0
    )?;

    // Example 2: a star seen on 60 uneven nights, a brightness cycle of 2.5 days.
    let t: Vec<f64> = (0..60)
        .map(|j| f64::from(j) * 1.3 + 0.37 * f64::from((j * 7) % 5))
        .collect();
    let y: Vec<f64> = t.iter().map(|d| (TAU * d / 2.5).sin()).collect();
    let freqs: Vec<f64> = (1..=100).map(|k| f64::from(k) * 0.005).collect();
    let mut ls = vec![0.0f64; freqs.len()];
    let model = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    lomb_scargle(&t, &y, &vec![1.0; t.len()], &freqs, model, &mut ls)?;
    let best = argmax(&ls);
    writeln!(
        out,
        "star period: {:.2} days",
        1.0 / freqs.get(best).copied().unwrap_or(f64::NAN)
    )?;

    // Example 3: a beam monitor, a tune of 0.31 cycles per turn.
    let z: Vec<Complex<f64>> = (0..128)
        .map(|j| {
            let a = TAU * 0.31 * f64::from(j);
            Complex::new(a.cos(), a.sin())
        })
        .collect();
    let mut work = vec![Complex::new(0.0, 0.0); 128];
    let tune = tone_frequency(&z, &mut work)?;
    writeln!(out, "tune: {tune:.4} cycles per turn")?;
    Ok(())
}

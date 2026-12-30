//! The examples of docs/guide/numbers-with-an-uncertainty.md. The gate compares the output with the page.

use ricemath_spectral_est::drw::{DampedRandomWalk, drw_covariance, drw_covariance_u};
use ricemath_spectral_est::{Complex, ComplexVariance, polar};

fn main() -> Result<(), ricemath_spectral_est::Error> {
    let walk = DampedRandomWalk {
        std_dev: 2.0f64,
        tau: 10.0,
    };
    let plain = drw_covariance(5.0, walk)?;
    println!("plain: {plain:.6}");
    let (value, u) = drw_covariance_u(5.0, walk, 0.1, 1.0)?;
    println!("uncertain: {value:.6} +- {u:.6}");
    let (exact, zero) = drw_covariance_u(5.0, walk, 0.0, 0.0)?;
    println!("exact: {exact:.6} +- {zero:.6}");
    let variance = ComplexVariance {
        re: 0.01,
        im: 0.01,
        covariance: 0.0,
    };
    let p = polar(Complex::new(3.0, 4.0), variance)?;
    println!("polar: {:.6} +- {:.6}", p.amplitude, p.amplitude_std_dev);
    let lost = polar(Complex::new(0.01, 0.0), variance);
    println!("unavailable: {}", lost.is_err());
    Ok(())
}

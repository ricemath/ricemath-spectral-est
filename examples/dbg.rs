//! debug
use ricemath_spectral_est::{Complex, tone_frequency};
fn main() {
    for (n, f) in [(17_usize, 0.2054222791604976_f64), (17, 0.2), (17, 0.19), (64, 0.1234567), (256, 0.17)] {
        let x: Vec<Complex<f64>> = (0..n)
            .map(|j| {
                let a = std::f64::consts::TAU * (f * j as f64 + 0.3);
                Complex::new(a.cos(), a.sin())
            })
            .collect();
        let mut w = vec![Complex::new(0.0, 0.0); n];
        println!("{n} {f} {:?}", tone_frequency(&x, &mut w));
    }
}

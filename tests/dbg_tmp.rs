//! debug
use ricemath_spectral_est::{Complex, tone_frequency};

#[test]
fn dbg() {
    let n = 9;
    let f = -0.09517228252449178_f64;
    let x: Vec<Complex<f64>> = (0..n)
        .map(|j| {
            let a = std::f64::consts::TAU * (f * j as f64 + 0.3);
            Complex::new(a.cos(), a.sin())
        })
        .collect();
    let mut w = vec![Complex::new(0.0, 0.0); n];
    let g = tone_frequency(&x, &mut w).unwrap();
    println!("{g} {f} {}", g - f);
    for d in [-1e-6, -1e-7, 0.0, 1e-7, 1e-6] {
        let y: Vec<Complex<f64>> = (0..n)
            .map(|j| {
                let a = std::f64::consts::TAU * ((f + d) * j as f64 + 0.3);
                Complex::new(a.cos(), a.sin())
            })
            .collect();
        println!("{d}: {}", tone_frequency(&y, &mut w).unwrap() - f - d);
    }
}

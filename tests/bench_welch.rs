//! A benchmark by hand: `cargo test --release --test bench_welch -- --ignored --nocapture`.
//! It prints the time of one `welch` call for each size. It asserts nothing about time.

use ricemath_spectral_est::{welch, WelchOptions};
use std::time::Instant;

#[test]
#[ignore = "benchmark by hand"]
fn time_welch() {
    for n in [256_usize, 1024] {
        let x: Vec<f64> = (0..n * 64)
            .map(|i| (i as f64 * 0.37).sin() + (i % 7) as f64)
            .collect();
        let window = vec![1.0_f64; n];
        let mut power = vec![0.0_f64; n / 2 + 1];
        let mut scratch = vec![0.0_f64; 8 * n + x.len()];
        let options = WelchOptions::default();
        let start = Instant::now();
        let runs = 5;
        for _ in 0..runs {
            welch(&x, 1.0, &window, options, &mut power, &mut scratch).unwrap();
        }
        println!("welch n={n}: {:?} per call", start.elapsed() / runs);
    }
}

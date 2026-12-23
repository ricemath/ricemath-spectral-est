//! Every output bit of welch, stft and multitaper equals the output of the code before the
//! table of sine and cosine values (a copy from the merge base in `tests/old_speed`).

use ricemath_spectral_est::{Complex, Error, Float, dpss};

#[path = "old_speed/frames.rs"]
mod old_frames;
#[path = "old_speed/multitaper.rs"]
mod old_multitaper;
#[path = "old_speed/welch.rs"]
mod old_welch;

use ricemath_spectral_est as new;

fn signal(n: usize, seed: u64, kind: usize) -> Vec<f64> {
    let mut s = seed;
    (0..n)
        .map(|i| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let v = f64::from(u32::try_from(s >> 32).unwrap_or(0)) / 4_294_967_296.0 - 0.5;
            match kind {
                0 => v * 10.0,
                1 => 0.0,
                2 => {
                    if i % 2 == 0 {
                        0.0
                    } else {
                        -0.0
                    }
                }
                3 => v * 1e-40,
                4 => {
                    if i == 3 {
                        f64::INFINITY
                    } else {
                        v
                    }
                }
                _ => {
                    if i == 5 {
                        f64::NAN
                    } else {
                        v
                    }
                }
            }
        })
        .collect()
}

fn same<T: Float>(a: &Result<(), Error>, b: &Result<(), Error>, x: &[T], y: &[T]) {
    assert_eq!(a.is_ok(), b.is_ok());
    for (p, q) in x.iter().zip(y) {
        assert_eq!(p.to_f64().to_bits(), q.to_f64().to_bits());
    }
}

macro_rules! check {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            for n in [255usize, 256, 1024] {
                for kind in 0..6 {
                    let x: Vec<$t> = signal(2 * n + 7, n as u64 + 3, kind)
                        .into_iter()
                        .map(|v| c::<$t>(v))
                        .collect();
                    let mut w = vec![c::<$t>(0.0); n];
                    new::kaiser(c::<$t>(3.0), &mut w).unwrap();
                    let bins = n / 2 + 1;
                    let big = 40 * n + 64;
                    // welch
                    for flag in [false, true] {
                        let o = new::WelchOptions {
                            overlap: n / 2,
                            detrend: if flag {
                                new::Detrend::None
                            } else {
                                new::Detrend::Constant
                            },
                            scaling: if flag {
                                new::Scaling::Spectrum
                            } else {
                                new::Scaling::Density
                            },
                        };
                        let o2 = old_welch::WelchOptions {
                            overlap: o.overlap,
                            detrend: if flag {
                                old_welch::Detrend::None
                            } else {
                                old_welch::Detrend::Constant
                            },
                            scaling: if flag {
                                old_welch::Scaling::Spectrum
                            } else {
                                old_welch::Scaling::Density
                            },
                        };
                        let (mut p1, mut p2) = (vec![c::<$t>(0.0); bins], vec![c::<$t>(0.0); bins]);
                        let (mut s1, mut s2) = (vec![c::<$t>(0.0); big], vec![c::<$t>(0.0); big]);
                        let a = new::welch(&x, c::<$t>(2.0), &w, o, &mut p1, &mut s1);
                        let b = old_welch::welch(&x, c::<$t>(2.0), &w, o2, &mut p2, &mut s2);
                        same(&a, &b, &p1, &p2);
                    }
                    // stft
                    let count = (x.len() - n) / (n / 2) + 1;
                    let z = Complex::new(c::<$t>(0.0), c::<$t>(0.0));
                    let (mut f1, mut f2) = (vec![z; count * bins], vec![z; count * bins]);
                    let (mut c1, mut c2) = (vec![z; big], vec![z; big]);
                    let a = new::stft(&x, &w, n / 2, &mut f1, &mut c1).map(|_| ());
                    let b = old_frames::stft(&x, &w, n / 2, &mut f2, &mut c2).map(|_| ());
                    assert_eq!(a.is_ok(), b.is_ok());
                    for (p, q) in f1.iter().zip(&f2) {
                        assert_eq!(p.re.to_f64().to_bits(), q.re.to_f64().to_bits());
                        assert_eq!(p.im.to_f64().to_bits(), q.im.to_f64().to_bits());
                    }
                    // multitaper
                    let (mut m1, mut m2) = (vec![c::<$t>(0.0); bins], vec![c::<$t>(0.0); bins]);
                    let (mut g1, mut g2) = (vec![0.0f64; 40 * n + 64], vec![0.0f64; 40 * n + 64]);
                    let t1 = new::Tapers {
                        half_bandwidth: c::<$t>(2.5),
                        count: 3,
                    };
                    let t2 = old_multitaper::Tapers {
                        half_bandwidth: c::<$t>(2.5),
                        count: 3,
                    };
                    let a = new::multitaper(&x, c::<$t>(2.0), t1, &mut m1, &mut g1);
                    let b = old_multitaper::multitaper(&x, c::<$t>(2.0), t2, &mut m2, &mut g2);
                    same(&a, &b, &m1, &m2);
                }
            }
        }
    };
}

check!(bits_f64, f64);
check!(bits_f32, f32);

fn c<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

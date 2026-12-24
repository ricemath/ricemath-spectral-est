//! The C cross-spectrum exports replay the reference file and reject one invalid input.
use ricemath_spectral_est::{Complex, CosineWindow, Symmetry, cosine_window};
use ricemath_spectral_est_capi::{
    Buffer, CoherenceArgs, CrossArgs, CrossScratchLenArgs, Detail, PeriodogramArgs, View,
    rm_spectralest_coherence, rm_spectralest_cross_spectrum,
    rm_spectralest_cross_spectrum_scratch_len, rm_spectralest_periodogram,
    rm_spectralest_transfer_h1, rm_spectralest_transfer_h2,
};

fn detail() -> Detail {
    Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    }
}

fn view(v: &[f64]) -> View<f64> {
    View {
        data: v.as_ptr(),
        len: v.len(),
    }
}

fn buffer<T>(out: &mut [T], staging: &mut [T]) -> Buffer<T> {
    Buffer {
        data: out.as_mut_ptr(),
        len: out.len(),
        staging: staging.as_mut_ptr(),
    }
}

fn num<T: core::str::FromStr + Default>(t: &str) -> T {
    t.parse().unwrap_or_default()
}

fn at<T: Copy + Default>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or_default()
}

fn list(t: &str) -> Vec<f64> {
    t.split(',').map(num).collect()
}

fn close(got: f64, want: f64, scale: f64) {
    assert!((got - want).abs() <= 1e-10 * scale, "{got} != {want}");
}

type CrossFn = unsafe extern "C" fn(CrossArgs, *mut Detail) -> i32;

fn replay_complex(name: &str, call: CrossFn) {
    let text = include_str!("../../tests/fixtures/cross.tsv");
    let mut seen = 0;
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if at(&c, 0) != name {
            continue;
        }
        seen += 1;
        let a: Vec<&str> = at(&c, 1).split(';').collect();
        let n: usize = num(at(&a, 1));
        let mut window = vec![0.0; n];
        let kind = if at(&a, 3) == "hann" {
            CosineWindow::Hann
        } else {
            CosineWindow::Rectangular
        };
        assert!(cosine_window(kind, Symmetry::Periodic, &mut window).is_ok());
        let (x, y) = (list(at(&a, 6)), list(at(&a, 7)));
        let scale: f64 = num(at(&c, 4));
        let mut out = vec![Complex::ZERO; n / 2 + 1];
        let mut out_s = out.clone();
        let mut scratch = vec![0.0; n * 2];
        let mut scratch_s = scratch.clone();
        let mut seg = [0usize];
        let mut seg_s = [0usize];
        let args = CrossArgs {
            x: view(&x),
            y: view(&y),
            rate: num(at(&a, 0)),
            window: view(&window),
            overlap: num(at(&a, 2)),
            detrend: u32::from(at(&a, 4) != "none"),
            scaling: u32::from(at(&a, 5) != "density"),
            out: buffer(&mut out, &mut out_s),
            scratch: buffer(&mut scratch, &mut scratch_s),
            result: buffer(&mut seg, &mut seg_s),
        };
        let mut d = detail();
        // SAFETY: all arrays are valid, aligned and disjoint.
        assert_eq!(unsafe { call(args, &raw mut d) }, 0);
        assert!(at(&seg, 0) >= 1);
        let (re, im) = at(&c, 3).split_once('|').unwrap_or_default();
        let (re, im) = (list(re), list(im));
        for (k, v) in out.iter().enumerate() {
            if at(&re, k) != 0.0 || at(&im, k) != 0.0 {
                close(v.re, at(&re, k), scale);
                close(v.im, at(&im, k), scale);
            }
        }
    }
    assert!(seen > 0);
}

#[test]
fn cross_spectrum_and_transfer_functions_match_the_reference() {
    replay_complex("cross", rm_spectralest_cross_spectrum);
    replay_complex("h1", rm_spectralest_transfer_h1);
    replay_complex("h2", rm_spectralest_transfer_h2);
}

#[test]
fn coherence_matches_the_reference_and_one_segment_is_an_error() {
    let text = include_str!("../../tests/fixtures/cross.tsv");
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] != "coherence" {
            continue;
        }
        let a: Vec<&str> = at(&c, 1).split(';').collect();
        let n: usize = num(at(&a, 1));
        let mut window = vec![0.0; n];
        cosine_window(CosineWindow::Rectangular, Symmetry::Periodic, &mut window).unwrap();
        let (x, y) = (list(at(&a, 6)), list(at(&a, 7)));
        let want = list(c[3]);
        let run = |x: &[f64], y: &[f64], window: &[f64]| {
            let mut out = vec![0.0; n / 2 + 1];
            let mut out_s = out.clone();
            let mut scratch = vec![0.0; n * 2];
            let mut scratch_s = scratch.clone();
            let mut seg = [0usize];
            let mut seg_s = [0usize];
            let args = CoherenceArgs {
                x: view(x),
                y: view(y),
                rate: num(at(&a, 0)),
                window: view(window),
                overlap: num(at(&a, 2)),
                detrend: u32::from(at(&a, 4) != "none"),
                scaling: u32::from(at(&a, 5) != "density"),
                out: buffer(&mut out, &mut out_s),
                scratch: buffer(&mut scratch, &mut scratch_s),
                result: buffer(&mut seg, &mut seg_s),
            };
            let mut d = detail();
            // SAFETY: all arrays are valid, aligned and disjoint.
            let status = unsafe { rm_spectralest_coherence(args, &raw mut d) };
            (status, out)
        };
        if at(&a, 3) == "hann" {
            cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window).unwrap();
        }
        let (status, out) = run(&x, &y, &window);
        assert_eq!(status, 0);
        for (k, v) in out.iter().enumerate() {
            if want[k] != 0.0 {
                close(*v, want[k], 1.0);
            }
        }
        // One segment: input error, outputs unchanged.
        let (status, out) = run(&x[..n], &y[..n], &window);
        assert_eq!(status, 1);
        assert!(out.iter().all(|v| *v == 0.0));
    }
}

#[test]
fn periodogram_and_scratch_len_work() {
    let n: usize = 8;
    let x: Vec<f64> = (0..8_i32).map(|i| f64::from(i).sin()).collect();
    let window = vec![1.0; n];
    let mut out = vec![0.0; 5];
    let mut out_s = out.clone();
    let mut scratch = vec![0.0; 3 * n];
    let mut scratch_s = scratch.clone();
    let args = PeriodogramArgs {
        x: view(&x),
        rate: 1.0,
        window: view(&window),
        detrend: 0,
        scaling: 0,
        out: buffer(&mut out, &mut out_s),
        scratch: buffer(&mut scratch, &mut scratch_s),
    };
    let mut d = detail();
    // SAFETY: all arrays are valid, aligned and disjoint.
    assert_eq!(unsafe { rm_spectralest_periodogram(args, &raw mut d) }, 0);
    assert!(out.iter().all(|v| *v >= 0.0) && at(&out, 1) > 0.0);
    let mut len = [0usize];
    let mut len_s = [0usize];
    let a = CrossScratchLenArgs {
        n: 8,
        result: buffer(&mut len, &mut len_s),
    };
    // SAFETY: all arrays are valid, aligned and disjoint.
    let status = unsafe { rm_spectralest_cross_spectrum_scratch_len(a, &raw mut d) };
    assert_eq!(status, 0);
    assert_eq!(at(&len, 0), 16);
}

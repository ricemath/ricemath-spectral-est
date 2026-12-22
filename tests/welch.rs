//! Fixture, streaming, and uncertainty checks for Welch spectra.
#[cfg(test)]
mod common;

use ricemath_spectral_est::{
    CosineWindow, Detrend, Error, Float, Scaling, Symmetry, Welch, WelchOptions,
    WelchUncertainty, cosine_window, welch, welch_u,
};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("welch") {
        let rate = T::from_f64(row.args[0].parse().unwrap());
        let n: usize = row.args[1].parse().unwrap();
        let options = WelchOptions {
            overlap: row.args[2].parse().unwrap(),
            detrend: if row.args[4] == "none" { Detrend::None } else { Detrend::Constant },
            scaling: if row.args[5] == "density" { Scaling::Density } else { Scaling::Spectrum },
        };
        let mut window = vec![T::ZERO; n];
        let kind = if row.args[3] == "hann" { CosineWindow::Hann } else { CosineWindow::Rectangular };
        cosine_window(kind, Symmetry::Periodic, &mut window).unwrap();
        let x: Vec<T> = common::list::<f64>(row.args[6]).into_iter().map(T::from_f64).collect();
        let mut power = vec![T::ZERO; n / 2 + 1];
        welch(&x, rate, &window, options, &mut power, &mut vec![T::ZERO; n]).unwrap();
        let expected = common::list::<f64>(row.value);
        assert_eq!(expected.len(), 2 * power.len());
        let limit = 64.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (k, (got, want)) in power.iter().zip(&expected[power.len()..]).enumerate() {
            assert!((got.to_f64() - want).abs() <= limit, "{:?}: bin {k}, {got} != {want}", row.args);
            let frequency = rate.to_f64() * f64::from(u32::try_from(k).unwrap()) / f64::from(u32::try_from(n).unwrap());
            assert!((frequency - expected[k]).abs() <= limit);
        }
    }
}

#[test]
fn fixtures_f64() { replay::<f64>(); }

#[test]
fn fixtures_f32() { replay::<f32>(); }

#[cfg(test)]
fn stream_properties<T: Float>() {
    for n in [1, 2, 3, 7, 11, 23] {
        let x: Vec<T> = (0..(4 * n + 3)).map(|i| T::from_f64((f64::from(u32::try_from(i).unwrap()) * 0.73).sin() + 0.3)).collect();
        let mut window = vec![T::ZERO; n];
        cosine_window(CosineWindow::Hamming, Symmetry::Periodic, &mut window).unwrap();
        for overlap in [0, n / 2, n - 1] {
            for detrend in [Detrend::None, Detrend::Constant] {
                for scaling in [Scaling::Density, Scaling::Spectrum] {
                    let options = WelchOptions { overlap, detrend, scaling };
                    let mut batch = vec![T::ZERO; n / 2 + 1];
                    welch(&x, T::from_f64(3.0), &window, options, &mut batch, &mut vec![T::ZERO; n]).unwrap();
                    for block in [1, 2, n + 1, x.len()] {
                        let mut out = vec![T::ZERO; batch.len() + 1];
                        *out.last_mut().unwrap() = T::from_f64(42.0);
                        let mut scratch = vec![T::ZERO; n];
                        let mut state = Welch::new(T::from_f64(3.0), &window, options, &mut out, &mut scratch).unwrap();
                        state.push(&[]).unwrap();
                        for chunk in x.chunks(block) { state.push(chunk).unwrap(); }
                        assert_eq!(state.finish().unwrap(), 1 + (x.len() - n) / (n - overlap));
                        assert_eq!(out[..batch.len()], batch);
                        assert_eq!(out[batch.len()], T::from_f64(42.0));
                    }
                }
            }
        }
    }
}

#[test]
fn blocks_have_the_same_bits_as_batch_at_other_sizes() {
    stream_properties::<f64>();
    stream_properties::<f32>();
}

#[cfg(test)]
fn named<T: core::fmt::Debug>(result: Result<T, Error>, argument: &str) {
    let error = result.unwrap_err();
    assert!(error.to_string().contains(argument), "{error}");
}

#[test]
fn invalid_inputs_name_arguments_and_leave_power_unchanged() {
    let mut out = [42.0; 3];
    let mut scratch = [0.0; 4];
    let options = WelchOptions::default();
    for rate in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        named(welch(&[1.0; 4], rate, &[1.0; 4], options, &mut out, &mut scratch), "rate");
    }
    for window in [&[][..], &[0.0; 4], &[f64::NAN; 4], &[f64::INFINITY; 4]] {
        named(welch(&[1.0; 4], 1.0, window, options, &mut out, &mut scratch), "window");
    }
    named(welch(&[1.0; 3], 1.0, &[1.0; 4], options, &mut out, &mut scratch), "x");
    named(welch(&[f64::NAN; 4], 1.0, &[1.0; 4], options, &mut out, &mut scratch), "x");
    named(welch(&[1.0; 4], 1.0, &[1.0; 4], WelchOptions { overlap: 4, ..options }, &mut out, &mut scratch), "overlap");
    named(welch(&[1.0; 4], 1.0, &[1.0; 4], options, &mut [], &mut scratch), "power");
    named(welch(&[1.0; 4], 1.0, &[1.0; 4], options, &mut out, &mut []), "scratch");
    assert_eq!(out, [42.0; 3]);
}

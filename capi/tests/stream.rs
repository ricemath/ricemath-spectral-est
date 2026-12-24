//! C streaming Welch agrees with Rust for both precisions.
use core::ptr;
use ricemath_spectral_est::{Detrend, Scaling, Welch, WelchOptions};
use ricemath_spectral_est_capi::{Buffer, View};

#[cfg(test)]
fn buffer<T>(data: &mut [T], staging: &mut [T]) -> Buffer<T> {
    assert_eq!(data.len(), staging.len());
    Buffer {
        data: data.as_mut_ptr(),
        len: data.len(),
        staging: staging.as_mut_ptr(),
    }
}
#[cfg(test)]
fn view<T>(data: &[T]) -> View<T> {
    View {
        data: data.as_ptr(),
        len: data.len(),
    }
}

#[cfg(test)]
macro_rules! replay {
    ($test:ident, $real:ty, $args:ident, $new:ident, $push:ident, $finish:ident) => {
        #[test]
        fn $test() {
            use ricemath_spectral_est_capi::{$args, $finish, $new, $push};
            let samples: [$real; 7] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
            let window = [1.0; 4];
            let mut archive = [42.0; 8];
            let mut archive_stage = archive;
            let mut power = [42.0; 3];
            let mut power_stage = power;
            let mut scratch = [42.0; 28];
            let mut scratch_stage = scratch;
            let mut used = [0];
            let mut used_stage = used;
            let mut result = [0];
            let mut result_stage = result;
            let mut args = $args {
                rate: 1.0,
                overlap: 2,
                detrend: 1,
                scaling: 0,
                window: view(&window),
                x: view(&[]),
                archive: buffer(&mut archive, &mut archive_stage),
                used: buffer(&mut used, &mut used_stage),
                result: buffer(&mut result, &mut result_stage),
                power: buffer(&mut power, &mut power_stage),
                scratch: buffer(&mut scratch, &mut scratch_stage),
            };
            // SAFETY: Arrays are separate, initialized, and live through all calls.
            let status = unsafe { $new(args, ptr::null_mut()) };
            assert_eq!(status, 0);
            for block in [&samples[..3], &samples[3..]] {
                args.x = view(block);
                // SAFETY: The new input is live and separate from all writable arrays.
                let status = unsafe { $push(args, ptr::null_mut()) };
                assert_eq!(status, 0);
            }
            let before = (archive, power, scratch, used, result);
            let invalid = [<$real>::NAN];
            args.x = view(&invalid);
            // SAFETY: The sample is live for this call; validation rejects NaN.
            let status = unsafe { $push(args, ptr::null_mut()) };
            assert_eq!(status, 1);
            assert_eq!((archive, power, scratch, used, result), before);
            args.x = view(&[]);
            // SAFETY: All storage remains valid and separate.
            let status = unsafe { $finish(args, ptr::null_mut()) };
            assert_eq!(status, 0);
            let mut expected = [42.0; 3];
            let mut work = [42.0; 28];
            let mut state = Welch::new(
                1.0,
                &window,
                WelchOptions {
                    overlap: 2,
                    detrend: Detrend::Constant,
                    scaling: Scaling::Density,
                },
                &mut expected,
                &mut work,
            )
            .unwrap();
            state.push(&samples[..3]).unwrap();
            state.push(&samples[3..]).unwrap();
            assert_eq!(result[0], state.finish().unwrap());
            assert_eq!(power.map(<$real>::to_bits), expected.map(<$real>::to_bits));
            assert_eq!(scratch.map(<$real>::to_bits), work.map(<$real>::to_bits));
            assert_eq!(used, [7]);
        }
    };
}
replay!(
    f64_stream,
    f64,
    WelchStreamArgs,
    rm_spectralest_welch_new,
    rm_spectralest_welch_push,
    rm_spectralest_welch_finish
);
replay!(
    f32_stream,
    f32,
    WelchStreamArgsF32,
    rm_spectralest_welch_new_f32,
    rm_spectralest_welch_push_f32,
    rm_spectralest_welch_finish_f32
);

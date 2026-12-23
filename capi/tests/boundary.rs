//! Pointer validation, atomic errors, and independent thread calls.
use core::ptr;
use ricemath_spectral_est_capi::{Buffer, CosineWindowArgs, Detail, rm_spectralest_cosine_window};

#[test]
fn null_lengths_alignment_aliases_and_enums_are_checked() {
    let mut out = [42.0; 4];
    let mut staging = [0.0; 4];
    let mut detail = Detail {
        kind: 0,
        argument: [0; 64],
        reason: [0; 256],
    };
    let args = CosineWindowArgs {
        window: 1,
        symmetry: 1,
        out: Buffer {
            data: out.as_mut_ptr(),
            len: 4,
            staging: staging.as_mut_ptr(),
        },
    };
    let cases = cases(args);
    for (request, expected) in cases {
        // SAFETY: Invalid ranges are rejected before use; all other arrays are valid and separate.
        let status = unsafe { rm_spectralest_cosine_window(request, &raw mut detail) };
        assert_eq!(status, expected);
        assert_eq!(detail.kind, expected);
        assert_ne!(detail.argument[0], 0);
        assert_ne!(detail.reason[0], 0);
        assert!(out.iter().all(|x| f64::to_bits(*x) == 42.0_f64.to_bits()));
    }
    // SAFETY: The detail pointer aliases output storage; the call must reject it before dereference.
    let status = unsafe { rm_spectralest_cosine_window(args, out.as_mut_ptr().cast()) };
    assert_eq!(status, 1);
    assert!(out.iter().all(|x| f64::to_bits(*x) == 42.0_f64.to_bits()));
}

#[test]
fn four_threads_have_no_shared_state() {
    let handles: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..100 {
                    let mut out = [0.0; 4];
                    let mut staging = [0.0; 4];
                    let args = CosineWindowArgs {
                        window: 1,
                        symmetry: 1,
                        out: Buffer {
                            data: out.as_mut_ptr(),
                            len: 4,
                            staging: staging.as_mut_ptr(),
                        },
                    };
                    // SAFETY: This thread owns the separate initialized output and staging arrays.
                    let status = unsafe { rm_spectralest_cosine_window(args, ptr::null_mut()) };
                    assert_eq!(status, 0);
                    assert_eq!(
                        out.map(f64::to_bits),
                        [0.0_f64, 0.5, 1.0, 0.5].map(f64::to_bits)
                    );
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
}

#[cfg(test)]
fn cases(args: CosineWindowArgs) -> [(CosineWindowArgs, i32); 7] {
    [
        (
            CosineWindowArgs {
                out: Buffer {
                    data: ptr::null_mut(),
                    ..args.out
                },
                ..args
            },
            4,
        ),
        (
            CosineWindowArgs {
                out: Buffer {
                    staging: ptr::null_mut(),
                    ..args.out
                },
                ..args
            },
            4,
        ),
        (
            CosineWindowArgs {
                out: Buffer {
                    staging: args.out.data,
                    ..args.out
                },
                ..args
            },
            1,
        ),
        (
            CosineWindowArgs {
                out: Buffer {
                    data: args.out.data.cast::<u8>().wrapping_add(1).cast(),
                    ..args.out
                },
                ..args
            },
            1,
        ),
        (
            CosineWindowArgs {
                window: u32::MAX,
                ..args
            },
            1,
        ),
        (
            CosineWindowArgs {
                symmetry: u32::MAX,
                ..args
            },
            1,
        ),
        (
            CosineWindowArgs {
                out: Buffer {
                    data: ptr::null_mut(),
                    len: 0,
                    staging: ptr::null_mut(),
                },
                ..args
            },
            2,
        ),
    ]
}

#[test]
fn overflowing_pointer_length_is_rejected() {
    let mut out = [42.0; 4];
    let mut stage = [0.0; 4];
    let args = CosineWindowArgs {
        window: 1,
        symmetry: 1,
        out: Buffer {
            data: out.as_mut_ptr(),
            len: usize::MAX,
            staging: stage.as_mut_ptr(),
        },
    };
    // SAFETY: The impossible range must be rejected without a dereference.
    let status = unsafe { rm_spectralest_cosine_window(args, ptr::null_mut()) };
    assert_eq!(status, 3);
    assert_eq!(out.map(f64::to_bits), [42.0_f64; 4].map(f64::to_bits));
}

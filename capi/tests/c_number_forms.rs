//! The C number forms cover the shared list or state a storage limit.
#[test]
fn shared_forms_have_an_export_or_a_reason() {
    let header = include_str!("../include/ricemath_spectral_est.h");
    let page = include_str!("../../docs/c-api.md");
    for row in include_str!("../../docs/number-forms.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let name = fields[1];
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if fields[column] == "-" && suffix != "f32" {
                assert!(!header.contains(&format!("int32_t rm_spectralest_{name}_{suffix}(")));
            }
            if fields[column] != "-" {
                assert!(
                    header.contains(&format!("int32_t rm_spectralest_{name}_{suffix}("))
                        || page.contains(&format!("`{name}_{suffix}`:")),
                    "{name}_{suffix} has neither an export nor a reason"
                );
            }
        }
    }
}

#[cfg(test)]
fn buffer<T>(out: &mut [T], staging: &mut [T]) -> ricemath_spectral_est_capi::Buffer<T> {
    ricemath_spectral_est_capi::Buffer {
        data: out.as_mut_ptr(),
        len: out.len(),
        staging: staging.as_mut_ptr(),
    }
}
#[cfg(test)]
#[path = "generated/number_forms.rs"]
mod examples;

#[cfg(test)]
fn call<A>(
    export: unsafe extern "C" fn(A, *mut ricemath_spectral_est_capi::Detail) -> i32,
    a: A,
) -> i32 {
    // SAFETY: Each test passes initialized live buffers with separate staging and valid lengths.
    unsafe { export(a, core::ptr::null_mut()) }
}

#[test]
fn ratio_sign_reduction_and_errors_preserve_outputs() {
    use ricemath_spectral_est_capi::{
        BrokenPowerLawArgsRatio, Ratio, rm_spectralest_broken_power_law_ratio,
    };
    let mut out = [0.0];
    let mut stage = out;
    let a = BrokenPowerLawArgsRatio {
        frequency: Ratio { num: -4, den: -2 },
        amplitude: Ratio { num: 3, den: 1 },
        knee_frequency: Ratio { num: 1, den: 1 },
        slope_low: Ratio { num: 0, den: 1 },
        slope_high: Ratio { num: 1, den: 1 },
        out: buffer(&mut out, &mut stage),
    };
    assert_eq!(call(rm_spectralest_broken_power_law_ratio, a), 0);
    assert_eq!(out, [1.5]);
    for frequency in [
        Ratio { num: 1, den: 0 },
        Ratio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        Ratio {
            num: -9_007_199_254_740_993,
            den: -1,
        },
    ] {
        assert_eq!(
            call(
                rm_spectralest_broken_power_law_ratio,
                BrokenPowerLawArgsRatio { frequency, ..a }
            ),
            1
        );
        assert_eq!(out, [1.5]);
    }
}

#[test]
fn above_float_range_is_checked_and_double_stays_available() {
    use ricemath_spectral_est_capi::{
        PowerLawArgs, PowerLawArgsF32, rm_spectralest_broken_power_law,
        rm_spectralest_broken_power_law_f32,
    };
    let mut out = [0.0];
    let mut stage = out;
    let a = PowerLawArgs {
        frequency: 2.0,
        amplitude: f64::from(f32::MAX) * 2.0,
        knee_frequency: 1.0,
        slope_low: 0.0,
        slope_high: 0.0,
        out: buffer(&mut out, &mut stage),
    };
    assert_eq!(call(rm_spectralest_broken_power_law, a), 0);
    assert!(out[0] > f64::from(f32::MAX));
    let mut single = [7.0_f32];
    let mut single_stage = single;
    let a = PowerLawArgsF32 {
        frequency: 2.0,
        amplitude: f32::INFINITY,
        knee_frequency: 1.0,
        slope_low: 0.0,
        slope_high: 0.0,
        out: buffer(&mut single, &mut single_stage),
    };
    assert_eq!(call(rm_spectralest_broken_power_law_f32, a), 1);
    assert_eq!(single, [7.0]);
}

#[test]
fn exact_large_integers_and_int32_inputs_are_accepted() {
    use ricemath_spectral_est_capi::{
        BrokenPowerLawArgsI64, BrokenPowerLawArgsRatio, Ratio, rm_spectralest_broken_power_law_i64,
        rm_spectralest_broken_power_law_ratio,
    };
    let mut out = [0.0];
    let mut stage = out;
    let a = BrokenPowerLawArgsI64 {
        frequency: 2,
        amplitude: i64::from(i32::MAX),
        knee_frequency: 1,
        slope_low: 0,
        slope_high: 0,
        out: buffer(&mut out, &mut stage),
    };
    assert_eq!(call(rm_spectralest_broken_power_law_i64, a), 0);
    assert_eq!(out, [f64::from(i32::MAX)]);
    let a = BrokenPowerLawArgsI64 {
        amplitude: 9_007_199_254_740_994,
        ..a
    };
    assert_eq!(call(rm_spectralest_broken_power_law_i64, a), 0);
    assert_eq!(out, [9_007_199_254_740_994.0]);
    let a = BrokenPowerLawArgsRatio {
        frequency: Ratio { num: 2, den: 1 },
        amplitude: Ratio {
            num: i64::MIN,
            den: -1,
        },
        knee_frequency: Ratio { num: 1, den: 1 },
        slope_low: Ratio { num: 0, den: 1 },
        slope_high: Ratio { num: 0, den: 1 },
        out: a.out,
    };
    assert_eq!(call(rm_spectralest_broken_power_law_ratio, a), 0);
    assert_eq!(out, [2.0_f64.powi(63)]);
}

//! The C number forms cover the shared list or state a storage limit.
#[test]
fn shared_forms_have_an_export_or_a_reason() {
    let header = include_str!("../include/ricemath_spectral_est.h");
    let page = include_str!("../../docs/c-api.md");
    for row in include_str!("../../docs/number-forms.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let name = fields[1];
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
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

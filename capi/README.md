# C library

Include `include/ricemath_spectral_est.h`.
See [the C API](../docs/c-api.md) for builds, buffers, errors, and units.

## Number types

Use the plain name for `double` and the `_f32` ending for `float`.
Use `_ratio` for `rm_ratio { int64_t num; int64_t den; }` inputs.
Use `_i64` for `int64_t` inputs. An `int32_t` fits with no loss.
C converts an `int64_t` to `double` without a message, even above 2^53.
The integer form checks this conversion. An integer that double cannot hold
exactly gives status 1. A ratio with denominator zero also gives status 1.
A ratio is reduced before the integer check. Negative denominators are valid.
Noninteger ratios are rounded once to double. These functions have rounded
results in the shared index, so their result buffers still hold double.
There is no exact-result formula in the current C index. An exact result would
need an `rm_ratio` result and status 3 when its integers do not fit in 64 bits.
A float result can overflow; check the status and the result for finiteness.
The existing native float behavior is preserved.

For example, call `broken_power_law` with frequency 2, amplitude 3,
knee frequency 1, low slope 0, and high slope 1. The result is 1.5.
The plain request uses `double` and `rm_buffer_f64`; the `_f32` request uses
`float` and `rm_buffer_f32`, and also gives 1.5.
The `_ratio` request uses `{2,1}`, `{3,1}`, `{1,1}`, `{0,1}`, `{1,1}`
and gives double 1.5. The `_i64` request uses 2, 3, 1, 0, 1 and gives double 1.5.
All four calls use the same units and output transaction rules.

The following forms cannot use the current binding without extra storage.
The library does not allocate conversion arrays.

- `periodogram_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `periodogram_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `cross_spectrum_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `cross_spectrum_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherence_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherence_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h1_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h1_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h2_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h2_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_log_likelihood_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_log_likelihood_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_fit_mean_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_fit_mean_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_simulate_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_simulate_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `stft_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `stft_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `istft_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `istft_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `analytic_signal_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `analytic_signal_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `structure_function_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `structure_function_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `interpolated_cross_correlation_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `interpolated_cross_correlation_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `discrete_correlation_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `discrete_correlation_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `excess_variance_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `excess_variance_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_adaptive_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_adaptive_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_f_test_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_f_test_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherent_gain_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherent_gain_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `noise_bandwidth_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `noise_bandwidth_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_fast_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_fast_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `welch_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `welch_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.

The index has no ratio or integer form for `tone_frequency`, `naff`,
`polar`, or `cosine_window`. Complex inputs have no ratio representation here.
Work-length helpers take counts and have no real input.

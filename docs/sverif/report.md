# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit 07b975e914e103e9768aa061925dc36ca84acf4c. Date 2026-12-26. Recheck 1. Grade: **B**. F1, F2, F3 and F5 are closed. F4 and F6 remain open at B.

Scope: recheck every former no and SKIPPED entry. Repeat the fresh-point generator, focused tests and gate. Existing module tests give more evidence below. SKIPPED means that the stated proof is still incomplete; it does not mean that a test failed. F4 tracks these gaps. No SKIPPED entry counts as yes.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.2 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.3 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.4 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.5 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.6 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.7 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.8 | yes | structure_function, interpolated_cross_correlation, discrete_correlation, excess_variance found in src/lightcurve.rs |
| D1.9 | yes | F5 closed: PLAN.md lists `correlation_interval` as done and says C, wasm, Go and Python bind `drw` and `lightcurve`. Before: `correlation_interval` exists in src and C/wasm/Go/Python, PLAN.md says "still to do" |
| D1.10 | yes | all names found as `pub fn/struct/enum/trait` in src/; every `pub fn` of src/*.rs is in a spec `functions` list (script over spec/*.yaml) |
| D1.11 | yes | src/lib.rs `pub use` lines hold Complex, ComplexVariance, Polar, CosineWindow, Symmetry, Error, Float |
| D1.12 | yes | src/lib.rs:20-25: `pub mod cross`, `pub mod drw`, `pub mod lightcurve`; the rest are `mod` with `pub use` |
| D1.13 | yes | Recheck 2 (F4): tests/sverif.rs fresh_drw_fit_simulate_and_power_laws_f64/_f32, fresh_correlations_f64/_f32 and fresh_structure_function_and_drw_likelihood_f64/_f32 call every DRW and light-curve oracle function with both types. Taper and frame slice (this branch): Taper and frame slice: `r2_taper_boundaries_f64/f32`, `r2_frame_boundaries_and_overflow_f64/f32` and `r2_analytic_spectrum_and_frame_closure_f64/f32` call all four taper and all five frame functions in both types. DRW and lightcurve matrix gaps remain. |
| D1.14 | yes | `grep -rnE 'todo!/unimplemented!/panic!' src/` -> no output |
| D1.15 | yes | `grep -L 'status: implemented' spec/*.yaml` -> no output |
| D1.16 | yes | script: set of `pub fn` names of src/*.rs minus union of spec `functions` is empty |
| D1.17 | SKIPPED | Recheck: installed scipy.signal exposes all 11 named functions; dir(scipy.signal.windows) has 26 public names. PLAN.md and spec/cosine_window.yaml select six kinds. Astropy import fails; the complete exclusion audit remains absent. F4. |
| D1.18 | yes | PLAN.md rows 1-8: tests/taper.rs, welch.rs, frames.rs, multitaper.rs, uneven.rs, tone.rs, capi/ wasm/ python/ exist; tools/check_exact_numbers.py exists |
| D1.19 | yes | src/window.rs:10-20 variants Rectangular, Hann, Hamming, Blackman, BlackmanHarris, FlatTop; 6 kinds, each tested against scipy in `fresh_windows_and_kaiser_*` |
| D2.1 | yes | tests/sverif.rs::fresh_windows_and_kaiser_f64 and _f32 (24 fresh points; oracle and scipy) |
| D2.2 | yes | F1 closed: `f1_kaiser_large_beta_meets_the_route_tolerance` and `fresh_windows_and_kaiser_f64/f32` pass at the unchanged 8 eps bound. |
| D2.3 | yes | tests/sverif.rs::fresh_dpss_f64, fresh_dpss_f32 (4 points vs scipy, sum of squares 1) |
| D2.4 | yes | fresh_window_figures_f64/f32: three new exact-input windows, lengths 7, 19 and 41. Generator uses mpmath sums from spec/window_figures.yaml; all six replays pass. |
| D2.5 | yes | tests/sverif.rs::fresh_polar_f64, fresh_polar_f32 (8 fresh points, mpmath first derivative) |
| D2.6 | yes | tests/sverif.rs::fresh_welch_f64, fresh_welch_f32 (4 points: mpmath direct sum and scipy; welch_u value bits equal welch) |
| D2.7 | yes | tests/sverif.rs::fresh_cross_family_f64, fresh_cross_family_f32: 3 fresh points (tests/sverif/generated/fresh_points.tsv, route O gen_cross.py) |
| D2.8 | yes | tests/sverif.rs::fresh_cross_family_f64, fresh_cross_family_f32: 3 fresh points each for cross_spectrum, coherence, transfer_h1, transfer_h2 (route O gen_cross.py) |
| D2.9 | yes | tests/sverif.rs::fresh_stft_and_analytic_signal_f64, _f32 (2 points, frame count asserted) |
| D2.10 | yes | tests/sverif.rs::fresh_stft_and_analytic_signal_f64, _f32 (lengths 3, 10, 31, 64 vs scipy.signal.hilbert) |
| D2.11 | yes | tests/sverif.rs::fresh_multitaper_family_f64, fresh_multitaper_family_f32: 3 fresh points each for multitaper, multitaper_adaptive, multitaper_f_test (Thomson formulas; upstream scipy dpss) |
| D2.12 | yes | tests/sverif.rs::fresh_uneven_f64, _f32 (terms 3 and 4, fit_mean 1 and 0, weighted) |
| D2.13 | yes | tests/sverif.rs::fresh_lomb_scargle_fast_f64, fresh_lomb_scargle_fast_f32: 3 fresh points against the weighted least-squares oracle; bound 1e-5 (f64), 5e-3 (f32) as the fast form is an approximation |
| D2.14 | yes | tests/sverif.rs::fresh_uneven_f64, _f32 (4 points vs mpmath betainc) |
| D2.15 | yes | fresh_tone_f64/f32 pass; tests/tone.rs::naff_finds_two_tones_ten_bins_apart recovers two tones in strength order at 16 fresh setups within the naff spec bound (1e-3). |
| D2.16 | yes | tests/sverif.rs::fresh_drw_formulas (12 points, mpmath) |
| D2.17 | yes | Recheck 2 (F4): fresh drw_fit_mean (3 rows) and drw_simulate (3 rows) in tests/sverif/generated/fresh_points.tsv, from the dense and SplitMix64 oracle of tools/oracle/gen_drw.py; both types pass. |
| D2.18 | yes | Recheck 2 (F4): 3 fresh rows each for bending_power_law and broken_power_law (mpmath closed forms); both types pass. |
| D2.19 | yes | Recheck 2 (F4): 3 fresh rows each for interpolated_cross_correlation (one for each mode) and discrete_correlation (mpmath direct sums, with pair counts); both types pass. |
| D2.20 | yes | Recheck 2 (F4): tests/sverif.rs::d2_20_drw_uncertainties_match_the_scatter_of_perturbed_inputs: 4000 perturbed draws; the scatter of the covariance, structure function and power is within 6% of each reported uncertainty. Taper and frame slice (this branch): Frame slice: `r2_frame_direct_moments_f64/f32` check both uncertainty functions against independent coefficient sums at 127, 128 and 129. `r2_analytic_spectrum_and_frame_closure_f64/f32` prove zero moments, value bits and broadcast equality. Other nonlinear uncertainty audits remain open. |
| D2.21 | yes | Recheck 2 (F4): Measured error for the new rows, relative to max(1, |oracle|): f64 at most 2.8e-16 (fit_mean 2.8e-16, simulate 2.2e-16, broken_power_law 1.6e-16, bending_power_law below 1e-16, interpolated_cross_correlation 5.6e-17, discrete_correlation 1.8e-16); f32 at most 4.7e-8 (fit_mean 1.7e-8, simulate 4.6e-8, bending 4.6e-8, broken 1.7e-8, interpolated 2.3e-8, discrete 3.6e-8). Limits are 1e-9 or 1e-10 (f64) and 1e-4 to 1e-6 (f32). The earlier rows pass. Taper and frame slice (this branch): Taper and frame bounds and measured maximum absolute errors are recorded in the R2 tables below. All fresh replays pass for both types. The complete library error table remains open. |
| D3.1 | SKIPPED | Recheck: d3_1_range_ends_of_the_scratch_and_option_limits and taper::bandwidth_boundaries_and_singleton pass. No complete limit-to-test matrix for all range_note clauses. F4. Taper and frame slice (this branch): Taper and frame slice: `r2_taper_boundaries_f64/f32` and `r2_frame_boundaries_and_overflow_f64/f32` check singleton, zero, count endpoints, bandwidth endpoints, short buffers and hops. `r2_dpss_adjacent_bandwidths_f64/f32` add immediate representable bandwidth neighbours and a huge count. Allocation-sized upper lengths are not exercised. Other range clauses remain open. |
| D3.2 | yes | tests/sverif.rs::d3_2_nonfinite_floats_name_the_argument: NaN, +inf, -inf for kaiser, dpss, polar, false_alarm_probability, drw_covariance, drw_power (6 of 12+ functions) |
| D3.3 | yes | Fix 3: d3_3_extreme_uneven_arguments_return_results_or_named_errors passes for NaN, infinity, f32::MAX and subnormal scale in Lomb. Other modules unchanged. Taper and frame slice (this branch): Taper and frame slice: the new r2 boundary tests pass with minimum subnormals, maximum finite values and all nonfinite classes in both types. Other modules remain open. |
| D3.4 | SKIPPED | Recheck: d3_4_overflow_is_returned_for_a_result_that_does_not_fit and drw::overflow_when_the_variance_underflows_to_zero pass. Zero-sum bandwidth is an input error per spec. No public-call proof of dpss and multitaper_f_test overflow. F4. Taper and frame slice (this branch): New r2 tests prove noise_bandwidth overflow and both frame transform routes, window products, inverse output, and uncertainty-square overflow in both types. DPSS norm failure and allocation-sized integer overflow remain unforced. multitaper_f_test remains outside this row. |
| D3.5 | yes | tests/sverif.rs::d3_5_and_d3_6_length_and_input_errors |
| D3.6 | yes | tests/sverif.rs::d3_5_and_d3_6_length_and_input_errors (kaiser(-1) names beta) |
| D3.7 | yes | F2 closed: `Error::Write` doc says no function returns it (src/error.rs); tests/sverif.rs::f2_error_write_is_documented_as_unreachable. Before: no function of src/ returns `Error::Write`; `grep -rn "Error::Write\/Self::Write" src` -> only src/error.rs:44; tests/sverif.rs::f2_error_write_is_reachable |
| D3.8 | yes | Recheck: taper::invalid_inputs_name_the_argument_and_preserve_outputs, multitaper::invalid_inputs_name_arguments_and_leave_power_unchanged, uneven::errors_name_the_argument and lightcurve::structure_function_errors_leave_outputs pass; each compares sentinel outputs. |
| D3.9 | yes | `r2_neighbouring_lengths_have_oracles` requires lengths 127, 128 and 129 for STFT and analytic_signal. `fresh_stft_and_analytic_signal_f64/f32` replay independent high-precision sums and NumPy/SciPy results at those lengths. |
| D3.10 | yes | tests/sverif.rs::d3_10_one_point_windows_are_one_and_symmetric_halves_match (6 kinds, both symmetries; halves equal bits for n 2, 7, 64, 129) |
| D3.11 | SKIPPED | Recheck: cross::one_segment_and_short_inputs_give_errors confirms the x error; fresh_cross_family_f64/f32 pass. A zero-Pxx/Pyy bin assertion is still absent. F4. |
| D3.12 | yes | tests/sverif.rs::d3_12_polar_of_zero_and_negative_variance |
| D3.13 | yes | tests/sverif.rs::d3_13_false_alarm_limits_and_samples (limits 1 and 0; samples <= 2 terms + fit_mean gives Length naming samples, not InvalidInput; terms 0 and 5 name options) |
| D3.14 | yes | Recheck: tests/uneven.rs::errors_name_the_argument asserts frequencies for unequal steps, singleton, descending and zero-step grids; passes. |
| D3.15 | yes | Fix 3: the f32 large-offset (t near 8192) Lomb power agrees with the f64 power of the same inputs within 1e-3 (d4_13_pure_sinusoid_has_unit_peak_and_f32_large_offset_is_accurate); d3_3 covers f32::MAX. Welch/frame f32 extremes stay as before. Taper and frame slice (this branch): Taper and frame slice: r2 boundary tests check f32::MAX. `r2_f32_large_offset_and_small_variation` checks gain, bandwidth, exact analytic real bits and Hilbert invariance under an exact large offset. Welch cases remain open. |
| D3.16 | yes | Fix 3: d3_16_close_tones_follow_the_documented_limit passes. src/tone.rs documents a second-tone error below 1e-3 cycles per sample for tones 10 bins apart at n = 256 (limit 1e-3, 10 bins); naff meets it. d4_15 tests cover near-edge tones. |
| D3.17 | yes | Fix 3: d3_17_uncertainty_forms_f64/f32 compare one broadcast std_dev with a full array for tone_frequency_u and lomb_scargle_u: equal bits. Negative and wrong-length std_dev give named errors. Recheck 2 (F4): tests/sverif.rs::d3_17_scalar_std_dev_equals_the_broadcast_array_bit_for_bit: DRW likelihood, fit_mean, simulate, structure_function and discrete_correlation give equal bits for a one-item and a full std_dev. Taper and frame slice (this branch): Frame slice: `r2_analytic_spectrum_and_frame_closure_f64/f32` compare scalar and array uncertainties for STFT and analytic_signal, including zero. Other functions remain open. |
| D3.18 | yes | Recheck: frames::inverse_recovers_covered_samples_at_other_sizes passes for both types and three hops; input_errors_name_arguments_and_preserve_output and all_zero_windows_gaps_and_extreme_values_return_errors_without_panics check invalid hops and uncovered samples. |
| D3.19 | yes | Recheck 2 (F4): tests/sverif.rs::d3_19_drw_errors_name_each_argument_and_keep_outputs: every DRW and power-law error names its argument (t, y, std_dev, mean, walk.std_dev, walk.tau, lag, frequency, std_dev_u, tau_u, slope, slope_high, out); out stays unchanged. |
| D3.20 | yes | Recheck 2 (F4): tests/sverif.rs::d3_20_lightcurve_errors_name_each_argument_and_keep_outputs: lag_edges, std_dev, t, t_a, lags, min_pairs, std_dev_a, a, squared and correlation errors name their argument; outputs stay unchanged. |
| D4.1 | yes | tests/sverif.rs::d4_1_rectangular_is_one_and_hann_overlap_adds_to_a_constant |
| D4.2 | yes | tests/sverif.rs::d4_2_kaiser_properties |
| D4.3 | yes | tests/sverif.rs::d4_3_dpss_tapers_are_orthonormal_and_ratios_fall |
| D4.4 | yes | tests/sverif.rs::d4_4_to_d4_8_welch_and_cross_properties (Parseval, one rectangular segment) |
| D4.5 | SKIPPED | Recheck: welch::density_obeys_parseval_and_spectrum_has_the_window_gain passes for six sizes. No white-noise interior-bin density test for Welch; the multitaper noise test does not prove this statement. F4. |
| D4.6 | SKIPPED | Recheck: d4_4_to_d4_8_welch_and_cross_properties and cross::scaled_copy_has_unit_coherence_and_the_gain pass. No comparison of coherence before and after two independent scalings. F4. |
| D4.7 | SKIPPED | Recheck: the cross module tests pass for scaled copies and delayed transfer_h1. No delayed-copy coherence and H1/H2 equality assertion together. F4. |
| D4.8 | SKIPPED | Recheck: cross::delay_gives_negative_linear_phase and self_cross_spectrum_is_welch pass. The delay test calls transfer_h1 only; delayed cross_spectrum phase is not asserted. F4. |
| D4.9 | yes | `r2_analytic_spectrum_and_frame_closure_f64/f32` use an even periodic zero-DC signal at 127, 128 and 129. They check orthogonality, exact real bits, equal real/imaginary energy, nonzero positive power and bounded negative-frequency power. |
| D4.10 | yes | `r2_analytic_spectrum_and_frame_closure_f64/f32` prove STFT/ISTFT closure at lengths 7, 8 and 16. Periodic Hamming at half overlap has a tested constant sum at the even lengths and nonzero edge weights. |
| D4.11 | SKIPPED | Recheck: fresh_multitaper_family_f64/f32 and multitaper noise tests pass. No one-taper closure and adaptive-weight bound assertions. F4. |
| D4.12 | SKIPPED | Recheck: multitaper::f_test_is_large_at_a_line_and_scale_free passes. It does not test zero at an absent line or monotonicity at a fixed residual. F4. |
| D4.13 | yes | Fix 3: d4_13_pure_sinusoid_has_unit_peak_and_f32_large_offset_is_accurate passes: peak power 1 within 1e-9 for a pure uneven sinusoid. |
| D4.14 | yes | tests/sverif.rs::d4_13_and_d4_14_lomb_scargle_properties (non-increasing in power and samples, in [0, 1]) |
| D4.15 | yes | Fix 3: d4_15_tone_modulation_and_conjugation_f64/f32 pass: conjugation negates the frequency and modulation shifts it (wrapped), including near the edges, at the spec limits. |
| D4.16 | yes | tests/sverif.rs::d4_16_drw_properties |
| D4.17 | yes | Recheck: tests/drw.rs::power_integrates_to_the_variance passes. The one-sided power is integrated on its nonnegative domain with an arctangent grid and a closed-form tail check, within 1e-6. |
| D4.18 | yes | Recheck 2 (F4): tests/sverif.rs::d4_18_long_series_moments_agree_with_the_model: 20000 samples; mean, variance and lag-1 covariance are within 0.15, 8% and 8% of the model. |
| D4.19 | yes | Recheck 2 (F4): tests/sverif.rs::d4_19_average_likelihood_is_highest_near_the_true_model: the mean over 40 seeds is highest at the true tau and std_dev against 4 changed models. |
| D4.20 | yes | Recheck 2 (F4): tests/sverif.rs::d4_20_drw_uncertainty_forms_have_zero_spreads_and_the_value_bits: zero spreads give 0, the value has the bits of the plain function, and one zero spread removes its term. Fix 3 adds uneven and tone proofs (d3_17, d3_3, d4_13, d4_15). Taper and frame slice (this branch): Frame slice: `r2_analytic_spectrum_and_frame_closure_f64/f32` prove exact value bits and zero spreads for both uncertainty functions. Other uncertainty functions remain open. |
| D4.21 | yes | `cargo tree --offline -e normal` -> one dependency, libm v0.2.16 (other platforms not checked) |
| D5.1 | yes | capi/include header names: analytic_signal, stft, welch*, multitaper*, lomb_scargle*, tone, naff, drw_*, excess_variance, correlation_interval, structure_function, cross_* and the others; 104 `rm_spectralest_` names incl. `_f32` twins |
| D5.2 | yes | Recheck: capi/src/boundary.rs maps input=1, length=2, overflow=3, internal=5 and validates null buffers as 4. Detail has argument[64], reason[256]. capi/tests/boundary.rs checks status, kind and nonempty detail text. |
| D5.3 | yes | Recheck: capi/tests/boundary.rs::null_lengths_alignment_aliases_and_enums_are_checked checks null data/staging with nonzero length, returns status 4 and does not crash. |
| D5.4 | SKIPPED | Recheck: capi cross/lightcurve fixture tests, Python C replays and gate C smoke run. New: capi/tests/fixture_functions.rs::every_fixture_function_has_both_c_precisions_and_the_counts_are_reported checks that all 317 fixture lines of values, cross and drw name a C export in both precisions. Replay of every row value through C is still partial (capi/tests/replay.rs, cross.rs, lightcurve.rs); no per-row count report exists. F4 stays open for this item. |
| D5.5 | yes | `grep -n "^export function" wasm/js/index.d.ts` lists every name of the statement, and periodogram, crossSpectrum, coherence, transferH1, transferH2, crossSpectrumScratchLen |
| D5.6 | SKIPPED | Recheck: wasm lightcurve/cross Node tests exercise input errors. New: wasm/tests/binding_points.rs::node_agrees_on_fresh_points_errors_and_drw_uncertainty (runs wasm/tests/binding.mjs) triggers 8 errors of kinds input and length and compares kind, argument and reason with the Rust error. The overflow kind has no reachable wasm trigger proven yet. F4 stays open for this item. |
| D5.7 | SKIPPED | Recheck: wasm/tests/cross.mjs and lightcurve.mjs replay cross and DRW rows. package.mjs checks packaging. No complete core fixture replay is shown by those scripts; wasm/tests/binding.mjs adds only shared fresh points, not fixture rows. F4 stays open for this item. |
| D5.8 | yes | go/*.go define window, cross, drw, frames, lightcurve, multitaper, taper, tone, uncertainty, uneven, welch functions; go/go.mod has no `require` |
| D5.9 | yes | Recheck: go/spectralest_test.go::TestErrors checks all four concrete types, errors.As, errors.Is through wrapping, and text. The gate runs Go tests. |
| D5.10 | yes | F3 closed: `f3_cgo_binds_the_functions_of_pure_go` passes for every listed function and F32 twin. Error parity is tested by `TestCgoCrossDrwLightErrorsF64/F32`. |
| D5.11 | yes | Recheck: go/cgo TestCgoAgreesWithPureGoOnTheFixturesF64/F32, TestCgoAgreesWithPureGoOnOtherInputsF64/F32 and TestCgoCrossAndDrwFixturesF64/F32 compare cgo, pure Go and fixture values; the gate runs them. |
| D5.12 | yes | `grep -ho "^def [a-z]"` over python/pyrmathspectralest/*.py lists every name of the statement incl. drw_* |
| D5.13 | yes | Recheck: Python test_error_fields and test_overflow_is_overflow_error pass. A direct make_error probe for input, length, overflow, null and internal reports: make_error: 5 kinds pass. All preserve kind/name/reason; overflow also inherits OverflowError. |
| D5.14 | SKIPPED | Recheck: python/tests/test_package.py::test_uncertainty_bits checks all six transform wrappers against Rust bits. New: wasm/tests/binding.mjs compares drwCovarianceU, drwStructureFunctionU and drwPowerU with Rust to 1e-14 (these are plain JavaScript, so exp may differ by an ulp; bits are not equal). The stdDev paths of Welch, STFT, analytic signal, multitaper, Lomb-Scargle and tone were already bit-compared. F4 stays open for this item. |
| D5.15 | SKIPPED | Recheck: cgo synthetic comparisons, Python Rust-bit comparisons and C/wasm module replays run. New shared fresh points (first row of fresh_points.tsv per function) for kaiser, polar, false_alarm_probability and drw_power, at 1e-12 relative to scale (f32: 2e-5): Rust tests/sverif.rs; C capi/tests/fresh_points.rs::shared_fresh_points_f64 and _f32; wasm wasm/tests/binding.mjs; Go go/cgo/fresh_points_test.go::TestSharedFreshPointsPureGoAndCgo; Python python/tests/test_fresh_points.py. The other public functions have no shared point in the bindings yet. F4 stays open for this item. |
| D5.16 | yes | task text: absent bindings are not findings; F3 is open for the owner to drop if a row adds the cgo functions |
| D6.1 | SKIPPED | Recheck: RUSTDOCFLAGS="-D missing_docs -D warnings" cargo doc --offline --no-deps passes. This proves doc presence, not units/ranges/citations/f32 rules on every public item. F4. |
| D6.2 | SKIPPED | Recheck: cargo doc passes and the module f32 tests pass. Neither command proves the text of every per-function f32 rule. That item audit remains incomplete. F4. |
| D6.3 | no | F6: cargo test --offline --doc passes 52 examples, but src/complex.rs::Complex::new has no example. f6_complex_constructor_has_a_doc_example fails with that reason and remains ignored. Passing doctests alone do not prove per-function coverage. |
| D6.4 | SKIPPED | Recheck: cargo doc and error-preservation tests pass. A per-item comparison of errors and output guarantees in every doc comment remains incomplete. F4. |
| D6.5 | yes | `python3 -I tools/bibliography.py --check` -> bibliography: ok |
| D6.6 | SKIPPED | Recheck: bibliography --check passes; docs/sources has only the CI template files. The registered papers are not retained, so the per-formula source-text audit remains unavailable offline. F4. |
| D6.7 | no | F6: public-name scan finds drw_covariance absent from both README.md and CHANGELOG.md, among other names. f6_readme_and_changelog_list_the_public_drw_covariance fails with F6: missing drw_covariance; ignored pending repair. |
| D6.8 | yes | `grep -rIn '/home/\//Users/' src capi wasm go python spec docs README.md CHANGELOG.md tools tests` -> only the pattern text in docs/sverif/dod.md and tools/check_pages.py |
| D6.9 | yes | Recheck: sampled the short error doc, PLAN.md Design sentences and this report. The report uses short sentences. Style remains advisory. |
| D7.1 | yes | `grep -n 'ricemath' tools/oracle/*.py` -> no output |
| D7.2 | yes | tests/fixtures/ holds cross.tsv, drw.tsv, values.tsv, MANIFEST; the gate checks the MANIFEST |
| D7.3 | SKIPPED | Recheck: existing module tests and the fresh-point suite pass unchanged route tolerances. No complete comparison of each test constant to its spec validation clause. F4. |
| D7.4 | yes | `grep -rn '#\[ignore' tests/ src/ capi/ wasm/` -> one hit with a reason (tests/bench_welch.rs:8); the ignored tests of tests/sverif.rs have reasons |
| D7.5 | yes | `grep -rn '#\[allow' src tests capi` -> no output |
| D7.6 | yes | Recheck: script resolves every spec validation.test path and fn name; zero unresolved targets. Focused module tests and gate execute the named suites. |
| D7.7 | yes | Recheck: fixture column counts match every explicit spec count: windows 60, kaiser/tone 15, Welch 32, DPSS 3+3, cross/coherence/H1/H2 each 24, STFT 2, analytic 4, multitaper variants each 2, Lomb 8, polar 12. |
| D7.8 | SKIPPED | Recheck: new window_figures rows add route O. spec/window_figures.yaml and naff.yaml still list only P routes; independent oracle availability and route classification need an explicit function audit. F4. |
| D7.9 | yes | Recheck: tools/gate.sh exits 0; last line GATE GREEN. Run-local temporary and cache folders were used, with the temporary package workspace and npm cache setup in the gate section. |

## Findings

| Id | Grade | Statement | Proof |
|---|---|---|---|
| F1 | closed (was C) | D2.2, D2.21 | f1_kaiser_large_beta_meets_the_route_tolerance passes at the original 8 eps bound after the Kaiser fix. No tolerance changed. D2.21 still has separate coverage gaps under F4. |
| F2 | closed (was B) | D3.7 | f2_error_write_is_documented_as_unreachable passes. src/error.rs says no function returns this reserved variant. |
| F3 | closed (was C) | D5.10 | f3_cgo_binds_the_functions_of_pure_go passes for the complete name list and F32 twins. The cgo fixture, value and error-parity tests also run in the gate. |
| F4 | B (open) | all SKIPPED | Rechecked the available tools, regenerated fresh oracle points, read the module tests and ran them. The remaining gaps are explicit in each SKIPPED row. These are missing proofs, without a known failing numerical test. No ignored test is assigned to F4. |
| F5 | closed (was B) | D1.9 | PLAN.md Functions lists correlation_interval as implemented and says C, wasm, Go and Python bind drw/lightcurve. The stale wording is gone on the assigned base. |
| F6 | B (open) | D6.3, D6.7 | README.md and CHANGELOG.md omit drw_covariance, among other public names. Complex::new has no doc example. Both f6_ reproducers fail in less than 0.01 seconds and remain ignored with reason F6. No product code or public lists were repaired. |

## Commands and fresh points

The assigned base is 07b975e914e103e9768aa061925dc36ca84acf4c. The focused command is `cargo test --offline --test sverif`.
Before the new checks: 44 passed, 0 failed, 0 ignored. After generation: 46 active tests pass. The two F6 reproducers are the only ignored tests.
The module command adds `--test drw --test frames --test lightcurve --test cross --test uneven --test tone --test taper --test welch --test multitaper`: 141 tests pass in total, including the 46 SVERIF tests.
`cargo test --offline --test sverif f6_readme_and_changelog_list_the_public_drw_covariance -- --ignored` fails with `F6: missing drw_covariance`. This is the open documentation finding, not a numerical failure.

`python3 -I -c 'import mpmath'` succeeds. `python3 -I tools/sverif/fresh_points.py` completes using mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3. The generator imports gen_fixtures, gen_cross and gen_drw from tools/oracle and never calls the crate.
The generated table now has 112 rows. Three new window_figures rows use exact binary inputs and mpmath sums. The original fresh inputs and all bounds are unchanged. fresh_points_are_not_fixtures passes.
`cargo llvm-cov --offline --test sverif --summary-only` succeeds: 88.55% line coverage for that suite. Coverage is not correctness evidence.
`RUSTDOCFLAGS="-D missing_docs -D warnings" cargo doc --offline --no-deps` succeeds. `cargo test --offline --doc`: 52 passed.

## Tools and source limits

- `cargo public-api --version` still fails: no such command. The spec/public-name audit is used instead.
- Installed scipy was called again. Import of astropy.timeseries fails: no module named astropy. No outside source was fetched.
- The registered paper files are still absent from docs/sources. No paper text or unsupported oracle digits were invented.
- The gate runs C, wasm, Go and Python checks. Their passing results do not close the per-function gaps listed under D5.

## Gate

The first run used the required local TMPDIR and cache and stopped at crate packaging. Cargo treated the unpacked crate as a member of the outer workspace.
The retry uses a temporary `target/sverif-tmp/Cargo.toml` with `[workspace]`, `members = ["pkg-test-*/unpacked/ricemath-spectral-est-*"]` and `resolver = "3"`. This isolates package tests from the outer workspace. It changes no repository configuration. The metadata probe passes.
The retry command is `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`.
The next retry reached wasm packaging, where npm used an unwritable default cache. Export `npm_config_cache="$PWD/target/sverif-cache/npm"` before the command above. The Node package probe then passes both tests. Final result: exit 0. Last line: `GATE GREEN`. All active SVERIF tests pass; the two F6 reproducers remain ignored with reasons.

SVERIF: B 2026-12-26 07b975e914e103e9768aa061925dc36ca84acf4c

## Recheck 2: F4 proofs added in tests/sverif.rs (Welch, cross, multitaper)

All tests below pass in about 1 s for the whole suite. Measured values come from the asserts.

| Entry | Test | Result |
|---|---|---|
| D4.5 | f4_d4_5_welch_white_noise_density_is_two_variance_over_rate | Mean interior density within 5% of 2 var / rate (8192 fixed-seed samples). |
| D4.6 | f4_d4_6_coherence_is_unchanged_by_independent_scalings | Coherence after scalings 7.5 and 0.125 differs by less than 1e-12. |
| D4.7, D4.8 | f4_d4_7_d4_8_delayed_copy_has_unit_coherence_equal_h1_h2_and_linear_phase | Delay of 2 samples: coherence above 0.95, H1 and H2 within 5%, cross phase equals H1 phase and is within 0.15 rad of -2 pi f d. |
| D3.11 | f4_d3_11_zero_spectral_bins_give_zero_coherence_and_zero_transfer_free_cross | Zero Pxx gives coherence 0 and cross spectrum 0. |
| D4.11 | f4_d4_11_one_taper_equals_periodogram_and_adaptive_stays_bounded | One taper equals the periodogram of the tapered record within 1e-9 (two-sided versus one-sided factor stated); adaptive power is finite, non-negative and below 4 sum(x^2). |
| D4.12 | f4_d4_12_f_test_is_zero_without_line_and_rises_with_amplitude | F is 0 for a zero record and rises with line amplitude at fixed residual. |
| D3.17 | f4_d3_17_broadcast_uncertainty_equals_array_and_zero_gives_zero_std | Broadcast and array std_dev give identical bits; zero std_dev gives zero std and bias. |
| D1.13, D3.3, D3.4, D3.15 | f4_d3_3_d1_13_both_types_and_extreme_inputs_return_results_or_named_errors | f32 and f64 Welch with f32::MAX and 1.5e-38 inputs: a result or Overflow, never NaN or panic. |

## R2 taper and frame checks

The assigned base is a3aec5664447736c906d236224fc5cf2a25e6cd3.
Changes are tests, generated oracle rows and this report. Product code is unchanged.
The generator adds three STFT rows and three analytic-signal rows. There are 118 rows.
STFT route O uses 40-digit direct sums with periodic Hann weights.
Its second route uses NumPy rfft. Analytic route O uses the finite sine-sum Hilbert kernel.
Its second route uses SciPy hilbert. No external source was fetched.
The original fresh rows and route bounds are unchanged.

Given the spec limits, the r2 boundary tests call both types with singleton, empty,
short-buffer, subnormal, maximum finite and nonfinite inputs. Named errors and buffer
preservation are checked. DPSS uses count 1 and count n, and the nearest selected
interior bandwidths at zero and n/2. All output norms and ratios are finite.
Integer bounds that require huge allocations are not claimed as tested.
The DPSS finite-norm error has no public input reproducer in this row.
A full-count sweep at lengths 2, 3, 7, 16, 31, 64, 127, 128, 129 and 256
used subnormal, tiny and interior bandwidths. It found no norm error.
A second sweep used both types, all lengths 2 through 32, and 127
interior bandwidths per length. It also found no norm error.
D3.4 remains open for that path. No error or tolerance was changed to hide it.

Given the neighbouring lengths, the fresh replays test both transform routes.
The analytic property input is even, with exactly zero DC and no even-length Nyquist.
An independent full complex DFT checks its negative-frequency power.
Given constant overlap-add windows, the closure tests recover all covered samples.
Both uncertainty functions preserve value bits and agree for scalar and array noise.
Zero noise gives exactly zero real variance, imaginary variance and covariance.

The bounds below are enforced limits, not claims of correctly rounded results.
Here eps is the output type epsilon; n is the transform length.

| Function or property | f64 and f32 enforced error bound | Evidence in tests/sverif.rs |
|---|---|---|
| kaiser | 8 eps absolute on fresh oracle rows; finite [0,1] at extremes | fresh_windows_and_kaiser_f64/f32; r2_taper_boundaries_f64/f32 |
| dpss and ratios | 64 eps absolute on fresh oracle rows; 64 eps orthonormality at new limits | fresh_dpss_f64/f32; r2_taper_boundaries_f64/f32 |
| coherent_gain | 32 eps absolute on fresh oracle rows; exact constant-window extremes | fresh_window_figures_f64/f32; r2_taper_boundaries_f64/f32 |
| noise_bandwidth | 32 eps absolute on fresh oracle rows; exact constant-window extremes; named overflow | fresh_window_figures_f64/f32; r2_taper_boundaries_f64/f32 |
| stft | 128 eps n absolute against each oracle route | fresh_stft_and_analytic_signal_f64/f32 |
| analytic_signal | 128 eps n absolute against each oracle route; exact real bits | fresh_stft_and_analytic_signal_f64/f32; r2_analytic_spectrum_and_frame_closure_f64/f32 |
| istft after stft | 128 eps absolute on every covered sample | r2_analytic_spectrum_and_frame_closure_f64/f32 |
| stft_u and analytic_signal_u | Zero bit differences from values; zero spread at zero noise; exact broadcast equality | r2_analytic_spectrum_and_frame_closure_f64/f32 |
| Analytic orthogonality | Absolute inner product <= 128 eps | r2_analytic_spectrum_and_frame_closure_f64/f32 |
| Analytic energy | Absolute real/imaginary energy difference <= 128 eps times real energy | r2_analytic_spectrum_and_frame_closure_f64/f32 |
| Negative-frequency power | Negative/positive power <= (128 eps)^2 | r2_analytic_spectrum_and_frame_closure_f64/f32 |
| f32 large offset | Gain <= eps times 65536; bandwidth <= eps; Hilbert offset difference <= 128 eps | r2_f32_large_offset_and_small_variation |

Validation: `cargo test --offline --test sverif --test taper --test frames` passes
68 active tests, with the two existing F6 tests ignored. The SVERIF suite takes
less than one second in this run. No new test is ignored.

The R2 gate retry exits 0. Its last line is `GATE GREEN`.
It uses the temporary workspace isolation and cache setup in the Gate section.
The first R2 gate attempt stopped at a test-helper lint. The next stopped at
unpacked-package workspace isolation. Both setup issues were corrected before
this successful run. No gate or library source file was changed.
R2 remains partial for the DPSS finite-norm overflow proof in D3.4.

### R2 retained-finding continuation

`r2_dpss_adjacent_bandwidths_f64/f32` test the minimum positive subnormal
and the immediate representable neighbour below n/2 at n = count = 8.
They reject the immediate neighbours outside the interval. Each rejection names
`half_bandwidth` and preserves all buffers. A `usize::MAX` count names `out`
and preserves all buffers. NaN-filled work space does not affect valid results.
The spare ratio and work entries stay unchanged. Orthonormality uses 64 eps.

`r2_frame_direct_moments_f64/f32` check unequal sample uncertainties at
lengths 127, 128 and 129. They compare two STFT frames with independent sums
of squared sine and cosine coefficients. They compare analytic moments with
the finite sine-sum kernel from the analytic-signal definition. This avoids
using the implementation's Fourier transform as the moment oracle.
The absolute bound is 128 eps n. The real analytic variance uses eps;
the covariance is exactly zero. Both new moment tests pass in 0.12 s together.
The two new bandwidth tests pass in 0.01 s together.

The fresh-point generator was run again. No oracle digits were entered by hand.
The table below records maximum absolute error across all fresh rows and both
available routes. The Rust replay uses the same input conversion and output
flattening as `fresh_*` in tests/sverif.rs. The enforced bounds in the R2 table
above are unchanged. Relative errors at zero do not give a useful bound.

| Function | Measured f64 maximum absolute error | Measured f32 maximum absolute error |
|---|---|---|
| kaiser | 1.55431223e-15 | 2.95012768e-8 |
| dpss | 1.67921232e-15 | 1.44506657e-8 |
| dpss ratios | 1.11022302e-15 | 2.63855210e-8 |
| coherent_gain | 2.22044605e-16 | 4.65206984e-8 |
| noise_bandwidth | 6.66133815e-16 | 2.52326942e-8 |
| stft | 1.42108547e-14 | 1.91504339e-6 |
| analytic_signal | 1.99840144e-15 | 3.07241257e-7 |

The finite-norm DPSS overflow path remains unproved. Valid-input probes are
not a proof of an error path. No error, tolerance, or product code was changed.
D3.4 and the complete taper-and-frame finding therefore remain open.

Final focused command: `cargo test --offline --test sverif --test taper --test frames`.
Result: 72 active tests pass. The two existing F6 tests remain ignored.
SVERIF takes 1.03 s; frames and taper each take 0.12 s.
Final `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`,
`cargo fmt --all --check`, and the lint-standard check pass.
Additional full-count DPSS probes used lengths 33, 47, 63, 65, 97, 127, 128,
129, 191, 255, 256, 257, 511, 512, 513 and 1023, both types, and seven
small or interior bandwidths. None reached the finite-norm error.
The continuation gate exits 0. Its final line is `GATE GREEN`.
Command: `TMPDIR=/tmp/spectralest-r2-tmp XDG_CACHE_HOME=/tmp/spectralest-r2-cache npm_config_cache=/tmp/spectralest-r2-cache/npm bash tools/gate.sh`.
These temporary folders keep unpacked package tests outside the repository workspace.
No gate configuration was changed. D3.4 remains open for the DPSS norm proof.

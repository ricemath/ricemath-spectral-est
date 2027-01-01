# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Recheck 2, 2026-12-27, base 0a90b0a2c15df86aa18d2d8eec98825a02b6bd42. Grade: **B**.
F1, F2, F3, F5 and F6 are closed. The current repair status is below.
F4 still needs the complete D5.15 cross-interface fresh-point matrix.
The statement table gives the current result. Later R2 sections retain historical evidence.

Historical recheck. Base commit 07b975e914e103e9768aa061925dc36ca84acf4c. Date 2026-12-26. Recheck 1. Grade: **B**. F1, F2, F3 and F5 are closed. F4 and F6 remain open at B.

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
| D1.17 | yes | R2-6 upstream exclusion table names every selected upstream function and every installed public window name, with its API route or scope reason. |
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
| D3.1 | yes (resource limits recorded) | R3 range-note matrix maps all 23 spec files to active tests and reachability limits. Both types run the new boundary checks. Large-array endpoints are subject to L1 and L2; they are not claimed as directly tested. |
| D3.2 | yes | tests/sverif.rs::d3_2_nonfinite_floats_name_the_argument: NaN, +inf, -inf for kaiser, dpss, polar, false_alarm_probability, drw_covariance, drw_power (6 of 12+ functions) |
| D3.3 | yes | Fix 3: d3_3_extreme_uneven_arguments_return_results_or_named_errors passes for NaN, infinity, f32::MAX and subnormal scale in Lomb. Other modules unchanged. Taper and frame slice (this branch): Taper and frame slice: the new r2 boundary tests pass with minimum subnormals, maximum finite values and all nonfinite classes in both types. Other modules remain open. |
| D3.4 | yes | R3: r3_dpss_finite_norm_overflow_f64 reaches the norm guard through a valid public call. r3_residual_free_f_test_f64/f32 prove exact zero-residual line Overflow. The f32 precision limit of the DPSS witness is tested and stated below. |
| D3.5 | yes | tests/sverif.rs::d3_5_and_d3_6_length_and_input_errors |
| D3.6 | yes | tests/sverif.rs::d3_5_and_d3_6_length_and_input_errors (kaiser(-1) names beta) |
| D3.7 | yes | F2 closed: `Error::Write` doc says no function returns it (src/error.rs); tests/sverif.rs::f2_error_write_is_documented_as_unreachable. Before: no function of src/ returns `Error::Write`; `grep -rn "Error::Write\/Self::Write" src` -> only src/error.rs:44; tests/sverif.rs::f2_error_write_is_reachable |
| D3.8 | yes | Recheck: taper::invalid_inputs_name_the_argument_and_preserve_outputs, multitaper::invalid_inputs_name_arguments_and_leave_power_unchanged, uneven::errors_name_the_argument and lightcurve::structure_function_errors_leave_outputs pass; each compares sentinel outputs. |
| D3.9 | yes | `r2_neighbouring_lengths_have_oracles` requires lengths 127, 128 and 129 for STFT and analytic_signal. `fresh_stft_and_analytic_signal_f64/f32` replay independent high-precision sums and NumPy/SciPy results at those lengths. |
| D3.10 | yes | tests/sverif.rs::d3_10_one_point_windows_are_one_and_symmetric_halves_match (6 kinds, both symmetries; halves equal bits for n 2, 7, 64, 129) |
| D3.11 | yes | R3: `f4_d3_11_zero_spectral_bins_give_zero_coherence_and_zero_transfer_free_cross` checks zero Pxx, zero Pyy and both, for f32 and f64. All nine bins give zero coherence and cross power. One segment gives InvalidInput naming x and preserves output. |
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
| D4.5 | yes | Recheck 2: f4_d4_5_welch_white_noise_density_is_two_variance_over_rate passes at 5% for fixed-seed noise; welch::density_obeys_parseval_and_spectrum_has_the_window_gain proves density integration. |
| D4.6 | yes | Recheck 2: f4_d4_6_coherence_is_unchanged_by_independent_scalings passes at 1e-12 for factors 7.5 and 0.125; d4_4_to_d4_8_welch_and_cross_properties proves quadratic power scaling. |
| D4.7 | yes | Recheck 2: f4_d4_7_d4_8_delayed_copy_has_unit_coherence_equal_h1_h2_and_linear_phase passes: coherence > 0.95 and H1/H2 within 5% for windowed delayed noise. cross::scaled_copy_has_unit_coherence_and_the_gain checks unit coherence for an exact scaled copy. These are finite-window bounds, not bit equality. |
| D4.8 | yes | Recheck 2: f4_d4_7_d4_8_delayed_copy_has_unit_coherence_equal_h1_h2_and_linear_phase passes: cross phase agrees with H1 within 1e-9 rad and delay phase within 0.15 rad. cross::self_cross_spectrum_is_welch proves self-cross closure. |
| D4.9 | yes | `r2_analytic_spectrum_and_frame_closure_f64/f32` use an even periodic zero-DC signal at 127, 128 and 129. They check orthogonality, exact real bits, equal real/imaginary energy, nonzero positive power and bounded negative-frequency power. |
| D4.10 | yes | `r2_analytic_spectrum_and_frame_closure_f64/f32` prove STFT/ISTFT closure at lengths 7, 8 and 16. Periodic Hamming at half overlap has a tested constant sum at the even lengths and nonzero edge weights. |
| D4.11 | yes | Repair: the normalized weights, not the raw coefficients, lie in [0, 1]. The calculation and the f32/f64 weight audit are in the repair section below. |
| D4.12 | yes | Recheck 2: f4_d4_12_f_test_is_zero_without_line_and_rises_with_amplitude passes: zero record gives zero F; increasing line amplitude at fixed residual increases F. |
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
| D5.4 | yes | Repair: capi/tests/fresh_points.rs::f32_fixture_replay replays all cross and DRW numerical fixture functions. capi/tests/cross.rs asserts zero bins in f64. capi/tests/replay.rs retains the core replay in both types. The splitmix row is generator state, not a public function. |
| D5.5 | yes | `grep -n "^export function" wasm/js/index.d.ts` lists every name of the statement, and periodogram, crossSpectrum, coherence, transferH1, transferH2, crossSpectrumScratchLen |
| D5.6 | yes (reachability limits recorded) | Repair: binding_points.rs and binding.mjs assert input, length, overflow and init, with kind, argument and nonempty reason. The repair section explains why null and internal cannot be reached through valid high-level wrapper calls. |
| D5.7 | yes | Repair: wasm/tests/cross.mjs compares every zero reference bin. replay.mjs uses the spec Kaiser bound of 8 eps. node_replays_fixtures_and_uncertainties passes all 2246 numerical comparisons. |
| D5.8 | yes | go/*.go define window, cross, drw, frames, lightcurve, multitaper, taper, tone, uncertainty, uneven, welch functions; go/go.mod has no `require` |
| D5.9 | yes | Recheck: go/spectralest_test.go::TestErrors checks all four concrete types, errors.As, errors.Is through wrapping, and text. The gate runs Go tests. |
| D5.10 | yes | F3 closed: `f3_cgo_binds_the_functions_of_pure_go` passes for every listed function and F32 twin. Error parity is tested by `TestCgoCrossDrwLightErrorsF64/F32`. |
| D5.11 | yes | Recheck: go/cgo TestCgoAgreesWithPureGoOnTheFixturesF64/F32, TestCgoAgreesWithPureGoOnOtherInputsF64/F32 and TestCgoCrossAndDrwFixturesF64/F32 compare cgo, pure Go and fixture values; the gate runs them. |
| D5.12 | yes | `grep -ho "^def [a-z]"` over python/pyrmathspectralest/*.py lists every name of the statement incl. drw_* |
| D5.13 | yes | Recheck: Python test_error_fields and test_overflow_is_overflow_error pass. A direct make_error probe for input, length, overflow, null and internal reports: make_error: 5 kinds pass. All preserve kind/name/reason; overflow also inherits OverflowError. |
| D5.14 | yes | Repair: node_replays_fixtures_and_uncertainties checks equal and adaptive multitaper uncertainty against Rust bits. multitaperFTest has no optional stdDev route or Rust _u twin; it returns a line statistic, not an uncertainty result. |
| D5.15 | incomplete | The shared-point tests cover kaiser, polar, false_alarm_probability and drw_power only. No complete cross-interface fresh-point matrix is claimed. See docs/sverif/followups.md for the remaining work. |
| D5.16 | yes | Absent bindings are outside the stated finding scope. F3 is closed by the active cgo name audit and the binding tests. |
| D6.1 | yes | R2-6 per-function matrix and contract snapshots record units, range, source/gap and errors. Public type/field/trait table records their contracts. |
| D6.2 | yes | Each public function comment now states its f32 rule. Primitive trait rules and work-buffer element types are explicit. |
| D6.3 | yes | Enabled F6 constructor check, full per-function example audit and cargo doctests. Complex::new example was already in the starting checkout. |
| D6.4 | yes | R2-6 matrix records named errors and buffer promises per function. It makes no extra work-buffer preservation promise. |
| D6.5 | yes | `python3 -I tools/bibliography.py --check` -> bibliography: ok |
| D6.6 | yes | Source/gap column resolves all 53 function registrations. The 26 missing-citation reasons remain explicit. Prior direct reads are identified; absent paper text was not re-read. |
| D6.7 | yes | f6_complete_public_names_are_listed scans all public function declarations; both README and CHANGELOG contain each name. |
| D6.8 | yes | `grep -rIn '/home/\//Users/' src capi wasm go python spec docs README.md CHANGELOG.md tools tests` -> only the pattern text in docs/sverif/dod.md and tools/check_pages.py |
| D6.9 | yes | Recheck: sampled the short error doc, PLAN.md Design sentences and this report. The report uses short sentences. Style remains advisory. |
| D7.1 | yes | `grep -n 'ricemath' tools/oracle/*.py` -> no output |
| D7.2 | yes | tests/fixtures/ holds cross.tsv, drw.tsv, values.tsv, MANIFEST; the gate checks the MANIFEST |
| D7.3 | yes | All validation clauses are listed below. Kaiser, polar and fast f64 bounds were tightened to the existing spec. No spec numeric accuracy limit was relaxed. |
| D7.4 | yes | Recheck 2: tests/sverif.rs has no ignore attribute. All 93 tests pass. tests/bench_welch.rs retains its reasoned benchmark ignore. |
| D7.5 | yes | `grep -rn '#\[allow' src tests capi` -> no output |
| D7.6 | yes | Recheck: script resolves every spec validation.test path and fn name; zero unresolved targets. Focused module tests and gate execute the named suites. |
| D7.7 | yes | Recheck: fixture column counts match every explicit spec count: windows 60, kaiser/tone 15, Welch 32, DPSS 3+3, cross/coherence/H1/H2 each 24, STFT 2, analytic 4, multitaper variants each 2, Lomb 8, polar 12. |
| D7.8 | yes | Per-function oracle column and new O entries in window_figures, periodogram, false_alarm_probability, lomb_scargle_fast, drw, lightcurve and stft. NAFF separated-tone oracle is explicit. |
| D7.9 | yes | Recheck 2: tools/gate.sh retry exits 0 and ends with GATE GREEN. The required local-TMPDIR attempt hit Cargo workspace discovery; isolated mktemp storage and local cache overrides let the complete gate pass. No gate or manifest changed. |

## Findings

| Id | Grade | Statement | Proof |
|---|---|---|---|
| F1 | closed (was C) | D2.2, D2.21 | f1_kaiser_large_beta_meets_the_route_tolerance passes at the original 8 eps bound after the Kaiser fix. No tolerance changed. D2.21 still has separate coverage gaps under F4. |
| F2 | closed (was B) | D3.7 | f2_error_write_is_documented_as_unreachable passes. src/error.rs says no function returns this reserved variant. |
| F3 | closed (was C) | D5.10 | f3_cgo_binds_the_functions_of_pure_go passes for the complete name list and F32 twins. The cgo fixture, value and error-parity tests also run in the gate. |
| F4 | proof pending | D5.15 | D4.11, D5.4, D5.6, D5.7 and D5.14 have the repairs and focused proofs below. The complete shared fresh-point matrix is still missing. |
| F5 | closed (was B) | D1.9 | PLAN.md Functions lists correlation_interval as implemented and says C, wasm, Go and Python bind drw/lightcurve. The stale wording is gone on the assigned base. |
| F6 | closed (was B) | D6.3, D6.7 | Both original F6 tests are active. The full name audit and constructor doctest pass; the complete audit is below. |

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

## Fix R2-6: public lists and documentation audit (F4, F6)

Audit date: 2026-12-27. Comparison base: a3aec5664447736c906d236224fc5cf2a25e6cd3.
The historical recheck above describes the earlier state. This section supersedes its documentation claims.
No algorithm or fixture changes. The two original F6 checks were enabled in the checkout at the start of this run.
The complete-name check first failed on `Complex::new`. It now checks every public function declaration.

### Audit rules

Each row below records Units, Range, f32 rules, Errors, Output guarantees, Example, Source and Oracle.
The linked contract text is copied from this repository's rustdoc, not from an outside source.
`cargo test --offline --doc` executes the examples. The source declaration scanner checks that no function row is absent.
Examples for a type or field are the examples of the functions that construct or consume it.
For f32 the input is already rounded. Internal f64 sums cannot recover lost input bits.
Output rounding does not imply identical f32 and f64 bits. Workspace types and sizes remain those in each contract.
An error promise covers only the named result buffers. It gives no extra promise for scratch buffers.

The source column uses the existing bibliography register. `direct` records a previous reading.
The registered paper files are absent offline. This run does not claim a new reading or a formula-text recheck.
A definition needs no outside citation. Every incomplete source keeps its explicit reason in `docs/missing-citations.txt`.
These are source gaps, not evidence that numerical oracle routes are unavailable.
No paid standard, incompatible licensed code, or new outside source was read.

### Public function contracts and oracle routes

Unless a path is given, Oracle test names refer to `tests/sverif.rs`.
O means an independent numerical or analytic calculation. X means an upstream comparison.
P means an identity or property. S means comparison to another crate method, which alone is not independent.
A closed-form oracle at selected points does not establish fresh coverage across the entire range.

| Function | Units | Range | f32 | Errors | Output | Example | Source | Oracle |
|---|---|---|---|---|---|---|---|---|
| `bending_power_law_u` | amplitude unit for value and standard deviation | Plain function domain; independent measured inputs | Value bits match the plain f32 result; standard deviation rounded from f64 | Plain input errors; uncertainty error for missing slope or overflow | First-order standard deviation; warning near domain limit | Tested rustdoc example in src/drw.rs | docs/methods/drw.md#bending_power_law_u | O: tests/uncertain_rest.rs::all_power_law_inputs_match_analytic_partials, relative error below 1e-6 |
| `broken_power_law_u` | amplitude unit for value and standard deviation | Plain function domain; independent measured inputs | Value bits match the plain f32 result; standard deviation rounded from f64 | Plain input errors; uncertainty error for missing slope or overflow | First-order standard deviation; warning near domain limit | Tested rustdoc example in src/drw.rs | docs/methods/drw.md#broken_power_law_u | O: tests/uncertain_rest.rs::all_power_law_inputs_match_analytic_partials, relative error below 1e-6 |
| `correlation_interval_u` | dimensionless for value and standard deviation | Plain function domain; independent measured inputs | Value bits match the plain f32 result; standard deviation rounded from f64 | Plain input errors; uncertainty error for missing slope or overflow | First-order standard deviation; warning near domain limit | Tested rustdoc example in src/lightcurve.rs | docs/methods/lightcurve.md#correlation_interval_u | O: tests/uncertain_rest.rs::correlation_interval_preserves_both_fields_and_matches_derivative, relative error below 1e-6 |
| `Complex::new` | sample unit for both parts | `spec/complex.yaml` range_note and [contract](#contract-complex-new) | Stored exactly, including nonfinite values. | [Named errors](#contract-complex-new) | Both fields keep the input bits; no arithmetic or error. | `src/complex.rs::Complex::new` doctest | Definition/derivation: docs/methods/complex.md#complexnew | Definition: constructor doctest stores each part exactly. |
| `cross_spectrum_scratch_len` | T entries | `spec/cross_spectrum.yaml` range_note and [contract](#contract-cross_spectrum_scratch_len) | 6*n entries instead of 2*n for f64; None on size overflow. | [Named errors](#contract-cross_spectrum_scratch_len) | Returned value only; no caller output buffer. | `src/cross.rs::cross_spectrum_scratch_len` doctest | Definition/derivation: docs/methods/cross.md#cross_spectrum_scratch_len | O: fresh_cross_family_f64/f32; independent direct Fourier sums in gen_cross. |
| `periodogram` | sample squared per rate, or sample squared | `spec/periodogram.yaml` range_note and [contract](#contract-periodogram) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-periodogram) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/cross.rs::periodogram` doctest | Definition/derivation: docs/methods/cross.md#periodogram | O: fresh_cross_family_f64/f32; independent direct Fourier sums in gen_cross. |
| `cross_spectrum` | x times y per rate, or x times y | `spec/cross_spectrum.yaml` range_note and [contract](#contract-cross_spectrum) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-cross_spectrum) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/cross.rs::cross_spectrum` doctest | Definition/derivation: docs/methods/cross.md#cross_spectrum | O: fresh_cross_family_f64/f32; independent direct Fourier sums in gen_cross. |
| `coherence` | none | `spec/coherence.yaml` range_note and [contract](#contract-coherence) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-coherence) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/cross.rs::coherence` doctest | Definition/derivation: docs/methods/cross.md#coherence | O: fresh_cross_family_f64/f32; independent direct Fourier sums in gen_cross. |
| `transfer_h1` | y divided by x | `spec/transfer_function.yaml` range_note and [contract](#contract-transfer_h1) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-transfer_h1) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/cross.rs::transfer_h1` doctest | Definition/derivation: docs/methods/cross.md#transfer_h1 | O: fresh_cross_family_f64/f32; independent direct Fourier sums in gen_cross. |
| `transfer_h2` | y divided by x | `spec/transfer_function.yaml` range_note and [contract](#contract-transfer_h2) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-transfer_h2) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/cross.rs::transfer_h2` doctest | Definition/derivation: docs/methods/cross.md#transfer_h2 | O: fresh_cross_family_f64/f32; independent direct Fourier sums in gen_cross. |
| `DampedRandomWalk::from_driving_amplitude` | sigma_hat in sample per square root of time; tau in time | `spec/drw.yaml` range_note and [contract](#contract-dampedrandomwalk-from_driving_amplitude) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-dampedrandomwalk-from_driving_amplitude) | Returned value only; no caller output buffer. | `src/drw.rs::DampedRandomWalk::from_driving_amplitude` doctest | Definition/derivation: docs/methods/drw.md#dampedrandomwalkfrom_driving_amplitude | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `DampedRandomWalk::from_sf_infinity` | sf_infinity in sample; tau in time | `spec/drw.yaml` range_note and [contract](#contract-dampedrandomwalk-from_sf_infinity) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-dampedrandomwalk-from_sf_infinity) | Returned value only; no caller output buffer. | `src/drw.rs::DampedRandomWalk::from_sf_infinity` doctest | kozlowski2016 Section 2.6 (direct) | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_covariance` | sample squared | `spec/drw.yaml` range_note and [contract](#contract-drw_covariance) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_covariance) | Returned value only; no caller output buffer. | `src/drw.rs::drw_covariance` doctest | kelly2009 Eq. 1 (direct) | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_covariance_u` | sample squared | `spec/drw.yaml` range_note and [contract](#contract-drw_covariance_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_covariance_u) | Returned value only; no caller output buffer. | `src/drw.rs::drw_covariance_u` doctest | kelly2009 Eq. 1 (direct) | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_structure_function` | sample | `spec/drw.yaml` range_note and [contract](#contract-drw_structure_function) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_structure_function) | Returned value only; no caller output buffer. | `src/drw.rs::drw_structure_function` doctest | Definition/derivation: docs/methods/drw.md#drw_structure_function | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_structure_function_u` | sample | `spec/drw.yaml` range_note and [contract](#contract-drw_structure_function_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_structure_function_u) | Returned value only; no caller output buffer. | `src/drw.rs::drw_structure_function_u` doctest | Definition/derivation: docs/methods/drw.md#drw_structure_function | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_power` | sample squared times time | `spec/drw.yaml` range_note and [contract](#contract-drw_power) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_power) | Returned value only; no caller output buffer. | `src/drw.rs::drw_power` doctest | kelly2009 Eq. 2 (direct) | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_power_u` | sample squared times time | `spec/drw.yaml` range_note and [contract](#contract-drw_power_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_power_u) | Returned value only; no caller output buffer. | `src/drw.rs::drw_power_u` doctest | kelly2009 Eq. 2 (direct) | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `bending_power_law` | amplitude unit | `spec/drw.yaml` range_note and [contract](#contract-bending_power_law) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-bending_power_law) | Returned value only; no caller output buffer. | `src/drw.rs::bending_power_law` doctest | Definition/derivation: docs/methods/drw.md#bending_power_law | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `broken_power_law` | amplitude unit | `spec/drw.yaml` range_note and [contract](#contract-broken_power_law) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-broken_power_law) | Returned value only; no caller output buffer. | `src/drw.rs::broken_power_law` doctest | Definition/derivation: docs/methods/drw.md#broken_power_law | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_log_likelihood` | log density for the chosen sample unit | `spec/drw.yaml` range_note and [contract](#contract-drw_log_likelihood) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_log_likelihood) | Returned value only; no caller output buffer. | `src/drw.rs::drw_log_likelihood` doctest | kelly2009 Eq. 6 to 12 (direct) | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_fit_mean` | sample mean and standard error; log density | `spec/drw.yaml` range_note and [contract](#contract-drw_fit_mean) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_fit_mean) | Returned value only; no caller output buffer. | `src/drw.rs::drw_fit_mean` doctest | Gap: no full derivation of the generalized least-squares mean is written, and no source was read | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `drw_simulate` | sample | `spec/drw.yaml` range_note and [contract](#contract-drw_simulate) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-drw_simulate) | Same seed gives same bits. No general preservation promise on error. | `src/drw.rs::drw_simulate` doctest | Gap: the `SplitMix64` generator and the Box-Muller step have no source that was read | O: covariance_structure_function_and_power_equal_the_oracle, log_likelihood_equals_the_dense_form, fit_mean_equals_the_dense_least_squares_mean, splitmix_and_first_simulated_values_match_the_oracle in tests/drw.rs. Constructors and laws: audit_definition_oracles. |
| `stft` | sample | `spec/stft.yaml` range_note and [contract](#contract-stft) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-stft) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/frames.rs::stft` doctest | Definition/derivation: docs/methods/frames.md#stft | O/X: fresh_stft_and_analytic_signal_f64/f32. Inverse: inverse_recovers_covered_samples_at_other_sizes in tests/frames.rs (P). Independent inverse constant oracle: audit_definition_oracles. Moments: exact_uncertainties_match_impulse_sums_and_values_have_identical_bits in tests/frames.rs. |
| `istft` | sample | `spec/stft.yaml` range_note and [contract](#contract-istft) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-istft) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/frames.rs::istft` doctest | Gap: no source was read; the weighted overlap-add is written in the section only | O/X: fresh_stft_and_analytic_signal_f64/f32. Inverse: inverse_recovers_covered_samples_at_other_sizes in tests/frames.rs (P). Independent inverse constant oracle: audit_definition_oracles. Moments: exact_uncertainties_match_impulse_sums_and_values_have_identical_bits in tests/frames.rs. |
| `analytic_signal` | sample | `spec/analytic_signal.yaml` range_note and [contract](#contract-analytic_signal) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-analytic_signal) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/frames.rs::analytic_signal` doctest | Gap: no source was read; the construction is written in the section only | O/X: fresh_stft_and_analytic_signal_f64/f32. Inverse: inverse_recovers_covered_samples_at_other_sizes in tests/frames.rs (P). Independent inverse constant oracle: audit_definition_oracles. Moments: exact_uncertainties_match_impulse_sums_and_values_have_identical_bits in tests/frames.rs. |
| `stft_u` | sample; variance in sample squared | `spec/stft.yaml` range_note and [contract](#contract-stft_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-stft_u) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/frames.rs::stft_u` doctest | Definition/derivation: docs/methods/frames.md#stft | O/X: fresh_stft_and_analytic_signal_f64/f32. Inverse: inverse_recovers_covered_samples_at_other_sizes in tests/frames.rs (P). Independent inverse constant oracle: audit_definition_oracles. Moments: exact_uncertainties_match_impulse_sums_and_values_have_identical_bits in tests/frames.rs. |
| `analytic_signal_u` | sample; variance in sample squared | `spec/analytic_signal.yaml` range_note and [contract](#contract-analytic_signal_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-analytic_signal_u) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/frames.rs::analytic_signal_u` doctest | Gap: same as `analytic_signal`, which has a gap | O/X: fresh_stft_and_analytic_signal_f64/f32. Inverse: inverse_recovers_covered_samples_at_other_sizes in tests/frames.rs (P). Independent inverse constant oracle: audit_definition_oracles. Moments: exact_uncertainties_match_impulse_sums_and_values_have_identical_bits in tests/frames.rs. |
| `structure_function` | sample squared; lag edges in time | `spec/lightcurve.yaml` range_note and [contract](#contract-structure_function) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-structure_function) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/lightcurve.rs::structure_function` doctest | kozlowski2016 Eq. 7 and Eq. 9 (direct) | O: fresh_structure_function_and_drw_likelihood_f64/f32 for structure_function. Direct closed-form routes for correlations, excess variance and Fisher interval: audit_definition_oracles. General fresh correlation coverage remains F4. |
| `interpolated_cross_correlation` | none; lags in time | `spec/lightcurve.yaml` range_note and [contract](#contract-interpolated_cross_correlation) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-interpolated_cross_correlation) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/lightcurve.rs::interpolated_cross_correlation` doctest | Gap: Gaskell and Peterson 1987 was not read; the procedure is defined in the section only | O: fresh_structure_function_and_drw_likelihood_f64/f32 for structure_function. Direct closed-form routes for correlations, excess variance and Fisher interval: audit_definition_oracles. General fresh correlation coverage remains F4. |
| `discrete_correlation` | none; lag edges in time | `spec/lightcurve.yaml` range_note and [contract](#contract-discrete_correlation) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-discrete_correlation) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/lightcurve.rs::discrete_correlation` doctest | Gap: Edelson and Krolik 1988 was not read; the procedure is defined in the section only | O: fresh_structure_function_and_drw_likelihood_f64/f32 for structure_function. Direct closed-form routes for correlations, excess variance and Fisher interval: audit_definition_oracles. General fresh correlation coverage remains F4. |
| `excess_variance` | sample squared variance; normalized fields have no unit | `spec/lightcurve.yaml` range_note and [contract](#contract-excess_variance) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-excess_variance) | Returned value only; no caller output buffer. | `src/lightcurve.rs::excess_variance` doctest | vaughan2003 Eq. 6, 8, 9, 10, 11 and B2 (direct) | O: fresh_structure_function_and_drw_likelihood_f64/f32 for structure_function. Direct closed-form routes for correlations, excess variance and Fisher interval: audit_definition_oracles. General fresh correlation coverage remains F4. |
| `correlation_interval` | none | `spec/lightcurve.yaml` range_note and [contract](#contract-correlation_interval) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-correlation_interval) | Returned value only; no caller output buffer. | `src/lightcurve.rs::correlation_interval` doctest | alexander2013 Eq. 5 to 8 (direct) | O: fresh_structure_function_and_drw_likelihood_f64/f32 for structure_function. Direct closed-form routes for correlations, excess variance and Fisher interval: audit_definition_oracles. General fresh correlation coverage remains F4. |
| `multitaper` | sample squared per rate | `spec/multitaper.yaml` range_note and [contract](#contract-multitaper) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-multitaper) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/multitaper.rs::multitaper` doctest | Gap: Thomson 1982 and Percival and Walden 1993 were not read | O: fresh_multitaper_family_f64/f32; independent Thomson sums. Uncertainty: monte_carlo_scatter_and_bias_match_the_uncertainty in tests/multitaper.rs. |
| `multitaper_adaptive` | sample squared per rate | `spec/multitaper_adaptive.yaml` range_note and [contract](#contract-multitaper_adaptive) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-multitaper_adaptive) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/multitaper.rs::multitaper_adaptive` doctest | Gap: Thomson 1982 was not read | O: fresh_multitaper_family_f64/f32; independent Thomson sums. Uncertainty: monte_carlo_scatter_and_bias_match_the_uncertainty in tests/multitaper.rs. |
| `multitaper_f_test` | none | `spec/multitaper_f_test.yaml` range_note and [contract](#contract-multitaper_f_test) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-multitaper_f_test) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/multitaper.rs::multitaper_f_test` doctest | Gap: Thomson 1982 was not read | O: fresh_multitaper_family_f64/f32; independent Thomson sums. Uncertainty: monte_carlo_scatter_and_bias_match_the_uncertainty in tests/multitaper.rs. |
| `multitaper_u` | sample squared per rate; degrees of freedom have no unit | `spec/multitaper.yaml` range_note and [contract](#contract-multitaper_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-multitaper_u) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/multitaper.rs::multitaper_u` doctest | Gap: same as `multitaper`, which has a gap | O: fresh_multitaper_family_f64/f32; independent Thomson sums. Uncertainty: monte_carlo_scatter_and_bias_match_the_uncertainty in tests/multitaper.rs. |
| `kaiser` | none | `spec/kaiser.yaml` range_note and [contract](#contract-kaiser) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-kaiser) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/taper.rs::kaiser` doctest | Gap: Harris 1978 was not read; no source for the Bessel function series was read | O/X: fresh_dpss_f64/f32, fresh_windows_and_kaiser_f64/f32, fresh_window_figures_f64/f32. |
| `coherent_gain` | none | `spec/window_figures.yaml` range_note and [contract](#contract-coherent_gain) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-coherent_gain) | Returned value only; no caller output buffer. | `src/taper.rs::coherent_gain` doctest | Definition/derivation: docs/methods/taper.md#coherent_gain | O/X: fresh_dpss_f64/f32, fresh_windows_and_kaiser_f64/f32, fresh_window_figures_f64/f32. |
| `noise_bandwidth` | bins | `spec/window_figures.yaml` range_note and [contract](#contract-noise_bandwidth) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-noise_bandwidth) | Returned value only; no caller output buffer. | `src/taper.rs::noise_bandwidth` doctest | Definition/derivation: docs/methods/taper.md#noise_bandwidth | O/X: fresh_dpss_f64/f32, fresh_windows_and_kaiser_f64/f32, fresh_window_figures_f64/f32. |
| `dpss` | none; bandwidth in bins | `spec/dpss.yaml` range_note and [contract](#contract-dpss) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-dpss) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/taper.rs::dpss` doctest | Gap: Percival and Walden 1993 and Thomson 1982 were not read | O/X: fresh_dpss_f64/f32, fresh_windows_and_kaiser_f64/f32, fresh_window_figures_f64/f32. |
| `tone_frequency` | cycles per sample | `spec/tone_frequency.yaml` range_note and [contract](#contract-tone_frequency) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-tone_frequency) | Returned value only; no caller output buffer. | `src/tone.rs::tone_frequency` doctest | Gap: Laskar 1990 was not read | O: fixtures_f64/f32 in tests/tone.rs; known analytic tone frequencies. NAFF: naff_finds_two_tones_ten_bins_apart (analytic two-tone oracle). Uncertainty: uncertainty_bits_zero_monte_carlo_and_bound. |
| `tone_frequency_u` | cycles per sample | `spec/tone_frequency.yaml` range_note and [contract](#contract-tone_frequency_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-tone_frequency_u) | Returned value only; no caller output buffer. | `src/tone.rs::tone_frequency_u` doctest | Gap: same as `tone_frequency`, which has a gap | O: fixtures_f64/f32 in tests/tone.rs; known analytic tone frequencies. NAFF: naff_finds_two_tones_ten_bins_apart (analytic two-tone oracle). Uncertainty: uncertainty_bits_zero_monte_carlo_and_bound. |
| `naff` | cycles per sample | `spec/naff.yaml` range_note and [contract](#contract-naff) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-naff) | On error, output can hold tones found so far. | `src/tone.rs::naff` doctest | Gap: Laskar 1990 was not read | O: fixtures_f64/f32 in tests/tone.rs; known analytic tone frequencies. NAFF: naff_finds_two_tones_ten_bins_apart (analytic two-tone oracle). Uncertainty: uncertainty_bits_zero_monte_carlo_and_bound. |
| `polar` | sample amplitude; radians phase | `spec/polar.yaml` range_note and [contract](#contract-polar) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-polar) | Returned value only; no caller output buffer. | `src/uncertainty.rs::polar` doctest | Definition/derivation: docs/methods/uncertainty.md#polar | O: fresh_polar_f64/f32; independent mpmath derivatives. |
| `lomb_scargle` | none; frequencies in cycles per time | `spec/lomb_scargle.yaml` range_note and [contract](#contract-lomb_scargle) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-lomb_scargle) | Power unchanged on error; scratch unspecified. | `src/uneven.rs::lomb_scargle` doctest | Gap: Lomb 1976, Scargle 1982 and Zechmeister and Kuerster 2009 were not read | O: fresh_uneven_f64/f32 (least squares and beta integral); fresh_lomb_scargle_fast_f64/f32 use independent least squares, not just the direct crate function. Uncertainty: uncertainty_is_exact_for_small_errors in tests/uneven.rs. |
| `fast_scratch_len` | f64 entries | `spec/lomb_scargle_fast.yaml` range_note and [contract](#contract-fast_scratch_len) | Integer size calculation; same f64 workspace for both types. | [Named errors](#contract-fast_scratch_len) | Returned value only; no caller output buffer. | `src/uneven.rs::fast_scratch_len` doctest | Definition/derivation: docs/methods/uneven.md#fast_scratch_len | O: fresh_uneven_f64/f32 (least squares and beta integral); fresh_lomb_scargle_fast_f64/f32 use independent least squares, not just the direct crate function. Uncertainty: uncertainty_is_exact_for_small_errors in tests/uneven.rs. |
| `lomb_scargle_fast` | none; frequencies in cycles per time | `spec/lomb_scargle_fast.yaml` range_note and [contract](#contract-lomb_scargle_fast) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-lomb_scargle_fast) | Power unchanged on error; scratch unspecified. | `src/uneven.rs::lomb_scargle_fast` doctest | Gap: Zechmeister and Kuerster 2009 was not read; the spreading method has no source that was read | O: fresh_uneven_f64/f32 (least squares and beta integral); fresh_lomb_scargle_fast_f64/f32 use independent least squares, not just the direct crate function. Uncertainty: uncertainty_is_exact_for_small_errors in tests/uneven.rs. |
| `lomb_scargle_u` | none; frequencies in cycles per time | `spec/lomb_scargle.yaml` range_note and [contract](#contract-lomb_scargle_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-lomb_scargle_u) | Power bits equal plain call; zero-noise rule does not apply to strictly positive weights; overflow outputs undefined. | `src/uneven.rs::lomb_scargle_u` doctest | Gap: same as `lomb_scargle`, which has a gap | O: fresh_uneven_f64/f32 (least squares and beta integral); fresh_lomb_scargle_fast_f64/f32 use independent least squares, not just the direct crate function. Uncertainty: uncertainty_is_exact_for_small_errors in tests/uneven.rs. |
| `false_alarm_probability` | none | `spec/false_alarm_probability.yaml` range_note and [contract](#contract-false_alarm_probability) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-false_alarm_probability) | Returned value only; no caller output buffer. | `src/uneven.rs::false_alarm_probability` doctest | Gap: no source was read and no full derivation is written | O: fresh_uneven_f64/f32 (least squares and beta integral); fresh_lomb_scargle_fast_f64/f32 use independent least squares, not just the direct crate function. Uncertainty: uncertainty_is_exact_for_small_errors in tests/uneven.rs. |
| `Welch::new` | same as welch | `spec/welch.yaml` range_note and [contract](#contract-welch-new) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-welch-new) | Clears used power on success; input errors preserve both buffers. | `src/welch.rs::Welch::new` doctest | Gap: Welch 1967 was not read | O/X: fresh_welch_f64/f32; independent direct sums and scipy. Stream: blocks_have_the_same_bits_as_batch_at_other_sizes links to that oracle. Uncertainty: overlap_derivatives_match_finite_differences_and_bias_is_quadratic and fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom in tests/welch.rs. |
| `Welch::push` | sample input | `spec/welch.yaml` range_note and [contract](#contract-welch-push) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-welch-push) | Nonfinite block preserves state; discard state on overflow. | `src/welch.rs::Welch::push` doctest | Gap: Welch 1967 was not read | O/X: fresh_welch_f64/f32; independent direct sums and scipy. Stream: blocks_have_the_same_bits_as_batch_at_other_sizes links to that oracle. Uncertainty: overlap_derivatives_match_finite_differences_and_bias_is_quadratic and fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom in tests/welch.rs. |
| `Welch::finish` | same as welch | `spec/welch.yaml` range_note and [contract](#contract-welch-finish) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-welch-finish) | Writes mean power and returns segment count; unused entries unchanged; partial on overflow. | `src/welch.rs::Welch::finish` doctest | Gap: Welch 1967 was not read | O/X: fresh_welch_f64/f32; independent direct sums and scipy. Stream: blocks_have_the_same_bits_as_batch_at_other_sizes links to that oracle. Uncertainty: overlap_derivatives_match_finite_differences_and_bias_is_quadratic and fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom in tests/welch.rs. |
| `welch` | sample squared per rate, or sample squared | `spec/welch.yaml` range_note and [contract](#contract-welch) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-welch) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/welch.rs::welch` doctest | Gap: Welch 1967 and Harris 1978 were not read | O/X: fresh_welch_f64/f32; independent direct sums and scipy. Stream: blocks_have_the_same_bits_as_batch_at_other_sizes links to that oracle. Uncertainty: overlap_derivatives_match_finite_differences_and_bias_is_quadratic and fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom in tests/welch.rs. |
| `welch_u` | same as welch; degrees of freedom have no unit | `spec/welch.yaml` range_note and [contract](#contract-welch_u) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-welch_u) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/welch.rs::welch_u` doctest | Gap: same as `welch`, which has a gap | O/X: fresh_welch_f64/f32; independent direct sums and scipy. Stream: blocks_have_the_same_bits_as_batch_at_other_sizes links to that oracle. Uncertainty: overlap_derivatives_match_finite_differences_and_bias_is_quadratic and fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom in tests/welch.rs. |
| `cosine_window` | none | `spec/cosine_window.yaml` range_note and [contract](#contract-cosine_window) | Input rounding retained; output rounded to f32; buffers as documented. | [Named errors](#contract-cosine_window) | Input errors preserve result buffers where the contract below says so. Work buffers have no extra promise. Overflow can leave partial results. | `src/window.rs::cosine_window` doctest | Gap: Harris 1978 was not read; the coefficients have no source that was read | X/O: fresh_windows_and_kaiser_f64/f32; scipy windows. |

### Contract text for each function

### Contract Complex-new

Location: `src/complex.rs:42`. Example: `Complex::new` doctest.

The number `re + i im`.

Both parts have the same unit. Every `f32` or `f64` value is accepted,
including NaN and infinity. The fields keep the input bits.
This constructor does no arithmetic and returns no error.

### Contract cross_spectrum_scratch_len

Location: `src/cross.rs:55`. Example: `cross_spectrum_scratch_len` doctest.

The number of `T` values of `scratch` that `cross_spectrum` and its relatives need for segments of length `n`.

`None` when the size does not fit in `usize`.

The result counts `T` entries, not bytes: `2*n` for `f64` and `6*n` for `f32`. Any `usize` `n` is accepted; arithmetic overflow returns `None`.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract periodogram

Location: `src/cross.rs:190`. Example: `periodogram` doctest.

Gives the power spectrum of one real signal, from one segment. Use it for a short record where no averaging is wanted.

The segment is all of `x`: `x.len()` must equal `window.len()`. The result is
`welch`(fn@crate::welch) with no overlap on one segment, with the same window,
detrending and scaling. Units: the square of the unit of `x` per hertz for
`Scaling::Density` (with `rate` in hertz), or the square of the unit of `x` for
`Scaling::Spectrum`. `power` needs `n/2 + 1` entries and `scratch` needs `n` entries plus
`cross_spectrum_scratch_len`(fn@crate::cross::cross_spectrum_scratch_len).

**Use**
For many segments, use `welch`(fn@crate::welch). A [periodogram](https://en.wikipedia.org/wiki/Periodogram) has no averaging, so its error does not fall with more data.

**Errors and range**
Names `x` when its length differs from `window.len()`, and every error of `welch`(fn@crate::welch).

Density has sample unit squared per unit rate; spectrum has sample unit squared.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract cross_spectrum

Location: `src/cross.rs:245`. Example: `cross_spectrum` doctest.

Estimates the cross power spectral density of two signals by Welch averaging. Use it to see which frequencies two signals share, and their phase.

`out[k] = mean over segments of conj(X_k) * Y_k`, scaled and made one-sided as in
`welch`(fn@crate::welch). **`x` is conjugated.** The phase `atan2(im, re)` is the phase of
`y` minus the phase of `x`; a `y` that is `x` delayed by `d` samples has phase `-2 pi k d / n`.
With `y == x` the result is the `welch` power with zero imaginary part. Units: unit of `x` times
unit of `y` per hertz (density) or without "per hertz" (spectrum). `x` and `y` must have the
same length. Returns the number of segments. `out` needs `n/2 + 1` entries and `scratch` needs
`cross_spectrum_scratch_len`(fn@crate::cross::cross_spectrum_scratch_len) entries.

**Use**
`coherence`(fn@crate::cross::coherence) and the transfer functions `transfer_h1`(fn@crate::cross::transfer_h1) and `transfer_h2`(fn@crate::cross::transfer_h2) use the same segments.

**Errors and range**
The input errors of `welch`(fn@crate::welch) apply to `x`, `rate`, `window` and `overlap`. A different length of `y`, or a non-finite `y`, names `y`. A short `out` or `scratch` names it. A result that does not fit gives `Error::Overflow`.

Frequency bins are in the unit of rate. Density has unit x times unit y per unit rate; spectrum omits per unit rate.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract coherence

Location: `src/cross.rs:297`. Example: `coherence` doctest.

Estimates the magnitude-squared coherence of two signals. It is 0 to 1: 1 means a fixed linear link at that frequency.

`out[k] = |Pxy|^2 / (Pxx * Pyy)` from the Welch sums of `cross_spectrum`(fn@crate::cross::cross_spectrum).
It has no unit. Two or more segments are needed: with one segment the value is always 1,
so one segment is an error. A bin where `Pxx` or `Pyy` is zero gives 0. `out` needs `n/2 + 1`
entries. Returns the number of segments.

**Use**
The method is [coherence](https://en.wikipedia.org/wiki/Coherence_(signal_processing)). For the gain and phase of the link, use `transfer_h1`(fn@crate::cross::transfer_h1).

**Errors and range**
The errors of `cross_spectrum`(fn@crate::cross::cross_spectrum), and `x` when fewer than two segments fit.

The output has no unit and is from 0 to 1.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract transfer_h1

Location: `src/cross.rs:359`. Example: `transfer_h1` doctest.

Estimates the transfer function `H1 = Pxy / Pxx` of a system with input `x` and output `y`. Use it when the noise is in the output.

`x` is conjugated in `Pxy` (see `cross_spectrum`(fn@crate::cross::cross_spectrum)), so the phase of
`H1` is the phase of the output minus that of the input; a pure delay of `d` samples gives
`-2 pi k d / n`. The result has the unit of `y` over the unit of `x`. A bin where `Pxx` is
zero gives 0. `out` needs `n/2 + 1` entries. Returns the number of segments.

**Use**
`transfer_h2`(fn@crate::cross::transfer_h2) is the other usual estimate (noise in the input). They agree when the coherence is 1.

**Errors and range**
The errors of `cross_spectrum`(fn@crate::cross::cross_spectrum).

The output unit is the unit of y divided by the unit of x.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract transfer_h2

Location: `src/cross.rs:415`. Example: `transfer_h2` doctest.

Estimates the transfer function `H2 = Pyy / Pyx` of a system with input `x` and output `y`. Use it when the noise is in the input.

`Pyx = conj(Pxy)`, so `H2 = Pyy / conj(Pxy)`. The phase has the same sign as in
`transfer_h1`(fn@crate::cross::transfer_h1): output minus input, `-2 pi k d / n` for a delay of `d`
samples. The unit is the unit of `y` over the unit of `x`. A bin where `Pxy` is zero gives 0.
`out` needs `n/2 + 1` entries. Returns the number of segments.

**Use**
See `transfer_h1`(fn@crate::cross::transfer_h1) for the other estimate.

**Errors and range**
The errors of `cross_spectrum`(fn@crate::cross::cross_spectrum).

The output unit is the unit of y divided by the unit of x.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract DampedRandomWalk-from_driving_amplitude

Location: `src/drw.rs:94`. Example: `DampedRandomWalk::from_driving_amplitude` doctest.

The walk from the driving amplitude `sigma_hat` (Kelly et al. 2009): `std_dev = sigma_hat
sqrt(tau / 2)`.

**Errors and range**
`Error::InvalidInput` when `sigma_hat` or `tau` is not finite and above 0.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract DampedRandomWalk-from_sf_infinity

Location: `src/drw.rs:125`. Example: `DampedRandomWalk::from_sf_infinity` doctest.

The walk from the structure function at infinity: `std_dev = sf_infinity / sqrt(2)`.

**Errors and range**
`Error::InvalidInput` when `sf_infinity` or `tau` is not finite and above 0.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_covariance

Location: `src/drw.rs:180`. Example: `drw_covariance` doctest.

The covariance `sigma^2 exp(-|lag| / tau)` of the walk (Kelly et al. 2009, Eq. 1).

Unit: the square of the unit of `y`. `lag` is in the unit of the sample times.

**Errors and range**
`Error::InvalidInput` when `lag` is not finite, or the walk is not valid.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_covariance_u

Location: `src/drw.rs:209`. Example: `drw_covariance_u` doctest.

`drw_covariance` with the first-order standard uncertainty from those of `std_dev` and
`tau` (independent, 0 or more). Returns `(value, standard uncertainty)`.

**Errors and range**
As `drw_covariance`; also when an uncertainty is negative or not finite.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_structure_function

Location: `src/drw.rs:261`. Example: `drw_structure_function` doctest.

The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))` of the walk.

It is the root of the noise-free result of
`structure_function`(crate::lightcurve::structure_function). The factor `1 - exp(-x)` uses
`expm1`, so a short lag keeps its accuracy. Unit: the unit of `y`.

**Errors and range**
`Error::InvalidInput` when `lag` is not finite, or the walk is not valid.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_structure_function_u

Location: `src/drw.rs:292`. Example: `drw_structure_function_u` doctest.

`drw_structure_function` with the first-order standard uncertainty from those of `std_dev`
and `tau` (independent, 0 or more). At lag 0 the value and the uncertainty are 0.

**Errors and range**
As `drw_structure_function`; also when an uncertainty is negative or not finite.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_power

Location: `src/drw.rs:342`. Example: `drw_power` doctest.

The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)` of the walk
(Kelly et al. 2009, Eq. 2).

`frequency` is 0 or more, in cycles for each time unit. The unit is `y^2` times the time
unit. It has the scaling of `Scaling::Density`(crate::Scaling::Density): its integral over
all positive frequencies is `sigma^2`.

**Errors and range**
`Error::InvalidInput` when `frequency` is negative or not finite, or the walk is not valid.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_power_u

Location: `src/drw.rs:372`. Example: `drw_power_u` doctest.

`drw_power` with the first-order standard uncertainty from those of `std_dev` and `tau`
(independent, 0 or more).

**Errors and range**
As `drw_power`; also when an uncertainty is negative or not finite.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract bending_power_law

Location: `src/drw.rs:432`. Example: `bending_power_law` doctest.

The bending power law `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with
`x = frequency / bend_frequency`.

At the bend the value is `amplitude / 2`. A positive slope is a falling spectrum.
`slope_high` must be above `slope_low`. The unit is the unit of `amplitude`.

**Errors and range**
`Error::InvalidInput` when `frequency`, `amplitude` or `bend_frequency` is not finite and
above 0, a slope is not finite, or `slope_high` is not above `slope_low`.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract broken_power_law

Location: `src/drw.rs:481`. Example: `broken_power_law` doctest.

The broken power law: `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)`
above, with `x = frequency / break_frequency`.

The two slopes can have any order. A positive slope is a falling spectrum. The unit is the
unit of `amplitude`.

**Errors and range**
`Error::InvalidInput` when `frequency`, `amplitude` or `break_frequency` is not finite and
above 0, or a slope is not finite.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_log_likelihood

Location: `src/drw.rs:644`. Example: `drw_log_likelihood` doctest.

The exact natural logarithm of the Gaussian likelihood of samples `y` at the strictly
increasing times `t`, with independent errors `std_dev` (Kelly et al. 2009, Eq. 6 to 12).

It takes O(n) time and constant memory. `std_dev` has one value or one for each sample, each 0
or more. With `z = y - mean`, the first sample has `h = 0` and `P = sigma^2`; for each sample
`F = P + s^2` adds `-(ln(2 pi F) + (z - h)^2 / F) / 2`; the step to the next sample uses
`r = exp(-dt / tau)`, `h = r (h + P (z - h) / F)` and
`P = sigma^2 (1 - r^2) + r^2 P s^2 / F`, with `1 - r^2` from `expm1`. The result is the dense
`-(n ln(2 pi) + ln det C + z^T C^-1 z) / 2` with `C_ij = sigma^2 exp(-|t_i - t_j| / tau)`
plus `s_i^2` on the diagonal.

**Errors and range**
`Error::Length` when `y` or `std_dev` has the wrong length. `Error::InvalidInput` when `t`
is empty, not finite or not strictly increasing, `y` or `mean` is not finite, a `std_dev` is
negative or not finite, or the walk is not valid. `Error::Overflow` when `F` is 0 or not
finite.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_fit_mean

Location: `src/drw.rs:685`. Example: `drw_fit_mean` doctest.

The best constant mean of the light curve for a given walk: the generalized least-squares
mean `1^T C^-1 y / 1^T C^-1 1`, its standard error and the log-likelihood there.

It takes O(n) time. The recursion of `drw_log_likelihood` runs on `y` and on a series of ones
with the same `P` and `F`. With the innovations `v` and `w`, `A = sum w^2 / F`,
`mean = (sum w v / F) / A` and `std_err = 1 / sqrt(A)`.

**Errors and range**
As `drw_log_likelihood`, without the `mean` argument.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract drw_simulate

Location: `src/drw.rs:784`. Example: `drw_simulate` doctest.

One light curve of the walk at the strictly increasing times `t`, by the exact step of
Kozlowski 2016, Section 2.6: `q_1 = sigma g_1`, `q_i = r q_(i-1) + sigma sqrt(1 - r^2) g_i`,
`out[i] = mean + q_i + s_i e_i`.

`std_dev` is as in `drw_log_likelihood`; `[0.0]` gives a curve without measurement noise.
The generator is `SplitMix64` with Box-Muller normal numbers: the state starts at `seed`; each
sample draws `g_i` and then `e_i` (also when `s_i` is 0), so one seed gives the same process
with and without noise. The first value for seed 0 is `0xE220A8397B1DCDAF`. The generator is
not for security. The same seed gives the same bits on every platform.

**Errors and range**
`Error::Length` when `out` or `std_dev` has the wrong length. `Error::InvalidInput` when
`t` is empty, not finite or not strictly increasing, `mean` is not finite, a `std_dev` is
negative or not finite, or the walk is not valid.

Times, lags and tau use one time unit. Samples and `std_dev` use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract stft

Location: `src/frames.rs:112`. Example: `stft` doctest.

Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

Computes raw one-sided DFTs of real, windowed, whole frames.

Frames start at `0, hop, ...`. There is no padding or scale factor.
Returns the frame count. `out` holds frames in time order, each with
`window.len()/2 + 1` bins in frequency order. Unused output stays unchanged.
`scratch` needs `2 * window.len()` complex entries. Powers of two use an FFT;
other lengths use a direct Fourier sum.

**Use**
Make the window with `cosine_window`(fn@crate::cosine_window) or `kaiser`(fn@crate::kaiser). Turn the frames back to samples with `istft`(fn@crate::istft). For the variance of each bin, use `stft_u`(fn@crate::stft_u). To read a bin as amplitude and phase, use `polar`(fn@crate::polar). The method is the [short-time Fourier transform](https://en.wikipedia.org/wiki/Short-time_Fourier_transform).

**Errors and range**
Names `window` for an empty, too large, or non-finite window, `hop` for zero,
and `x` for non-finite samples or fewer samples than one frame.
Short buffers name `out` or `scratch`. Input errors leave `out` unchanged.
An unrepresentable intermediate or result gives `Error::Overflow` and can leave partial output.

Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract istft

Location: `src/frames.rs:238`. Example: `istft` doctest.

Turns the frames of an `stft`(fn@crate::stft) back into a signal. Use it after you change the frames, for example to remove a band.

Inverts one-sided frames with normalized overlap-add.

`x` holds whole frames in the layout of `stft`. The result has
`(frames - 1) * hop + window.len()` real samples. Returns that length.
Each inverse frame is divided by the frame length, multiplied by the window,
then added and divided by the sum of squared windows at each sample.
DC and Nyquist imaginary parts are ignored. Unused output stays unchanged.
`scratch` needs `2 * window.len()` complex entries.

**Use**
It reverses `stft`(fn@crate::stft) when both use the same `window` and `hop`. The method is [overlap-add](https://en.wikipedia.org/wiki/Short-time_Fourier_transform).

**Errors and range**
Names `x` for empty, incomplete, or non-finite frames, `hop` for zero or gaps,
and `window` for an invalid window or any sample with zero total weight.
Short buffers name `out` or `scratch`. Input errors leave `out` unchanged.
An unrepresentable intermediate or result gives `Error::Overflow` and can leave partial output.

Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract analytic_signal

Location: `src/frames.rs:311`. Example: `analytic_signal` doctest.

Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

Computes the periodic analytic signal of real samples.

Keeps DC and even-length Nyquist, doubles positive frequencies, and removes
negative frequencies. The real part equals `x`; the imaginary part is its
periodic Hilbert transform. `out` needs `x.len()` entries and `scratch` needs
`2 * x.len()` complex entries. Unused output stays unchanged.
Powers of two use an FFT; other lengths use direct Fourier sums.

**Use**
Read amplitude and phase with `polar`(fn@crate::polar). For the variance of each output, use `analytic_signal_u`(fn@crate::analytic_signal_u). See the [analytic signal](https://en.wikipedia.org/wiki/Analytic_signal) article.

**Errors and range**
Names `x` for an empty, too large, or non-finite input. Short buffers name
`out` or `scratch`. Input errors leave `out` unchanged.
An unrepresentable intermediate or result gives `Error::Overflow` and can leave partial output.

Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract stft_u

Location: `src/frames.rs:429`. Example: `stft_u` doctest.

Gives the same frames as `stft`(fn@crate::stft), and also the variance of each bin when the samples have independent errors.

Computes `stft` with exact variances for independent real input errors.

`std_dev` holds one finite nonnegative value, or one for each input sample.
`variance` has the same layout and minimum length as `out`. Each entry gives
the real variance, imaginary variance, and their covariance. Frames that
overlap can be correlated; this function reports each bin's marginal moments.
A DFT of `window^2 * std_dev^2` at twice each frequency gives the moments.
The values have the same bits as `stft`. Zero noise gives zero moments.
`scratch` needs `2 * window.len()` complex entries.

**Use**
Pass a bin and its variance to `polar`(fn@crate::polar) to get an amplitude and a phase with their uncertainty. See also `analytic_signal_u`(fn@crate::analytic_signal_u) and `welch_u`(fn@crate::welch_u). The variance is exact for a linear transform: see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
The errors of `stft` apply. Bad noise names `std_dev`; a short moment buffer
names `variance`. Input errors leave outputs unchanged. Overflow can leave
partial output.

Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract analytic_signal_u

Location: `src/frames.rs:557`. Example: `analytic_signal_u` doctest.

Gives the same output as `analytic_signal`(fn@crate::analytic_signal), and also the variance of each value when the samples have independent errors.

Computes `analytic_signal` and exact moments for independent real errors.

`std_dev` holds one finite nonnegative value, or one for each input sample.
`variance` needs `x.len()` entries. Real variance is `std_dev[j]^2`;
imaginary variance is the circular convolution of input variances with the
squared periodic Hilbert kernel. Covariance is zero because that kernel is
zero at lag zero. Convolution uses Fourier transforms. The values have the
same bits as `analytic_signal`. Zero noise gives zero moments.
`scratch` needs `3 * x.len()` complex entries. Unused outputs stay unchanged.

**Use**
Pass an output and its variance to `polar`(fn@crate::polar) to get an envelope and a phase with their uncertainty. See also `stft_u`(fn@crate::stft_u). The variance is exact for a linear transform: see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
The errors of `analytic_signal` apply. Bad noise names `std_dev`; a short
moment buffer names `variance`. Input errors leave outputs unchanged.
Overflow can leave partial output.

Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract structure_function

Location: `src/lightcurve.rs:159`. Example: `structure_function` doctest.

The first-order structure function of a light curve, with the noise taken out.

For each pair `i < j` the lag is `|t_j - t_i|`, `d = y_j - y_i` and the noise is
`n = std_dev_i^2 + std_dev_j^2`. The bin `k` holds the lags with
`lag_edges[k] <= lag < lag_edges[k+1]`; other pairs are not used. `pairs[k]` is the number of
pairs of bin `k` and `squared[k]` is the square of the structure function of the bin:

- `StructureEstimator::RootMeanSquare`: `mean(d^2) - mean(n)` (Kozlowski 2016, Eq. 7 and 9).
- `StructureEstimator::MeanAbsolute`: `(pi/2) mean(|d|)^2 - mean(n)`.

The result is a square and not a root, because noise can make it negative. With
`std_dev = [0.0]` the function is the observed one. A bin with no pair gets 0 in both outputs.
No error is given, because the pairs of a bin are not independent.

Units: `t` and `lag_edges` in one unit of time; `y` and `std_dev` in one unit; `squared` in the
square of the unit of `y`.

**Errors and range**
- `t`, `y`: the lengths differ, there are fewer than 2 samples, or a value is not finite.
- `std_dev`: it has neither 1 nor `t.len()` values, or a value is negative or not finite.
- `lag_edges`: fewer than 2 edges, a negative or not finite edge, or the edges do not increase strictly.
- `squared`, `pairs`: the length is not `lag_edges.len() - 1`. `work`: shorter than 3 times that.

On an error the outputs do not change.

Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract interpolated_cross_correlation

Location: `src/lightcurve.rs:293`. Example: `interpolated_cross_correlation` doctest.

The correlation of two series with uneven times by linear interpolation.

For each lag, the correlation of `b` with `a` earlier by that lag. A positive lag means that
`b` follows `a`. Pass 1 pairs `b[j]` with the value of `a` at `t_b[j] - lag`, when that time
is in `[t_a[0], t_a[last]]`. Pass 2 pairs `a[i]` with the value of `b` at `t_a[i] + lag`, when
that time is in the range of `t_b`. There is no extrapolation. The value of a pass is the
Pearson coefficient of its own pairs. `mode` chooses pass 1, pass 2 or the mean of both.
`pairs[k]` is the number of pairs (the smaller one for `Both`).

When a pass that the mode uses has fewer than `min_pairs` pairs, or one of its sums of squares
is 0, the lag has no value: `correlation[k]` and `pairs[k]` are 0. The caller finds the peak
and the centroid. The error of a lag needs repeated runs on changed data.

Units: `t_a`, `t_b` and `lags` in one unit of time; the result has no unit.

**Errors and range**
- A series has a different length for times and samples, fewer than 2 samples, a value that is not finite, or times that do not increase strictly.
- `lags`: a value is not finite. `min_pairs` is below 3.
- `correlation` or `pairs` has not the length of `lags`.

On an error the outputs do not change.

Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract discrete_correlation

Location: `src/lightcurve.rs:468`. Example: `discrete_correlation` doctest.

The discrete correlation function of two series with uneven times, with no interpolation.

For each pair `(i, j)` of a sample of `a` and a sample of `b`, the lag is `t_b[j] - t_a[i]`
(positive: `b` follows `a`) and
`u = (a_i - abar)(b_j - bbar) / sqrt((va - ea)(vb - eb))`. `abar` and `va` are the mean and the
variance (divisor `N`) of the whole series `a`, `ea` is the mean of `std_dev_a^2`; the same for
`b`. The bin `k` holds the lags with `lag_edges[k] <= lag < lag_edges[k+1]`; the edges can be
negative. In a bin with `M` pairs, `correlation = mean(u)` and
`std_err = sqrt(sum (u - mean)^2 / (M (M - 1)))`. A bin with fewer than 2 pairs gets 0 in both
outputs, and `pairs` holds `M` (0 or 1).

A value can be outside -1 to 1. `std_err` treats the pairs as independent. This is not true:
the pairs of a bin share samples.

Units: times and lags in one unit of time; the result has no unit.

**Errors and range**
- A series has different lengths, fewer than 2 samples, or a value that is not finite.
- `std_dev_a` or `std_dev_b` has neither 1 nor `N` values, or a value that is negative or not finite.
- `lag_edges` has fewer than 2 values, a value that is not finite, or does not increase strictly.
- `va - ea` or `vb - eb` is not above 0: the error names the series (`a` or `b`).
- An output or `work` has the wrong length: `correlation`, `std_err` and `pairs` need
`lag_edges.len() - 1` values, `work` needs twice that.

On an error the outputs do not change.

Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract excess_variance

Location: `src/lightcurve.rs:598`. Example: `excess_variance` doctest.

The excess variance, the normalised excess variance and the fractional variability amplitude.

Follows Vaughan, Edelson, Warwick & Uttley 2003, arXiv:astro-ph/0307420, Eq. 6, 8, 9, 10
(the variances and `F_var`) and Eq. 11, B2 (the errors) (`read: direct`). `S^2` has the
divisor `N - 1`. Where the paper divides by the mean, this function uses `|mean|`.

In Eq. 11, `F_var^2 = max(normalized, 0)` is used. So the error is also given for a negative
result: its second term is then 0. This is a choice of this library. The errors come from the
measurement errors only: the random scatter of a red-noise process is not in them.

Units: `y` and `std_dev` in one unit; `normalized` and `fractional_variability` have no unit.

**Errors and range**
- `y`: fewer than 2 samples, a value not finite, or a mean equal to 0.
- `std_dev`: it has neither 1 nor `y.len()` values, or a value is negative or not finite.

Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract correlation_interval

Location: `src/lightcurve.rs:688`. Example: `correlation_interval` doctest.

The errors of a correlation coefficient from `pairs` independent pairs, by the Fisher z transform.

Follows Alexander 2013, arXiv:1302.1508 (method of Alexander 1997), Eq. 5 to 8
(`read: direct`), with `rho = r` and the series cut after the printed terms:
`zbar = z + r/(2(n-1)) [1 + (5+r^2)/(4(n-1)) + (11+2r^2+3r^4)/(8(n-1)^2)]`,
`s_z^2 = 1/(n-1) [1 + (4-r^2)/(2(n-1)) + (22-6r^2-3r^4)/(6(n-1)^2)]`, `z = atanh(r)`,
`lower_error = |tanh(zbar - s_z) - r|`, `upper_error = |tanh(zbar + s_z) - r|`.

Units: `r` has no unit. The bins of `discrete_correlation` in general share samples, so
their pairs are not independent: the result is then only a guide.

**Errors and range**
- `r`: not finite or `|r| >= 1`.
- `pairs`: below 4.

Times and lags use one time unit. Samples and their standard uncertainties use one sample unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract multitaper

Location: `src/multitaper.rs:287`. Example: `multitaper` doctest.

Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for `welch`(fn@crate::welch) averaging.

The multitaper power with equal weights: the mean of `|FFT(taper*x)|^2 / rate`.

The power is the two-sided density for the `n/2 + 1` frequencies `0..=rate/2`. No mean is
taken off. The tapers are the Slepian sequences of `dpss`. `scratch` takes
`count*(n + 4) + 5*n` values.

**Use**
`multitaper_adaptive`(fn@crate::multitaper_adaptive) weights the tapers by their quality. `multitaper_f_test`(fn@crate::multitaper_f_test) tests for a pure tone. `multitaper_u`(fn@crate::multitaper_u) adds errors. The tapers come from `dpss`(fn@crate::dpss). The method is the [multitaper method](https://en.wikipedia.org/wiki/Multitaper).

**Errors and range**
Input errors name `rate`, `x`, `tapers`, `power` or `scratch`. Input errors leave `power`
unchanged. A non-finite result gives `Error::Overflow`.

Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract multitaper_adaptive

Location: `src/multitaper.rs:331`. Example: `multitaper_adaptive` doctest.

Estimates the power spectrum like `multitaper`(fn@crate::multitaper), with a weight for each taper at each frequency. Use it when the spectrum has a large range.

The multitaper power with the adaptive weights of Thomson.

Start from the mean of the first two single-taper spectra. Repeat
`S = sum(d_k^2 S_k) / sum(d_k^2)` with `d_k = sqrt(r_k) S / (r_k S + (1 - r_k) V)`,
`r_k` the taper concentration and `V = mean(x^2) / rate`, until the change is below
`1e-13` of `S`, at most 2000 steps. Units, buffers and errors follow `multitaper`.

**Use**
It has the same inputs as `multitaper`(fn@crate::multitaper). With `multitaper_u`(fn@crate::multitaper_u), pass `Weighting::Adaptive` to get these weights with an uncertainty. See the [multitaper method](https://en.wikipedia.org/wiki/Multitaper).

**Errors and range**
The errors of `multitaper`.

Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract multitaper_f_test

Location: `src/multitaper.rs:376`. Example: `multitaper_f_test` doctest.

Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

The F value of a line at each frequency, with 2 and `2K - 2` degrees of freedom.

The line amplitude is `mu = sum(s_k X_k) / sum(s_k^2)` with `s_k` the sum of taper `k`.
The value is `(K - 1) |mu|^2 sum(s_k^2) / sum |X_k - mu s_k|^2`. A bin with no line
gives 0. A bin with a line and no residual gives `Error::Overflow`.
At least 2 tapers are needed. `f` has `n/2 + 1` entries; `scratch` follows `multitaper`.

**Use**
It uses the same tapers as `multitaper`(fn@crate::multitaper). For the frequency of a line in a complex record, see `tone_frequency`(fn@crate::tone_frequency). The test is the [F-test](https://en.wikipedia.org/wiki/F-test).

**Errors and range**
The errors of `multitaper`, with `f` for the output name, and `tapers` when `count < 2`.

Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract multitaper_u

Location: `src/multitaper.rs:478`. Example: `multitaper_u` doctest.

Gives the multitaper power with its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

The multitaper power with its uncertainty, noise bias and degrees of freedom.

`std_dev` has one standard uncertainty per sample, or one for all. Sample errors are
independent. Power is quadratic, so the standard uncertainty is a first-order result
from the derivative of `sum(w_k |X_k|^2) / sum(w_k) / rate`, with the weights `w_k` held
(adaptive weights are not differentiated). The bias is the expected power of the noise
alone, `sum(w_k sum_j (h_kj s_j)^2) / sum(w_k) / rate`; it is returned, not subtracted.
The degrees of freedom are `2 (sum w)^2 / sum w^2` for white Gaussian input, and half of
that at frequency 0 and at the Nyquist frequency of an even `n`.
The power has the same bits as `multitaper` or `multitaper_adaptive`. Zero `std_dev`
gives zero uncertainty and bias. `scratch` follows `multitaper`.

**Use**
It is the error-carrying form of `multitaper`(fn@crate::multitaper) and `multitaper_adaptive`(fn@crate::multitaper_adaptive). For the Welch form, see `welch_u`(fn@crate::welch_u). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
The errors of `multitaper`. A `std_dev` of wrong length, or with a negative or
non-finite value, gives an error that names `std_dev`. A short output names its field.

Power and its standard uncertainty and bias have sample unit squared per unit rate. F values and degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract kaiser

Location: `src/taper.rs:109`. Example: `kaiser` doctest.

Fills a buffer with a Kaiser window, a window that you tune with one number. A larger `beta` gives lower side lobes and a wider main peak.

Writes the symmetric Kaiser window `I0(beta sqrt(1-r*r))/I0(beta)`.
Here `r = 2*i/(n-1)-1`. A one-point window is 1.

**Use**
It gives the `window` argument of `welch`(fn@crate::welch) and `stft`(fn@crate::stft), like `cosine_window`(fn@crate::cosine_window). Measure it with `noise_bandwidth`(fn@crate::noise_bandwidth) and `coherent_gain`(fn@crate::coherent_gain). The shape is the [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window).

**Errors and range**
Returns an error naming `beta` unless it is finite and nonnegative.
Returns an error naming `out` unless its length is in `1..=u32::MAX`.
On an input error, `out` is unchanged.

Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract coherent_gain

Location: `src/taper.rs:197`. Example: `coherent_gain` doctest.

Gives the mean value of a window. It tells you how much the window lowers the height of a steady wave.

Returns the mean of the window samples, `sum(window)/n`.

**Use**
Use it with `noise_bandwidth`(fn@crate::noise_bandwidth) when you read a peak from `welch`(fn@crate::welch) or `multitaper`(fn@crate::multitaper). Make the window with `cosine_window`(fn@crate::cosine_window) or `kaiser`(fn@crate::kaiser). See also the [window function](https://en.wikipedia.org/wiki/Window_function) article.

**Errors and range**
Returns an error naming `window` if it is empty, longer than `u32::MAX`,
or has a nonfinite sample.

Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract noise_bandwidth

Location: `src/taper.rs:229`. Example: `noise_bandwidth` doctest.

Gives the width of a window for noise, in bins. Use it to compare windows, or to turn a power in one bin into a power density.

Returns the equivalent noise bandwidth in bins, `n*sum(w*w)/sum(w)^2`.

**Use**
Use it with `coherent_gain`(fn@crate::coherent_gain). Make the window with `cosine_window`(fn@crate::cosine_window) or `kaiser`(fn@crate::kaiser). The measure is the [equivalent noise bandwidth](https://en.wikipedia.org/wiki/Equivalent_noise_bandwidth).

**Errors and range**
Returns an error naming `window` if it is empty, longer than `u32::MAX`,
has a nonfinite sample, or has a zero sum. Returns `Error::Overflow`
if the result does not fit in `T`.

Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract dpss

Location: `src/taper.rs:399`. Example: `dpss` doctest.

Makes the special windows (tapers) that the multitaper functions use. Each taper keeps as much of its energy as it can inside a chosen frequency band.

Writes `count` unit-norm discrete prolate spheroidal sequences, in order.
The length `n` is `out.len()/count`. `half_bandwidth` is the time-bandwidth
product `n*W`. The tapers occupy consecutive blocks of `n` samples.
The first `count` entries of `ratios` receive their band concentration.
Even tapers have a positive sum. Odd tapers have a positive first lobe.
Uses tridiagonal bisection and inverse iteration. Work takes `3*n` f64 values,
for both output types. The concentration calculation takes O(count*n*n) time.

**Use**
`multitaper`(fn@crate::multitaper), `multitaper_adaptive`(fn@crate::multitaper_adaptive), `multitaper_f_test`(fn@crate::multitaper_f_test) and `multitaper_u`(fn@crate::multitaper_u) call this function inside, so you rarely call it yourself. The sequences are the [discrete prolate spheroidal sequences](https://en.wikipedia.org/wiki/Window_function#DPSS_or_Slepian_window).

**Errors and range**
Returns a named input error unless `1 <= count <= n <= u32::MAX`,
`out.len()` is divisible by `count`, and `0 < half_bandwidth < n/2` is finite.
Returns a length error naming `ratios` or `work` if either buffer is short.
Input errors leave `out`, `ratios`, and `work` unchanged.
Returns `Error::Overflow` if iteration cannot produce a finite norm;
in this case the buffers can contain partial results.

Window weights, gains and concentration ratios have no unit. Noise bandwidth is in bins.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract tone_frequency

Location: `src/tone.rs:227`. Example: `tone_frequency` doctest.

Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

The frequency of the strongest tone in `x`, in cycles per sample, from `-0.5` to `0.5`.

The rule: a periodic Hann window, the largest bin of the transform, then Newton steps on the
squared size of the windowed transform. `work` holds the windowed samples and needs at least
`x.len()` places. The function reads `x` and changes only `work`.

**Use**
For the uncertainty of the frequency, use `tone_frequency_u`(fn@crate::tone_frequency_u). For more than one tone, use `naff`(fn@crate::naff). The steps are [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).

**Errors and range**
`Error::Length` naming `x` when it has fewer than 4 samples, and naming `work` when it is
too short. `Error::InvalidInput` naming `x` when a sample is not finite or all samples are
zero.

Frequency and its standard uncertainty are in cycles per sample.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract tone_frequency_u

Location: `src/tone.rs:281`. Example: `tone_frequency_u` doctest.

Finds the frequency of the strongest tone and gives its standard uncertainty. Use it when the samples have a known error.

The frequency of the strongest tone and its standard uncertainty, by the first derivative.

The frequency has the same bits as `tone_frequency`. `std_dev` has one value for all
samples or one for each sample: the standard uncertainty of the real part in `re` and of the
imaginary part in `im`. The errors of two samples are independent. The estimate is not linear
in the samples, so the result is the first-order value, exact only for small errors. A
`std_dev` of zeros gives an uncertainty of zero.

**Use**
It is the error-carrying form of `tone_frequency`(fn@crate::tone_frequency). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
The errors of `tone_frequency`, and `Error::Length` or `Error::InvalidInput` naming
`std_dev` when its length is not 1 and not `x.len()`, or a value is negative or not finite.

Frequency and its standard uncertainty are in cycles per sample.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract naff

Location: `src/tone.rs:371`. Example: `naff` doctest.

Finds the frequencies of the strongest tones in a complex record, strongest first. Use it when a record has several tones.

The frequencies of the `count` strongest tones in `x`, strongest first, in `out`.

Each step finds the strongest tone as `tone_frequency` does, removes it from the samples by
its windowed projection, and searches again. The first tone has the bits of
`tone_frequency`. Tones closer than about 4 bins are not separated well. `work` holds the
windowed residual and needs at least `x.len()` places. After an error the first places of
`out` can hold the tones found so far.

**Use**
It repeats the step of `tone_frequency`(fn@crate::tone_frequency). For one tone, call `tone_frequency`(fn@crate::tone_frequency) directly.

**Errors and range**
The errors of `tone_frequency`, and `Error::Length` naming `out` when it has fewer than
`count` places. `Error::InvalidInput` naming `count` when it is zero.

Frequency and its standard uncertainty are in cycles per sample.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract polar

Location: `src/uncertainty.rs:71`. Example: `polar` doctest.

Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

The amplitude and the phase of `value` with their standard uncertainties, by the first
derivative.

**Use**
Take the value and the variance from `stft_u`(fn@crate::stft_u) or `analytic_signal_u`(fn@crate::analytic_signal_u). The method is [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
`Error::InvalidInput` when `value` or `variance` is not finite, when a variance is
negative, and when `value` is zero within its uncertainty: its squared amplitude is not above
the largest variance in any direction, so the phase has no meaning.

Amplitude and its standard uncertainty have the sample unit. Phase and its standard uncertainty are in radians.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract lomb_scargle

Location: `src/uneven.rs:434`. Example: `lomb_scargle` doctest.

Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

The Lomb-Scargle power at each frequency, by weighted least squares.

`t` are the times, `y` the values and `std_dev` the standard uncertainty of each value
(one per sample, or one for all; each finite and above 0). The weights are `1 / std_dev^2`.
The model is described in the module text; the power is
`1 - chi2(waves) / chi2(no waves)`, from 0 to 1. `frequencies` are in cycles per unit of
`t`, finite and not negative, in any order. `power` has at least one entry for each frequency.
The sums use `f64` inside, so `f32` input costs no accuracy in the method. A column of the
model that the data cannot tell from the others (for example `cos` at frequency 0 with a
fitted mean) adds nothing to the power.

**Use**
For many evenly spaced frequencies, `lomb_scargle_fast`(fn@crate::lomb_scargle_fast) is faster. Judge a peak with `false_alarm_probability`(fn@crate::false_alarm_probability). For errors, use `lomb_scargle_u`(fn@crate::lomb_scargle_u). The method is [least-squares spectral analysis](https://en.wikipedia.org/wiki/Least-squares_spectral_analysis).

**Errors and range**
An error names the argument: `options` (terms not from 1 to 4), `t`, `y` or `std_dev`
(wrong length, or fewer than `2 * terms + fit_mean + 1` samples), `std_dev` (a value that is
not finite or not above 0), `t`, `y` or `frequencies` (a value that is not finite, or a
negative frequency), `y` (no variance to explain) and `power` (too short). On an error
`power` is unchanged. No input makes the function panic.

Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract fast_scratch_len

Location: `src/uneven.rs:482`. Example: `fast_scratch_len` doctest.

Tells you how big the `scratch` buffer for `lomb_scargle_fast`(fn@crate::lomb_scargle_fast) must be.

The workspace length, in `f64`, that `lomb_scargle_fast` needs for `count` frequencies.

**Use**
Call it before `lomb_scargle_fast`(fn@crate::lomb_scargle_fast) and give a buffer of that length.

**Errors and range**
`frequencies` when `count` is below 2; `Overflow` when the length does not fit.

The result counts `f64` entries for either output type. This function does integer size arithmetic only.
The workspace size is the same for f32 and f64; no float result is rounded.

### Contract lomb_scargle_fast

Location: `src/uneven.rs:563`. Example: `lomb_scargle_fast` doctest.

Gives the same result as `lomb_scargle`(fn@crate::lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

The Lomb-Scargle power by a fast method for evenly spaced frequencies.

The f64 result agrees with `lomb_scargle` to about `1e-10` for well-posed input. The method
spreads the weighted samples on a periodic grid with its own private code, applies an FFT,
and builds the least-squares sums of every harmonic from them. `frequencies` must rise by
an equal step (to 16 times the machine epsilon of the type, relative to the larger of the step and the last one), at least 2 of them. `scratch` needs
`fast_scratch_len` entries; its content on return is not defined. The cost is
`O(samples + frequencies * log frequencies)` for each harmonic, against
`O(samples * frequencies)` for the direct method.

**Use**
Get the buffer size from `fast_scratch_len`(fn@crate::fast_scratch_len). The direct method `lomb_scargle`(fn@crate::lomb_scargle) accepts any list of frequencies. The method is a [non-uniform fast Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform).

**Errors and range**
The errors of `lomb_scargle`; `frequencies` when they are not evenly spaced; `scratch`
when it is too short. On an error `power` is unchanged.

Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract lomb_scargle_u

Location: `src/uneven.rs:711`. Example: `lomb_scargle_u` doctest.

Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

The Lomb-Scargle power with its uncertainty and its noise bias.

`std_dev` gives both the weights (as in `lomb_scargle`, so each value is above 0) and the
independent standard uncertainty of each sample. The power is not linear in `y`, so the
uncertainty is a first-order result: the derivative of `1 - chi2(waves) / chi2(no waves)`
with respect to each `y`, with the weights and the model columns held, which is exact for
the least-squares minimum. A power near 0 has no symmetric uncertainty: the power is never
below 0, so the interval `power +- std_dev` is not valid there. The bias is the mean power
of pure noise, `rank / (samples - fit_mean)`, where `rank` is the number of wave columns
that the fit keeps. It is returned and not subtracted. The power has the same bits as
`lomb_scargle`.

**Use**
It is the error-carrying form of `lomb_scargle`(fn@crate::lomb_scargle). Test a peak with `false_alarm_probability`(fn@crate::false_alarm_probability). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
The errors of `lomb_scargle`; `uncertainty.std_dev` or `uncertainty.bias` when too short.
After an `Overflow` error the outputs are not defined.

Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract false_alarm_probability

Location: `src/uneven.rs:825`. Example: `false_alarm_probability` doctest.

Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

The probability that noise alone gives a power at one frequency of `power` or more.

For Gaussian noise the power at one fixed frequency follows a beta distribution with
`terms` and `(samples - fit_mean - 2 * terms) / 2` as its shape numbers. The result is the
upper tail of that distribution. It is for one frequency chosen before the data are seen.
To search a band, count the independent frequencies `M`, about the band width times the time
span `max(t) - min(t)` (at least 1), and use `1 - (1 - p)^M`, which is `M p` for small `p`.

**Use**
Use it on a peak from `lomb_scargle`(fn@crate::lomb_scargle) or `lomb_scargle_fast`(fn@crate::lomb_scargle_fast). The result is a [p-value](https://en.wikipedia.org/wiki/P-value) from a [beta distribution](https://en.wikipedia.org/wiki/Beta_distribution).

**Errors and range**
`power` when it is not finite or not in 0 to 1; `options` when `terms` is not from 1 to 4;
`samples` when it is not above `2 * terms + fit_mean`.

Times use one time unit; frequencies use cycles per time unit. Power, its uncertainty and bias, and probabilities have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract Welch-new

Location: `src/welch.rs:222`. Example: `Welch::new` doctest.

Starts a Welch average that takes its samples in blocks. Use it when the whole record does not fit in memory, or when data arrive over time.

Starts a mean with zero complete segments. Clears the used part of `power`.
`power` needs `window.len()/2 + 1` entries and `scratch` needs `window.len()` entries and the table of sine and cosine values: `2 * window.len()` more for `f64`, `6 * window.len()` more for `f32`.
Supply a periodic window for the usual Welch convention.

**Use**
Add samples with `Welch::push`(crate::Welch::push) and end with `Welch::finish`(crate::Welch::finish). `welch`(fn@crate::welch) does the same for one slice.

**Errors and range**
Names `rate`, `window`, or `overlap` for invalid settings. Names `power` or
`scratch` for a short buffer. Input errors leave both buffers unchanged.

Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract Welch-push

Location: `src/welch.rs:291`. Example: `Welch::push` doctest.

Adds a block of samples, in time order, to a running Welch average.

Adds samples, in time order. An empty block has no effect.

**Use**
Start with `Welch::new`(crate::Welch::new) and end with `Welch::finish`(crate::Welch::finish).

**Errors and range**
Non-finite samples name `x` and leave the state unchanged. More than
`u32::MAX` complete segments, or a power sum that does not fit, gives
`Error::Overflow`. Discard the state after an overflow.

Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract Welch-finish

Location: `src/welch.rs:355`. Example: `Welch::finish` doctest.

Ends a running Welch average and writes the mean power.

Writes the mean into the original `power` buffer and returns the segment count.
Unused buffer entries are unchanged.

**Use**
Start with `Welch::new`(crate::Welch::new) and add samples with `Welch::push`(crate::Welch::push). `welch`(fn@crate::welch) does all three steps for one slice.

**Errors and range**
Names `x` if no complete segment was supplied. A result that does not fit
gives `Error::Overflow`. On overflow, some outputs may be written.

Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract welch

Location: `src/welch.rs:410`. Example: `welch` doctest.

Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

Computes the mean of complete, one-sided real periodograms.

The segment length is `window.len()`, with hop `window.len() - options.overlap`.
Supply a periodic window. There is no padding. Trailing incomplete samples are
ignored. One full-length segment is a periodogram. Frequencies are `k*rate/n`.
Interior bins are doubled; DC and the even-length Nyquist bin are not.
`power` needs `n/2 + 1` entries; `scratch` needs `n` entries and the table of sine and cosine values: `2 * n` more for `f64`, `6 * n` more for `f32`. Extra entries are unchanged.

**Use**
Make the window with `cosine_window`(fn@crate::cosine_window) or `kaiser`(fn@crate::kaiser). For data in blocks, use `Welch`(crate::Welch). For the error of each bin, use `welch_u`(fn@crate::welch_u). For a short record, try `multitaper`(fn@crate::multitaper). The method is [Welch's method](https://en.wikipedia.org/wiki/Welch%27s_method).

**Errors and range**
Names `x` for non-finite samples or fewer than `n` samples. Names `rate` unless
finite and positive, `window` unless its length is in `1..=u32::MAX` with finite
entries and positive finite normalization, and `overlap` unless less than `n`.
A short buffer names `power` or `scratch`. Input errors leave outputs unchanged.
An unrepresentable power sum or result gives `Error::Overflow` and may leave
partial output. At most `u32::MAX` segments are supported.

Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract welch_u

Location: `src/welch.rs:608`. Example: `welch_u` doctest.

Gives the Welch power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

Welch power, its first-derivative standard uncertainty, noise bias, and degrees of freedom.

`std_dev` contains one standard uncertainty per sample, or one for all samples.
Sample errors are independent. Power is quadratic, so the standard uncertainty
is a first-order approximation. Derivatives of shared samples are added across
segments before their squares are summed. The bias is the exact expected power
of the noise alone, including constant detrending. It is returned, not subtracted.
Degrees of freedom are `tr(A)^2 / tr(A*A)` for the quadratic power matrix `A`.
They describe independent white Gaussian input samples, including overlap and
finite-window real/imaginary correlations. A zero filter returns zero degrees.
They do not estimate the spectrum's uncertainty for arbitrary colored input.

Power has the same bits as `welch`. Zero `std_dev` gives zero uncertainty and
bias. Each output needs `n/2 + 1` entries. `scratch` needs `x.len() + 2*n` entries and the table of sine and cosine values: `2 * n` more for `f64`, `6 * n` more for `f32`.
Extra output and scratch entries are unchanged. Frequencies and segments follow
`welch`. The direct Fourier method uses no allocation.

**Use**
It is the error-carrying form of `welch`(fn@crate::welch). For the same idea with tapers, see `multitaper_u`(fn@crate::multitaper_u). The error comes by [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**Errors and range**
The input errors of `welch` apply. Invalid `std_dev` length, negative values,
or non-finite values name `std_dev`. Short uncertainty buffers name their field.
A short workspace names `scratch`. Input errors leave outputs unchanged.
Size arithmetic or a non-finite result gives `Error::Overflow`; outputs may
then be partial. At most `u32::MAX` complete segments are supported.

Density, its standard uncertainty and bias have sample unit squared per unit rate. Spectrum omits per unit rate. Degrees of freedom have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Contract cosine_window

Location: `src/window.rs:83`. Example: `cosine_window` doctest.

Fills a buffer with a window made from a short sum of cosines, such as the Hann or the Hamming window. Use it to get the `window` argument of `welch`(fn@crate::welch) or `stft`(fn@crate::stft).

Writes the window with `out.len()` points: `sum over j of (-1)^j a_j cos(2 pi j i / m)`, where
`m` is `out.len() - 1` for the symmetric form and `out.len()` for the periodic form.

A window of one point is 1. The two halves of a symmetric window have the same bits.

**Use**
Measure the window with `coherent_gain`(fn@crate::coherent_gain) and `noise_bandwidth`(fn@crate::noise_bandwidth). For a window with a tunable side-lobe level, use `kaiser`(fn@crate::kaiser). See also the [window function](https://en.wikipedia.org/wiki/Window_function) article.

**Errors and range**
`Error::Length` when `out` is empty or has more than `2^32 - 1` items.

Window weights have no unit.

For f32, input rounding is retained and outputs are rounded to f32.
The f64 form retains f64 precision. Buffer sizes follow the rules above.

### Public types, fields, constants and primitive trait

These items store settings or results. Their fields do not run an algorithm.
Their range is checked by the consuming function, except that `Complex` stores any bits.
They return no error when constructed as a struct. Units and f32 storage follow the corresponding function row.
Their source is the API definition. The tested examples below construct or consume each item.
Enum variants select only the cases printed in their declaration. They accept no arbitrary numeric code in Rust.

| Item | Units and range | Errors and output | Example |
|---|---|---|---|
| `Complex` | Declaration and `Complex::new` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `Complex::new` doctest |
| `ComplexVariance` | Declaration and `polar` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `polar` doctest |
| `Polar` | Declaration and `polar` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `polar` doctest |
| `CosineWindow` | Declaration and `cosine_window` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `cosine_window` doctest |
| `Symmetry` | Declaration and `cosine_window` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `cosine_window` doctest |
| `Error` | Declaration and `kaiser` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `kaiser` doctest |
| `Float` | Declaration and `Float` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `Float` doctest |
| `Scaling` | Declaration and `periodogram` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `periodogram` doctest |
| `Detrend` | Declaration and `welch` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `welch` doctest |
| `WelchOptions` | Declaration and `welch` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `welch` doctest |
| `Welch` | Declaration and `Welch::new` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `Welch::new` doctest |
| `WelchUncertainty` | Declaration and `welch_u` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `welch_u` doctest |
| `Tapers` | Declaration and `multitaper` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `multitaper` doctest |
| `Weighting` | Declaration and `multitaper_u` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `multitaper_u` doctest |
| `MultitaperUncertainty` | Declaration and `multitaper_u` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `multitaper_u` doctest |
| `LombScargle` | Declaration and `lomb_scargle` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `lomb_scargle` doctest |
| `LombScargleUncertainty` | Declaration and `lomb_scargle_u` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `lomb_scargle_u` doctest |
| `DampedRandomWalk` | Declaration and `drw_covariance` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `drw_covariance` doctest |
| `DrwMean` | Declaration and `drw_fit_mean` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `drw_fit_mean` doctest |
| `StructureEstimator` | Declaration and `structure_function` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `structure_function` doctest |
| `Interpolate` | Declaration and `interpolated_cross_correlation` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `interpolated_cross_correlation` doctest |
| `ExcessVariance` | Declaration and `excess_variance` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `excess_variance` doctest |
| `CorrelationInterval` | Declaration and `correlation_interval` contract above; all fields and variants are documented in rustdoc. | Settings have no construction error; function contracts govern result fields. | `correlation_interval` doctest |

`Complex::ZERO` stores two exact zeros. `Float::ZERO`, `Float::ONE` and `Float::EPSILON` are primitive constants.
The sealed trait exposes `Float::from_f64`, `Float::to_f64`, `Float::is_finite`, `Float::round`, `Float::sqrt`, `Float::cos`, `Float::ln`, `Float::exp`, `Float::sin_cos`, `Float::atan2` and `Float::hypot`.
The trait doctest calls each method. Conversion and elementary operations follow their primitive or libm definitions.
All floating-point inputs are accepted; a domain error can return NaN, and overflow can return infinity.
These low-level operations return no `Error`. They write no caller buffer.
Angles use radians. Logarithms and exponentials take numbers without a unit.
Square root changes the unit to its square root; hypot retains the common unit of its inputs.
Rounding retains the numeric unit; finiteness has no unit. f32 operations round to f32; f64 operations round to f64.
This primitive contract differs from the finite-result checks of the estimation functions.

### Upstream exclusions (D1.17)

This inventory uses the upstream names in D1.17 and the public window names returned by the installed scipy module.
It does not expand the project to all scipy signal processing. No upstream implementation text was read.
The astropy package is absent. Its `LombScargle` name is in the original spec; no current method inventory is inferred.

| Upstream name | Route or scope reason |
|---|---|
| `scipy.signal.welch`, `periodogram`, `csd`, `coherence` | `welch`, `periodogram`, `cross_spectrum`, `coherence`; direct-sum and fixture routes. |
| `scipy.signal.stft`, `istft`, `hilbert` | `stft`, `istft`, `analytic_signal`; raw whole frames and periodic analytic signal. Padding and upstream normalization options are outside the declared API. |
| `scipy.signal.spectrogram` | Compose stft and squared amplitudes. No distinct spectrogram API is in PLAN.md. |
| `scipy.signal.get_window`, `scipy.signal.windows.get_window` | String dispatch is excluded. Rust uses CosineWindow and explicit kaiser/dpss parameters. |
| `scipy.signal.detrend` | Constant removal is Detrend::Constant. Linear or polynomial detrending is outside PLAN.md. |
| `scipy.signal.check_COLA` | No standalone checker is planned. istft validates nonzero squared overlap weights directly. |
| `boxcar`, `hann`, `hamming`, `blackman`, `blackmanharris`, `flattop` | The six CosineWindow variants. |
| `kaiser`, `dpss` | Explicit taper functions with the independent upstream routes above. |
| `barthann`, `bartlett`, `bohman`, `cosine`, `lanczos`, `nuttall`, `parzen`, `triang` | Other fixed window shapes. PLAN.md and spec/cosine_window.yaml select six shapes. These shapes are outside that list. |
| `chebwin`, `exponential`, `gaussian`, `general_cosine`, `general_gaussian`, `general_hamming`, `kaiser_bessel_derived`, `taylor`, `tukey` | Additional parameterized shapes. PLAN.md selects kaiser and dpss only. General coefficient and other parameter APIs are outside that list. |
| `windows` | Module alias in the installed windows namespace; not a function. |
| `astropy.timeseries.LombScargle` | Weighted multi-term power is covered by lomb_scargle and its fast form. Object fitting, plotting, grid selection and band-search significance APIs are not in PLAN.md. false_alarm_probability is explicitly a single-frequency probability. No astropy numerical comparison is claimed. |

### Validation bounds (D7.3)

The following table accounts for every validation clause in every spec file.
Each named target is checked by `validation_clauses_have_tests_and_audited_bounds`.
No numeric spec limit was raised. Most validation clauses state an identity or a route, with no numeric limit.
For such clauses, a test tolerance is an observed regression threshold, not a new accuracy promise.
Finite-difference step sizes, integration truncation, asymptotic comparisons and Monte Carlo scatter limits are method checks.
They do not replace a stricter fixture or oracle bound for the underlying function.

The explicit limits and their comparisons are:

| Spec limit | Test comparison | Result |
|---|---|---|
| kaiser: 8 eps for every beta | tests/taper.rs fixture replay tightened from 128 eps times scale to 8; fixture scale is one. Fresh windows_and_kaiser and the large-beta reproducer use 8 eps. | Within spec. |
| polar: 1e-14 times (1+abs(expected)) in f64 | tests/polar.rs uses that componentwise bound. fresh_polar_f64 now uses the same componentwise bound, replacing a global 8e-14 bound. f32 has no spec numeric limit. | Within spec. |
| tone_frequency fixture: 1e-10 f64, 64 eps times scale f32 | tests/tone.rs::fixtures_f64/f32 and fresh_tone_f64/f32 use these bounds. | Within spec. |
| tone_frequency random-size property: 1e-9 | tests/tone.rs::property_sizes_and_frequencies uses 1e-9. This is a separate validation clause from the fixture limit. | Equal to clause. |
| fast Lomb-Scargle: about 1e-10 for well-posed input | tests/uneven.rs::fast_agrees_with_direct tightened from 1e-8 to 1e-10. fresh_lomb_scargle_fast_f64 tightened from 1e-5 to 1e-10. f32 fresh bound is 5e-3; no f32 numeric spec limit was previously stated. | f64 within spec; f32 bound now explicit in validation. |
| fast frequency-grid spacing: 16 eps relative to the larger step | This is an input rule, not an output tolerance. tests/uneven.rs::errors_name_the_argument tests unequal grids. | No output bound substituted. |
| adaptive iteration: 1e-13 change, at most 2000 steps | This is a stopping rule, not a bound on oracle error. Fixture comparisons use 64 eps times fixture scale. | Distinct quantities. |
| naff separated tones | No numeric spec accuracy limit. tests/tone.rs uses 1e-3 for separated frequencies; it does not claim the single-tone fixture limit for later residual tones. | No spec limit exceeded. |

Other fixture bounds are 8 eps times scale for cosine windows, 256 eps times scale for DPSS,
64 eps times scale for Welch, multitaper and direct Lomb-Scargle, and 128 eps times scale for frame transforms.
Cross-family fixtures use 1e-10 times scale. DRW scalar fixtures use 1e-14 times scale;
likelihood uses 1e-11 times max(scale,1), fitted mean uses 1e-10 times max(scale,1), and simulation uses 1e-12 times scale.
These specs state no tighter numeric limit. Fresh SVERIF cross, multitaper, structure-function and likelihood bounds are likewise regression thresholds.
Uncertainty checks use exact bit equality for values, impulse sums for linear moments, finite differences for derivatives and fixed-seed scatter for nonlinear statistics.
The bounds in these checks measure different quantities. No empirical scatter tolerance is presented as a deterministic value bound.

| Spec | Route | Validation clause | Test | Bound comparison |
|---|---|---|---|---|
| `spec/analytic_signal.yaml` | O | 4 fixture rows against scipy.signal.hilbert values, in f64 | `tests/frames.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/analytic_signal.yaml` | O | the same rows in f32 | `tests/frames.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/analytic_signal.yaml` | P | harmonics at odd and even lengths | `tests/frames.rs::analytic_harmonics_at_other_odd_and_even_lengths` | No numeric bound in this clause; regression/property check. |
| `spec/analytic_signal.yaml` | P | exact variances match impulse sums and the values have the bits of analytic_signal | `tests/frames.rs::exact_uncertainties_match_impulse_sums_and_values_have_identical_bits` | No numeric bound in this clause; regression/property check. |
| `spec/analytic_signal.yaml` | P | invalid input names its argument and keeps the output | `tests/frames.rs::input_errors_name_arguments_and_preserve_output` | No numeric bound in this clause; regression/property check. |
| `spec/coherence.yaml` | O | 24 fixture rows against a direct sum in the generator | `tests/cross.rs::coherence_matches_the_direct_sum` | No numeric bound in this clause; regression/property check. |
| `spec/coherence.yaml` | P | a scaled copy has coherence 1 and a known gain | `tests/cross.rs::scaled_copy_has_unit_coherence_and_the_gain` | No numeric bound in this clause; regression/property check. |
| `spec/coherence.yaml` | P | one segment and short inputs give errors | `tests/cross.rs::one_segment_and_short_inputs_give_errors` | No numeric bound in this clause; regression/property check. |
| `spec/complex.yaml` | P | the tone tests build every complex sample with Complex::new and check the result | `tests/tone.rs::property_sizes_and_frequencies` | No numeric bound in this clause; regression/property check. |
| `spec/cosine_window.yaml` | O | 60 fixture rows against scipy.signal.windows values, for f64 and f32 | `tests/window.rs::cosine_window_replays_the_fixtures` | No numeric bound in this clause; regression/property check. |
| `spec/cosine_window.yaml` | P | an empty buffer is an error | `tests/window.rs::an_empty_window_is_an_error` | No numeric bound in this clause; regression/property check. |
| `spec/cross_spectrum.yaml` | O | 24 fixture rows of the cross spectrum against a direct sum in the generator | `tests/cross.rs::cross_spectrum_matches_the_direct_sum` | No numeric bound in this clause; regression/property check. |
| `spec/cross_spectrum.yaml` | P | with y equal to x the result is the welch power | `tests/cross.rs::self_cross_spectrum_is_welch` | No numeric bound in this clause; regression/property check. |
| `spec/cross_spectrum.yaml` | P | a delay gives a negative linear phase | `tests/cross.rs::delay_gives_negative_linear_phase` | No numeric bound in this clause; regression/property check. |
| `spec/cross_spectrum.yaml` | P | the f32 form runs | `tests/cross.rs::f32_runs` | No numeric bound in this clause; regression/property check. |
| `spec/cross_spectrum.yaml` | P | invalid input and short buffers give errors | `tests/cross.rs::invalid_inputs_give_errors` | No numeric bound in this clause; regression/property check. |
| `spec/dpss.yaml` | O | 3 fixture rows of tapers and 3 of ratios, scipy.signal.windows.dpss values | `tests/taper.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/dpss.yaml` | O | the same rows in f32 | `tests/taper.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/dpss.yaml` | P | orthonormality, symmetry and sign rules at 7 sizes | `tests/taper.rs::orthonormal_tapers_at_other_sizes` | No numeric bound in this clause; regression/property check. |
| `spec/dpss.yaml` | P | eigen-residual of the tridiagonal problem at the bandwidth limits, and the ratio sum 2W | `tests/taper.rs::bandwidth_boundaries_and_singleton` | No numeric bound in this clause; regression/property check. |
| `spec/dpss.yaml` | P | invalid arguments are named and outputs stay unchanged | `tests/taper.rs::invalid_inputs_name_the_argument_and_preserve_outputs` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | O | analytic constructor and power-law definitions at independent selected points | `tests/sverif.rs::audit_definition_oracles` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | O | covariance, structure function and power equal the oracle | `tests/drw.rs::covariance_structure_function_and_power_equal_the_oracle` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | O | the likelihood equals the dense form | `tests/drw.rs::log_likelihood_equals_the_dense_form` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | O | the fitted mean equals the dense least squares mean | `tests/drw.rs::fit_mean_equals_the_dense_least_squares_mean` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | O | the first simulated values match the oracle | `tests/drw.rs::splitmix_and_first_simulated_values_match_the_oracle` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | P | the power integrates to the variance | `tests/drw.rs::power_integrates_to_the_variance` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | P | the uncertainty forms match finite differences | `tests/drw.rs::uncertainty_forms_match_finite_differences` | No numeric bound in this clause; regression/property check. |
| `spec/drw.yaml` | P | every limited argument has an error | `tests/drw.rs::every_limited_argument_has_an_error` | No numeric bound in this clause; regression/property check. |
| `spec/false_alarm_probability.yaml` | O | independent mpmath beta-tail integral at fresh inputs | `tests/sverif.rs::fresh_uneven_f64` | No numeric bound in this clause; regression/property check. |
| `spec/false_alarm_probability.yaml` | P | closed forms of the beta tail | `tests/uneven.rs::false_alarm_closed_forms` | No numeric bound in this clause; regression/property check. |
| `spec/false_alarm_probability.yaml` | P | invalid arguments are errors | `tests/uneven.rs::false_alarm_errors` | No numeric bound in this clause; regression/property check. |
| `spec/kaiser.yaml` | O | 15 fixture rows, for f64 and f32 | `tests/taper.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/kaiser.yaml` | O | the same 15 rows in f32 | `tests/taper.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/kaiser.yaml` | P | the window is finite, in 0 to 1 and symmetric for betas up to 1e300 | `tests/taper.rs::window_figures_and_kaiser_properties` | No numeric bound in this clause; regression/property check. |
| `spec/kaiser.yaml` | P | an invalid beta or length names its argument | `tests/taper.rs::invalid_inputs_name_the_argument_and_preserve_outputs` | No numeric bound in this clause; regression/property check. |
| `spec/lightcurve.yaml` | O | independent Pearson sums, pair scatter, sample variance and zero-correlation Fisher series | `tests/sverif.rs::audit_definition_oracles` | No numeric bound in this clause; regression/property check. |
| `spec/lightcurve.yaml` | S | a constant series gives minus two noise variance | `tests/lightcurve.rs::constant_series_gives_minus_two_noise_variance` | No numeric bound in this clause; regression/property check. |
| `spec/lightcurve.yaml` | S | a ramp on an even grid gives lag squared | `tests/lightcurve.rs::ramp_on_even_grid_gives_lag_squared` | No numeric bound in this clause; regression/property check. |
| `spec/lightcurve.yaml` | P | errors leave the outputs unchanged | `tests/lightcurve.rs::structure_function_errors_leave_outputs` | No numeric bound in this clause; regression/property check. |
| `spec/lightcurve.yaml` | S | the interpolated self correlation and the shift | `tests/lightcurve.rs::interpolated_self_correlation_and_shift` | No numeric bound in this clause; regression/property check. |
| `spec/lightcurve.yaml` | P | the discrete form is mirrored by a swap | `tests/lightcurve.rs::discrete_self_correlation_is_mirrored_by_swap` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | O | 8 fixture rows against the generator, in f64 | `tests/uneven.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | O | the same rows in f32 | `tests/uneven.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | P | errors name the argument | `tests/uneven.rs::errors_name_the_argument` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | P | a bad std_dev is named | `tests/uneven.rs::std_dev_errors_name_std_dev` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | P | no input makes the function panic | `tests/uneven.rs::no_input_panics` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | P | the value has the bits of lomb_scargle and the scatter matches | `tests/uneven.rs::uncertainty_value_bits_and_scatter` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle.yaml` | P | the uncertainty is exact for small errors | `tests/uneven.rs::uncertainty_is_exact_for_small_errors` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle_fast.yaml` | O | independent weighted least-squares oracle; f64 absolute bound 1e-10 | `tests/sverif.rs::fresh_lomb_scargle_fast_f64` | Explicit bound; comparison recorded above. |
| `spec/lomb_scargle_fast.yaml` | O | independent weighted least-squares oracle; f32 absolute bound 5e-3 | `tests/sverif.rs::fresh_lomb_scargle_fast_f32` | Explicit bound; comparison recorded above. |
| `spec/lomb_scargle_fast.yaml` | S | the fast result agrees with the direct method lomb_scargle | `tests/uneven.rs::fast_agrees_with_direct` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle_fast.yaml` | P | the f32 form runs | `tests/uneven.rs::fast_f32_runs` | No numeric bound in this clause; regression/property check. |
| `spec/lomb_scargle_fast.yaml` | P | errors name the argument | `tests/uneven.rs::errors_name_the_argument` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | O | 2 fixture rows against the generator, in f64 | `tests/multitaper.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | O | the same rows in f32 | `tests/multitaper.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | P | white noise has a mean density of variance over rate | `tests/multitaper.rs::white_noise_has_mean_density_of_variance_over_rate` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | P | invalid input is named and power stays unchanged | `tests/multitaper.rs::invalid_inputs_name_arguments_and_leave_power_unchanged` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | P | uncertainty values have the bits of the plain functions and zero noise gives zero | `tests/multitaper.rs::uncertainty_values_have_the_bits_of_the_plain_functions_and_zero_gives_zero` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | P | a Monte Carlo with a fixed seed matches the scatter and the bias | `tests/multitaper.rs::monte_carlo_scatter_and_bias_match_the_uncertainty` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | P | a bad std_dev is named | `tests/multitaper.rs::invalid_std_dev_names_std_dev` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper.yaml` | P | other sizes give finite nonnegative results without panics | `tests/multitaper.rs::sizes_without_fixtures_give_finite_nonnegative_results_without_panics` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_adaptive.yaml` | O | 2 fixture rows against the generator, in f64 | `tests/multitaper.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_adaptive.yaml` | O | the same rows in f32 | `tests/multitaper.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_adaptive.yaml` | P | invalid input is named and power stays unchanged | `tests/multitaper.rs::invalid_inputs_name_arguments_and_leave_power_unchanged` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_f_test.yaml` | O | 2 fixture rows against the generator, in f64 | `tests/multitaper.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_f_test.yaml` | O | the same rows in f32 | `tests/multitaper.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_f_test.yaml` | P | the value is large at a line and does not depend on the scale | `tests/multitaper.rs::f_test_is_large_at_a_line_and_scale_free` | No numeric bound in this clause; regression/property check. |
| `spec/multitaper_f_test.yaml` | P | invalid input is named and the output stays unchanged | `tests/multitaper.rs::invalid_inputs_name_arguments_and_leave_power_unchanged` | No numeric bound in this clause; regression/property check. |
| `spec/naff.yaml` | O | for the 15 fixture rows of tone, the first tone has the bits of tone_frequency | `tests/tone.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/naff.yaml` | O | two independent analytic tones ten bins apart are found at four sizes | `tests/tone.rs::naff_finds_two_tones_ten_bins_apart` | No numeric bound in this clause; regression/property check. |
| `spec/naff.yaml` | P | out and count errors are named | `tests/tone.rs::errors_name_the_argument` | No numeric bound in this clause; regression/property check. |
| `spec/periodogram.yaml` | O | independent direct Fourier sums at fresh inputs in f64 and f32 | `tests/sverif.rs::fresh_cross_family_f64` | No numeric bound in this clause; regression/property check. |
| `spec/periodogram.yaml` | P | the periodogram is a one-segment welch result | `tests/cross.rs::periodogram_is_one_segment_welch` | No numeric bound in this clause; regression/property check. |
| `spec/periodogram.yaml` | P | invalid input gives errors | `tests/cross.rs::invalid_inputs_give_errors` | No numeric bound in this clause; regression/property check. |
| `spec/polar.yaml` | O | 12 fixture rows, error limit 1e-14 times (1 + abs(expected)), in f64 | `tests/polar.rs::polar_replays_the_fixtures` | Explicit bound; comparison recorded above. |
| `spec/polar.yaml` | P | a value that is zero within its uncertainty is an error | `tests/polar.rs::a_value_that_is_zero_within_its_uncertainty_is_an_error` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | O | inverse DC-only frame equals the constant from the inverse DFT definition | `tests/sverif.rs::audit_definition_oracles` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | O | 2 fixture rows of stft, in f64 | `tests/frames.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | O | the same rows in f32 | `tests/frames.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | P | istft recovers the covered samples at other sizes | `tests/frames.rs::inverse_recovers_covered_samples_at_other_sizes` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | P | invalid input names its argument and keeps the output | `tests/frames.rs::input_errors_name_arguments_and_preserve_output` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | P | exact variances match impulse sums and the values have the bits of stft | `tests/frames.rs::exact_uncertainties_match_impulse_sums_and_values_have_identical_bits` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | P | a bad std_dev or a short variance buffer is named | `tests/frames.rs::uncertainty_errors_name_std_dev_and_short_buffers` | No numeric bound in this clause; regression/property check. |
| `spec/stft.yaml` | P | all-zero windows, gaps and extreme values give errors and no panic | `tests/frames.rs::all_zero_windows_gaps_and_extreme_values_return_errors_without_panics` | No numeric bound in this clause; regression/property check. |
| `spec/tone_frequency.yaml` | O | 15 fixture rows, error limit 1e-10 in f64 | `tests/tone.rs::fixtures_f64` | Explicit bound; comparison recorded above. |
| `spec/tone_frequency.yaml` | O | the same rows in f32, error limit 64 epsilon times the scale | `tests/tone.rs::fixtures_f32` | Explicit bound; comparison recorded above. |
| `spec/tone_frequency.yaml` | P | random frequencies at 7 sizes are found to 1e-9 | `tests/tone.rs::property_sizes_and_frequencies` | Explicit bound; comparison recorded above. |
| `spec/tone_frequency.yaml` | P | invalid input names its argument | `tests/tone.rs::errors_name_the_argument` | No numeric bound in this clause; regression/property check. |
| `spec/tone_frequency.yaml` | P | a bad std_dev is named | `tests/tone.rs::std_dev_errors_name_std_dev` | No numeric bound in this clause; regression/property check. |
| `spec/tone_frequency.yaml` | P | bits, zero noise, a Monte Carlo of the scatter and a lower bound for the uncertainty | `tests/tone.rs::uncertainty_bits_zero_monte_carlo_and_bound` | No numeric bound in this clause; regression/property check. |
| `spec/transfer_function.yaml` | O | 24 fixture rows each of H1 and H2 against a direct sum in the generator | `tests/cross.rs::transfer_functions_match_the_direct_sum` | No numeric bound in this clause; regression/property check. |
| `spec/transfer_function.yaml` | P | a delay gives a negative linear phase | `tests/cross.rs::delay_gives_negative_linear_phase` | No numeric bound in this clause; regression/property check. |
| `spec/transfer_function.yaml` | P | a scaled copy gives the gain | `tests/cross.rs::scaled_copy_has_unit_coherence_and_the_gain` | No numeric bound in this clause; regression/property check. |
| `spec/transfer_function.yaml` | P | invalid input gives errors | `tests/cross.rs::invalid_inputs_give_errors` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | O | 32 fixture rows against scipy.signal.welch values, for f64 | `tests/welch.rs::fixtures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | O | the same 32 rows in f32 | `tests/welch.rs::fixtures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | block input has the bits of the batch function at 6 sizes | `tests/welch.rs::blocks_have_the_same_bits_as_batch_at_other_sizes` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | invalid input names its argument and leaves power unchanged | `tests/welch.rs::invalid_inputs_name_arguments_and_leave_power_unchanged` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | uncertainty values have the bits of the batch power; zero noise gives zero | `tests/welch.rs::uncertainty_values_have_batch_bits_and_zero_noise_is_zero` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | derivatives match finite differences and the bias is quadratic | `tests/welch.rs::overlap_derivatives_match_finite_differences_and_bias_is_quadratic` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | a fixed-seed Monte Carlo checks scatter, bias and degrees of freedom | `tests/welch.rs::fixed_seed_monte_carlo_checks_scatter_bias_and_degrees_of_freedom` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | density obeys Parseval and the spectrum has the window gain | `tests/welch.rs::density_obeys_parseval_and_spectrum_has_the_window_gain` | No numeric bound in this clause; regression/property check. |
| `spec/welch.yaml` | P | an invalid block does not change the stream and an incomplete stream is an error | `tests/welch.rs::invalid_stream_blocks_are_atomic_and_incomplete_streams_return_an_error` | No numeric bound in this clause; regression/property check. |
| `spec/window_figures.yaml` | O | independent mpmath sums for coherent gain and noise bandwidth at fresh exact inputs | `tests/sverif.rs::fresh_window_figures_f64` | No numeric bound in this clause; regression/property check. |
| `spec/window_figures.yaml` | O | the same independent window-figure sums in f32 | `tests/sverif.rs::fresh_window_figures_f32` | No numeric bound in this clause; regression/property check. |
| `spec/window_figures.yaml` | P | exact values for a rectangular window, a triangle and large samples | `tests/taper.rs::window_figures_and_kaiser_properties` | No numeric bound in this clause; regression/property check. |
| `spec/window_figures.yaml` | P | an empty, nonfinite or zero-sum window names window | `tests/taper.rs::invalid_inputs_name_the_argument_and_preserve_outputs` | No numeric bound in this clause; regression/property check. |

### Audit outcomes and limits

F6 is closed. The complete function lists include constructors, stream methods, workspace helpers and primitive trait methods.
D1.17, D6.1-D6.4, D6.6, D6.7, D7.3 and D7.8 have an explicit audit here.
D6.6 records source availability and missing reasons. It does not claim the absent paper text was read again.
The bibliography still has 26 gaps; none was hidden or replaced with an unsupported citation.
Independent routes are now recorded for window figures, the fast method, single-frequency probability, inverse frames and definition models.
The NAFF analytic two-tone test is an oracle, not merely a closure with tone_frequency.
Original F4 range, precision, uncertainty and fresh-point coverage gaps outside this documentation audit remain open.
No failing numerical test was suppressed. New audit tests are short and use no network or external process.

### Verification for R2-6

- `cargo test --offline --test sverif --test taper --test uneven`: 54, 6 and 11 tests pass. Suite times are 1.35 s, 0.12 s and 0.50 s.
- `cargo test --offline --doc`: 54 examples pass. Each function has an example; the Float example calls all eleven primitive methods.
- `RUSTDOCFLAGS="-D missing_docs -D warnings" cargo doc --offline --no-deps`: passes.
- `cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings`: passes.
- `python3 -I tools/check_specs.py`: 23 specs pass. Bibliography `--write` and `--check` pass.
- The source diff contains comments only. Fixtures, common test helpers and oracle generators are unchanged.

The gate needs a writable npm cache for the Node packaging tests.
The command is `npm_config_cache="$PWD/target/sverif-cache/npm" bash tools/gate.sh`.
The cache is build output. No repository setting was changed.
The audit embeds its spec and test inputs at compile time. It runs without repository paths at runtime.
All 54 SVERIF tests also pass from an isolated working directory.
The package-test build cache was cleared after it reused a binary with the old filesystem audit.
The package archive was checked to contain the embedded-input version before this retry.
Only build output was cleared. The gate command and package checks were not changed.
The fresh unpacked-crate run passed all 212 tests. The later Go lint check also needs `XDG_CACHE_HOME="$PWD/target/sverif-cache"` because the default cache is read-only.
The final command sets both XDG_CACHE_HOME and npm_config_cache. These are environment overrides only.

Session-limit status: the documentation and test work is complete. The task-specific 54 SVERIF tests, 54 doctests and fresh 212 package tests passed.
Go build, vet, format, static analysis and race tests passed with the writable cache settings.
The continuous gate retry was still running at the session limit. A full `tools/gate.sh` exit 0 and final `GATE GREEN` are not claimed for this audit run.
Run the gate with both cache overrides stated above to complete that verification.

### R2-6 retained review verification

The test conflict is resolved. Both additions remain in `tests/sverif.rs`:
the public documentation audit and the uneven-sampling and tone checks.
No algorithm, fixture, or source registration changed in this continuation.

The validation audit now matches each spec clause to its full report row.
The match includes its path, route, description, and test target.
Bound checks inspect the named test function. They cannot pass by matching their own assertion text.
The bound checks cover Kaiser, polar, fast Lomb-Scargle, and tone fixture comparisons.

- `cargo test --offline --locked --test sverif`: 73 pass, none ignored, in 1.32 s.
- `cargo test --offline --locked --doc`: 54 examples pass.
- `cargo test --offline --locked --test taper --test uneven`: 6 and 11 pass.
- `python3 -I tools/bibliography.py --write` and `--check`: pass.

These results supersede the earlier session-limit status for the focused checks.
The existing source gaps remain explicit. No new outside source was needed or read.

Full gate result for this continuation:
`XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" bash tools/gate.sh`
exited 0. Its last line was `GATE GREEN`.
The unpacked crate passed 231 tests. Go race tests and all five cross builds passed.
Ada proved all 20 checks and passed all 75 tests.
This result supersedes the earlier session-limit status for the full gate.
The gate script was not changed.
## Recheck 2: F4 proofs added in tests/sverif.rs (Welch, cross, multitaper)

All tests below pass in about 1 s for the whole suite. Measured values come from the asserts.

| Entry | Test | Result |
|---|---|---|
| D4.5 | yes | Recheck 2: f4_d4_5_welch_white_noise_density_is_two_variance_over_rate passes at 5% for fixed-seed noise; welch::density_obeys_parseval_and_spectrum_has_the_window_gain proves density integration. |
| D4.6 | yes | Recheck 2: f4_d4_6_coherence_is_unchanged_by_independent_scalings passes at 1e-12 for factors 7.5 and 0.125; d4_4_to_d4_8_welch_and_cross_properties proves quadratic power scaling. |
| D4.7, D4.8 | f4_d4_7_d4_8_delayed_copy_has_unit_coherence_equal_h1_h2_and_linear_phase | Delay of 2 samples: coherence above 0.95, H1 and H2 within 5%, cross phase equals H1 phase and is within 0.15 rad of -2 pi f d. |
| D3.11 | yes | R3: `f4_d3_11_zero_spectral_bins_give_zero_coherence_and_zero_transfer_free_cross` checks zero Pxx, zero Pyy and both, for f32 and f64. All nine bins give zero coherence and cross power. One segment gives InvalidInput naming x and preserves output. |
| D4.11 | PARTIAL | R3: `f4_d4_11_one_taper_equals_periodogram_and_adaptive_stays_bounded` proves one-taper closure and per-bin bounds from independent single-taper DFTs, for f32 and f64. The raw-weight interval [0, 1] is incompatible with the documented formula and stays open. See the R3 weight audit below. |
| D4.12 | yes | Recheck 2: f4_d4_12_f_test_is_zero_without_line_and_rises_with_amplitude passes: zero record gives zero F; increasing line amplitude at fixed residual increases F. |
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

## Recheck 2 result

The comparison base is 0a90b0a2c15df86aa18d2d8eec98825a02b6bd42.
The current statement table supersedes earlier no and SKIPPED claims.
F1, F2, F3 and F6 reproducer tests are active and pass. F5 stays closed.
F4 stays at B. Passing a partial test does not close an untested clause.
No implementation was changed. No numerical failure was found or hidden.
There were no ignored tests in tests/sverif.rs on the base or after this check.
The missing proofs have no failing reproducer. No artificial failure was added.

`cargo test --offline --test sverif`: 93 passed, 0 failed, 0 ignored; 1.38 s.
The focused command also selected taper, frames, welch, cross, multitaper, uneven,
tone, drw and lightcurve with `--test` options. All 188 tests passed.
The longest suite was multitaper at 14.35 s. No test was added in this row.
`python3 -I tools/sverif/fresh_points.py` exits 0. The generated table is unchanged.
The generator imports tools/oracle modules and does not call the crate.
The installed versions are mpmath 1.3.0, NumPy 2.3.5 and SciPy 1.16.3.
`python3 -I -c 'import mpmath'` succeeds; no alternate interpreter is needed.
Astropy is still absent. `cargo public-api --version` still has no such command.
The registered arXiv PDF files are still absent from docs/sources.
Those source reads remain SKIPPED. The spec and public-name audits are available.
No new source was fetched. Existing independent oracle routes were run again.
These tool limits do not replace the explicit F4 missing-proof reasons.

Binding checks in the gate passed: 58 C adapter tests, 8 shared C-point tests,
11 C light-curve tests, the Node fixture replay and the Node binding check.
The core table has 160 rows, cross has 96, and DRW has 58 including SplitMix.
The header audit counts 317 lines because it also counts the three headers.
These counts do not establish every precision or every zero-bin comparison.

The required gate command used TMPDIR under target/sverif-tmp and local caches.
It stopped at the unpacked-crate test. Cargo treated that crate as a member of
the outer workspace. This is the same setup failure recorded in Recheck 1.
The retry uses `SVERIF_PACKAGE_TMP=$(mktemp -d -t spectralest-sverif-recheck-XXXXXXXX)`
and `TMPDIR="$SVERIF_PACKAGE_TMP" XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" bash tools/gate.sh`.
This changes only process environment and temporary build output.
No workspace manifest or repository configuration was changed.
The full retry exited 0. Its last line was `GATE GREEN`.
The unpacked-crate check passed with the isolated temporary directory.
The gate also passed Python, C and wasm replays, Go race tests and five cross
builds, the remaining language checks, and Ada proof and AUnit checks.

Final structural checks pass: all six findings have a closure or open grade;
the report ends with the required grade, date and base commit; the follow-up
file has three R3 blocks; and every protected path has an empty diff to base.
The fresh-point generator, tests and fixture values remain unchanged.
F4 needs the three R3 proof groups. The overall grade therefore remains B.

## R3 cross and adaptive proofs

This section supersedes the earlier D3.11 and D4.11 proof gaps.
Only tests and this report change. No oracle row or product code changes.

Given zero Pxx and zero Pyy separately, when
`tests/sverif.rs::f4_d3_11_zero_spectral_bins_give_zero_coherence_and_zero_transfer_free_cross`
runs, then each bin has zero coherence and cross power. The test uses f32 and f64.
It also checks both powers zero and a nonzero self-coherence control.
Each zero case rejects one segment with `InvalidInput` naming `x`.
The error reason is checked and the sentinel output stays unchanged.

Given three fixed-seed white-noise records, when
`tests/sverif.rs::f4_d4_11_one_taper_equals_periodogram_and_adaptive_stays_bounded`
runs, then each adaptive bin is between the single-taper extrema.
The test uses four DPSS tapers, lengths 31 and 32, rates 1 and 4, and both types.
It checks every returned bin, including DC and even-length Nyquist.
The reference uses separate `dpss` output and direct sine and cosine sums.
It does not read estimator scratch or call an estimator to form the extrema.
Each single-taper power is `|DFT(h_k x)|^2 / rate`, without one-sided doubling.
The bound margin is `64 * epsilon(T) * max_k(S_k)` for that bin.
This follows the existing multitaper regression tolerance. The spec gives no
stricter numerical bound. The original one-taper periodogram check is retained.
The adaptive one-taper output is also checked against the equal-weight output.

### R3 adaptive-weight interval audit

Given the equation in `spec/multitaper_adaptive.yaml` and
`docs/methods/multitaper.md#multitaper_adaptive`, take
`d_k = sqrt(r_k) S / (r_k S + (1 - r_k) V)`.
This is an algebra check of the local formula. No external source was read.
For `0 < r_k <= 1`, `S >= 0`, `V >= 0` and positive denominator,
`0 <= d_k <= 1 / sqrt(r_k)`. Thus `0 <= d_k^2 <= 1 / r_k`.
Neither raw interval is in general `[0, 1]`.
For example, `r_k = 1/4`, `S = 4`, `V = 1` gives denominator `7/4`,
`d_k = 8/7` and `d_k^2 = 64/49`. Both exceed one.
The named adaptive test checks this calculation as well as the bin bounds.
These are formula inputs, not a claim about a measured DPSS concentration.

The normalized weights are `alpha_k = d_k^2 / sum_j(d_j^2)`.
When the sum is positive, `0 <= alpha_k <= 1` and `sum_k(alpha_k) = 1`.
Therefore `min_k(S_k) <= sum_k(alpha_k S_k) <= max_k(S_k)`.
If the weight sum vanishes, `src/multitaper.rs::adapt` keeps its current estimate.
The initial estimate is the mean of the first one or two taper spectra.
Each later estimate is a weighted mean. These estimates lie within the extrema.
The all-zero record gives zero for the same reason.

D3.11 is closed. The power-bound part of D4.11 is proved.
The raw-weight `[0, 1]` statement in `docs/sverif/dod.md` remains open.
Changing the product formula or the statement is outside this tests-only row.
F4 and the overall grade stay B. The other F4 proof gaps are unchanged.

R3 focused validation:
`cargo test --offline --locked --test sverif --test cross --test multitaper`
passes all 112 tests, with none ignored. SVERIF takes 1.23 s, cross 0.05 s,
and multitaper 12.73 s. The changed tests are below the one-minute limit.
`cargo clippy --offline --locked --workspace --all-targets -- -D warnings`,
`cargo fmt --all --check` and the lint-standard check pass.

R3 full gate:
`TMPDIR=$(mktemp -d -t spectralest-r3-cross-XXXXXXXX) XDG_CACHE_HOME=/tmp/spectralest-r3-cross-cache npm_config_cache=/tmp/spectralest-r3-cross-cache/npm bash tools/gate.sh`
exits 0. Its last line is `GATE GREEN`.
The unpacked crate passes 251 tests. Go race tests and all five cross builds pass.
Ada proves all 20 checks and passes all 75 AUnit tests.
No gate configuration is changed.

SVERIF: B 2026-12-27 0a90b0a2c15df86aa18d2d8eec98825a02b6bd42

## R3 range clauses and overflow witnesses

This section updates D3.1 and D3.4. Earlier R2 notes describe the earlier checks.
Product code, spec bounds, oracle rows and fixtures are unchanged.
All test names below refer to `tests/sverif.rs`, unless a path is given.
`r3_range_matrix_names_each_spec_and_active_test` checks the spec set and paired test names.
A suffix `f64/f32` means the two active tests with those suffixes.
Each row names the accepted side and the rejected side of a clause.
Rules inherited from another spec use that spec's rows below.

### Range-note matrix

| Spec and clause | Accepted endpoint or property | Rejected endpoint or reachability limit | Tests |
|---|---|---|---|
| `spec/complex.yaml`: any T, no limit | Signed zero, finite values, infinities and NaN keep their bits. | No rejected endpoint exists. The constructor stores the fields. | `r3_tone_polar_complex_ranges_f64/f32` |
| `spec/cosine_window.yaml`: length 1 through u32::MAX | One sample gives exactly one for each kind and symmetry. | Empty output names out. Large lengths: L1 below. | `r3_tone_polar_complex_ranges_f64/f32` |
| `spec/cosine_window.yaml`: symmetric halves | Reflected entries have equal bits for all kinds. | Periodic windows do not have this promise. | `r3_tone_polar_complex_ranges_f64/f32`; `d3_10_one_point_windows_are_one_and_symmetric_halves_match` |
| `spec/kaiser.yaml`: finite beta at least zero | Zero, smallest positive subnormal and largest finite beta pass. | Negative beta, NaN and both infinities name beta. | `r2_taper_boundaries_f64/f32` |
| `spec/kaiser.yaml`: length and input-error preservation | Singleton passes. | Empty output names out; bad beta preserves output. Large lengths: L1. | `r2_taper_boundaries_f64/f32` |
| `spec/window_figures.yaml`: 1 through u32::MAX finite samples | Singleton and constant windows at both finite extremes pass. | Empty, NaN and both infinities name window. Large lengths: L1. | `r2_taper_boundaries_f64/f32`; `r3_tone_polar_complex_ranges_f64/f32` |
| `spec/window_figures.yaml`: nonzero sum and result fits T | Constant windows have bandwidth one, even at subnormal amplitude. | Zero and cancelling sums name window. A subnormal residual sum gives Overflow. | `r2_taper_boundaries_f64/f32` |
| `spec/dpss.yaml`: 1 <= count <= n, positive u32 n, divisible output | count=1 and count=n; n=1 and n=2 pass. | count=0, count>n, empty and indivisible output name the argument. Large n: L1. | `r2_taper_boundaries_f64/f32` |
| `spec/dpss.yaml`: finite 0 < half_bandwidth < n/2 | Smallest positive value and the adjacent interior upper value pass. | Zero, negative values, n/2, adjacent exterior upper value and nonfinite values fail. | `r2_dpss_adjacent_bandwidths_f64/f32`; `r2_taper_boundaries_f64/f32` |
| `spec/dpss.yaml`: 3*n f64 work, ratios, unchanged buffers on input error | Exact work and ratio sizes pass; unused tails keep markers. | One-short work and ratios fail with all buffers unchanged. | `r2_taper_boundaries_f64/f32` |
| `spec/dpss.yaml`: finite-norm Overflow | A valid input reaches the norm guard in f64. | The same bandwidth cannot enter the f32 API: it rounds to n/2. See the witness below. | `r3_dpss_finite_norm_overflow_f64`; `r3_dpss_overflow_witness_rounding_f32` |
| `spec/welch.yaml`: rate finite and positive | Rate one passes. | Zero, negative, NaN and infinity name rate. | `r3_spectral_ranges_f64/f32` |
| `spec/welch.yaml`: finite window, positive finite normalization | Singleton and two-sample nonzero windows pass. | Empty, all-zero and infinite windows name window. Large lengths: L1. | `r3_spectral_ranges_f64/f32` |
| `spec/welch.yaml`: overlap < n; at least n finite x | overlap=0 and n-1, exactly n samples and several segments pass. | overlap=n, n-1 samples and NaN x fail. Segment upper limit: L2. | `r3_spectral_ranges_f64/f32` |
| `spec/welch.yaml`: power n/2+1; scratch n+table | Exact buffers pass for both table widths. | One-short power and scratch fail without changing power. | `r3_spectral_ranges_f64/f32` |
| `spec/welch.yaml`: uncertainty scratch x.len()+2*n+table and output rules | Broadcast and full arrays pass; zero noise gives zero uncertainty and bias. | Short buffers and invalid std_dev fail. Shared input checks apply before the uncertainty calculation. | `r3_welch_uncertainty_ranges_f64/f32`; `tests/welch.rs::uncertainty_rejects_invalid_std_dev_and_short_buffers` |
| `spec/welch.yaml`: Overflow may leave partial output | Ordinary finite outputs pass. | Extreme finite input gives Overflow. No preservation promise applies to Overflow. | `f4_d3_3_d1_13_both_types_and_extreme_inputs_return_results_or_named_errors`; `tests/welch.rs::extreme_finite_inputs_return_overflow_without_panics` |
| `spec/cross_spectrum.yaml`: inherited Welch inputs | See the Welch rows. | These functions share the Welch normalization and input checks. | `r3_spectral_ranges_f64/f32`; `tests/cross.rs::invalid_inputs_give_errors` |
| `spec/cross_spectrum.yaml`: equal x/y length and finite y | Equal lengths pass. | One-short y and infinite y name y and preserve output. | `r3_spectral_ranges_f64/f32` |
| `spec/cross_spectrum.yaml`: out n/2+1, scratch table length | Exact output and scratch pass. | One-short output and scratch fail. | `r3_spectral_ranges_f64/f32` |
| `spec/cross_spectrum.yaml`: scratch length overflow | Zero and floor(usize::MAX/factor) return exact lengths. | The next n gives None for factor 2 in f64 and 6 in f32. No signal allocation is needed. | `r3_spectral_ranges_f64/f32` |
| `spec/coherence.yaml`: at least two segments and output length | Exactly two segments and exact output pass. | One segment names x; one-short output fails. Other errors inherit cross_spectrum. | `r3_spectral_ranges_f64/f32` |
| `spec/transfer_function.yaml`: cross errors and output length | Exact output passes for H1 and H2. | One-short output fails. Other errors inherit cross_spectrum. | `r3_spectral_ranges_f64/f32` |
| `spec/transfer_function.yaml`: equal estimates at coherence one | A delayed copy gives equal H1 and H2. | This is a conditional identity, not an input restriction. | `f4_d4_7_d4_8_delayed_copy_has_unit_coherence_equal_h1_h2_and_linear_phase` |
| `spec/periodogram.yaml`: x.len() equals window.len() | Equal lengths pass. | A different length names x. Welch input rules also apply. | `r3_spectral_ranges_f64/f32` |
| `spec/periodogram.yaml`: power and n+table scratch | Exact buffers pass. | One-short buffers name power or scratch. | `r3_spectral_ranges_f64/f32` |
| `spec/stft.yaml`: finite nonempty window, positive hop, at least one frame | Singleton window, hop=1, exactly one frame and a single-frame hop=usize::MAX pass. | Empty/nonfinite window, hop=0 and short x fail. Large lengths: L1. | `r2_frame_boundaries_and_overflow_f64/f32` |
| `spec/stft.yaml`: frame bins and 2*n scratch | Enough bins and scratch pass for odd, even and singleton sizes. | Short out and one-short scratch fail with output unchanged. | `r2_frame_boundaries_and_overflow_f64/f32` |
| `spec/stft.yaml`: FFT and direct Fourier routes | Power-of-two and other lengths pass independent oracle checks. | Algorithm choice is not an input restriction. | `fresh_stft_and_analytic_signal_f64/f32`; `r2_neighbouring_lengths_have_oracles` |
| `spec/stft.yaml`: inverse hop has no gaps, nonzero sample weights | Constant overlap-add reconstruction passes for covered samples. | Hop n+1 with multiple frames and all-zero weights fail. | `r2_frame_boundaries_and_overflow_f64/f32`; `r2_analytic_spectrum_and_frame_closure_f64/f32` |
| `spec/stft.yaml`: input preservation; partial Overflow allowed | Input errors retain output markers. | Large finite samples and tiny inverse weights give named errors or Overflow as specified by type. | `r2_frame_boundaries_and_overflow_f64/f32` |
| `spec/analytic_signal.yaml`: finite nonempty x, bounded size | Singleton, subnormal and ordinary inputs pass. | Empty/nonfinite x fails. Large lengths: L1. | `r2_frame_boundaries_and_overflow_f64/f32` |
| `spec/analytic_signal.yaml`: out n, scratch 2*n or 3*n for _u | Exact-sized uncertainty buffers pass. | One-short output or scratch fails and preserves output. | `r2_frame_boundaries_and_overflow_f64/f32` |
| `spec/analytic_signal.yaml`: scalar/full finite nonnegative std_dev | Scalar, full and zero arrays pass. | Negative, nonfinite and wrong-length std_dev fail. | `r2_frame_boundaries_and_overflow_f64/f32`; `r2_analytic_spectrum_and_frame_closure_f64/f32` |
| `spec/analytic_signal.yaml`: Fourier routes and error writes | Both routes replay the oracle; input errors retain output. | Overflow has no atomic-output promise. | `fresh_stft_and_analytic_signal_f64/f32`; `r2_frame_boundaries_and_overflow_f64/f32` |
| `spec/multitaper.yaml`: named inputs and preserved power | Finite x, positive rate, count=1 and count=n pass. | Empty x, zero rate, count=0 or n+1, bandwidth zero or n/2 fail. | `r3_multitaper_ranges_f64/f32` |
| `spec/multitaper.yaml`: n/2+1 power, count*(n+4)+5*n scratch | Exact sizes pass. | One-short sizes fail and preserve power. | `r3_multitaper_ranges_f64/f32` |
| `spec/multitaper.yaml`: nonfinite result gives Overflow | Oracle outputs are finite in both types. | A finite input with squared amplitude too large gives Overflow. | `fresh_multitaper_family_f64/f32`; `d3_4_overflow_is_returned_for_a_result_that_does_not_fit` |
| `spec/multitaper.yaml`: scalar/full finite nonnegative std_dev | Both zero-noise shapes give zero uncertainty and bias. | Empty, wrong-length, negative, NaN and infinite noise fail without output writes. | `r3_multitaper_ranges_f64/f32` |
| `spec/multitaper_adaptive.yaml`: inherits multitaper | Both count endpoints and exact buffers pass. | The same one-short buffers and bad arguments fail. | `r3_multitaper_ranges_f64/f32` |
| `spec/multitaper_f_test.yaml`: at least two tapers, f and scratch | Two tapers, exact f and exact scratch pass on zero input. | One taper, one-short f and one-short scratch fail. | `r3_multitaper_ranges_f64/f32`; `r3_residual_free_f_test_f64/f32` |
| `spec/multitaper_f_test.yaml`: no line; no residual | Zero input gives exactly zero in every bin. | Nonzero constant input gives Overflow with exact zero residual. | `r3_residual_free_f_test_f64/f32` |
| `spec/lomb_scargle.yaml`: finite nonnegative frequencies, any order | Zero and a positive frequency in descending order pass. | Negative, NaN and infinite frequencies fail. No finite upper cutoff is specified. | `r3_uneven_ranges_f64/f32` |
| `spec/lomb_scargle.yaml`: scalar/full positive finite std_dev | Both shapes with positive noise pass. | Zero, negative, NaN, infinity and wrong lengths fail. | `r3_uneven_ranges_f64/f32`; `d3_17_uncertainty_forms_f64/f32` |
| `spec/lomb_scargle.yaml`: terms 1..4, samples above rank | Both term endpoints, both mean options and exactly rank+1 samples pass. | Terms 0 and 5 and exactly rank samples fail. | `r3_uneven_ranges_f64/f32` |
| `spec/lomb_scargle.yaml`: power buffer and error preservation | Exact power length passes. | Empty power with a requested frequency fails. Invalid inputs preserve marker values. | `r3_uneven_ranges_f64/f32` |
| `spec/lomb_scargle.yaml`: near-zero power has no symmetric uncertainty | The _u form reports a first-order quantity, not a symmetric confidence interval at zero. | This is a statistical interpretation, not a rejected input endpoint. | `d3_17_uncertainty_forms_f64/f32`; `tests/uneven.rs::uncertainty_is_exact_for_small_errors` |
| `spec/lomb_scargle_fast.yaml`: at least two equally spaced rising frequencies, 16 eps tolerance | Two frequencies pass. A three-point grid at the exact tolerance passes. | Empty, singleton, constant, descending and one-epsilon-beyond-tolerance grids fail. | `r3_uneven_ranges_f64/f32` |
| `spec/lomb_scargle_fast.yaml`: scratch size and unspecified contents | Exact queried length passes. No assertion constrains returned scratch contents. | One-short scratch fails. Inherited Lomb rules apply. | `r3_uneven_ranges_f64/f32` |
| `spec/lomb_scargle_fast.yaml`: size query errors | Count two passes. | Count one names frequencies; usize::MAX gives Overflow without allocation. | `r3_uneven_ranges_f64/f32` |
| `spec/false_alarm_probability.yaml`: finite power in [0,1] | Power zero gives one; power one gives zero. | Adjacent values below zero and above one, NaN and infinity fail. | `r3_uneven_ranges_f64/f32` |
| `spec/false_alarm_probability.yaml`: terms and samples | Terms 1 and 4, both mean options, samples=rank+1 pass. | Terms 0 and 5 and samples=rank fail. | `r3_uneven_ranges_f64/f32` |
| `spec/false_alarm_probability.yaml`: one preselected frequency | Fresh rows check the one-frequency tail. | Selection after looking at data is not represented by a public argument. It cannot trigger a separate validation branch. | `fresh_uneven_f64/f32` |
| `spec/tone_frequency.yaml`: frequency [-1/2,1/2] | An alternating real tone reaches the Nyquist boundary in either type. Other fresh tones cover both signs. | The frequency is an output. An out-of-range input frequency parameter does not exist. The two Nyquist signs identify the same sampled tone. | `r3_tone_polar_complex_ranges_f64/f32`; `fresh_tone_f64/f32` |
| `spec/tone_frequency.yaml`: at least four finite, nonzero samples | Four alternating samples pass. | Three samples, all zeros, nonfinite real or imaginary parts fail. | `r3_tone_polar_complex_ranges_f64/f32` |
| `spec/tone_frequency.yaml`: work at least n, x unchanged | Exact work passes. x is borrowed immutably; there is no public write access through this call. | One-short work names work. | `r3_tone_polar_complex_ranges_f64/f32` |
| `spec/tone_frequency.yaml`: scalar/full finite nonnegative complex std_dev; zero and first order | Scalar and full arrays agree; zero noise gives zero uncertainty. | Negative or nonfinite real or imaginary noise parts and wrong lengths fail. First-order accuracy is not an input boundary. | `r3_tone_polar_complex_ranges_f64/f32`; `d3_17_uncertainty_forms_f64/f32`; `tests/tone.rs::uncertainty_bits_zero_monte_carlo_and_bound` |
| `spec/naff.yaml`: count positive, out at least count, work at least n | count=1, exact output and work pass. | count=0 and one-short output fail. Work and sample errors inherit tone_frequency. | `r3_tone_polar_complex_ranges_f64/f32` |
| `spec/naff.yaml`: close tones and partial output | Separated tones meet the documented error bound. | About four bins is a resolution warning, not a validation cutoff. Error output may contain earlier tones; no atomic-output claim is made. | `d3_16_close_tones_follow_the_documented_limit`; `tests/tone.rs::naff_finds_two_tones_ten_bins_apart` |
| `spec/polar.yaml`: finite value and variance; nonnegative variances | Zero variances and a nonzero value pass; isotropic unit variance accepts amplitude just above one. | Nonfinite parts, negative variances and amplitude exactly at the unit-variance boundary fail. | `r3_tone_polar_complex_ranges_f64/f32`; `fresh_polar_f64/f32` |
| `spec/drw.yaml`: finite positive std_dev and tau | Smallest positive subnormal, one and largest finite values pass validation. | Zero, negative subnormal, NaN and both infinities fail. | `r3_drw_lightcurve_ranges_f64/f32` |
| `spec/drw.yaml`: finite lags; finite nonnegative frequencies | Both finite lag extremes, zero lag, zero frequency and largest finite frequency pass. | Negative frequency and nonfinite lag/frequency fail. | `r3_drw_lightcurve_ranges_f64/f32` |
| `spec/drw.yaml`: times strictly rise | Ordered times pass. | Equal and descending times fail. | `r3_drw_lightcurve_ranges_f64/f32`; `d3_19_drw_errors_name_each_argument_and_keep_outputs` |
| `spec/drw.yaml`: nonnegative finite parameter uncertainties | Zero and largest finite uncertainties pass validation in all three _u forms. | Negative subnormal, NaN and infinity fail for both uncertainty arguments. | `r3_drw_lightcurve_ranges_f64/f32` |
| `spec/lightcurve.yaml`: finite times and values | Ordinary samples and both finite extremes pass validation. | Nonfinite times or values fail with result markers intact. | `r3_drw_lightcurve_ranges_f64/f32`; `r3_correlation_ranges_f64/f32` |
| `spec/lightcurve.yaml`: finite std_dev at least zero | Zero noise passes; largest finite noise passes validation. | Negative subnormal, NaN and infinity fail with result markers intact. | `r3_drw_lightcurve_ranges_f64/f32`; `r3_correlation_ranges_f64/f32` |
| `spec/lightcurve.yaml`: strictly rising finite bin edges | Zero to smallest positive edge, zero to largest finite edge and negative correlation edges pass. | Equal, descending and nonfinite edges fail without output changes. | `r3_drw_lightcurve_ranges_f64/f32`; `r3_correlation_ranges_f64/f32` |

L1 is the large-slice reachability limit. A safe Rust slice must fit in
`isize::MAX` bytes. On a 32-bit target, even the valid u32::MAX length cannot
be supplied for f32 or f64. On a 64-bit target the endpoint is reachable in
principle. An f32 buffer at that length needs `4*(2^32-1)` bytes; an f64
buffer needs `8*(2^32-1)` bytes. DPSS also needs three f64 work arrays.
A successful endpoint call must traverse those buffers. It is outside the
five-second test budget. We do not claim that this 64-bit endpoint is
unreachable or directly tested. The tests check singleton/empty boundaries;
scalar scratch queries test integer overflow without a large slice.

L2 is the segment-count limit. With length and hop one, u32::MAX segments
require u32::MAX samples. More segments require still more samples.
The same slice and runtime limits in L1 apply. This is a resource limit,
not a proof that the segment-count error cannot occur on a 64-bit target.

### Public-call overflow proofs

`r3_dpss_finite_norm_overflow_f64` calls dpss with n=4096, count=1,
and half_bandwidth equal to `2048.0_f64.next_down()`.
All public shape and bandwidth conditions hold. Work has exactly 3*n entries.
The result is `Error::Overflow { function: "dpss" }`.
The test also checks that the returned work vector has zero or nonfinite norm.
The only earlier Overflow checks 3*n for integer overflow. Here 3*n=12288,
so that check cannot explain the result. Thus the finite-norm guard is reached.
The test does not treat valid DPSS output as overflow evidence.

`r3_dpss_overflow_witness_rounding_f32` checks the precision limit of this
witness. Conversion of that bandwidth to f32 gives exactly 2048, which is
outside the open interval. The public call rejects it and preserves all buffers.
The nearest interior f32 bandwidth gives finite output at n=4096.
This proves why this particular f64 witness cannot pass f32 validation.
It does not prove that every valid f32 input avoids the norm guard.
D3.4 has a public-call proof for DPSS; it does not require a claim of global
unreachability for either type.

`r3_residual_free_f_test_f64/f32` calls the F-test with two constant samples
of amplitude one, rate one, count two and half_bandwidth one half.
At DC, each transformed value is its taper sum s_j. The fit has amplitude
`sum(s_j*s_j/flats)=1`, with `flats=sum(s_j*s_j)>0`.
Each residual is exactly `s_j-1*s_j=0`. The numerator is positive.
The tests check these equalities from the tapers in returned public scratch.
The public call gives `Error::Overflow { function: "multitaper" }`.
A control call with zero samples gives exactly zero in both bins.
This distinguishes residual-free line overflow from large-amplitude overflow.

### R3 validation

`cargo test --offline --test sverif` passes: 112 passed, zero failed and zero ignored.
There are 19 new active tests. The full suite took 1.26 seconds in the focused run.
Thus each new test finished below five seconds in that run.
`cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings` passes.
No lint exception was added. The report names L1 and L2 as resource limits;
it does not replace those limits with a claim of global unreachability.

## Fix R3-3: binding replay counts, wasm error kinds and optional stdDev paths

### JavaScript value comparisons (wasm/tests/replay.mjs)
The Node replay prints the real number of compared values for each fixture function. A run gave 2246 values in 13 functions (window 588, kaiser 147, dpss 615, dpss_ratios 16, polar 48, welch 304, stft 202, istft 72, analytic 56, multitaper 50, multitaper_adaptive 50, multitaper_f_test 50, lomb 48). Each comparison needs a positive route bound and at least one value. Tone rows compare one frequency each and are not in the counts. Cross and DRW fixture rows have no JavaScript replay in this file; the JavaScript cross and DRW checks are in `wasm/tests/cross.mjs` and `wasm/tests/lightcurve.mjs`.

### wasm error kinds (wasm/tests/binding_points.rs, binding.mjs)
| Kind | Status | Proof or reason |
|---|---|---|
| input | reachable | `kaiserBeta`, `polarValue`, `falseAlarmPower`, `drwPowerWalk`, `drwPowerUStdDev`, `welchOverlap` |
| length | reachable | `kaiserLength`, `welchLength` |
| overflow | reachable | `drwLikelihoodOverflow`: sigma 1e200 makes F infinite in `drw_log_likelihood`; kind and argument equal the Rust ones |
| null | unreachable | The JavaScript wrapper passes a pointer from its own allocator and never a null pointer. Only a direct C caller can reach it. The C tests cover it. |
| internal | unreachable | The kind is for a status code that the C layer does not define. No Rust path returns such a code. |
| init | unreachable under test | It needs a call before `initSync`. Each test file calls `initSync` first, as the package requires. |
| write (Rust `Error::Write`) | unreachable | No public function takes a writer (see F2 above). |

### Optional stdDev paths (node_replays_fixtures_and_uncertainties)
| JavaScript path | Rust function | Assertion in replay.mjs |
|---|---|---|
| `multitaper(..., {weighting:'adaptive', stdDev})` | `multitaper_u` Adaptive | `multitaper power/stdDev/bias/dof` |
| `multitaperAdaptive(..., {stdDev})` | `multitaper_u` Adaptive | `multitaperAdaptive stdDev power/stdDev/bias/dof` |
| `multitaper(..., {weighting:'equal', stdDev})` | `multitaper_u` Equal | `multitaper equal power/stdDev/bias/dof` |
All three compare bit by bit with the Rust result.

### Shared fresh points
`wasm/tests/binding.mjs` checks the first fresh point of kaiser, polar, false_alarm_probability and drw_power against the oracle table. The C tests are in `capi/tests/fresh_points.rs`; Rust is in `tests/sverif.rs`.

### Open items
Not done in this row: f32 cross and DRW replay through C with zero-bin assertions, per-call counts in `capi/tests/fixture_functions.rs`, and a shared fresh point per function in Go and Python.

## Recheck 3

Base commit 18b9ad6cafb7f670ec0d163bdd646eb5ddc9a0b1. Date 2026-12-27. Grade: **B**.

Step 1. `grep -n "#\[ignore" tests/sverif.rs` finds no ignored test. `cargo test --offline --test sverif` passes 112 tests and ignores 0. No finding has an ignored failing test to turn on.

Step 2. `python3 -I -c 'import mpmath'` works, so the oracle table needs no other interpreter. The SKIPPED rows are not missing a tool. They are missing replay tests in capi/, wasm/, go/ and python/. This row may not add them.

Findings after recheck 3:

| Finding | Result | Evidence |
|---|---|---|
| F1, F2, F3, F5, F6 | closed | Unchanged since recheck 2. |
| F4 / D3.1, D3.4, D3.11 | closed | Recheck 3 runs the R3 tests: all 112 pass, 0 ignored. |
| F4 / D4.11 | open, B | The raw-weight interval [0, 1] still conflicts with the documented formula. No product change in this row. |
| F4 / D5.4, D5.6, D5.7, D5.14, D5.15 | open, B | The binding test files hold no new replay test since recheck 2. The rows stay SKIPPED with the reasons in the statement table. |

The follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-27 18b9ad6cafb7f670ec0d163bdd646eb5ddc9a0b1

## Open-finding repairs

This section supersedes earlier open and SKIPPED statements for D4.11,
D5.4, D5.6, D5.7 and D5.14. It assigns no new grade.
D5.15 remains incomplete. The follow-up file lists the missing work.

### Adaptive weight interval (D4.11)

Use the formula in `spec/multitaper_adaptive.yaml`.
For `0 < r <= 1`, `S >= 0` and `V >= 0`, the denominator is at least `r S`.
Thus `0 <= d = sqrt(r) S / (r S + (1-r) V) <= 1/sqrt(r)`.
The squared raw weight is in `[0, 1/r]`. It can exceed one.
The normalized weight is `alpha_k = d_k^2 / sum_j(d_j^2)`.
For a positive sum, each alpha is in `[0, 1]` and their sum is one.
The spectrum is therefore between the smallest and largest single-taper spectra.
A zero denominator gives raw weight zero in the implementation.
A zero total weight retains the current estimate, which has the same bounds.

`f4_d4_11_one_taper_equals_periodogram_and_adaptive_stays_bounded`
now checks the raw coefficients against the formula and the proved bounds.
It checks normalization for white-noise records at odd and even lengths,
three seeds, two rates, and both input precisions.
The existing `r=1/4, S=4, V=1` calculation gives `d=8/7 > 1`.
The D4.11 wording now distinguishes raw and normalized weights.
No product formula or accuracy bound changed for this repair.

### Detrended DC and binding replays (D5.4, D5.7)

The new zero-bin assertions failed before the repair.
C coherence gave `0.2708323954396155` against oracle zero.
H1 gave `0.5083447169923383` against oracle zero.
The Rust regression `constant_detrending_removes_dc_for_a_constant_window`
also failed: its coherence DC value was `0.021212121212121213`.
A constant window and constant detrending have exactly zero DC by definition:
`sum_j c (x_j - mean(x)) = 0`.
Roundoff in the direct sum had formed a ratio of small residuals.
`src/cross.rs::Setup::bin` now returns exact zero for that DC case.
`go/cross.go` uses the same rule. There is no small-power cutoff.
Nonconstant windows and all other bins retain the direct sum.

The C and Node cross fixture replays now assert zero reference bins.
The generated f32 C replay covers cross, coherence, H1, H2 and all six
numerical DRW fixture functions. It uses the f32 scratch-size contract.
The scalar comparison bound is `1e-5`, as used by the f32 DRW route.
The generator changes no oracle value. The `splitmix` fixture records the
simulation generator state; it has no C export to replay.
`python3 -I tools/sverif/capi_f32.py --check` checks regeneration.
The Node core replay now uses the original Kaiser limit, `8 eps`.
The other route bounds stay unchanged.

### JavaScript errors and optional paths (D5.6, D5.14)

`wasm/tests/binding.mjs` now checks init before initialization.
It checks the error class, kind, argument and exact init reason.
Its existing input, length and overflow probes now require a nonempty reason
for every exception. Input reasons also equal the Rust reason.
The wasm boundary uses `invalid slice length` for Rust length errors and
`the value does not fit` for Rust overflow errors.

Null is a C pointer error. `wasm/js/index.js::call` makes each pointer itself.
A nonempty allocation that returns zero throws overflow before the C call.
An empty buffer has a valid null pointer and zero length.
Thus a valid high-level call cannot supply a nonempty null buffer.
Internal is reserved for an unexpected status or the reserved Rust Write error.
The Rust API documents Write as unreachable. The boundary maps the three
reachable Rust errors to input, length and overflow. No high-level call
can supply an arbitrary status. Null and internal have no valid public-call
witness. This is a reachability limit, not a skipped executable test.

`wasm/tests/node_replay.rs::multitaper_part` already makes Rust uncertainty
results for both equal and adaptive weights. `replay.mjs` checks their bits,
including the optional `multitaperAdaptive` route.
`multitaperFTest` takes four arguments and returns the F statistic.
It has no optional uncertainty argument and no Rust uncertainty twin.
The numerical F-test fixtures still run. No optional F-test route is claimed.

### Historical source-read limits

The initial SKIPPED source reads in `dod.md` describe its input stage.
They are not test failures. This run uses the repository formula and oracle
sources only. It makes no new claim to have read absent upstream papers.
The missing paper texts and their recorded hashes remain in PROVENANCE.md.
Their absence prevents a new direct-source audit in this offline run.
The earlier R2 public-name and formula audits remain the available proof.

## Recheck 4

Base commit 0f4c5515a064f7a27942c8318effa5825a71cf78. Date 2026-12-31. Grade: **B**.
This recheck ran each command again. It did not take the word repaired as proof.

| Check | Command | Result |
|---|---|---|
| SVERIF suite | `cargo test --offline --test sverif` | 112 passed, 0 failed, 0 ignored. |
| No ignored SVERIF test | `grep -c "#\[ignore" tests/sverif.rs` | 0 |
| No lint exception | `grep -rn '#\[allow' src tests capi` | no output |
| Oracle tool | `python3 -I -c 'import mpmath'` | works (1.3.0); no other interpreter needed |
| C f32 replay generation | `python3 -I tools/sverif/capi_f32.py --check` | generated file matches |
| C fresh points | `cargo test --offline -p ricemath-spectral-est-capi --test fresh_points` | 15 passed |
| Shared fresh-point functions | `grep -n "fn " capi/tests/fresh_points.rs` | only kaiser, polar, false_alarm_probability, drw_power |

Closed findings F1, F2, F3, F5 and F6 keep their closure: their named tests are in the 112 passing tests.
F4 / D4.11, D5.4, D5.6, D5.7 and D5.14 are closed: their focused tests pass (D5.4 by the capi run above).
F4 / D5.15 is open at B. Four functions have the shared point. The other numerical public functions have none. The missing work is test work in this repository. No source that we may not use blocks it.
The SKIPPED source reads of dod.md stay a limit: the paper texts are absent offline. They keep their grade and reason, and no direct-source claim is made.
The whole gate was not run in this session. The merge tests must run `tools/gate.sh` and require GATE GREEN.

The grade is the lowest grade of the open findings: only D5.15 is open, at B.

SVERIF: B 2026-12-31 0f4c5515a064f7a27942c8318effa5825a71cf78

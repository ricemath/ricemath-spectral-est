# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit 5c8a15dd4d73a61189f5981c537026aee5f9ce75. Date 2026-12-26. Grade: **C**. The grade is the lowest grade of the findings (F1 and F3 are C).

Scope of this run: the run had a limit of 40 minutes, so many statements were not checked. They are marked SKIPPED, with the reason, and grouped in finding F4. No statement marked SKIPPED is counted as yes.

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
| D1.13 | SKIPPED | scratch crate with both types not built in this run; tests/sverif.rs runs f32 and f64 for window, kaiser, dpss, polar, welch, welch_u, stft, analytic_signal, lomb_scargle, false_alarm_probability, tone_frequency |
| D1.14 | yes | `grep -rnE 'todo!/unimplemented!/panic!' src/` -> no output |
| D1.15 | yes | `grep -L 'status: implemented' spec/*.yaml` -> no output |
| D1.16 | yes | script: set of `pub fn` names of src/*.rs minus union of spec `functions` is empty |
| D1.17 | SKIPPED | upstream module lists not compared (no upstream dir() run in this run) |
| D1.18 | yes | PLAN.md rows 1-8: tests/taper.rs, welch.rs, frames.rs, multitaper.rs, uneven.rs, tone.rs, capi/ wasm/ python/ exist; tools/check_exact_numbers.py exists |
| D1.19 | yes | src/window.rs:10-20 variants Rectangular, Hann, Hamming, Blackman, BlackmanHarris, FlatTop; 6 kinds, each tested against scipy in `fresh_windows_and_kaiser_*` |
| D2.1 | yes | tests/sverif.rs::fresh_windows_and_kaiser_f64 and _f32 (24 fresh points; oracle and scipy) |
| D2.2 | no | F1: kaiser beta 20, n 64 is 13 eps from mpmath I0; `f1_kaiser_large_beta_meets_the_route_tolerance`; other 3 points pass at 8 eps |
| D2.3 | yes | tests/sverif.rs::fresh_dpss_f64, fresh_dpss_f32 (4 points vs scipy, sum of squares 1) |
| D2.4 | SKIPPED | coherent_gain and noise_bandwidth on fresh windows: only hand-sized checks in d3_2_window_figures_error_paths |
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
| D2.15 | SKIPPED | tone_frequency part holds: fresh_tone_f64, fresh_tone_f32 (4 points incl. -0.4999 and 0.5-2^-12); naff not checked |
| D2.16 | yes | tests/sverif.rs::fresh_drw_formulas (12 points, mpmath) |
| D2.17 | SKIPPED | drw_log_likelihood has 3 fresh points (fresh_structure_function_and_drw_likelihood_f64/f32, dense matrix oracle of gen_drw.py); drw_fit_mean and drw_simulate not checked |
| D2.18 | SKIPPED | not checked in this run (time limit) |
| D2.19 | SKIPPED | structure_function has 3 fresh points (fresh_structure_function_and_drw_likelihood_f64/f32); the constant-series -2v check, interpolated_cross_correlation and discrete_correlation not checked |
| D2.20 | SKIPPED | not checked in this run (time limit) |
| D2.21 | SKIPPED | not checked in this run (time limit) |
| D3.1 | SKIPPED | range ends called in d3_1_range_ends_of_the_scratch_and_option_limits: terms 0, 1, 4, 5, count 1 and 2 of fast_scratch_len, welch overlap n-1 and n; the other range_note limits not called |
| D3.2 | yes | tests/sverif.rs::d3_2_nonfinite_floats_name_the_argument: NaN, +inf, -inf for kaiser, dpss, polar, false_alarm_probability, drw_covariance, drw_power (6 of 12+ functions) |
| D3.3 | SKIPPED | not checked in this run (time limit) |
| D3.4 | SKIPPED | multitaper with x = 1e200 gives Overflow (d3_4_overflow_is_returned_for_a_result_that_does_not_fit); noise_bandwidth zero sum gives InvalidInput (spec says nonzero sum); multitaper_f_test and dpss Overflow calls not made |
| D3.5 | yes | tests/sverif.rs::d3_5_and_d3_6_length_and_input_errors |
| D3.6 | yes | tests/sverif.rs::d3_5_and_d3_6_length_and_input_errors (kaiser(-1) names beta) |
| D3.7 | yes | F2 closed: `Error::Write` doc says no function returns it (src/error.rs); tests/sverif.rs::f2_error_write_is_documented_as_unreachable. Before: no function of src/ returns `Error::Write`; `grep -rn "Error::Write\/Self::Write" src` -> only src/error.rs:44; tests/sverif.rs::f2_error_write_is_reachable |
| D3.8 | SKIPPED | kaiser out unchanged is checked in d3_2_nonfinite_floats_name_the_argument; dpss, multitaper, lomb_scargle, structure_function not checked |
| D3.9 | SKIPPED | not checked in this run (time limit) |
| D3.10 | yes | tests/sverif.rs::d3_10_one_point_windows_are_one_and_symmetric_halves_match (6 kinds, both symmetries; halves equal bits for n 2, 7, 64, 129) |
| D3.11 | SKIPPED | not checked in this run (time limit) |
| D3.12 | yes | tests/sverif.rs::d3_12_polar_of_zero_and_negative_variance |
| D3.13 | yes | tests/sverif.rs::d3_13_false_alarm_limits_and_samples (limits 1 and 0; samples <= 2 terms + fit_mean gives Length naming samples, not InvalidInput; terms 0 and 5 name options) |
| D3.14 | SKIPPED | not checked in this run (time limit) |
| D3.15 | SKIPPED | not checked in this run (time limit) |
| D3.16 | SKIPPED | not checked in this run (time limit) |
| D3.17 | SKIPPED | not checked in this run (time limit) |
| D3.18 | SKIPPED | not checked in this run (time limit) |
| D3.19 | SKIPPED | drw tau and std_dev of 0 or negative give an error (d3_19_drw_rejects_bad_parameters); the name of the argument and the time order are not checked |
| D3.20 | SKIPPED | not checked in this run (time limit) |
| D4.1 | yes | tests/sverif.rs::d4_1_rectangular_is_one_and_hann_overlap_adds_to_a_constant |
| D4.2 | yes | tests/sverif.rs::d4_2_kaiser_properties |
| D4.3 | yes | tests/sverif.rs::d4_3_dpss_tapers_are_orthonormal_and_ratios_fall |
| D4.4 | yes | tests/sverif.rs::d4_4_to_d4_8_welch_and_cross_properties (Parseval, one rectangular segment) |
| D4.5 | SKIPPED | not checked in this run (time limit) |
| D4.6 | SKIPPED | welch power times 4 for a scale of 2 and coherence of a scaled copy is 1 (d4_4_to_d4_8_welch_and_cross_properties); coherence of two different scalings not compared |
| D4.7 | SKIPPED | coherence in [0, 1], 1 for a scaled copy and transfer_h1 equals transfer_h2 (d4_4_to_d4_8_welch_and_cross_properties); a delayed copy not checked |
| D4.8 | SKIPPED | cross_spectrum(x, x) is real and equals welch (d4_4_to_d4_8_welch_and_cross_properties); the phase of a delay not checked |
| D4.9 | SKIPPED | real part equals input (d4_9_analytic_real_part_is_input, n 3 to 100); orthogonality and spectrum not checked |
| D4.10 | SKIPPED | not checked in this run (time limit) |
| D4.11 | SKIPPED | not checked in this run (time limit) |
| D4.12 | SKIPPED | not checked in this run (time limit) |
| D4.13 | SKIPPED | range [0, 1], shift of t, constant added, order of frequencies (d4_13_and_d4_14_lomb_scargle_properties); the pure sinusoid peak not checked |
| D4.14 | yes | tests/sverif.rs::d4_13_and_d4_14_lomb_scargle_properties (non-increasing in power and samples, in [0, 1]) |
| D4.15 | SKIPPED | not checked in this run (time limit) |
| D4.16 | yes | tests/sverif.rs::d4_16_drw_properties |
| D4.17 | SKIPPED | not checked in this run (time limit) |
| D4.18 | SKIPPED | not checked in this run (time limit) |
| D4.19 | SKIPPED | not checked in this run (time limit) |
| D4.20 | SKIPPED | welch_u only: fresh_welch_* compare value bits and zero std_dev; other _u functions not checked |
| D4.21 | yes | `cargo tree --offline -e normal` -> one dependency, libm v0.2.16 (other platforms not checked) |
| D5.1 | yes | capi/include header names: analytic_signal, stft, welch*, multitaper*, lomb_scargle*, tone, naff, drw_*, excess_variance, correlation_interval, structure_function, cross_* and the others; 104 `rm_spectralest_` names incl. `_f32` twins |
| D5.2 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.3 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.4 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.5 | yes | `grep -n "^export function" wasm/js/index.d.ts` lists every name of the statement, and periodogram, crossSpectrum, coherence, transferH1, transferH2, crossSpectrumScratchLen |
| D5.6 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.7 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.8 | yes | go/*.go define window, cross, drw, frames, lightcurve, multitaper, taper, tone, uncertainty, uneven, welch functions; go/go.mod has no `require` |
| D5.9 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.10 | no | F3: go/cgo/spectralestcgo.go has no Periodogram, CrossSpectrum, Coherence, TransferH1, TransferH2, CrossSpectrumScratchLen, Drw*, BendingPowerLaw, BrokenPowerLaw, StructureFunction, InterpolatedCrossCorrelation, DiscreteCorrelation, ExcessVarianceOf, CorrelationIntervalOf; tests/sverif.rs::f3_cgo_binds_the_functions_of_pure_go |
| D5.11 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.12 | yes | `grep -ho "^def [a-z]"` over python/pyrmathspectralest/*.py lists every name of the statement incl. drw_* |
| D5.13 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.14 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.15 | SKIPPED | not checked in this run (replay tests not read; binding scripts not run) |
| D5.16 | yes | task text: absent bindings are not findings; F3 is open for the owner to drop if a row adds the cgo functions |
| D6.1 | SKIPPED | doc read of each public item not done in this run |
| D6.2 | SKIPPED | doc read of each public item not done in this run |
| D6.3 | SKIPPED | doc read of each public item not done in this run |
| D6.4 | SKIPPED | doc read of each public item not done in this run |
| D6.5 | yes | `python3 -I tools/bibliography.py --check` -> bibliography: ok |
| D6.6 | SKIPPED | doc read of each public item not done in this run |
| D6.7 | SKIPPED | doc read of each public item not done in this run |
| D6.8 | yes | `grep -rIn '/home/\//Users/' src capi wasm go python spec docs README.md CHANGELOG.md tools tests` -> only the pattern text in docs/sverif/dod.md and tools/check_pages.py |
| D6.9 | SKIPPED | doc read of each public item not done in this run |
| D7.1 | yes | `grep -n 'ricemath' tools/oracle/*.py` -> no output |
| D7.2 | yes | tests/fixtures/ holds cross.tsv, drw.tsv, values.tsv, MANIFEST; the gate checks the MANIFEST |
| D7.3 | SKIPPED | not checked in this run (time limit) |
| D7.4 | yes | `grep -rn '#\[ignore' tests/ src/ capi/ wasm/` -> one hit with a reason (tests/bench_welch.rs:8); the ignored tests of tests/sverif.rs have reasons |
| D7.5 | yes | `grep -rn '#\[allow' src tests capi` -> no output |
| D7.6 | SKIPPED | not checked in this run (time limit) |
| D7.7 | SKIPPED | not checked in this run (time limit) |
| D7.8 | SKIPPED | not checked in this run (time limit) |
| D7.9 | yes | `TMPDIR=<folder outside the work tree> tools/gate.sh` -> exit 0, last line GATE GREEN (the gate failed once with TMPDIR inside the work tree: the package test finds the unpacked crate in the workspace; with the temporary folder outside the repository it is green) |

## Findings

| Id | Grade | Statement | Proof |
|---|---|---|---|
| F1 | C | D2.2, D2.21 | `kaiser(20.0, out of 64)`: at one point of the window the oracle (mpmath I0 ratio, exact r) gives 0.8188040362574369 and the crate gives 0.818804036257434 (2.9e-15, 13 eps; the fixture route allows 8 eps). scipy is 1.6e-15 from the oracle at the worst point. Test `f1_kaiser_large_beta_meets_the_route_tolerance`. Other points (beta 0.5, 2.5, 8.6) pass at 8 eps; f32 passes. |
| F2 | B | D3.7 | `grep -rn "Error::Write\|Self::Write" src` returns only src/error.rs:44 (the Display line). No public function returns the variant, and its doc says "The writer that the caller gave reported an error" with no writer in the API. Fixed in SVERIF-FIX-3: the doc now says so; test `f2_error_write_is_documented_as_unreachable`. |
| F3 | C | D5.10 | go/cgo/spectralestcgo.go defines no Periodogram, CrossSpectrum, Coherence, TransferH1, TransferH2, CrossSpectrumScratchLen, Drw*, BendingPowerLaw, BrokenPowerLaw, StructureFunction, InterpolatedCrossCorrelation, DiscreteCorrelation, ExcessVarianceOf or CorrelationIntervalOf; Go pure and the C header have them. Not known whether an open row adds them (D5.16): the owner can drop this finding. Test `f3_cgo_binds_the_functions_of_pure_go`. |
| F4 | B | all SKIPPED | The statements still marked SKIPPED in the table: not checked. SVERIF-FIX-3 closed D2.7, D2.8, D2.11, D2.13, D4.1, D4.3, D4.4, D4.14 and D4.16, and part of D2.17, D2.19, D3.1, D3.4, D4.6, D4.7, D4.8 and D4.13. Group finding. |
| F5 | B | D1.9 | PLAN.md says `correlation_interval` is still to do and `drw` is "Rust only for now"; the C header, wasm, Go and Python bind them and `correlation_interval` is in src/lightcurve.rs and in spec. Doc drift. |

Not findings (checked, hold): `welch_u` value bits equal `welch`, and a zero `std_dev` gives zero uncertainty, at 4 fresh points in f64 and f32. `false_alarm_probability` with `samples` not above `2 terms + fit_mean` gives `Error::Length` naming `samples` (the dod text says an error naming `samples`, so it holds).

## Ignored tests

`cargo test --offline --test sverif`: 26 passed, 0 failed, 3 ignored. Each ignored test names its finding.

`cargo test --offline --test sverif -- --ignored`:
```
test f3_cgo_binds_the_functions_of_pure_go ... FAILED   (go/cgo lacks Periodogram)
test f1_kaiser_large_beta_meets_the_route_tolerance ... FAILED   (kaiser ["20.0", "64"]: 0.818804036257434 != 0.8188040362574369)
test f2_error_write_is_reachable ... FAILED   (no function returns Error::Write)
test result: FAILED. 0 passed; 3 failed; 0 ignored
```

## Fresh points

`tools/sverif/fresh_points.py` (route O: mpmath, numpy least squares; route X: scipy 1.16.3 installed, mpmath 1.3.0) wrote 76 rows in tests/sverif/generated/fresh_points.tsv for cosine_window, kaiser, dpss, polar, welch, stft, analytic_signal, lomb_scargle, false_alarm_probability, tone and three drw formulas. The script drops each point that is in tests/fixtures/ after rounding to f32. For cosine_window, dpss and analytic_signal the oracle value is the scipy value (the same route as the fixtures), so route O and route X are the same there. The f32 run uses only points whose numbers are exact in f32. No network was used.

## Tools that were missing

- SKIPPED: `cargo public-api` is not installed; the API list was the `pub` items of src/ against the spec `functions` lists.
- SKIPPED: coverage. `cargo llvm-cov` is installed, but it was not run (time); coverage is not correctness evidence.
- SKIPPED: upstream source tree (`--upstream-src`) not used; the installed scipy was used for route X. astropy was not used.
- SKIPPED: papers of PROVENANCE.md (not kept in docs/sources/), as in dod.md.
- SKIPPED: the replay tests of the bindings (capi/tests, go/*_test.go, python/tests) were listed, not read for coverage of each function and error variant (D5).

SVERIF: C 2026-12-26 5c8a15dd4d73a61189f5981c537026aee5f9ce75

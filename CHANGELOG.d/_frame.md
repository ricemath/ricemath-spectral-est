# Changelog

## Unreleased

- Review gate: with SKYBUILD_REVIEW_BASE set, tools/gate.sh runs only the steps of the languages that the change touched; a failed short step runs the whole gate. The merge gate runs every step.
<!-- parts -->
- Document the Excel XLL, its unsigned install steps and all 49 functions. Check the page examples through the exported UDFs in the Wine harness.

- Run `CARGO_NET_OFFLINE=true cargo check --manifest-path /tmp/spectralest-no-default-check/Cargo.toml --target thumbv7em-none-eabihf`; the external path-dependent crate used `default-features = false`.

- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), their Languages links and gate steps.

Public data types: `Complex`, `ComplexVariance`, `CorrelationInterval`, `CosineWindow`, `DampedRandomWalk`, `Detrend`, `DrwMean`, `Error`, `ExcessVariance`, `Float`, `Interpolate`, `LombScargle`, `LombScargleUncertainty`, `MultitaperUncertainty`, `Polar`, `Scaling`, `StructureEstimator`, `Symmetry`, `Tapers`, `Weighting`, `Welch`, `WelchOptions`, `WelchUncertainty`.

The sealed primitive trait also provides `Float::from_f64`, `Float::to_f64`, `Float::is_finite`, `Float::round`, `Float::sqrt`, `Float::cos`, `Float::ln`, `Float::exp`, `Float::sin_cos`, `Float::atan2`, `Float::hypot`.


Public function inventory for this audit:

- `Complex::new`, `cross_spectrum_scratch_len`, `periodogram`, `cross_spectrum`, `coherence`
- `transfer_h1`, `transfer_h2`, `DampedRandomWalk::from_driving_amplitude`, `DampedRandomWalk::from_sf_infinity`, `drw_covariance`
- `drw_covariance_u`, `drw_structure_function`, `drw_structure_function_u`, `drw_power`, `drw_power_u`
- `bending_power_law`, `broken_power_law`, `drw_log_likelihood`, `drw_fit_mean`, `drw_simulate`
- `stft`, `istft`, `analytic_signal`, `stft_u`, `analytic_signal_u`
- `structure_function`, `interpolated_cross_correlation`, `discrete_correlation`, `excess_variance`, `correlation_interval`
- `multitaper`, `multitaper_adaptive`, `multitaper_f_test`, `multitaper_u`, `kaiser`
- `coherent_gain`, `noise_bandwidth`, `dpss`, `tone_frequency`, `tone_frequency_u`
- `naff`, `polar`, `lomb_scargle`, `fast_scratch_len`, `lomb_scargle_fast`
- `lomb_scargle_u`, `false_alarm_probability`, `Welch::new`, `Welch::push`, `Welch::finish`
- `welch`, `welch_u`, `cosine_window`

- Documentation audit: README and this file list every public function, including `drw_covariance`, `drw_covariance_u`, `drw_structure_function`, `drw_structure_function_u`, `drw_power`, `drw_power_u`, `bending_power_law`, `broken_power_law`, `drw_log_likelihood`, `drw_fit_mean` and `drw_simulate`. `Complex::new` has a doc example. The two F6 tests in `tests/sverif.rs` are enabled.

- NOTICE holds the licence texts of the crates that the compiled packages contain (libm, MIT only). `tools/third_party_notices.py --write` writes it and `tools/gate.sh` runs it with `--check`. The wheel, the npm package, the C archive and go/ carry NOTICE with LICENSE-MIT and LICENSE-APACHE; the copies in python/ and wasm/js/ are kept out of git. `tests/third_party_notice_files.rs` checks these. The built wheel itself was not built here.
- The platform workflow runs all tests of the C package (`cargo test -p ricemath-spectral-est-capi`) in the native and Alpine jobs, instead of a list of five files that left out `coverage` and `package_workflow`. The emulated jobs run the C package tests under cross and QEMU. A marked list in the workflow names any file that a job must leave out, with its reason; it is empty now. `tests/capi_test_coverage.rs` (in the gate) reads the workflow and `capi/tests/`, and fails when a test file is in neither place. Run here offline: the workflow itself was not started.

- Each user page has the language line, the footer, the user-page mark and `## Release notes`. `README.md` has Install, Quick start, Functions and Release notes. New pages: `go/README.md` and `docs/pages/under-construction.md`. `tools/check_pages.py` checks the form of each user page, with a self-test and `tests/user_pages.rs`; `tools/gate.sh` runs it.
- The platform workflow reads the binfmt version from both standard output and standard error (`2>&1`), takes the first N.N number, and prints the whole text before it exits when no version is found. `tests/binfmt_version.rs` (in the gate) runs the step with a `docker` stand-in that writes to standard error, and one that writes nothing, which must fail. The unit test in `src/phase.rs` that uses sizes beyond 32 bits is compiled only on 64-bit targets, and a new case uses the largest size that fits in 32 bits, so the unit tests build on i686 and armv7.
- The platform workflow's Alpine job finds the one `.crate` file with star expansion on (`set +f` before the find and the cd glob; `set -f` only around the splits of `EXTRA_ARGS`), and prints the reason before each `exit 1`. The emulated job registers the binfmt emulators before its tests, and s390x and powerpc64le check that binfmt is version 8 or later. `tests/platform_workflow.rs` (in the gate) runs the Alpine find part on 0, 1 and 2 `.crate` files and checks the step order.
- The gate and the platform workflow test the unpacked crate package, as a user gets it. Tests that read repository files or start python3, node or git (`tests/bibliography/`, `c_release_workflow`, `python_replay`, `release_files`, `shared_workflows`, `validation_report_coverage` and the helper `tests/tool_present/`) are left out of the package and still run in `tools/gate.sh`; the platform workflow no longer runs them.
- Fix the 8 mypy errors of the Python package with `float(...)` and explicit fields; `tools/gate.sh` now fails and names mypy when mypy is missing.

- Add `tools/check_language_functions.py` and `docs/language-coverage.md`: the gate fails when a language folder lacks a function of the C header and the table of exceptions does not give a reason. The check has a self-test.

- The Ada gnatcheck step of `tools/gate.sh` prints each finding (file, line, column and rule text) from `gnatcheck.out` when it fails, and deletes an old `gnatcheck.out` first.
- Add the missing functions to JavaScript (`WelchStream` push and finish), Perl (`coherence`, `periodogram`, `transfer_h1`, `transfer_h2`, `welch_push`) and MATLAB (19 cross-spectrum, light-curve and damped random walk functions, with the forms with an uncertainty). Add a coverage test to the Excel add-in and to Perl and MATLAB that reads the C header. Excel and MATLAB name the Welch stream on their pages as not offered, with the reason.

- Add a run example with real printed output for each of the 24 Ada functions that had none (`ada/examples/function_examples.adb`, `docs/ada.md`). The Ada test `each function has an example` runs the program and compares its output with the page.

- Add the cross-spectrum functions (`periodogram`, `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2`, `cross_spectrum_scratch_len`) to WebAssembly/JavaScript and the Excel add-in, with replay tests of `tests/fixtures/cross.tsv` and the `cross` module in the JavaScript coverage test.

- Add the light-curve statistics and the damped random walk functions to Go and JavaScript (`go/lightcurve.go`, `go/drw.go`, `wasm/js/lightcurve.js`). Add the same functions to Ada (`Ricemath_Spectral_Est.Lightcurve`) and the Excel add-in (18 new functions).

- Add the light-curve statistics (`excess_variance`, `structure_function`, `interpolated_cross_correlation`, `discrete_correlation`, `correlation_interval`) and the damped random walk functions to the C library (`double` and `float`). The other languages follow.

- Add the light-curve statistics and the damped random walk functions to C#, Java, Python (ctypes), Perl and R, with tests against the reference files and one invalid input for each language. MATLAB and Octave, Fortran and COBOL follow.

- The wheel and release test workflows call `platform-wheels.yml` and `platform-tests.yml` of this repository, not workflows of another repository.

- Add `spec/`, one spec file for each public function (source, check and range), `tools/check_specs.py` to check them, and the example `validation_report`, which writes the largest error of every fixture function to `docs/validation-report.json`. The gate checks the specs and compares the report with `cmp`.
- Run the tests of `matlab/` (Octave) and `wasm/` (Node) in `tools/gate.sh`; a missing tool fails the gate. Fix the MATLAB multitaper scratch size (5n, not 3n) and the replay test mapping.
- Add `periodogram`, `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2` and `cross_spectrum_scratch_len` to the C library (`double` and `float`).

## 0.1.0 - 2026-12-24

- Add `periodogram`, `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2` and `cross_spectrum_scratch_len` in Rust, Go and Ada. They are not yet in WebAssembly, JavaScript and the Excel add-in.

- Add the COBOL binding in `cobol/`: GnuCOBOL copybooks for the structs and status codes, a C pointer twin for each C function (a COBOL `CALL` cannot pass a record by value), a replay test of the C results, a gate step, and the user page `cobol/README.md`.

- Add the NuGet package `RiceMath.SpectralEst` with the C library for five platforms, the workflow `.github/workflows/nuget.yml`, and a gate step that packs and replays against the package.
- Build the NuGet package with `csharp/pack.sh` and test it on five platforms in `nuget.yml`; the workflow uploads the artifact `nuget-package` and publishes nothing.

- Make `welch`, `welch_u` and `multitaper` faster: they store one table of sine and cosine values. The results are the same bits. `scratch` is longer by `2*n` values (`6*n` for `f32` in `welch`); see the function pages. Callers who allocate the scratch themselves need the new length.

- Add the C# assembly `RiceMath.SpectralEst` in `csharp/`: source-generated P/Invoke over the C library, both precisions, `U` forms for sample uncertainty, one exception class with the error kind, a console test program that replays the fixtures and runs 4 threads, gate steps, and the user page `csharp/README.md`.

- Add the Java jar with the C library for six platforms, `java/pom.xml`, and a workflow that tests the jar on each platform and publishes to Maven Central on a `v*` tag.

- Add a workflow that builds C library archives for Linux, macOS and Windows. A `v*` or `c-v*` tag publishes them with SHA256SUMS.
- Add Fortran array bindings in both C precisions, optional sample uncertainty, and C replay tests.

- Load the bundled Python C library first. Check wheel contents and isolated calls offline.

- Add the Python package `pyrmathspectralest` in `python/`: ctypes over the C library, optional `std_dev` for uncertainty, error classes with kind, name and reason, and tests that replay the fixtures and call from 4 threads.
- Add C exports in both precisions, a generated header, and caller-owned staging buffers.
- Replay the Rust acceptance tests through C. Check C99 calls and parallel calls.

- Add the frequency of tones (`tone_frequency`, `tone_frequency_u`, `naff`) by a Hann window and Newton steps.

- Add whole-frame STFT, normalized inverse, and periodic analytic signals.
- Add exact linear variances and covariance for independent sample errors.

- Add one-sided Welch and periodogram spectra with density and spectrum scaling.
- Add multitaper spectra with equal and adaptive weights, the F-test for lines, and uncertainty.
- Add Lomb-Scargle power for uneven samples with weights, a fitted mean and more terms, a fast method for evenly spaced frequencies, uncertainty, and the false alarm probability.
- Add block input, first-derivative uncertainty, noise bias, and white Gaussian degrees of freedom.

- Add Kaiser and Slepian tapers, concentration ratios, noise bandwidth and coherent gain.

- Seed: `cosine_window`, `polar`, types `Complex`, `ComplexVariance`, `CosineWindow` and `Symmetry`, the error type, the fixtures and the gate.

- Add module `lightcurve` (Rust only): `structure_function`, `interpolated_cross_correlation` and `discrete_correlation` for light curves with uneven times. `excess_variance` is added; `correlation_interval` follows when its source is fetched.
- Add module `drw` (Rust only): damped random walk covariance, structure function, power, bending and broken power laws, exact likelihood, best mean and simulation.
- Add `tools/check_exact_numbers.py` and `tools/exact_scope.txt`: the gate stops on a rounded decimal literal in the new functions of `lightcurve` and `drw`.

- Bibliography register: `docs/bibliography/`, `docs/methods/`, `tools/bibliography.py`; the gate checks it. Doc comments of the public functions of 12 modules get a `# References` part. No result changes.

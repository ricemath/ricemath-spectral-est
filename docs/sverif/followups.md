KEY_TAIL: SVERIF-FIX-1-KAISER-LARGE-BETA
TITLE: Spectralest SVERIF fix 1: kaiser accuracy for beta above 14
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. `kaiser(20.0, 64 points)` is 13 eps from the mpmath I0 oracle (2.9e-15 at the centre of the window); the fixture route allows 8 eps. The cause to check: the large-argument branch of `log_i0` in src/taper.rs gives a log of absolute error about eps times the log, and `exp` of the difference keeps that error. Turn on the ignored test `f1_kaiser_large_beta_meets_the_route_tolerance` in tests/sverif.rs (remove its `#[ignore]` and set the bound of `windows_and_kaiser` back to 8 eps for every beta). Files it may change: src/taper.rs, tests/taper.rs, tests/sverif.rs, spec/kaiser.yaml (state the tolerance for beta above 14), docs/methods/taper.md. Do not change tests/fixtures/. Pass when: `tools/gate.sh` exits 0, its last line is `GATE GREEN`, and `cargo test --offline --test sverif` passes with F1 not ignored.
CRITERIA:
1. Given beta 20 and 64 points, when `kaiser` runs in f64, then each value is within 8 eps of the mpmath I0 ratio (test: tests/sverif.rs, `f1_kaiser_large_beta_meets_the_route_tolerance`).
2. Given the 15 kaiser fixture rows, when tests/taper.rs runs in f64 and f32, then all rows still pass.
3. Given beta 14, 20, 50 and 700 and a length of 2 to 65, when `kaiser` runs, then each value is finite, in 0 to 1, symmetric by bits and 1 at the centre (test: tests/taper.rs).

KEY_TAIL: SVERIF-FIX-2-CGO-CROSS-DRW-LIGHT
TITLE: Spectralest SVERIF fix 2: bind the cross-spectrum, drw and light-curve functions in go/cgo
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md. go/cgo/spectralestcgo.go binds none of Periodogram, CrossSpectrum, Coherence, TransferH1, TransferH2, CrossSpectrumScratchLen, the Drw* functions, BendingPowerLaw, BrokenPowerLaw, StructureFunction, InterpolatedCrossCorrelation, DiscreteCorrelation, ExcessVarianceOf and CorrelationIntervalOf, which Go pure and the C library have. If an open row already adds them, close this row as done. Turn on the ignored test `f3_cgo_binds_the_functions_of_pure_go` in tests/sverif.rs. Files it may change: go/cgo/, tests/sverif.rs. Keep the Go steps of tools/gate.sh green and the module free of `require`. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given go/cgo/spectralestcgo.go, when it is read, then it defines each function name listed in the TEXT, with an F32 twin where the file has F32 twins (test: tests/sverif.rs, `f3_cgo_binds_the_functions_of_pure_go`).
2. Given the fixtures of cross.tsv and drw.tsv, when the cgo test replays them, then cgo and Go pure agree within the spec tolerance (test: go/cgo/spectralestcgo_test.go).
3. Given a bad argument, when a cgo function of this row is called, then it gives the same error type and argument name as Go pure.

KEY_TAIL: SVERIF-FIX-3-ERROR-WRITE-AND-DOCS
TITLE: Spectralest SVERIF fix 3: Error::Write path, PLAN.md drift and the SKIPPED statements
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2, F4 and F5 of docs/sverif/report.md. F2: `Error::Write` is returned by no function of src/; either document it as unreachable in its doc comment (src/error.rs) and in spec, or add the path. Turn on the ignored test `f2_error_write_is_reachable` in tests/sverif.rs only if a path is added; else replace it by a test that reads the doc line. F5: PLAN.md says `drw` and `lightcurve` are not re-exported, `drw` is "Rust only for now" and `correlation_interval` is still to do; fix PLAN.md. F4: write tests in tests/sverif.rs for the SKIPPED statements of the report: fresh points for periodogram, cross_spectrum, coherence, transfer_h1, transfer_h2, multitaper, multitaper_adaptive, multitaper_f_test, lomb_scargle_fast, structure_function, drw_log_likelihood (route O from tools/oracle/gen_cross.py and gen_drw.py by `tools/sverif/fresh_points.py`), the range ends of D3.1, Overflow calls of D3.4 and the properties of D4. Files it may change: src/error.rs, spec/, PLAN.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Each new test runs in under 5 seconds. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/error.rs and spec/, when `Error::Write` is read, then its doc says that no function returns it, or a test shows a call that returns it.
2. Given PLAN.md, when "Functions" is read, then it lists `correlation_interval` as done and says that C, wasm, Go and Python bind `drw` and `lightcurve`.
3. Given tests/sverif/generated/fresh_points.tsv, when it is read, then it has at least 3 fresh points for each function of the list in the TEXT, and tests/sverif.rs replays them in f64 and f32 within the route tolerances.
4. Given the SKIPPED statements of the report, when the report is made again, then each is yes or no with evidence.

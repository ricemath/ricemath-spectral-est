I will check the cgo surface against the pure Go and C APIs.
I will first enable the F3 test and add fixture and error parity tests.
I will bind the missing functions within go/cgo and run the project gate.
Enabled F3 and extended it to every requested function and F32 twin; it fails on CrossSpectrumScratchLen as expected.
Checked C records and pure Go signatures. Implementing f64 and f32 wrappers with staged pair buffers.
Added wrappers for the full requested API in both precisions. Next: fixture replay, bad arguments, and staged-output tests.
- 2026-12-26T23:54:39Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-3c9ddfddecc2451281a7ae4bf706ce59.md, go/cgo/spectralestcgo.go, tests/sverif.rs.
Fixture replay now covers every cross.tsv and drw.tsv row in f64 and f32, using each implementation scratch-size helper.
Added success and invalid-input tests for every new wrapper in both precisions. Added all interpolation modes and both structure estimators.
Focused fixture and value/error tests pass. F3 passes. Lint found four slice-capacity hints; fixing those before the full gate.
Edge tests caught absent fractional fields returned as NaN; mapped them to the pure Go zero fields and false flag. Fixed lint slice-capacity hints.
Focused tests now pass in 0.036 seconds. Bibliography write and check pass. The full gate is running.
Go lint passes with zero issues. Full gate stopped in the language-function checker self-test; inspecting its clean-tree requirement.
The gate found the old Go F32 coverage exception is now unnecessary. The first removal missed its backticks. Removed the matching row and will rerun both checks.
The language coverage self-test now passes after the stale Go F32 exception was removed. Full gate rerun is in progress.
Gate passed coverage, bibliography, formatting, Rust lint and C checks. It has reached the language-package checks.
Gate passed Python and R package checks and continues. No fixture, dependency or gate-script change was needed.
Fortran and COBOL replay passed for all C exports in both precisions. The full gate is building the Java package next.
Java replay and coverage passed. Rust workspace tests now run; cross, DRW and light-curve tests have passed.
Rust workspace and documentation tests passed, including enabled F3. The gate is testing the unpacked crate next.
All 183 unpacked-crate tests passed. Validation-report comparison and Python binding replay passed. The no_std host test run is in progress.
The no_std host run passed. Excel and Perl checks passed. The gate has reached C#.
C# build, formatting, and all 17 binding tests passed. Package-only C# replay is next.
Gate passed C#, package-only replay, and MATLAB. It stopped at npm pack because the default npm cache is read-only. Rerunning with npm_config_cache in target/.
- 2026-12-27T00:06:53Z launcher: no commit for 60 s; 919 s elapsed. Files changed so far: docs/language-coverage.md, docs/worker-notes/demand-3c9ddfddecc2451281a7ae4bf706ce59.md, go/cgo/doc.go, go/cgo/spectralestcgo.go, go/cgo/spectralestcgo_test.go, tests/sverif.rs.
The cache-adjusted gate rerun has passed early checks and all Fortran and COBOL replay again. The full Go race test run is also active.
All Go race tests passed: pure Go 19.950 s, cgo 9.438 s. CGO-disabled build passed. Gate rerun has again passed Rust workspace tests.
Gate rerun passed packaged-crate, no_std, Excel and Perl stages again. No additional code changes were made.
C# build, formatting, and 17 binding tests passed on the rerun. Waiting for package replay and the last language checks.
JavaScript package tests now pass. Gate reached Go and stopped because the staticcheck cache is read-only. Checking staticcheck with XDG_CACHE_HOME under target/ before the final rerun.
Staticcheck passes with the writable cache. Started the full gate with npm, XDG and golangci-lint caches under target/.
Final gate run passed early language packages and is through the Rust workspace tests. Cache permissions are now set for all Go check tools.
Final gate has passed Rust, unpacked crate, no_std and Excel checks. It is repeating the remaining package checks before Go and Ada.
- 2026-12-27T00:14:29Z launcher: no commit for 60 s; 1375 s elapsed. Files changed so far: docs/language-coverage.md, docs/worker-notes/demand-3c9ddfddecc2451281a7ae4bf706ce59.md, go/cgo/doc.go, go/cgo/spectralestcgo.go, go/cgo/spectralestcgo_test.go, tests/sverif.rs.
Final gate passed C#, MATLAB and JavaScript, including npm pack. It has reached Go build and vet with the writable check caches.
All Go gate steps passed, including lint, race tests and cross builds. Ada build, format, lint and proof passed. Only Ada tests and final checks remain.
Completed: full gate exited 0 with last line GATE GREEN. All 75 Ada tests passed. Requested f64/F32 bindings, fixture replay, error parity, edge cases and enabled F3 are complete. Caches were set under target/ for the gate run.

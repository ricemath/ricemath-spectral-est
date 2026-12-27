KEY_TAIL: SVERIF-FIX-R3-1-RANGE-AND-OVERFLOW
TITLE: Spectralest SVERIF fix 1: prove range ends and overflow paths
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, grade B. Complete D3.1 and D3.4. Map every range_note clause to both endpoint tests or an explicit reason a public input cannot reach it. Prove DPSS finite-norm and residual-free multitaper F-test overflow with public calls, or document the mathematical reachability limit. Existing valid DPSS probes are not an overflow proof. No ignored test exists to turn on. Add active tests in tests/sverif.rs.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec range_note clause, when tests/sverif.rs runs, then a report matrix names tests for valid and invalid endpoints in both types, or a specific public-input reachability reason.
2. Given DPSS finite-norm and residual-free F-test cases, when named tests/sverif.rs checks run, then each asserts the specified Overflow or the report gives a proof that the path is unreachable through valid public inputs.
3. Given the existing oracle table, when cargo test --offline --test sverif runs, then all active tests pass with unchanged spec bounds and fixtures, and every new test takes under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-2-CROSS-AND-ADAPTIVE
TITLE: Spectralest SVERIF fix 2: complete cross and adaptive property proofs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, grade B. Complete D3.11 and D4.11. Extend the zero-spectral-bin check to zero Pyy as well as zero Pxx. Compare adaptive power to independently formed per-taper extrema in each bin. Audit the stated adaptive-weight interval against the formula before claiming it. No ignored test exists to turn on. Extend f4_d3_11_zero_spectral_bins_give_zero_coherence_and_zero_transfer_free_cross and f4_d4_11_one_taper_equals_periodogram_and_adaptive_stays_bounded.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given zero Pxx and zero Pyy separately, when the named zero-bin test runs for f32 and f64, then coherence is zero in every zero-power bin and the one-segment named error remains proved.
2. Given white noise and multiple tapers, when the named adaptive test runs, then every adaptive bin lies between the independently computed single-taper extrema within the spec tolerance.
3. Given the documented adaptive-weight formula, when the report is read, then the claimed weight interval has a calculation or citation, and any incompatible statement remains open without a product change.

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-REPLAY
TITLE: Spectralest SVERIF fix 3: complete binding value and error replay
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, grade B. Complete D5.4, D5.6, D5.7, D5.14 and D5.15. Core C adapter and Node replays already pass. Complete f32 cross/DRW replay, assert zero reference bins and use each route bound. Header-name counts are not numeric replay. Enumerate applicable fixture calls and report actual comparison counts. Add all reachable wasm error kinds and an explicit reachability reason for each excluded kind. Cover the missing equal-weight multitaper and multitaperAdaptive optional JavaScript uncertainty paths and one shared fresh point per public function across the five interfaces. No ignored test exists to turn on. Extend the active fixture_functions, node_replays_fixtures_and_uncertainties and node_agrees_on_fresh_points_errors_and_drw_uncertainty checks.
Files it may change: tests/sverif.rs, capi/tests/, wasm/tests/, go/cgo/spectralestcgo_test.go, python/tests/, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all applicable fixture rows, when the C and wasm replay tests run, then actual value comparisons cover both C precisions and JavaScript, meet route bounds, and print counts with explicit exclusions.
2. Given each wasm error kind, when wasm/tests runs, then reachable kinds preserve kind, argument and reason, and the report justifies each unreachable kind.
3. Given every optional JavaScript stdDev path, when node_replays_fixtures_and_uncertainties runs, then each is compared with Rust and a report matrix names its assertion.
4. Given one shared fresh point per public function, when C, wasm, Go, Python and Rust replay tests run, then every applicable interface agrees within the larger route tolerance and the report names each proof.
5. Given the full binding replay, when each new test is timed, then it takes under 5 seconds and the suite stays under one minute.

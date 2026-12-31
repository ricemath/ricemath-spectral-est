# Independent-check repairs

The current results below replace the three earlier follow-up packets.
Historical results stay in report.md. No new grade is assigned here.

| Finding or statement | Status | Proof or remaining reason |
|---|---|---|
| F1 / D2.2, D2.21 | repaired on the base | `tests/sverif.rs::f1_kaiser_large_beta_meets_the_route_tolerance` and both fresh window tests pass at 8 eps. This repair also tightens the wasm fixture replay to 8 eps. |
| F2 / D3.7 | repaired on the base | `tests/sverif.rs::f2_error_write_is_documented_as_unreachable` passes. `src/error.rs` reserves Write and states that no public function returns it. |
| F3 / D5.10 | repaired on the base | `tests/sverif.rs::f3_cgo_binds_the_functions_of_pure_go` passes. The cgo parity tests remain active. |
| F4 / D4.11 | repaired | `f4_d4_11_one_taper_equals_periodogram_and_adaptive_stays_bounded` checks the raw-weight formula, its bound, normalization and the spectral extrema in f32 and f64. `report.md` gives the calculation. D4.11 now names the normalized squared weights. |
| F4 / D5.4 | repaired | `capi/tests/fresh_points.rs::f32_fixture_replay` has seven tests. They replay the cross and DRW numerical fixture functions through f32 exports. `capi/tests/cross.rs` checks every f64 zero bin. `tools/sverif/capi_f32.py --check` verifies regeneration. |
| F4 / D5.6 | repaired | `wasm/tests/binding_points.rs::node_agrees_on_fresh_points_errors_and_drw_uncertainty` checks input, length and overflow. `binding.mjs` now checks init before initialization and requires every reason to be nonempty. The reachability calculation in report.md explains null and internal. |
| F4 / D5.7 | repaired | `mw-test --full wasm/tests/cross.mjs` passes all four tests with no omitted zero bins. `node_replays_fixtures_and_uncertainties` passes 2246 numerical comparisons with the 8 eps Kaiser bound. |
| F4 / D5.14 | repaired | `node_replays_fixtures_and_uncertainties` compares equal-weight and adaptive-weight multitaper uncertainties against Rust bits. `multitaperAdaptive` is also checked. `multitaperFTest` has no optional uncertainty route; its ordinary numerical fixtures pass. |
| F4 / D5.15 | not repaired | Only kaiser, polar, false_alarm_probability and drw_power have the shared Rust/C/wasm/Go/Python point replay. The other per-interface fixture tests use different points. They do not prove this statement. This is missing test work in this repository, not a missing tool or an external-source block. |
| F5 / D1.9 | repaired on the base | `PLAN.md` already names correlation_interval and the light-curve and DRW bindings. No plan edit was needed. |
| F6 / D6.3, D6.7 | repaired on the base | `f6_complete_public_names_are_listed`, `f6_readme_and_changelog_list_the_public_drw_covariance` and the constructor example audit pass in the active SVERIF suite. |
| Initial upstream and paper reads marked SKIPPED | reason recorded | The input-stage records in dod.md remain historical. This offline run did not read absent paper texts. PROVENANCE.md records their locations and hashes. No new direct-source proof is claimed. The existing formula and public-name audits remain available. |
| Earlier no and SKIPPED results in report.md | reason recorded | The current statement table and the Open-finding repairs section supersede the historical results. The only remaining executable-proof gap from F4 is D5.15. |
| Ignored tests | repaired | SVERIF has no ignored test. The manual Welch timing sample is now active. One run per size keeps this sample below one minute; it makes no timing pass claim. |
| Full gate | merge-test proof pending | The run instruction forbids the whole gate here. Focused tests were run instead. Merge tests must run `tools/gate.sh` and require exit 0 with last line `GATE GREEN`. No gate success is claimed by this repair. |

## Remaining D5.15 work

A continuation must add one shared independent point for each numerical public
function to `tools/sverif/fresh_points.py`. It must replay the same point in
`tests/sverif.rs`, `capi/tests/fresh_points.rs`, the Node binding tests,
`go/cgo/fresh_points_test.go` and `python/tests/test_fresh_points.py`.
It must include uncertainty outputs, both window figures, inverse STFT,
NAFF, the DRW constructors, excess variance and the correlation interval.
Size queries need exact integer checks. Stateful calls need a shared stream.
The existing four shared rows and the route bounds must stay unchanged.
Each interface must check an explicit expected function set. A missing route
must fail the test instead of silently skipping a point.
The oracle generator must not call the crate. Fixture values must come only
from generators. No grade is part of that repair.

## Product regression proof

Before the DC repair, the newly enabled C zero-bin assertions failed.
Coherence returned 0.2708323954396155 instead of zero; H1 returned
0.5083447169923383 instead of zero. The new Rust regression returned
0.021212121212121213 for DC coherence. The Go zero-bin tests also failed.
After the exact constant-window DC rule, all these tests pass.
`tests/cross.rs::constant_detrending_removes_dc_for_a_constant_window`
checks both precisions and retains nonzero-bin controls.
No oracle value or fixture file changed.

## Focused validation of this repair

- Rust cross: 11 tests pass. SVERIF: 112 tests pass, none ignored.
- C cross: 3 tests pass. Fresh points with the new f32 replay: 15 pass.
- C light-curve: 11 tests pass. C core replay: 58 pass.
- Node core and error replay: both Rust-driven tests pass.
- Node cross and light-curve scripts: 8 tests pass, none skipped.
- Python fixture and uncertainty replay: 31 Python tests pass.
- Pure Go cross fixture tests pass. The cgo f32 and f64 cross/DRW fixture tests pass.
- The active Welch timing sample passes in 11.09 seconds.
- Regeneration, fixture hashes, number forms, bibliography, format and the
  lint-standard check pass. No lint exception was added.

The full gate was not run in this author session.

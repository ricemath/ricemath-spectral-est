KEY_TAIL: SVERIF-FIX-R4-1-ADAPTIVE-WEIGHT-AUDIT
TITLE: Spectralest SVERIF fix R4 1: settle the adaptive weight interval
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, grade B. Statement D4.11. No ignored test is open. Settle the raw-weight interval [0, 1] of docs/sverif/dod.md against the documented adaptive-weight formula, with a calculation or a citation. Add a test that checks the weight bounds the formula gives.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the documented adaptive-weight formula, when the report is read, then the weight interval has a calculation or a citation.
2. Given white noise and several tapers, when the named test runs for f32 and f64, then the weights lie inside the proved interval.

KEY_TAIL: SVERIF-FIX-R4-2-C-AND-WASM-REPLAY
TITLE: Spectralest SVERIF fix R4 2: replay f32 cross and DRW in C and wasm
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, grade B. Statements D5.4, D5.6, D5.7 and D5.14. No ignored test is open. Add f32 cross and DRW fixture replay in C, assert zero reference bins, use each route bound in JavaScript, compare the equal-weight multitaper and multitaperAdaptive paths with Rust, and test each reachable wasm error kind. Justify each kind that is not reachable.
Files it may change: capi/tests/, wasm/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the f32 cross and DRW fixture rows, when the C replay runs, then each value is compared within the route bound, with zero reference bins asserted.
2. Given each wasm error kind, when wasm/tests runs, then each reachable kind keeps kind, argument and reason, and the report justifies each unreachable kind.
3. Given the optional JavaScript paths for multitaper, when the node replay runs, then each is compared with Rust.

KEY_TAIL: SVERIF-FIX-R4-3-SHARED-FRESH-POINTS
TITLE: Spectralest SVERIF fix R4 3: one shared fresh point per function
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, grade B. Statement D5.15. No ignored test is open. Add one shared fresh point for each public function to the oracle table, and replay it in Rust, C, wasm, Go and Python.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, capi/tests/, wasm/tests/, go/cgo/spectralestcgo_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given one fresh point per public function, when the Rust, C, wasm, Go and Python tests run, then each applicable interface agrees within the larger route tolerance.
2. Given the report, when it is read, then it names the proof of each function and each interface.

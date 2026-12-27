KEY_TAIL: SVERIF-FIX-R2-1-TAPER-AND-FRAMES
TITLE: Spectralest SVERIF recheck fix 1: complete taper and frame checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D1.13, D2.20, D2.21, D3.1, D3.3, D3.4, D3.9, D3.15, D3.17, D4.9, D4.10, D4.20 (taper and frames parts). Test each missing taper range and overflow path. Add direct/FFT neighbouring-size oracle cases, analytic orthogonality and spectrum checks, constant overlap-add closure and broadcast checks. Ignored tests to turn on: none; add the missing proofs. Keep any failing test ignored with its finding id. Each new test runs in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the taper and frame spec limits, when tests/sverif.rs calls both types at boundary and extreme inputs, then each call meets the spec bound or returns the named error without panic or silent NaN.
2. Given fresh lengths 127, 128 and 129 and an even zero-DC signal, when tests/sverif.rs compares the oracle and spectrum, then direct/FFT values meet the route bounds, the analytic parts are orthogonal and no negative-frequency power remains.
3. Given constant overlap-add windows and zero or broadcast uncertainties, when tests/sverif.rs runs, then inverse closure, value bits, zero spreads and broadcast-array equality hold; the report records the per-function error bounds.

KEY_TAIL: SVERIF-FIX-R2-2-WELCH-CROSS-MULTITAPER
TITLE: Spectralest SVERIF recheck fix 2: complete Welch, cross and multitaper checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D1.13, D2.20, D2.21, D3.1, D3.3, D3.4, D3.11, D3.15, D3.17, D4.5-D4.8, D4.11, D4.12, D4.20 (these modules). Add the missing Welch noise-density, independent scaling, delayed coherence/cross phase, zero-bin, one-taper and adaptive-bound tests. Check the F-test at zero and rising line amplitude with fixed residual. Ignored tests to turn on: none; add the missing proofs. Keep any failing test ignored with its finding id. Each new test runs in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fixed-seed noise, independent scalings and delayed copies, when tests/sverif.rs runs, then Welch density, coherence, H1/H2 equality and cross-spectrum phase meet their spec bounds.
2. Given one taper, adaptive tapers and a line with fixed residual, when tests/sverif.rs runs, then the periodogram closure, adaptive spectrum bounds and F-test zero/monotonicity properties hold.
3. Given both types, spec range ends, extreme inputs, zero spectral bins and broadcast or zero uncertainties, when tests/sverif.rs runs, then results, named errors, uncertainty values and bits meet each spec; the report lists measured errors.

KEY_TAIL: SVERIF-FIX-R2-3-UNEVEN-AND-TONE
TITLE: Spectralest SVERIF recheck fix 3: complete uneven and tone checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D1.13, D2.20, D2.21, D3.1, D3.3, D3.15-D3.17, D4.13, D4.15, D4.20 (uneven and tone parts). Check f32 large-offset Lomb accuracy, a pure-sinusoid unit peak, modulation and conjugation of tones, close-tone documentation and broadcast uncertainties. Complete the type and range matrix for these modules. Ignored tests to turn on: none; add the missing proofs. Keep any failing test ignored with its finding id. Each new test runs in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a pure uneven sinusoid and large-offset f32 samples, when tests/sverif.rs runs, then peak power and accuracy meet the Lomb spec bounds.
2. Given near-edge, modulated and conjugated tones, when tests/sverif.rs runs, then frequencies meet the spec limit and the report cites the documented limit for close-tone separation.
3. Given both types, range ends, extreme arguments and each uncertainty form, when tests/sverif.rs runs, then results or named errors are correct, broadcast arrays agree, zero uncertainties preserve value bits and measured errors are reported.

KEY_TAIL: SVERIF-FIX-R2-4-DRW-AND-LIGHTCURVE
TITLE: Spectralest SVERIF recheck fix 4: complete DRW and light-curve oracle checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D1.13, D2.17-D2.21, D3.1, D3.3, D3.17, D3.19, D3.20, D4.18-D4.20, D7.8 (these modules). Add three fresh oracle points each for fit_mean, simulate, both power laws and both correlations. Complete named-error, uncertainty and stochastic-property proofs for these modules. Ignored tests to turn on: none; add the missing proofs. Keep any failing test ignored with its finding id. Each new test runs in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given at least three fresh points per missing function, when the generator and tests/sverif.rs run, then f32 and f64 match the permitted oracle within the route tolerances without fixture changes.
2. Given invalid DRW parameters, time order or lag edges and broadcast uncertainties, when tests/sverif.rs runs, then each error names its argument, promised outputs stay unchanged and broadcast arrays agree.
3. Given fixed-seed DRW series and every DRW uncertainty form, when tests/sverif.rs runs, then long-series moments, average likelihood ordering, uncertainty scatter, zero spreads and value bits satisfy the report statements and measured errors are listed.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-COVERAGE
TITLE: Spectralest SVERIF recheck fix 5: complete binding replay and error proofs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D5.4, D5.6, D5.7, D5.14, D5.15. Complete C and wasm fixture replays, reachable wasm error kinds and optional JavaScript uncertainties. Drive one fresh point per function through Rust, C, wasm, Go and Python. Do not change binding implementations. Ignored tests to turn on: none; add the missing proofs. Keep any failing test ignored with its finding id. Each new test runs in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, capi/tests/, wasm/tests/, go/cgo/spectralestcgo_test.go, python/tests/, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every applicable fixture row, when the C and wasm replay tests run, then both C precisions and wasm meet the route tolerances and report their replay counts.
2. Given reachable wasm errors and every optional stdDev path, when wasm/tests runs, then each error preserves its kind, argument and reason and each uncertainty agrees with Rust.
3. Given one shared fresh point per public function, when the binding replay tests run, then all five interfaces agree within the larger route tolerance and docs/sverif/report.md names each proof.

KEY_TAIL: SVERIF-FIX-R2-6-DOCS-AND-SPEC-AUDIT
TITLE: Spectralest SVERIF recheck fix 6: complete public lists and documentation audit
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4 and F6. Close D1.17, D6.1-D6.4, D6.6, D6.7, D7.3, D7.8. List every public function in README.md and CHANGELOG.md. Audit units, ranges, f32 rules, errors and output guarantees. Compare every test tolerance with its spec. Record upstream exclusions and oracle-route coverage. Read only permitted sources and retain explicit missing-source reasons. Change no algorithm or fixture. Turn on f6_readme_and_changelog_list_the_public_drw_covariance and f6_complex_constructor_has_a_doc_example in tests/sverif.rs. Add the missing constructor example. Keep any failing test ignored with its finding id. Each new test runs in under 5 seconds; each suite in under 1 minute.
Files it may change: README.md, CHANGELOG.md, src/*.rs (doc comments only), spec/, tests/sverif.rs, docs/sverif/report.md, docs/bibliography/, docs/methods/, docs/missing-citations.txt, PROVENANCE.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public function name, when the enabled F6 test and the complete public-name audit run, then README.md and CHANGELOG.md list each name.
2. Given each public item, when the doc audit and doctests run, then its tested example, units, valid range, f32 rule, errors, output guarantee and permitted source or explicit missing-citation reason are recorded in docs/sverif/report.md.
3. Given each validation clause, upstream name and available oracle, when the audit in tests/sverif.rs runs, then test bounds do not exceed the spec, each exclusion has a scope reason and each applicable function has an independent oracle route.

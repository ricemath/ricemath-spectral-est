KEY_TAIL: SVERIF-FIX-R2-1-ORACLE-COVERAGE
TITLE: Spectralest SVERIF recheck fix 1: complete fresh oracle and type coverage
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D1.13, D1.17, D2.17-D2.21 and D7.8. Use only permitted sources. Add fresh oracle rows for DRW fit/simulation, both power laws and both correlation estimators. Complete the type, uncertainty and measured-error matrices. Record upstream exclusions against PLAN.md. Ignored tests to turn on: none; these are proof gaps. Do not fix product code. If a check fails, retain an ignored reproducer linked to the finding. Each new test must run in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec function list, when tests/sverif.rs runs, then each generic function is called with f32 and f64 and each upstream exclusion has a scope reason in docs/sverif/report.md.
2. Given at least three fresh points for each missing DRW, power-law and correlation function, when the generator and tests/sverif.rs run, then both types meet the route tolerances without fixture changes.
3. Given each uncertainty form, when its direct-sum or fixed-seed Monte Carlo test runs in tests/sverif.rs, then it meets its spec bound and docs/sverif/report.md lists each measured error and oracle route.

KEY_TAIL: SVERIF-FIX-R2-2-EDGE-COVERAGE
TITLE: Spectralest SVERIF recheck fix 2: complete input and boundary checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D3.1, D3.3, D3.4, D3.9, D3.11, D3.15-D3.17, D3.19 and D3.20. Add the missing range, extreme-float, branch, zero-bin, broadcast and named-error checks listed in the report. Ignored tests to turn on: none; add proofs. Do not fix product code. Keep any failing reproducer ignored with its finding id. Each new test must run in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec range clause and float argument, when tests/sverif.rs runs at the valid and invalid ends and at zero, negative, subnormal and MAX inputs, then it returns a finite correct value or the named error without panic or silent NaN.
2. Given FFT/direct neighbouring sizes, zero spectral bins and f32 extreme or large-offset inputs, when tests/sverif.rs compares generated references, then the results meet the applicable spec limits or return the specified errors.
3. Given broadcast uncertainty and invalid DRW or lag inputs, when tests/sverif.rs runs, then broadcast and array results agree, each error names its argument and promised outputs stay unchanged; the report also records the near-edge tone and close-tone documentation checks.

KEY_TAIL: SVERIF-FIX-R2-3-PROPERTY-COVERAGE
TITLE: Spectralest SVERIF recheck fix 3: complete spectral and stochastic properties
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D4.5-D4.13, D4.15 and D4.18-D4.20. Add only the missing properties listed in the statement table. Reuse existing module tests where they prove part of a statement. Ignored tests to turn on: none. Do not fix product code. Keep a failing reproducer ignored with its finding id. Each new test must run in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fixed-seed signals, independent scalings and circular delays, when tests/sverif.rs runs, then Welch noise density, coherence invariance, delayed coherence, H1/H2 closure and cross-spectrum phase meet the spec bounds.
2. Given analytic signals, constant overlap-add windows, single and adaptive tapers and a line with fixed residual, when tests/sverif.rs runs, then orthogonality, one-sided spectrum, inverse closure, taper bounds and F-test properties hold.
3. Given a pure uneven sinusoid and modulated or conjugated tones, when tests/sverif.rs runs, then the peak power and transformed frequencies meet their spec limits.
4. Given fixed-seed DRW series and every uncertainty form, when tests/sverif.rs runs, then long-series moments, average likelihood ordering and zero-uncertainty value bits satisfy the report statements.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-COVERAGE
TITLE: Spectralest SVERIF recheck fix 4: complete binding replay and error proofs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Close D5.4, D5.6, D5.7, D5.14 and D5.15. Complete the C and wasm fixture replays, reachable wasm error kinds and optional JavaScript uncertainties. Drive one fresh point per function through Rust, C, wasm, Go and Python. Ignored tests to turn on: none. Do not change binding implementations. Keep failing tests ignored with a finding id. Each new test must run in under 5 seconds; each suite in under 1 minute.
Files it may change: tests/sverif.rs, capi/tests/, wasm/tests/, go/cgo/spectralestcgo_test.go, python/tests/, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every applicable fixture row, when the C and wasm replay tests run, then both C precisions and wasm meet the route tolerances and report their replay counts.
2. Given reachable wasm errors and every optional stdDev path, when wasm/tests runs, then each error preserves its kind, argument and reason and each uncertainty agrees with Rust.
3. Given one shared fresh point per public function, when the binding replay tests run, then all five interfaces agree within the larger route tolerance and docs/sverif/report.md names each proof.

KEY_TAIL: SVERIF-FIX-R2-5-DOCS-AND-SPEC-AUDIT
TITLE: Spectralest SVERIF recheck fix 5: complete public lists and documentation audit
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4 and F6. Close D6.1, D6.2, D6.4, D6.6, D6.7 and D7.3. Turn on f6_readme_and_changelog_list_the_public_drw_covariance in tests/sverif.rs. List every public function in README.md and CHANGELOG.md. Check each public doc for units, range, f32 rules, errors and output guarantees. Trace each formula only to permitted sources; retain explicit missing-source reasons where proof is absent. Compare test tolerances with all spec clauses. Change no algorithm and no fixture. Each new test must run in under 5 seconds; each suite in under 1 minute.
Files it may change: README.md, CHANGELOG.md, src/*.rs (doc comments only), spec/, tests/sverif.rs, docs/sverif/report.md, docs/bibliography/, docs/methods/, docs/missing-citations.txt, PROVENANCE.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public function name, when the enabled F6 test and the complete public-name audit run, then README.md and CHANGELOG.md list each name.
2. Given each public item, when the doc audit and doctests run, then its units, valid range, f32 rule, errors, output guarantee and permitted source or explicit missing-citation reason are recorded in docs/sverif/report.md.
3. Given every validation clause and corresponding test constant, when the audit in tests/sverif.rs runs, then no test tolerance exceeds the spec limit and the report gives the comparison evidence.

I will read the plan and source rules before changing the C API.
I will compare the current exports with the Rust public functions.
I will start with a failing test if work remains, then check the C tests and gate.
I will keep fixture data unchanged and record any remaining limits here.
The first coverage check failed because the C crate was absent. I added the workspace crate and transactional buffer checks. I am resolving boundary lint errors before adding fixture replay.
The C exports and their coverage check pass. I added fixture and edge-case replay adapters for both precisions. The adapters compare C results with direct Rust results and check error atomicity, including scratch buffers.
All 58 fixture and edge-case replay tests passed in 18 seconds. I shortened the shared assertions to meet the lint limit. The header generator now reads concrete request structs and exports from the C crate.
- 2026-12-23T03:44:38Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/include/ricemath_spectral_est.h, capi/src/boundary.rs, capi/src/lib.rs, capi/tests/coverage.rs, capi/tests/replay.rs, capi/tests/support/frames.rs, capi/tests/support/mod.rs, capi/tests/support/multitaper.rs.
The pointer tests exposed the defined priority of detail overlap over oversized ranges. I split the range-overflow test from detail-alias tests. I also retained pointer provenance in byte copies. The full gate is now running.
The full gate reached C lint and found excess assertion complexity in the smoke test. I moved status checks into a helper. I added Welch method exports with caller-owned sample history so the C API also covers streaming operations without hidden state.
The gate passed before the streaming additions. The added stream uses a caller-owned archive and replays history through Rust. I am checking split blocks and error atomicity in both precisions, then will rerun the gate for the final files.
Both streaming precision tests pass, including split blocks and a rejected NaN block with unchanged outputs. Clippy and the fixed lint baseline pass. The final gate is building the release C library before its C checks.
The final gate passed the C99 smoke test, the compiled documentation example, all 58 C replay tests, and both stream tests. It is now checking no_std tests and documentation.
Final result: tools/gate.sh exited 0 and ended with GATE GREEN. The generated header, C lint, C99 smoke calls, documentation output, fixture replay, pointer errors, four threads, streaming, no_std tests, and documentation checks passed. No fixture values changed.

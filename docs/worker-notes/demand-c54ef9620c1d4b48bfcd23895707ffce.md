Plan: add C exports for periodogram/cross/coherence/h1/h2/scratch_len in capi (f64,f32), test, commit; then other languages as time allows.
capi exports + capi/tests/cross.rs done and passing; next docs, gate, then other languages
- 2026-12-24T17:43:39Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, ada/src/ricemath_spectral_est-cross.adb, ada/src/ricemath_spectral_est-cross.ads, ada/tests/test_cross.adb, ada/tests/test_cross.ads, ada/tests/test_suite.adb, capi/include/ricemath_spectral_est.h, capi/src/lib.rs, capi/tests/cross.rs, docs/c-api.md, docs/expansion/cross-spectrum-coherence-rs.md.
python ctypes functions + test pass; running gate to /tmp/gate-c54.log; remaining languages not started

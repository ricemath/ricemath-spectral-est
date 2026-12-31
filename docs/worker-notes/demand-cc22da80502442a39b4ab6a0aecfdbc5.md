I will check the current lint baseline and the named files.
I will remove exceptions where the code can meet the lint without API or result changes.
I will change generated files through their generators and record the remaining reasons.
I will run focused tests, formatting, Clippy and the lint count check. The full gate belongs to merge tests.
The base lint check passes with 15 exceptions. Public argument counts need reasons because their signatures must stay fixed; I will first remove the spread casts and the report reader exceptions.
The mw-test wrapper rejects Cargo with --collect-only. Direct focused Rust tests are running. The spread converter now uses float bits; the report will use a checked reader without changing shared fixtures.
Focused tests passed: lightcurve (15), number_forms (2), uneven (11). Workspace Clippy passed. The report reader is now fallible. C declaration macros need valid declarator parentheses; the baseline part must sort after the existing number-form parts.
The duplicate f64-to-f32 cast now calls the existing const helper, leaving six exceptions. C macro parentheses pass Clang analysis; Clang 21 crashed while reading a header that was being changed, so I will rerun it on stable files.
The lint count is six, down from fifteen. All 41 library tests pass, including conversion boundaries. Clippy passes. The stable XLL harness passes Clang analysis. Next I will build and run the XLL fixture replay.
The first XLL link missed Rust native libraries. I will use the compiler native-static-libs output, as the project gate does. The fixture report comparison remains exact.
All six additional module test targets pass. Two million input bit patterns give the same index as the base cast. The XLL rebuild now uses the compiler-listed synchronization library.
The XLL harness passed: 2547 checks, zero failures, 49 rows registered; fixture replay had zero differences. Baseline comparison confirms 15 to 6 and five removed file entries, with no count raised. The full gate is reserved for merge tests.
Final checks include unchanged public signatures, six baseline exceptions, clean formatting and Clippy, passing Rust and C tests, exact report output, and zero XLL replay differences. No full gate was run, as required by this session. Work is complete for merge tests.
Final formatting, exact-number scope, lint baseline, generated forms, parser tests and Clippy checks pass after the last test edit. The head removes nine exceptions and leaves six. The full gate remains for merge tests.
Done: all public Rust signatures match the base in each modified existing Rust file. Focused validation is green; nine exceptions are removed and six remain with factual reasons. The full gate is deferred to merge tests by the session rule.

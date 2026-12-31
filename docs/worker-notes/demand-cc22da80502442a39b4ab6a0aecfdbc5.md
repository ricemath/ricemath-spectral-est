I will check the current lint baseline and the named files.
I will remove exceptions where the code can meet the lint without API or result changes.
I will change generated files through their generators and record the remaining reasons.
I will run focused tests, formatting, Clippy and the lint count check. The full gate belongs to merge tests.
The base lint check passes with 15 exceptions. Public argument counts need reasons because their signatures must stay fixed; I will first remove the spread casts and the report reader exceptions.
The mw-test wrapper rejects Cargo with --collect-only. Direct focused Rust tests are running. The spread converter now uses float bits; the report will use a checked reader without changing shared fixtures.

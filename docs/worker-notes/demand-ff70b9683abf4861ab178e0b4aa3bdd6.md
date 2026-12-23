I will inspect the inherited C API and the author post-check findings.
I will reduce repeated binding and test code within the task scope.
I will preserve the C interface, verify the acceptance criteria, and run the project gate.
The focused C API suite passes. Duplicate precision bindings and copied acceptance tests account for most excess lines; I will share both without changing the ABI.
Shared precision macros now build. The replay driver compiles the original acceptance tests with adapter imports; the generated header is being checked for ABI changes.
All 58 shared acceptance tests, boundary tests, stream tests and C API doctests pass. Header changes only move declarations. Build-script lint failures were corrected; Clippy is running again.
The C API non-test files total 2684 lines, below 3000. Shared tests cut the test footprint from 5777 to about 2100 lines. I am resolving duplicate-module and inherited test lint checks before the full gate.
The stream exports now share validation too. The adapter shares error-detail initialization. The full gate and the reported refurb check are running.
Clippy and refurb pass. The gate found new Python lint diagnostics in header expansion; I fixed the exception messages and lambda binding without changing lint baselines.
The gate has passed header, Clippy, lint standard, C99 smoke, sanitizers, and the documentation output check. It is now running the Rust suites.
The test footprint is lower but remains above the advisory 1000-line note; I retain the full comparison coverage. The hard non-test budget is the final size check.
Request layout and field documentation now use one macro too. This provides more margin below the hard line budget; header verification still passes.
The full gate ended GATE GREEN. After the last request-macro change, Clippy and header checks also pass. A final full gate is running on those exact files; non-test C API files total 2436 lines.
Final refurb and header verification pass. The final gate has reached Rust tests; no fixture values or lint baselines were changed.
Final verification completed. The final gate exits zero with GATE GREEN; refurb and generated-header checks pass. Shared precision and request macros replace duplicate bindings; the replay driver reuses the original acceptance tests. The advisory test-line count remains above 1000 to retain full coverage. Work is ready for review.

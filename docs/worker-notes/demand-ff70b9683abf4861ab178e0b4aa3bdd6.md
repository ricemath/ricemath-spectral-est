I will inspect the inherited C API and the author post-check findings.
I will reduce repeated binding and test code within the task scope.
I will preserve the C interface, verify the acceptance criteria, and run the project gate.
The focused C API suite passes. Duplicate precision bindings and copied acceptance tests account for most excess lines; I will share both without changing the ABI.
Shared precision macros now build. The replay driver compiles the original acceptance tests with adapter imports; the generated header is being checked for ABI changes.
All 58 shared acceptance tests, boundary tests, stream tests and C API doctests pass. Header changes only move declarations. Build-script lint failures were corrected; Clippy is running again.

I will resolve the retained Python number-form type-check findings.
I will preserve the current dispatch rules and generated bindings.
I will run focused checks and tests, with the full gate reserved for merge tests.
The strict type check reproduced all four retained errors. I added a field-list annotation, split the variance constructor variable, and replaced nested dispatch lambdas with a typed function and partial application.
Mypy now passes all five source files. Ruff, generator freshness, cargo fmt, Clippy and both lint checks pass. The test runner routed Python paths to Cargo and collected no Python tests; I will retry with an explicit Python command.
The configured mw-test CLI supports Cargo for this project, not Python unittest. Its bounded runner can execute the named unittest modules directly. I will build the local C library and use that runner for the Python regression checks.

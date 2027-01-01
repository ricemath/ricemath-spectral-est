I will resolve the retained Python number-form type-check findings.
I will preserve the current dispatch rules and generated bindings.
I will run focused checks and tests, with the full gate reserved for merge tests.
The strict type check reproduced all four retained errors. I added a field-list annotation, split the variance constructor variable, and replaced nested dispatch lambdas with a typed function and partial application.
Mypy now passes all five source files. Ruff, generator freshness, cargo fmt, Clippy and both lint checks pass. The test runner routed Python paths to Cargo and collected no Python tests; I will retry with an explicit Python command.
The configured mw-test CLI supports Cargo for this project, not Python unittest. Its bounded runner can execute the named unittest modules directly. I will build the local C library and use that runner for the Python regression checks.
The bounded mw-test runner ran 40 Python tests in 2.974 seconds: 39 passed and one bitwise replay test needed Rust-generated expectations. I will run the existing focused Rust replay test to supply them.
The Rust replay test first required its declared python-replay feature. With that feature, mw-test passed python_replays_fixtures_and_uncertainties and all 40 Python tests, including bitwise uncertainty checks, with no skips.
Complete: all four retained type errors are fixed. Mypy, Ruff, generator freshness, cargo fmt, Clippy, repository lints and focused regression tests pass. The full gate remains for merge tests as required by this session.

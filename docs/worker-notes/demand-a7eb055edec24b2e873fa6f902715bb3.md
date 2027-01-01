I will trace the Python number-form export failure and reproduce it with focused tests.
I will change only the generator or tests needed to restore the expected public API.
I will preserve generated-file rules and use the declared focused gate checks.
I will not run the whole gate in this session.
The coverage assertion treats Rust batch forms as Python forms, but the C batch header exposes only native doubles. The first focused run needs the C library built. I will test the batch buffer contract and document the form limit.
The updated number-form tests pass: 10 tests in 0.023 s. Ruff passes. The new test checks all three batch calls, empty inputs, double results, and rejection without writes of f32, integer, ratio-object and f32 output buffers. The mw-test wrapper passes pytest flags to cargo and fails before tests; I will use the focused cargo replay command directly.
The original coverage assertion was reproduced for all three batch names. The focused Rust replay passes both tests and runs all 41 Python tests successfully in 3.079 s. Mypy and the Python form-generator check also pass. The attempted base-file read failed, so reproduction used the original assertion against the current form list.
Final: the focused replay, all 41 Python tests, Ruff, mypy, all number-form generator checks, parts checks, plain-word checks and diff whitespace checks pass. The standalone gate fragment initially lacked its step helper; it passed when sourced with that helper. The whole gate was not run, as instructed. Work is complete.

I will trace the Python number-form export failure and reproduce it with focused tests.
I will change only the generator or tests needed to restore the expected public API.
I will preserve generated-file rules and use the declared focused gate checks.
I will not run the whole gate in this session.
The coverage assertion treats Rust batch forms as Python forms, but the C batch header exposes only native doubles. The first focused run needs the C library built. I will test the batch buffer contract and document the form limit.

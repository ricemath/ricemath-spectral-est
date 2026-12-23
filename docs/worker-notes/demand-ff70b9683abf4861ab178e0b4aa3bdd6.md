I will read the plan and source rules before changing the C API.
I will compare the current exports with the Rust public functions.
I will start with a failing test if work remains, then check the C tests and gate.
I will keep fixture data unchanged and record any remaining limits here.
The first coverage check failed because the C crate was absent. I added the workspace crate and transactional buffer checks. I am resolving boundary lint errors before adding fixture replay.

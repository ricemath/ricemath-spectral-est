The gate enables `python-replay`, which builds the C library and requires Python to check all fixture and uncertainty comparisons.
The shared test workflow omits this feature, and the wheel workflow runs the Python tests on each real platform.

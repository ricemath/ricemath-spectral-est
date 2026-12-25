# Light-curve statistics in Rust (module `lightcurve`)

State of the work: all five functions are done.

## New signatures (for the later ports)

All functions are generic over `T: Float`. Sums use `f64`. Outputs do not change on an error.

- `excess_variance(y, std_dev) -> Result<ExcessVariance<T>, Error>`. Struct `ExcessVariance<T> { mean, variance, noise_variance, excess_variance, normalized, normalized_std_err, fractional_variability: Option<T>, fractional_variability_std_err: Option<T> }`. Eq. 6, 8-11 and B2 of Vaughan et al. 2003 were read in the fetched document and equal the planner readings.
- `structure_function(t, y, std_dev, lag_edges, estimator: StructureEstimator, squared: &mut [T], pairs: &mut [u64], work: &mut [f64]) -> Result<(), Error>`. `work` has `3 m` values for `m` bins. Enum `StructureEstimator { RootMeanSquare, MeanAbsolute }`.
- `interpolated_cross_correlation(t_a, a, t_b, b, lags, mode: Interpolate, min_pairs: usize, correlation: &mut [T], pairs: &mut [usize]) -> Result<(), Error>`. Enum `Interpolate { First, Second, Both }`. No `work` slice.
- `discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges, correlation: &mut [T], std_err: &mut [T], pairs: &mut [u64], work: &mut [f64]) -> Result<(), Error>`. `work` has `2 m` values (a Welford mean and sum of squares for each bin).

The `work` slice of `structure_function` and `discrete_correlation` is an addition to the signatures of the task. It holds the sums of each bin, so that one pass over the pairs is enough.

## Left out, and why

- Reference fixtures from `tools/oracle/`: not written yet. The tests in `tests/lightcurve.rs` use the identities of the task (constant series, ramp, self correlation, swap and mirror) and exact small cases.
- `_u` and `_f32` forms: the crate has no `_f32` forms of like functions. A `_u` form has no first-order rule here: the noise is an input of the three functions, and the bins share samples.

## Measured accuracy

Identity tests agree within 1e-12 for `f64`. No reference fixtures were measured yet.

## correlation_interval

`correlation_interval<T: Float>(r: T, pairs: usize) -> Result<CorrelationInterval<T>, Error>`. Struct `CorrelationInterval<T> { lower_error, upper_error }`. Eq. 5 to 8 of Alexander 2013 were read in the fetched document and equal the planner readings. Errors: `|r| >= 1` or not finite, `pairs < 4`.

## Languages

Go (`go/lightcurve.go`) and JavaScript (`wasm/js/lightcurve.js`, pure JavaScript) have all five functions. Ada (`ada/src/ricemath_spectral_est-lightcurve.ads`) and the Excel add-in (`excel/src/functions.ts`) have all of them too.

C: all five functions (`rm_spectralest_excess_variance`, `_structure_function`, `_interpolated_cross_correlation`, `_discrete_correlation`, `_correlation_interval`, and the `_f32` forms). The Rust functions have no callback, so no C function pointer is needed.

Languages with these functions now: C, C#, Java, Python (the ctypes module; the repository has no pyo3 module), Perl, R, Go, JavaScript (WebAssembly), Ada and the Excel add-in. Open: MATLAB and Octave (the generator `tools/matlab/gen_mex.py` has no length rule for the new functions; it also skips the cross spectrum functions), Fortran, COBOL. There is no `excel-xll/` folder, so no XLL work.

# Damped random walk in Rust (module `drw`)

State of the work: all functions of the work list are done.

## New signatures (for the later ports)

All functions are generic over `T: Float` and compute in `f64`. `Walk` is `DampedRandomWalk<T> { std_dev, tau }`.

- `DampedRandomWalk::from_driving_amplitude(sigma_hat, tau) -> Result<Walk, Error>`; `DampedRandomWalk::from_sf_infinity(sf_infinity, tau) -> Result<Walk, Error>`.
- `drw_covariance(lag, walk) -> Result<T, Error>`; `drw_covariance_u(lag, walk, std_dev_u, tau_u) -> Result<(T, T), Error>`.
- `drw_structure_function(lag, walk)`; `drw_structure_function_u(lag, walk, std_dev_u, tau_u)`.
- `drw_power(frequency, walk)`; `drw_power_u(frequency, walk, std_dev_u, tau_u)`.
- `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high) -> Result<T, Error>`; `broken_power_law(frequency, amplitude, break_frequency, slope_low, slope_high) -> Result<T, Error>`.
- `drw_log_likelihood(t, y, std_dev, mean, walk) -> Result<T, Error>`.
- `drw_fit_mean(t, y, std_dev, walk) -> Result<DrwMean<T>, Error>`; `DrwMean<T> { mean, std_err, log_likelihood }`.
- `drw_simulate(t, std_dev, mean, walk, seed: u64, out: &mut [T]) -> Result<(), Error>`. The generator is `SplitMix64` with Box-Muller (cosine value); first value for seed 0 is `0xE220A8397B1DCDAF`.

Each function returns `Error::InvalidInput` for an invalid walk, so a plain struct is checked at each call.

## Measured accuracy

The tests compare with `tests/fixtures/drw.tsv` (from `tools/oracle/gen_drw.py`, mpmath at 40 digits). Likelihood and best mean: relative to the larger of 1 and the value, 1e-11 and 1e-10 (up to 12 uneven samples, with and without noise). Covariance, structure function and power: 1e-14. First simulated values: 1e-12. Over 4000 curves the mean, the variance and the lag covariance agree within 5 standard errors.

## Left out, and why

- `_f32` forms: the crate has no `_f32` forms of like functions.
- `_u` forms of the likelihood, the best mean and the simulation: the noise of the samples is an input of these, so there is no first-order rule for the walk parameters. The two power laws have no `_u` form: the task asks none.
- `docs/uncertainty-scope.md` does not exist in the repository, so it is not changed.
- Zu, Kochanek, Kozlowski & Udalski 2013 (arXiv:1202.3783, key `zu2013_drw_covariance_psd`) is not in `docs/sources/` (the fetch was not done). No equation is taken from it. Its covariance and power equal those of Kelly et al. 2009 (Eq. 1 and 2, `read: direct`), and the structure function follows from `SF^2 = 2 (C(0) - C(lag))`. Fetch it to add its citation.
- The Kelly et al. likelihood recursion (Eq. 6 to 12) is written in the form of the task with `P = sigma^2 (1 - r^2) + r^2 P s^2 / F`. The tests prove it equals the dense form; the paper's printed equations were not retyped one by one.

## Languages

Go (`go/drw.go`) and JavaScript (`wasm/js/lightcurve.js`) have all functions of the list. The fixtures `tests/fixtures/drw.tsv` are replayed in both. Ada (`ada/src/ricemath_spectral_est-lightcurve.ads`) and the Excel add-in (`excel/src/functions.ts`) have all of them too.

C: all functions of the list above (`rm_spectralest_drw_*`, `rm_spectralest_bending_power_law`, `rm_spectralest_broken_power_law`, and the `_f32` forms). A walk is two scalars `walk_std_dev` and `tau` in each request.

Languages with these functions now: C, C#, Java, Python (the ctypes module; the repository has no pyo3 module), Perl, R, Go, JavaScript (WebAssembly), Ada and the Excel add-in. Open: MATLAB and Octave (no length rule in `tools/matlab/gen_mex.py` yet), Fortran, COBOL. There is no `excel-xll/` folder.

# PLAN: ricemath-spectral-est

Status: seeded. The seed holds the error type, `cosine_window`, `polar`, types `Complex`, `ComplexVariance`, `CosineWindow` and `Symmetry`, the fixtures of every planned function and
the gate. The other functions come row by row. Version 0.1.0 is the first release.

Spectrum estimation for f32 and f64 with stated statistics: windows, Welch, short-time Fourier transform, multitaper with F-test, Lomb-Scargle for uneven samples and precise frequency finding, each with uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `window`: CosineWindow, Symmetry, cosine_window(window, symmetry, out) (seed)
- `uncertainty`: ComplexVariance, Polar, polar(value, variance) (seed)
- `taper`: kaiser(beta, out), dpss(half_bandwidth, count, out, ratios, work) (tapers one after the other, sum of squares 1), noise_bandwidth(window) -> T, coherent_gain(window) -> T
- `welch`: Scaling { Density, Spectrum }, Detrend { None, Constant }, WelchOptions, welch(x, rate, window, options, power, scratch), welch_u, Welch (a state that takes blocks of a long series)
- `cross` (module `cross`, not re-exported at the crate root): periodogram(x, rate, window, scaling, detrend, power, scratch), cross_spectrum(x, y, rate, window, options, out, scratch) -> segments, coherence(..), transfer_h1(..), transfer_h2(..), cross_spectrum_scratch_len(n) (no `_u` yet: see docs/expansion/cross-spectrum-coherence-rs.md)
- `lightcurve` (module `lightcurve`, not re-exported at the crate root; the C, wasm, Go and Python packages bind it): structure_function(t, y, std_dev, lag_edges, estimator, squared, pairs, work), interpolated_cross_correlation(t_a, a, t_b, b, lags, mode, min_pairs, correlation, pairs), discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges, correlation, std_err, pairs, work); excess_variance and correlation_interval are done (see docs/expansion/light-curve-statistics-rs.md)
- `drw` (module `drw`, not re-exported at the crate root; the C, wasm, Go and Python packages bind it): DampedRandomWalk, drw_covariance, drw_structure_function, drw_power (each with a `_u` form), bending_power_law, broken_power_law, drw_log_likelihood, drw_fit_mean, drw_simulate.
- `frames`: stft(x, window, hop, out, scratch), istft(..), stft_u, analytic_signal(x, out, scratch), analytic_signal_u
- `multitaper`: multitaper(x, rate, tapers, power, scratch), multitaper_adaptive(..), multitaper_f_test(..), multitaper_u
- `uneven`: LombScargle { terms, fit_mean }, lomb_scargle(t, y, std_dev, frequencies, options, power), lomb_scargle_fast(.., scratch), lomb_scargle_u, false_alarm_probability(power, samples, options)
- `tone`: tone_frequency(x: &[Complex<T>], work) -> T, tone_frequency_u, naff(x, count, out, work) (count tones, strongest first)

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

No ARMA or other time-series models. The fast Lomb-Scargle method has its own private non-uniform transform, and does not use `ricemath-nufft`. Each library has its own private FFT: no library of this family depends on another.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Uncertainty

Uncertainty parameters (the same rule in every ricemath transform library):
- Each function `f` that takes measured samples gets a second function `f_u` in Rust, C, Go and other languages with no optional arguments. In Python, JavaScript, R, MATLAB and Perl the function `f` takes the optional argument `std_dev` (JavaScript `stdDev`) and then also returns the uncertainty of each output.
- `std_dev` holds one standard uncertainty for each sample, in the unit of the sample, or one value for all samples. Each value is finite and not negative; otherwise an input error names `std_dev`. For complex samples there is one value for the real part and one for the imaginary part. The errors of two samples are independent; the documents say so.
- For a complex output y the result is three numbers for each output: the variance of Re y, the variance of Im y, and their covariance. For a real output it is the standard uncertainty. A helper gives the standard uncertainty of the amplitude and the phase from the three numbers; at an output that is zero within its uncertainty it returns an error or a flag, not a number.
- For a linear transform y = A x these variances are exact, not an approximation: var(y_k) = sum over j of (A_kj std_dev_j)^2. Where a fast method exists (the squares of a Fourier kernel are a transform at twice the frequency), use it, and test it against the direct sum. For a function that is not linear use the first derivative, say so in the document, and test the result against a Monte Carlo run with a fixed seed.
- The value part of `f_u` has the same bits as `f`. A `std_dev` of zeros gives an uncertainty of zero.

## Conventions and measurements

Measure and report in docs/, not as a pass condition: the time of the fast Lomb-Scargle method against the direct one for 10^3 to 10^5 samples.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator calls scipy.signal for windows, Welch and the analytic signal, and uses numpy least squares for Lomb-Scargle. The multitaper rows follow the formulas of Thomson with the scipy tapers.

## Rows

1. `SPECTRALEST-TAPERS`: Kaiser and Slepian windows and the figures of a window
2. `SPECTRALEST-PERIODOGRAM-AND-WELCH`: the Welch spectrum with density and power scaling, and its uncertainty
3. `SPECTRALEST-SHORT-TIME-AND-ANALYTIC`: the short-time Fourier transform, its inverse and the analytic signal
4. `SPECTRALEST-MULTITAPER`: multitaper spectrum with adaptive weights and the F-test for lines
5. `SPECTRALEST-LOMB-SCARGLE`: Lomb-Scargle for uneven samples, with weights, a fitted mean and more terms
6. `SPECTRALEST-FREQUENCY-OF-TONES`: the frequency of tones, better than one spectrum bin
7. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
8. `SPECTRALEST-EXACT-NUMBERS-IN-THE-NEW-FUNCTIONS-RS`: done. The gate checks that exact numbers of the new functions stay exact (`tools/check_exact_numbers.py`).

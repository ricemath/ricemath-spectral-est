<!-- user-page -->
# rmathspectralest

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)

This library tells you which frequencies are in a signal, and how much power each one carries.
It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.
It has windows, Welch spectra, Fourier frames, multitaper spectra, Lomb-Scargle power, and tone frequencies.
The licence is MIT. The package calls the C library of ricemath-spectral-est.

## Install

You need R, a C compiler, and the built C library. For a source checkout, run these commands from its top folder:

```sh
cargo build --offline --locked --release -p ricemath-spectral-est-capi
R CMD INSTALL r
```

To install a source package from another folder, set `RICEMATH_SPECTRAL_EST_ROOT` to the absolute
path of a checkout with its C header and built static library. The installed R package includes
the C library. It does not need the checkout at run time.
The package is not published yet.

## Example

```r
library(rmathspectralest)
window <- cosine_window("hann", "periodic", 4)
print(window)
print(welch(rep(1, 4), 2, rep(1, 4), detrend = "none"))
```

Output:

```text
[1] 0.0 0.5 1.0 0.5
[1] 2 0 0
```

## Arrays, units, and uncertainty

Real inputs are numeric vectors. Complex inputs are R complex vectors.
Frames are matrices with one frame per row and one frequency bin per column.
Tapers are matrices with one taper per row. A variance matrix has columns `re`, `im`, and `covariance`.
Its rows follow the output values, frame by frame.

`rate` is in samples per unit of time. If time is in seconds, frequency is in hertz.
Samples can have any unit U. Welch density and multitaper power are in U squared per unit of frequency.
Welch spectrum scaling gives U squared. Fourier values and analytic signals are in U.
Lomb-Scargle power, F statistics, window weights, gain, and concentration ratios have no unit.
Noise bandwidth is in bins. Tone frequencies are in cycles per sample. Phase is in radians.
`half_bandwidth` is the time-half-bandwidth product, with no unit. Counts, lengths, overlap, and hop count samples.

Give `std_dev` to a measured-sample function to get uncertainty too.
It is one value for all samples, or one per sample, in U. Values must be finite and nonnegative.
Lomb-Scargle uses strictly positive standard uncertainties as weights.
The fast Lomb-Scargle function uses the weights but returns power alone.
For complex tone input, a complex `std_dev` gives the uncertainty of each real and imaginary part.
A real `std_dev` uses the same uncertainty for both parts.
Errors of different samples are independent.

With uncertainty, Welch and multitaper return a list with `power`, `std_dev`, `bias`, and `degrees_of_freedom`.
Lomb-Scargle returns `power`, `std_dev`, and `bias`.
Fourier frames and analytic signals return `values` and `variance`.
Tone frequency returns `frequency` and `std_dev`.
The value part has the same bits with and without uncertainty.
The C functions ending in `_u` use the plain R name with `std_dev`.

All functions take `precision = "double"` by default. Use `precision = "single"` to call the
C functions ending in `_f32`. R stores the returned numbers as doubles in both cases.

## Errors

An error is a catchable `spectralest_error`. Its `status` is the C status code.
Its `argument` names the input and its `reason` states the broken rule.
A failure does not stop the R process when you catch it.

```r
tryCatch(kaiser(NaN, 4), spectralest_error = function(e) {
  cat(e$argument, e$reason, "\n")
})
```

Status codes are 1 for invalid input, 2 for length, 3 for overflow, 4 for a null pointer,
and 5 for an internal error. R input checks also use status 1.

## Functions

Each signature below also takes `precision = "double"`.
See `help("spectralest")` for all defaults and runnable examples.

### cosine_window

`cosine_window(window, symmetry, length)`

Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for welch or stft.

The result is a numeric vector of window weights. Choose rectangular, hann, hamming, blackman, blackman_harris, or flat_top. Symmetry is symmetric or periodic.

### kaiser

`kaiser(beta, length)`

Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

Give the shape beta and the number of points length. The result is a numeric vector.

### dpss

`dpss(half_bandwidth, count, length)`

Makes the special windows (tapers) that the multitaper functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

Give half_bandwidth, taper count, and sample length. The result has tapers and ratios.

### coherent_gain

`coherent_gain(window)`

Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

Give a window vector. The result is its mean weight.

### noise_bandwidth

`noise_bandwidth(window)`

Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

Give a window vector. The result is its noise width in bins.

### polar

`polar(value, variance)`

Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

Give one complex value and variance = c(var_re, var_im, covariance), in U squared. The result has amplitude, amplitude_std_dev, phase, and phase_std_dev.

### welch

`welch(x, rate, window, overlap = 0, detrend = "constant", scaling = "density", std_dev = NULL)`

Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

Give real samples, rate, and window weights. Detrend is none or constant. Scaling is density or spectrum. The result has length floor(length(window)/2) + 1. With std_dev it is an uncertainty list.

### stft

`stft(x, window, hop, std_dev = NULL)`

Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

Give real samples, window weights, and hop. The result is a matrix of frames by bins. With std_dev it is a list of values and variance.

### istft

`istft(x, window, hop)`

Turns the frames of an stft back into a signal. Use it after you change the frames, for example to remove a band.

Give a complex frame matrix, the window weights, and hop. The result is a real vector of samples.

### analytic_signal

`analytic_signal(x, std_dev = NULL)`

Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

Give a real sample vector. The result is a complex vector. With std_dev it is a list of values and variance.

### multitaper

`multitaper(x, rate, half_bandwidth, taper_count, weighting = "equal", std_dev = NULL)`

Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

Give real samples, rate, half_bandwidth, and taper_count. Weighting is equal or adaptive. The result is a power vector of length floor(length(x)/2) + 1, or an uncertainty list.

### multitaper_adaptive

`multitaper_adaptive(x, rate, half_bandwidth, taper_count, std_dev = NULL)`

The same as multitaper, but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

Inputs and results have the same units as multitaper, with adaptive weights.

### multitaper_f_test

`multitaper_f_test(x, rate, half_bandwidth, taper_count)`

Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

Inputs have the same units as multitaper. Give at least two tapers. The result is a vector of F statistics.

### lomb_scargle

`lomb_scargle(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL)`

Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

Give times t, real samples y, and frequencies. Terms is the number of harmonics, from 1 to 4. Fit_mean selects a fitted mean. The result is a normalized power vector, or an uncertainty list.

### lomb_scargle_fast

`lomb_scargle_fast(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL)`

The same result as lomb_scargle, computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

Inputs have the same units as lomb_scargle. Frequencies must be evenly spaced. The result is a power vector, including when std_dev is given.

### fast_scratch_len

`fast_scratch_len(count, terms = 1, fit_mean = TRUE)`

Tells you how big the `scratch` buffer for lomb_scargle_fast must be.

Give the frequency count, terms, and fit_mean. The result is a work size for the C fast method, in double values, for either precision.

### false_alarm_probability

`false_alarm_probability(power, samples, terms = 1, fit_mean = TRUE)`

Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

Give normalized power, sample count, terms, and fit_mean. The result is a probability from zero to one.

### tone_frequency

`tone_frequency(x, std_dev = NULL)`

Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

Give complex samples. The result is a frequency from -0.5 to 0.5 cycles per sample, or a frequency and its standard uncertainty.

### naff

`naff(x, count)`

Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

Give complex samples and a tone count. The result is a frequency vector, strongest first.

### welch_stream

`welch_stream(rate, window, overlap = 0, detrend = "constant", scaling = "density")`

A state that adds up a Welch average from blocks of samples. Use it when the whole record does not fit in memory, or when data arrive over time.

Inputs and units are those of welch. The result has push(block) and finish() functions. Push adds a numeric sample block. Finish returns the power vector. The state retains samples, so its memory use grows with the record.

### periodogram

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** `periodogram(x, rate, window, detrend = "constant", scaling = "density", precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `detrend`: `none` or `constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared); `precision`: `"double"` (default) or `"single"`.

**Result:** The power values, `floor(length(window) / 2) + 1` of them, from 0 to the Nyquist frequency.

**It fails when:** the length of `x` differs from the window, `rate` is not above 0, a value is not finite, or an option is wrong. It raises `spectralest_error` (see Errors).

### cross_spectrum

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** `cross_spectrum(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density", precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `none` or `constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared); `precision`: `"double"` (default) or `"single"`.

**Result:** The complex cross power `mean(conj(X) * Y)`, `floor(length(window) / 2) + 1` bins. A `y` that lags `x` has a negative phase.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### coherence

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** `coherence(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density", precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `none` or `constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared); `precision`: `"double"` (default) or `"single"`.

**Result:** Real values from 0 to 1, with no unit, one for each bin. A bin with zero power gives 0.

**It fails when:** fewer than two segments fit (one segment always gives 1), or for a reason of `cross_spectrum`. It raises `spectralest_error` (see Errors).

### transfer_h1

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** `transfer_h1(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density", precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `none` or `constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared); `precision`: `"double"` (default) or `"single"`.

**Result:** The complex transfer function `Pxy / Pxx`, in unit of `y` per unit of `x`. A bin with `Pxx = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### transfer_h2

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** `transfer_h2(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density", precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `none` or `constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared); `precision`: `"double"` (default) or `"single"`.

**Result:** The complex transfer function `Pyy / Pyx`, in unit of `y` per unit of `x`. A bin with `Pxy = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### cross_spectrum_scratch_len

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** `cross_spectrum_scratch_len(n, precision = "double")`

**Inputs and units:** `n`: segment length, a whole number; `precision`: `"double"` (default) or `"single"`.

**Result:** The number of work values that the cross spectrum functions need for a segment of length `n`: `2 n` for double precision.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### structure_function

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Call:** `structure_function(t, y, std_dev, lag_edges, estimator = "root_mean_square", precision = "double")`

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `lag_edges`: lag bin edges in the time unit, finite, 0 or more, strictly increasing; m + 1 edges give m bins; `estimator`: `root_mean_square` or `mean_absolute`; `precision`: `"double"` (default) or `"single"`.

**Result:** The squared structure function of each lag bin, in the unit of `y` squared (noise taken out; it can be negative), and the number of pairs of each bin. A bin with no pair gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### interpolated_cross_correlation

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Call:** `interpolated_cross_correlation(t_a, a, t_b, b, lags, mode = "both", min_pairs = 3, precision = "double")`

**Inputs and units:** `t_a`: times of series a; `a`: samples of series a; `t_b`: times of series b; `b`: samples of series b; `lags`: lags in the time unit; `mode`: `first`, `second` or `both`; `min_pairs`: least number of pairs for a lag, 3 or more; `precision`: `"double"` (default) or `"single"`.

**Result:** The correlation at each lag (no unit, -1 to 1) and the number of pairs. A positive lag means that `b` follows `a`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### discrete_correlation

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Call:** `discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges, precision = "double")`

**Inputs and units:** `t_a`: times of series a; `a`: samples of series a; `std_dev_a`: errors of a; `t_b`: times of series b; `b`: samples of series b; `std_dev_b`: errors of b; `lag_edges`: lag bin edges in the time unit, finite, 0 or more, strictly increasing; m + 1 edges give m bins; `precision`: `"double"` (default) or `"single"`.

**Result:** The correlation of each lag bin (no unit), its standard error and the number of pairs.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### excess_variance

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).

**Call:** `excess_variance(y, std_dev, precision = "double")`

**Inputs and units:** `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `precision`: `"double"` (default) or `"single"`.

**Result:** The mean, the variance, the noise variance, the excess variance (unit of `y` squared), the normalized excess variance with its error, and the fractional variability with its error. The fractional variability is missing when the excess variance is not above 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### correlation_interval

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** `correlation_interval(r, pairs, precision = "double")`

**Inputs and units:** `r`: correlation coefficient, finite, with |r| below 1; `pairs`: number of pairs, 4 or more; `precision`: `"double"` (default) or `"single"`.

**Result:** The lower error and the upper error of `r`, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### drw_covariance

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** `drw_covariance(x, std_dev, tau, precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit; `precision`: `"double"` (default) or `"single"`.

**Result:** The covariance `std_dev^2 exp(-lag / tau)`, in the unit of `y` squared.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### drw_structure_function

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** `drw_structure_function(x, std_dev, tau, precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit; `precision`: `"double"` (default) or `"single"`.

**Result:** The structure function of the walk at `lag`, in the unit of `y`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### drw_power

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** `drw_power(x, std_dev, tau, precision = "double")`

**Inputs and units:** `x`: real samples, any unit U; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit; `precision`: `"double"` (default) or `"single"`.

**Result:** The power spectrum of the walk at `frequency`, in the unit of `y` squared times the time unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### bending_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `bending_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high, precision = "double")`

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law; `knee_frequency`: knee or break frequency, above 0; `slope_low`: slope below the knee; `slope_high`: slope above the knee; `precision`: `"double"` (default) or `"single"`.

**Result:** The bending power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### broken_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `broken_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high, precision = "double")`

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law; `knee_frequency`: knee or break frequency, above 0; `slope_low`: slope below the knee; `slope_high`: slope above the knee; `precision`: `"double"` (default) or `"single"`.

**Result:** The broken power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### drw_log_likelihood

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Call:** `drw_log_likelihood(t, y, std_dev, mean, walk_std_dev, tau, precision = "double")`

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `mean`: mean of the light curve, in the unit of `y`; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit; `precision`: `"double"` (default) or `"single"`.

**Result:** The log-likelihood of the light curve, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### drw_fit_mean

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Call:** `drw_fit_mean(t, y, std_dev, walk_std_dev, tau, precision = "double")`

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit; `precision`: `"double"` (default) or `"single"`.

**Result:** The best constant mean, its standard error and the log-likelihood.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### drw_simulate

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Call:** `drw_simulate(t, std_dev, mean, walk_std_dev, tau, seed, precision = "double")`

**Inputs and units:** `t`: times, finite, in one time unit; `std_dev`: standard deviation of each sample, 0 or more; `mean`: mean of the light curve, in the unit of `y`; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit; `seed`: whole number, 0 to 2^53; the same seed gives the same values; `precision`: `"double"` (default) or `"single"`.

**Result:** One simulated light curve at the times `t`; the same seed gives the same values.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It raises `spectralest_error` (see Errors).

### Example of the new functions

```r
library(rmathspectralest)
x <- c(1, 2, -1, 0.5, 0.25, -2, 1.5, 1)
print(periodogram(rep(1, 4), 2, rep(1, 4), detrend = "none"))
print(coherence(x, 2 * x, 1, rep(1, 4), overlap = 2))
print(cross_spectrum_scratch_len(8))
print(structure_function(0:3, 0:3, 0, c(0.5, 1.5))$pairs)
print(drw_covariance(0, 1, 4))
```

```text
[1] 2 0 0
[1] 0 1 1
[1] 16
[1] 3
[1] 1
```

## Release notes

Version 0.1.0 adds the R package. It supports both C precisions, sample uncertainty, and streaming Welch.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/r)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# SpectralEst for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)


The functions of SpectralEst for MATLAB and Octave call the C library through one MEX file.
Each function is in the package `ricemath.spectralest`.
The C library does all the numeric work. The MATLAB code does no math.
See [the plain-words guide](pages/functions.md) for the ideas behind each function.

## Install

Nothing is published: build from the source folder.

### Build with Octave

```sh
cargo build --release -p ricemath-spectral-est-capi
mkdir -p target/mexb
mkoctfile --mex -Icapi/include -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm \
  -o target/mexb/ricemath_spectralest_mex.mex
```

Then, in Octave, add the folders to the path:

```matlab
addpath('target/mexb'); addpath('matlab/src'); addpath('matlab/generated');
```

To make a package, call `build_pkg` and install the file:

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_spectralest_mex'));
pkg('install', '-local', archive);
pkg load ricemath-spectralest
```

`build_pkg` writes only in the folder you give it.

### Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_spectral_est_capi.a
```

The test gate does not run this step: it needs a MATLAB licence. Run `checkcode` yourself.

## Quick start

Use one output to get an exception. Use two outputs to get the error as data:

```matlab
r = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
[r, err] = ricemath.spectralest.polar(0, 0, 0, 0, 0);
```

See [Example](#example) for the printed output.

## Functions

| Function | C export | Arguments | Result |
| --- | --- | --- | --- |
| [`analytic_signal`](#analytic_signal) | `rm_spectralest_analytic_signal` | x | out |
| [`analytic_signal_u`](#analytic_signal_u) | `rm_spectralest_analytic_signal_u` | x, std_dev | out |
| [`coherent_gain`](#coherent_gain) | `rm_spectralest_coherent_gain` | window | result |
| [`cosine_window`](#cosine_window) | `rm_spectralest_cosine_window` | window, symmetry, n | out |
| [`dpss`](#dpss) | `rm_spectralest_dpss` | half_bandwidth, count, n | out |
| [`false_alarm_probability`](#false_alarm_probability) | `rm_spectralest_false_alarm_probability` | power, samples, terms, fit_mean | result |
| [`fast_scratch_len`](#fast_scratch_len) | `rm_spectralest_fast_scratch_len` | count, terms, fit_mean | result |
| [`istft`](#istft) | `rm_spectralest_istft` | x, window, hop | out |
| [`kaiser`](#kaiser) | `rm_spectralest_kaiser` | beta, n | out |
| [`lomb_scargle`](#lomb_scargle) | `rm_spectralest_lomb_scargle` | t, y, std_dev, frequencies, terms, fit_mean | power |
| [`lomb_scargle_fast`](#lomb_scargle_fast) | `rm_spectralest_lomb_scargle_fast` | t, y, std_dev, frequencies, terms, fit_mean | power |
| [`lomb_scargle_u`](#lomb_scargle_u) | `rm_spectralest_lomb_scargle_u` | t, y, std_dev, frequencies, terms, fit_mean | power |
| [`multitaper`](#multitaper) | `rm_spectralest_multitaper` | x, rate, half_bandwidth, taper_count | power |
| [`multitaper_adaptive`](#multitaper_adaptive) | `rm_spectralest_multitaper_adaptive` | x, rate, half_bandwidth, taper_count | power |
| [`multitaper_f_test`](#multitaper_f_test) | `rm_spectralest_multitaper_f_test` | x, rate, half_bandwidth, taper_count | f |
| [`multitaper_u`](#multitaper_u) | `rm_spectralest_multitaper_u` | x, std_dev, rate, half_bandwidth, taper_count, weighting | power |
| [`naff`](#naff) | `rm_spectralest_naff` | x, count | out |
| [`noise_bandwidth`](#noise_bandwidth) | `rm_spectralest_noise_bandwidth` | window | result |
| [`polar`](#polar) | `rm_spectralest_polar` | value_re, value_im, variance_re, variance_im, variance_covariance | result |
| [`stft`](#stft) | `rm_spectralest_stft` | x, window, hop | out |
| [`stft_u`](#stft_u) | `rm_spectralest_stft_u` | x, std_dev, window, hop | out |
| [`tone_frequency`](#tone_frequency) | `rm_spectralest_tone_frequency` | x | result |
| [`tone_frequency_u`](#tone_frequency_u) | `rm_spectralest_tone_frequency_u` | x, std_dev | result |
| [`version`](#version) | `rm_spectralest_version` | none | v |
| [`welch`](#welch) | `rm_spectralest_welch` | x, rate, window, overlap, detrend, scaling | power |
| [`welch_u`](#welch_u) | `rm_spectralest_welch_u` | x, std_dev, rate, window, overlap, detrend, scaling | power |
| [`cross_spectrum_scratch_len`](#cross_spectrum_scratch_len) | `rm_spectralest_cross_spectrum_scratch_len` | n | result |
| [`periodogram`](#periodogram) | `rm_spectralest_periodogram` | x, rate, window, detrend, scaling | out |
| [`cross_spectrum`](#cross_spectrum) | `rm_spectralest_cross_spectrum` | x, y, rate, window, overlap, detrend, scaling | out, result |
| [`transfer_h1`](#transfer_h1) | `rm_spectralest_transfer_h1` | x, y, rate, window, overlap, detrend, scaling | out, result |
| [`transfer_h2`](#transfer_h2) | `rm_spectralest_transfer_h2` | x, y, rate, window, overlap, detrend, scaling | out, result |
| [`coherence`](#coherence) | `rm_spectralest_coherence` | x, y, rate, window, overlap, detrend, scaling | out, result |
| [`excess_variance`](#excess_variance) | `rm_spectralest_excess_variance` | y, std_dev | out |
| [`structure_function`](#structure_function) | `rm_spectralest_structure_function` | t, y, std_dev, lag_edges, estimator | squared, pairs |
| [`interpolated_cross_correlation`](#interpolated_cross_correlation) | `rm_spectralest_interpolated_cross_correlation` | t_a, a, t_b, b, lags, mode, min_pairs | correlation, pairs |
| [`discrete_correlation`](#discrete_correlation) | `rm_spectralest_discrete_correlation` | t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges | correlation, std_err, pairs |
| [`correlation_interval`](#correlation_interval) | `rm_spectralest_correlation_interval` | r, pairs | out |
| [`drw_covariance`](#drw_covariance) | `rm_spectralest_drw_covariance` | x, std_dev, tau | out |
| [`drw_structure_function`](#drw_structure_function) | `rm_spectralest_drw_structure_function` | x, std_dev, tau | out |
| [`drw_power`](#drw_power) | `rm_spectralest_drw_power` | x, std_dev, tau | out |
| [`drw_covariance_u`](#drw_covariance_u) | `rm_spectralest_drw_covariance_u` | x, std_dev, tau, std_dev_u, tau_u | out |
| [`drw_structure_function_u`](#drw_structure_function_u) | `rm_spectralest_drw_structure_function_u` | x, std_dev, tau, std_dev_u, tau_u | out |
| [`drw_power_u`](#drw_power_u) | `rm_spectralest_drw_power_u` | x, std_dev, tau, std_dev_u, tau_u | out |
| [`bending_power_law`](#bending_power_law) | `rm_spectralest_bending_power_law` | frequency, amplitude, knee_frequency, slope_low, slope_high | out |
| [`broken_power_law`](#broken_power_law) | `rm_spectralest_broken_power_law` | frequency, amplitude, knee_frequency, slope_low, slope_high | out |
| [`drw_from_driving_amplitude`](#drw_from_driving_amplitude) | `rm_spectralest_drw_from_driving_amplitude` | amplitude, tau | out |
| [`drw_from_sf_infinity`](#drw_from_sf_infinity) | `rm_spectralest_drw_from_sf_infinity` | amplitude, tau | out |
| [`drw_log_likelihood`](#drw_log_likelihood) | `rm_spectralest_drw_log_likelihood` | t, y, std_dev, mean, walk_std_dev, tau | out |
| [`drw_fit_mean`](#drw_fit_mean) | `rm_spectralest_drw_fit_mean` | t, y, std_dev, walk_std_dev, tau | out |
| [`drw_simulate`](#drw_simulate) | `rm_spectralest_drw_simulate` | t, std_dev, mean, walk_std_dev, tau, seed | out |

The stream functions `welch_new`, `welch_push` and `welch_finish` are not in MATLAB. They need a state that lives between calls, and the gateway keeps no state. Call `welch` on the whole record instead.

A `single` input calls the f32 export and gives `single`. Other inputs use double.
Scalars broadcast. Other inputs have one size.

### `analytic_signal`

**In plain words:** Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

**Call:** `[out, err] = ricemath.spectralest.analytic_signal(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.analytic_signal
```

**Method:** The function calls the C export `rm_spectralest_analytic_signal` and returns its result unchanged.

### `analytic_signal_u`

**In plain words:** Does what [analytic_signal](#analytic_signal) does, and also gives the variance of each output when the samples have independent errors.

**Call:** `[out, err] = ricemath.spectralest.analytic_signal_u(x, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.analytic_signal_u
```

**Method:** The function calls the C export `rm_spectralest_analytic_signal_u` and returns its result unchanged.

### `coherent_gain`

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Call:** `[result, err] = ricemath.spectralest.coherent_gain(window)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | real vector | none | real vector | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.coherent_gain
```

**Method:** The function calls the C export `rm_spectralest_coherent_gain` and returns its result unchanged.

### `cosine_window`

**In plain words:** Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for [welch](#welch) or [stft](#stft).

**Call:** `[out, err] = ricemath.spectralest.cosine_window(window, symmetry, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | whole number | none | nonnegative integer | see Errors |
| `symmetry` | whole number | none | nonnegative integer | see Errors |
| `n` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.cosine_window
```

**Method:** The function calls the C export `rm_spectralest_cosine_window` and returns its result unchanged.

### `dpss`

**In plain words:** Makes the special windows (tapers) that the [multitaper](#multitaper) functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

**Call:** `[out, err] = ricemath.spectralest.dpss(half_bandwidth, count, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `half_bandwidth` | real number | none | real number | see Errors |
| `count` | whole number | none | nonnegative integer | see Errors |
| `n` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.dpss
```

**Method:** The function calls the C export `rm_spectralest_dpss` and returns its result unchanged.

### `false_alarm_probability`

**In plain words:** Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

**Call:** `[result, err] = ricemath.spectralest.false_alarm_probability(power, samples, terms, fit_mean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | real number | dimensionless | normalized power | see Errors |
| `samples` | whole number | a nonnegative integer | number of samples | see Errors |
| `terms` | whole number | a nonnegative integer | number of harmonic terms | see Errors |
| `fit_mean` | real number | none | 0 or 1: fit a mean term | see Errors |

**Result:**  Output: probability, dimensionless.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.false_alarm_probability
```

**Method:** The function calls the C export `rm_spectralest_false_alarm_probability` and returns its result unchanged.

### `fast_scratch_len`

**In plain words:** Tells you how big the `scratch` buffer for [lomb_scargle_fast](#lomb_scargle_fast) must be.

**Call:** `[result, err] = ricemath.spectralest.fast_scratch_len(count, terms, fit_mean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | whole number | a nonnegative integer | number of frequencies | see Errors |
| `terms` | whole number | a nonnegative integer | number of harmonic terms | see Errors |
| `fit_mean` | real number | none | 0 or 1: fit a mean term | see Errors |

**Result:**  Output: number of doubles (a count).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.fast_scratch_len
```

**Method:** The function calls the C export `rm_spectralest_fast_scratch_len` and returns its result unchanged.

### `istft`

**In plain words:** Turns the frames of an [stft](#stft) back into a signal. Use it after you change the frames, for example to remove a band.

**Call:** `[out, err] = ricemath.spectralest.istft(x, window, hop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | complex vector | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `hop` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.istft
```

**Method:** The function calls the C export `rm_spectralest_istft` and returns its result unchanged.

### `kaiser`

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Call:** `[out, err] = ricemath.spectralest.kaiser(beta, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | real number | none | real number | see Errors |
| `n` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.kaiser
```

**Method:** The function calls the C export `rm_spectralest_kaiser` and returns its result unchanged.

### `lomb_scargle`

**In plain words:** Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

**Call:** `[power, err] = ricemath.spectralest.lomb_scargle(t, y, std_dev, frequencies, terms, fit_mean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `frequencies` | real vector | none | real vector | see Errors |
| `terms` | whole number | none | nonnegative integer | see Errors |
| `fit_mean` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.lomb_scargle
```

**Method:** The function calls the C export `rm_spectralest_lomb_scargle` and returns its result unchanged.

### `lomb_scargle_fast`

**In plain words:** The same result as [lomb_scargle](#lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

**Call:** `[power, err] = ricemath.spectralest.lomb_scargle_fast(t, y, std_dev, frequencies, terms, fit_mean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `frequencies` | real vector | none | real vector | see Errors |
| `terms` | whole number | none | nonnegative integer | see Errors |
| `fit_mean` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.lomb_scargle_fast
```

**Method:** The function calls the C export `rm_spectralest_lomb_scargle_fast` and returns its result unchanged.

### `lomb_scargle_u`

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Call:** `[power, err] = ricemath.spectralest.lomb_scargle_u(t, y, std_dev, frequencies, terms, fit_mean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `frequencies` | real vector | none | real vector | see Errors |
| `terms` | whole number | none | nonnegative integer | see Errors |
| `fit_mean` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.lomb_scargle_u
```

**Method:** The function calls the C export `rm_spectralest_lomb_scargle_u` and returns its result unchanged.

### `multitaper`

**In plain words:** Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

**Call:** `[power, err] = ricemath.spectralest.multitaper(x, rate, half_bandwidth, taper_count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `half_bandwidth` | real number | none | real number | see Errors |
| `taper_count` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.multitaper
```

**Method:** The function calls the C export `rm_spectralest_multitaper` and returns its result unchanged.

### `multitaper_adaptive`

**In plain words:** The same as [multitaper](#multitaper), but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Call:** `[power, err] = ricemath.spectralest.multitaper_adaptive(x, rate, half_bandwidth, taper_count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `half_bandwidth` | real number | none | real number | see Errors |
| `taper_count` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.multitaper_adaptive
```

**Method:** The function calls the C export `rm_spectralest_multitaper_adaptive` and returns its result unchanged.

### `multitaper_f_test`

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Call:** `[f, err] = ricemath.spectralest.multitaper_f_test(x, rate, half_bandwidth, taper_count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `half_bandwidth` | real number | none | real number | see Errors |
| `taper_count` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.multitaper_f_test
```

**Method:** The function calls the C export `rm_spectralest_multitaper_f_test` and returns its result unchanged.

### `multitaper_u`

**In plain words:** Gives the multitaper power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

**Call:** `[power, err] = ricemath.spectralest.multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, weighting)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `half_bandwidth` | real number | none | real number | see Errors |
| `taper_count` | whole number | none | nonnegative integer | see Errors |
| `weighting` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.multitaper_u
```

**Method:** The function calls the C export `rm_spectralest_multitaper_u` and returns its result unchanged.

### `naff`

**In plain words:** Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

**Call:** `[out, err] = ricemath.spectralest.naff(x, count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | complex vector | see Errors |
| `count` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.naff
```

**Method:** The function calls the C export `rm_spectralest_naff` and returns its result unchanged.

### `noise_bandwidth`

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Call:** `[result, err] = ricemath.spectralest.noise_bandwidth(window)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | real vector | none | real vector | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.noise_bandwidth
```

**Method:** The function calls the C export `rm_spectralest_noise_bandwidth` and returns its result unchanged.

### `polar`

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Call:** `[result, err] = ricemath.spectralest.polar(value_re, value_im, variance_re, variance_im, variance_covariance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value_re` | real number | sample units | real part of the value | see Errors |
| `value_im` | real number | sample units | imaginary part of the value | see Errors |
| `variance_re` | real number | sample units squared | variance of the real part | see Errors |
| `variance_im` | real number | sample units squared | variance of the imaginary part | see Errors |
| `variance_covariance` | real number | sample units squared | covariance of real and imaginary part | see Errors |

**Result:**  Output: struct with amplitude (sample units), amplitude_std_dev, phase (radians), phase_std_dev.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.polar
```

**Method:** The function calls the C export `rm_spectralest_polar` and returns its result unchanged.

### `stft`

**In plain words:** Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

**Call:** `[out, err] = ricemath.spectralest.stft(x, window, hop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `hop` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.stft
```

**Method:** The function calls the C export `rm_spectralest_stft` and returns its result unchanged.

### `stft_u`

**In plain words:** Does what [stft](#stft) does, and also gives the variance of each bin when the samples have independent errors.

**Call:** `[out, err] = ricemath.spectralest.stft_u(x, std_dev, window, hop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `hop` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.stft_u
```

**Method:** The function calls the C export `rm_spectralest_stft_u` and returns its result unchanged.

### `tone_frequency`

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Call:** `[result, err] = ricemath.spectralest.tone_frequency(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | complex vector | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.tone_frequency
```

**Method:** The function calls the C export `rm_spectralest_tone_frequency` and returns its result unchanged.

### `tone_frequency_u`

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Call:** `[result, err] = ricemath.spectralest.tone_frequency_u(x, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | complex vector | see Errors |
| `std_dev` | real vector | none | complex vector | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.tone_frequency_u
```

**Method:** The function calls the C export `rm_spectralest_tone_frequency_u` and returns its result unchanged.

### `version`

**In plain words:** Version text of the C library that the MEX gateway binds.

**Call:** `[v, err] = ricemath.spectralest.version()`

**Inputs:** none.

**Result:** `v`, in the shape of the inputs, or a column for a vector function.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.version
```

**Method:** The function calls the C export `rm_spectralest_version` and returns its result unchanged.

### `welch`

**In plain words:** Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

**Call:** `[power, err] = ricemath.spectralest.welch(x, rate, window, overlap, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `overlap` | whole number | none | nonnegative integer | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.welch
```

**Method:** The function calls the C export `rm_spectralest_welch` and returns its result unchanged.

### `welch_u`

**In plain words:** Does what [welch](#welch) does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Call:** `[power, err] = ricemath.spectralest.welch_u(x, std_dev, rate, window, overlap, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `overlap` | whole number | none | nonnegative integer | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:**  Outputs are column vectors; a matrix has one column for each taper or frame;

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.welch_u
```

**Method:** The function calls the C export `rm_spectralest_welch_u` and returns its result unchanged.

### `cross_spectrum_scratch_len`

**In plain words:** Calls the C function `rm_spectralest_cross_spectrum_scratch_len` and gives its result: result.

**Call:** `[result, err] = ricemath.spectralest.cross_spectrum_scratch_len(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are result. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.cross_spectrum_scratch_len
```

**Method:** The function calls the C export `rm_spectralest_cross_spectrum_scratch_len` and returns its result unchanged.

### `periodogram`

**In plain words:** Calls the C function `rm_spectralest_periodogram` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.periodogram(x, rate, window, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.periodogram
```

**Method:** The function calls the C export `rm_spectralest_periodogram` and returns its result unchanged.

### `cross_spectrum`

**In plain words:** Calls the C function `rm_spectralest_cross_spectrum` and gives its result: out, result.

**Call:** `[out, result, err] = ricemath.spectralest.cross_spectrum(x, y, rate, window, overlap, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `overlap` | whole number | none | nonnegative integer | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out, result. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.cross_spectrum
```

**Method:** The function calls the C export `rm_spectralest_cross_spectrum` and returns its result unchanged.

### `transfer_h1`

**In plain words:** Calls the C function `rm_spectralest_transfer_h1` and gives its result: out, result.

**Call:** `[out, result, err] = ricemath.spectralest.transfer_h1(x, y, rate, window, overlap, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `overlap` | whole number | none | nonnegative integer | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out, result. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.transfer_h1
```

**Method:** The function calls the C export `rm_spectralest_transfer_h1` and returns its result unchanged.

### `transfer_h2`

**In plain words:** Calls the C function `rm_spectralest_transfer_h2` and gives its result: out, result.

**Call:** `[out, result, err] = ricemath.spectralest.transfer_h2(x, y, rate, window, overlap, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `overlap` | whole number | none | nonnegative integer | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out, result. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.transfer_h2
```

**Method:** The function calls the C export `rm_spectralest_transfer_h2` and returns its result unchanged.

### `coherence`

**In plain words:** Calls the C function `rm_spectralest_coherence` and gives its result: out, result.

**Call:** `[out, result, err] = ricemath.spectralest.coherence(x, y, rate, window, overlap, detrend, scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `rate` | real number | none | real number | see Errors |
| `window` | real vector | none | real vector | see Errors |
| `overlap` | whole number | none | nonnegative integer | see Errors |
| `detrend` | whole number | none | nonnegative integer | see Errors |
| `scaling` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out, result. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.coherence
```

**Method:** The function calls the C export `rm_spectralest_coherence` and returns its result unchanged.

### `excess_variance`

**In plain words:** Calls the C function `rm_spectralest_excess_variance` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.excess_variance(y, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.excess_variance
```

**Method:** The function calls the C export `rm_spectralest_excess_variance` and returns its result unchanged.

### `structure_function`

**In plain words:** Calls the C function `rm_spectralest_structure_function` and gives its result: squared, pairs.

**Call:** `[squared, pairs, err] = ricemath.spectralest.structure_function(t, y, std_dev, lag_edges, estimator)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `lag_edges` | real vector | none | real vector | see Errors |
| `estimator` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are squared, pairs. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.structure_function
```

**Method:** The function calls the C export `rm_spectralest_structure_function` and returns its result unchanged.

### `interpolated_cross_correlation`

**In plain words:** Calls the C function `rm_spectralest_interpolated_cross_correlation` and gives its result: correlation, pairs.

**Call:** `[correlation, pairs, err] = ricemath.spectralest.interpolated_cross_correlation(t_a, a, t_b, b, lags, mode, min_pairs)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_a` | real vector | none | real vector | see Errors |
| `a` | real vector | none | real vector | see Errors |
| `t_b` | real vector | none | real vector | see Errors |
| `b` | real vector | none | real vector | see Errors |
| `lags` | real vector | none | real vector | see Errors |
| `mode` | whole number | none | nonnegative integer | see Errors |
| `min_pairs` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are correlation, pairs. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.interpolated_cross_correlation
```

**Method:** The function calls the C export `rm_spectralest_interpolated_cross_correlation` and returns its result unchanged.

### `discrete_correlation`

**In plain words:** Calls the C function `rm_spectralest_discrete_correlation` and gives its result: correlation, std_err, pairs.

**Call:** `[correlation, std_err, pairs, err] = ricemath.spectralest.discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_a` | real vector | none | real vector | see Errors |
| `a` | real vector | none | real vector | see Errors |
| `std_dev_a` | real vector | none | real vector | see Errors |
| `t_b` | real vector | none | real vector | see Errors |
| `b` | real vector | none | real vector | see Errors |
| `std_dev_b` | real vector | none | real vector | see Errors |
| `lag_edges` | real vector | none | real vector | see Errors |

**Result:** Outputs are column vectors. The names are correlation, std_err, pairs. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.discrete_correlation
```

**Method:** The function calls the C export `rm_spectralest_discrete_correlation` and returns its result unchanged.

### `correlation_interval`

**In plain words:** Calls the C function `rm_spectralest_correlation_interval` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.correlation_interval(r, pairs)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | real number | none | real number | see Errors |
| `pairs` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.correlation_interval
```

**Method:** The function calls the C export `rm_spectralest_correlation_interval` and returns its result unchanged.

### `drw_covariance`

**In plain words:** Calls the C function `rm_spectralest_drw_covariance` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_covariance(x, std_dev, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real number | none | real number | see Errors |
| `std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_covariance
```

**Method:** The function calls the C export `rm_spectralest_drw_covariance` and returns its result unchanged.

### `drw_structure_function`

**In plain words:** Calls the C function `rm_spectralest_drw_structure_function` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_structure_function(x, std_dev, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real number | none | real number | see Errors |
| `std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_structure_function
```

**Method:** The function calls the C export `rm_spectralest_drw_structure_function` and returns its result unchanged.

### `drw_power`

**In plain words:** Calls the C function `rm_spectralest_drw_power` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_power(x, std_dev, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real number | none | real number | see Errors |
| `std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_power
```

**Method:** The function calls the C export `rm_spectralest_drw_power` and returns its result unchanged.

### `drw_covariance_u`

**In plain words:** Calls the C function `rm_spectralest_drw_covariance_u` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_covariance_u(x, std_dev, tau, std_dev_u, tau_u)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real number | none | real number | see Errors |
| `std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |
| `std_dev_u` | real number | none | real number | see Errors |
| `tau_u` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_covariance_u
```

**Method:** The function calls the C export `rm_spectralest_drw_covariance_u` and returns its result unchanged.

### `drw_structure_function_u`

**In plain words:** Calls the C function `rm_spectralest_drw_structure_function_u` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_structure_function_u(x, std_dev, tau, std_dev_u, tau_u)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real number | none | real number | see Errors |
| `std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |
| `std_dev_u` | real number | none | real number | see Errors |
| `tau_u` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_structure_function_u
```

**Method:** The function calls the C export `rm_spectralest_drw_structure_function_u` and returns its result unchanged.

### `drw_power_u`

**In plain words:** Calls the C function `rm_spectralest_drw_power_u` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_power_u(x, std_dev, tau, std_dev_u, tau_u)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real number | none | real number | see Errors |
| `std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |
| `std_dev_u` | real number | none | real number | see Errors |
| `tau_u` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_power_u
```

**Method:** The function calls the C export `rm_spectralest_drw_power_u` and returns its result unchanged.

### `bending_power_law`

**In plain words:** Calls the C function `rm_spectralest_bending_power_law` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.bending_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | real number | none | real number | see Errors |
| `amplitude` | real number | none | real number | see Errors |
| `knee_frequency` | real number | none | real number | see Errors |
| `slope_low` | real number | none | real number | see Errors |
| `slope_high` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.bending_power_law
```

**Method:** The function calls the C export `rm_spectralest_bending_power_law` and returns its result unchanged.

### `broken_power_law`

**In plain words:** Calls the C function `rm_spectralest_broken_power_law` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.broken_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | real number | none | real number | see Errors |
| `amplitude` | real number | none | real number | see Errors |
| `knee_frequency` | real number | none | real number | see Errors |
| `slope_low` | real number | none | real number | see Errors |
| `slope_high` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.broken_power_law
```

**Method:** The function calls the C export `rm_spectralest_broken_power_law` and returns its result unchanged.

### `drw_from_driving_amplitude`

**In plain words:** Calls the C function `rm_spectralest_drw_from_driving_amplitude` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_from_driving_amplitude(amplitude, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `amplitude` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_from_driving_amplitude
```

**Method:** The function calls the C export `rm_spectralest_drw_from_driving_amplitude` and returns its result unchanged.

### `drw_from_sf_infinity`

**In plain words:** Calls the C function `rm_spectralest_drw_from_sf_infinity` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_from_sf_infinity(amplitude, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `amplitude` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_from_sf_infinity
```

**Method:** The function calls the C export `rm_spectralest_drw_from_sf_infinity` and returns its result unchanged.

### `drw_log_likelihood`

**In plain words:** Calls the C function `rm_spectralest_drw_log_likelihood` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_log_likelihood(t, y, std_dev, mean, walk_std_dev, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `mean` | real number | none | real number | see Errors |
| `walk_std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_log_likelihood
```

**Method:** The function calls the C export `rm_spectralest_drw_log_likelihood` and returns its result unchanged.

### `drw_fit_mean`

**In plain words:** Calls the C function `rm_spectralest_drw_fit_mean` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_fit_mean(t, y, std_dev, walk_std_dev, tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `y` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `walk_std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_fit_mean
```

**Method:** The function calls the C export `rm_spectralest_drw_fit_mean` and returns its result unchanged.

### `drw_simulate`

**In plain words:** Calls the C function `rm_spectralest_drw_simulate` and gives its result: out.

**Call:** `[out, err] = ricemath.spectralest.drw_simulate(t, std_dev, mean, walk_std_dev, tau, seed)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real vector | none | real vector | see Errors |
| `std_dev` | real vector | none | real vector | see Errors |
| `mean` | real number | none | real number | see Errors |
| `walk_std_dev` | real number | none | real number | see Errors |
| `tau` | real number | none | real number | see Errors |
| `seed` | whole number | none | nonnegative integer | see Errors |

**Result:** Outputs are column vectors. The names are out. The buffer sizes follow `docs/c-api.md`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralest:invalid_input` | An input is outside its limits. | Read `err.reason` and change the input. |
| `ricemath:spectralest:length` | Two inputs have sizes that do not fit. | Give inputs of one size. |

**Example:**

```matlab
help ricemath.spectralest.drw_simulate
```

**Method:** The function calls the C export `rm_spectralest_drw_simulate` and returns its result unchanged.

## Errors

With one output a C status throws an exception. With the extra last output no exception is thrown:
the result is `[]` and `err` holds `status`, `kind_name`, `message`, `argument` and `reason`.

| Status | Identifier |
| --- | --- |
| 0 | `ricemath:spectralest:ok` |
| 1 | `ricemath:spectralest:invalid_input` |
| 2 | `ricemath:spectralest:length` |
| 3 | `ricemath:spectralest:overflow` |
| 4 | `ricemath:spectralest:null_pointer` |
| 5 | `ricemath:spectralest:internal` |

## Number types

Inputs are real `double` or `single` arrays. A `single` input gives `single` output through the f32 export.

## Accuracy

The result has the same bits as the Rust core. The tests replay every fixture row and compare the bits.
To see the bits of a result, use `lower(dec2hex(typecast(x, 'uint64'), 16))`.

## Release notes

Nothing is published. The version is the version of `Cargo.toml`.

## Help

Type `help ricemath.spectralest.<name>` for the text of one function.

## Technical notes

- `miss_hit` checks the MATLAB code with `matlab/miss_hit.cfg`.
- The C lint of the gate checks the gateway `matlab/src/mex_core.c`.
- `tools/matlab/gen_mex.py` makes `matlab/generated/`. Run it again and check that nothing changes.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m`, with the fixture replay.
- A test block has the Octave form `%!test`.
- `tools/gate.sh` builds the gateway with `mkoctfile --mex` and runs these tests in Octave. A missing `octave-cli` or `mkoctfile` fails the gate.

## Example

```matlab
% Example of ricemath.spectralest: four calls and one error.
%
% Copyright (c) 2026 Kevin J. Rice
r = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
fprintf('amplitude %.12g, phase %.12g\n', r.amplitude, r.phase);
s = ricemath.spectralest.polar(single(3), single(4), 0.25, 0.25, 0);
fprintf('single amplitude %.12g, class %s\n', s.amplitude, class(s.amplitude));
n = ricemath.spectralest.fast_scratch_len(64, 1, 1);
fprintf('scratch length is a positive whole number: %d\n', n > 0 && n == floor(n));
p = ricemath.spectralest.false_alarm_probability(0.5, 100, 1, 1);
fprintf('false alarm probability is in 0 to 1: %d\n', p >= 0 && p <= 1);
[~, err] = ricemath.spectralest.polar(0, 0, 0, 0, 0);
fprintf('error status %d, kind %s\n', err.status, err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->

```text
amplitude 5, phase 0.927295218002
single amplitude 5, class single
scratch length is a positive whole number: 1
false alarm probability is in 0 to 1: 1
error status 1, kind invalid_input
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

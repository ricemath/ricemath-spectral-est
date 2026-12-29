# SpectralEst XLL for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

This library tells you which frequencies are in a signal, and how much power each one carries. It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.

The XLL uses the native C library. It supports **64-bit Excel for Windows only**.
It is not signed and is not published.
The Office.js [Excel add-in](excel.md) supports web, Mac and Windows where Office.js is available.
The XLL runs in Windows desktop Excel without a web server. It can be faster on large sheets.
Both routes use the names `SPECTRALEST.<ID>`. Load only one route at a time.

## Install

These are **owner steps**. Do them on your own computer.
Build the file as described in Technical notes, or obtain it from your owner.

1. Copy `ricemath_spectral_est.xll` to a trusted folder.
2. Right-click the downloaded file. Select **Properties**. Tick **Unblock**, then select **Apply**.
3. In Excel, select **File > Options > Add-ins**.
4. Select **Excel Add-ins**, then **Go > Browse**. Select the XLL file.
5. Select its check box and select **OK**.

The XLL is **never signed** (owner decision D55).
Windows SmartScreen or Excel may warn about an unsigned add-in.
Use your organisation's policy to decide whether to load the file.
There is no signing step or certificate placeholder in the build.

## Quick start

Use English Excel formula syntax below. Use your local list separator if Excel requires it.
An array constant uses commas between columns and semicolons between rows.
Results below use 12 significant digits. A semicolon separates output rows.
Enter each formula in a cell. The next line shows its result.
Leave cells next to an array result empty so that the result can spill.

```text
=SPECTRALEST.COHERENT_GAIN({0.5,1,1,0.5})
0.75
=SPECTRALEST.FALSE_ALARM_PROBABILITY(0.4,20,1,1)
0.013010249592
=SPECTRALEST.DRW_COVARIANCE(1,1,3)
0.716531310574
=SPECTRALEST.FALSE_ALARM_PROBABILITY(-1,20,1,1)
#NUM!
```

The harness prints these four result lines:

<!-- expected output of the XLL harness example -->
```text
0.75
0.013010249592
0.716531310574
#NUM!
```

## Functions

All functions below are registered by the XLL. The last column names the C function.
Supply numeric cells only. A range is read row by row.
For complex inputs, use two columns: real part, then imaginary part.
The `_U` forms return values and their uncertainties together.

| Excel name | Arguments with units and limits | C function |
| --- | --- | --- |
| `SPECTRALEST.ANALYTIC_SIGNAL` | `x`: Real samples as a range (signal unit). | `rm_spectralest_analytic_signal` |
| `SPECTRALEST.ANALYTIC_SIGNAL_U` | `x`: Real samples as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit). | `rm_spectralest_analytic_signal_u` |
| `SPECTRALEST.BENDING_POWER_LAW` | `frequency`: Frequency, more than 0 (cycles per day).; `amplitude`: Amplitude, more than 0 (power unit).; `bendFrequency`: Bend frequency, more than 0 (cycles per day).; `slopeLow`: Slope below the bend (no unit).; `slopeHigh`: Slope above the bend, more than the slope below (no unit). | `rm_spectralest_bending_power_law` |
| `SPECTRALEST.BROKEN_POWER_LAW` | `frequency`: Frequency, more than 0 (cycles per day).; `amplitude`: Amplitude, more than 0 (power unit).; `breakFrequency`: Break frequency, more than 0 (cycles per day).; `slopeLow`: Slope up to the break (no unit).; `slopeHigh`: Slope above the break (no unit). | `rm_spectralest_broken_power_law` |
| `SPECTRALEST.COHERENCE` | `x`: Real samples of the first signal as a range (signal unit).; `y`: Real samples of the second signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_coherence` |
| `SPECTRALEST.COHERENT_GAIN` | `window`: The window samples as a range (no unit). | `rm_spectralest_coherent_gain` |
| `SPECTRALEST.CORRELATION_INTERVAL` | `coefficient`: Correlation coefficient, between -1 and 1, not equal to either (no unit).; `pairs`: Number of pairs, a whole number of 4 or more. | `rm_spectralest_correlation_interval` |
| `SPECTRALEST.COSINE_WINDOW` | `window`: Window number: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop.; `symmetry`: 0 symmetric, 1 periodic.; `length`: Number of samples, a whole number of 1 or more. | `rm_spectralest_cosine_window` |
| `SPECTRALEST.CROSS_SPECTRUM` | `x`: Real samples of the first signal as a range (signal unit).; `y`: Real samples of the second signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_cross_spectrum` |
| `SPECTRALEST.CROSS_SPECTRUM_SCRATCH_LEN` | `n`: Segment length in samples, a whole number. | `rm_spectralest_cross_spectrum_scratch_len` |
| `SPECTRALEST.DISCRETE_CORRELATION` | `tA`: Times of the first series as a range (days).; `a`: Values of the first series (signal unit).; `stdDevA`: Standard uncertainty of the first series, one cell or one for each sample (signal unit).; `tB`: Times of the second series as a range (days).; `b`: Values of the second series (signal unit).; `stdDevB`: Standard uncertainty of the second series, one cell or one for each sample (signal unit).; `lagEdges`: Lag bin edges as a range (days), strictly increasing; a lag is time B minus time A. | `rm_spectralest_discrete_correlation` |
| `SPECTRALEST.DPSS` | `halfBandwidth`: Half bandwidth in bins, more than 0.; `count`: Number of tapers, a whole number of 1 or more.; `length`: Number of samples of each taper, a whole number of 1 or more. | `rm_spectralest_dpss` |
| `SPECTRALEST.DRW_COVARIANCE` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_covariance` |
| `SPECTRALEST.DRW_COVARIANCE_U` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `stdDevU`: Standard uncertainty of the walk standard deviation, 0 or more (signal unit).; `tauU`: Standard uncertainty of the damping time, 0 or more (days). | `rm_spectralest_drw_covariance_u` |
| `SPECTRALEST.DRW_FIT_MEAN` | `t`: Sample times as a range (days).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_fit_mean` |
| `SPECTRALEST.DRW_FROM_DRIVING_AMPLITUDE` | `sigmaHat`: Driving amplitude, more than 0 (signal unit per square root of day).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_from_driving_amplitude` |
| `SPECTRALEST.DRW_FROM_SF_INFINITY` | `sfInfinity`: Structure function at infinite lag, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_from_sf_infinity` |
| `SPECTRALEST.DRW_LOG_LIKELIHOOD` | `t`: Sample times as a range (days).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `mean`: Mean of the walk (signal unit).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_log_likelihood` |
| `SPECTRALEST.DRW_POWER` | `frequency`: Frequency, 0 or more (cycles per day).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_power` |
| `SPECTRALEST.DRW_POWER_U` | `frequency`: Frequency, 0 or more (cycles per day).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `stdDevU`: Standard uncertainty of the walk standard deviation, 0 or more (signal unit).; `tauU`: Standard uncertainty of the damping time, 0 or more (days). | `rm_spectralest_drw_power_u` |
| `SPECTRALEST.DRW_SIMULATE` | `t`: Sample times as a range (days).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `mean`: Mean of the walk (signal unit).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `seed`: Seed, a whole number of 0 or more up to 2^53. | `rm_spectralest_drw_simulate` |
| `SPECTRALEST.DRW_STRUCTURE_FUNCTION` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `rm_spectralest_drw_structure_function` |
| `SPECTRALEST.DRW_STRUCTURE_FUNCTION_U` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `stdDevU`: Standard uncertainty of the walk standard deviation, 0 or more (signal unit).; `tauU`: Standard uncertainty of the damping time, 0 or more (days). | `rm_spectralest_drw_structure_function_u` |
| `SPECTRALEST.EXCESS_VARIANCE` | `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit). | `rm_spectralest_excess_variance` |
| `SPECTRALEST.FALSE_ALARM_PROBABILITY` | `power`: Normalized power, 0 or more (no unit).; `samples`: Number of samples, a whole number of 3 or more.; `terms`: Number of harmonic terms, a whole number of 1 or more.; `fitMean`: TRUE if the mean was fitted. | `rm_spectralest_false_alarm_probability` |
| `SPECTRALEST.FAST_SCRATCH_LEN` | `count`: Number of frequencies, a whole number of 1 or more.; `terms`: Number of harmonic terms, a whole number of 1 or more.; `fitMean`: TRUE to fit the mean. | `rm_spectralest_fast_scratch_len` |
| `SPECTRALEST.INTERPOLATED_CROSS_CORRELATION` | `tA`: Times of the first series as a range (days), strictly increasing.; `a`: Values of the first series (signal unit).; `tB`: Times of the second series as a range (days), strictly increasing.; `b`: Values of the second series (signal unit).; `lags`: Lags as a range (days).; `mode`: 0 interpolate the first series, 1 the second, 2 both.; `minPairs`: Fewest pairs for a lag, a whole number of 3 or more. | `rm_spectralest_interpolated_cross_correlation` |
| `SPECTRALEST.ISTFT` | `values`: Frames as a range with two columns: real and imaginary part.; `window`: The window samples as a range (no unit).; `hop`: Step between frames in samples, a whole number of 1 or more. | `rm_spectralest_istft` |
| `SPECTRALEST.KAISER` | `beta`: Shape parameter, at least 0 (no unit).; `length`: Number of samples, a whole number of 1 or more. | `rm_spectralest_kaiser` |
| `SPECTRALEST.LOMB_SCARGLE` | `t`: Sample times as a range (s).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `frequencies`: Frequencies as a range (Hz), more than 0.; `terms`: Number of harmonic terms, a whole number of 1 or more.; `fitMean`: TRUE to fit the mean. | `rm_spectralest_lomb_scargle` |
| `SPECTRALEST.LOMB_SCARGLE_FAST` | `t`: Sample times as a range (s).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `frequencies`: Evenly spaced frequencies as a range (Hz).; `terms`: Number of harmonic terms, a whole number of 1 or more.; `fitMean`: TRUE to fit the mean. | `rm_spectralest_lomb_scargle_fast` |
| `SPECTRALEST.LOMB_SCARGLE_U` | `t`: Sample times as a range (s).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `frequencies`: Frequencies as a range (Hz), more than 0.; `terms`: Number of harmonic terms, a whole number of 1 or more.; `fitMean`: TRUE to fit the mean. | `rm_spectralest_lomb_scargle_u` |
| `SPECTRALEST.MULTITAPER` | `x`: Real samples as a range (signal unit).; `rate`: Sample rate in Hz, more than 0.; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0.; `tapers`: Number of tapers, a whole number of 1 or more. | `rm_spectralest_multitaper` |
| `SPECTRALEST.MULTITAPER_ADAPTIVE` | `x`: Real samples as a range (signal unit).; `rate`: Sample rate in Hz, more than 0.; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0.; `tapers`: Number of tapers, a whole number of 1 or more. | `rm_spectralest_multitaper_adaptive` |
| `SPECTRALEST.MULTITAPER_F_TEST` | `x`: Real samples as a range (signal unit).; `rate`: Sample rate in Hz, more than 0.; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0.; `tapers`: Number of tapers, a whole number of 2 or more. | `rm_spectralest_multitaper_f_test` |
| `SPECTRALEST.MULTITAPER_U` | `x`: Real samples as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `rate`: Sample rate in Hz, more than 0.; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0.; `tapers`: Number of tapers, a whole number of 1 or more.; `weighting`: 0 equal, 1 adaptive. | `rm_spectralest_multitaper_u` |
| `SPECTRALEST.NAFF` | `x`: Complex samples as a range with two columns: real and imaginary part (signal unit).; `count`: Number of tones, a whole number of 1 or more. | `rm_spectralest_naff` |
| `SPECTRALEST.NOISE_BANDWIDTH` | `window`: The window samples as a range (no unit). | `rm_spectralest_noise_bandwidth` |
| `SPECTRALEST.PERIODOGRAM` | `x`: Real samples as a range (signal unit); the length equals the window length.; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_periodogram` |
| `SPECTRALEST.POLAR` | `re`: Real part (signal unit).; `im`: Imaginary part (signal unit).; `varRe`: Variance of the real part (signal unit squared).; `varIm`: Variance of the imaginary part (signal unit squared).; `covariance`: Covariance of the two parts (signal unit squared). | `rm_spectralest_polar` |
| `SPECTRALEST.STFT` | `x`: Real samples as a range (signal unit).; `window`: The window samples as a range (no unit).; `hop`: Step between frames in samples, a whole number of 1 or more. | `rm_spectralest_stft` |
| `SPECTRALEST.STFT_U` | `x`: Real samples as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `window`: The window samples as a range (no unit).; `hop`: Step between frames in samples, a whole number of 1 or more. | `rm_spectralest_stft_u` |
| `SPECTRALEST.STRUCTURE_FUNCTION` | `t`: Sample times as a range (days).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `lagEdges`: Lag bin edges as a range (days), 0 or more, strictly increasing.; `estimator`: 0 root mean square, 1 mean absolute. | `rm_spectralest_structure_function` |
| `SPECTRALEST.TONE_FREQUENCY` | `x`: Complex samples as a range with two columns: real and imaginary part (signal unit). | `rm_spectralest_tone_frequency` |
| `SPECTRALEST.TONE_FREQUENCY_U` | `x`: Complex samples as a range with two columns: real and imaginary part (signal unit).; `stdDev`: Standard uncertainty: one cell, or two columns for real and imaginary part (signal unit). | `rm_spectralest_tone_frequency_u` |
| `SPECTRALEST.TRANSFER_H1` | `x`: Real samples of the input signal as a range (signal unit).; `y`: Real samples of the output signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_transfer_h1` |
| `SPECTRALEST.TRANSFER_H2` | `x`: Real samples of the input signal as a range (signal unit).; `y`: Real samples of the output signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_transfer_h2` |
| `SPECTRALEST.WELCH` | `x`: Real samples as a range (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_welch` |
| `SPECTRALEST.WELCH_U` | `x`: Real samples as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `rm_spectralest_welch_u` |

Enum numbers: window is 0 rectangular, 1 Hann, 2 Hamming, 3 Blackman,
4 Blackman-Harris or 5 flat top. Symmetry is 0 symmetric or 1 periodic.
Detrend is 0 none or 1 constant. Scaling is 0 density or 1 spectrum.
Weighting is 0 equal or 1 adaptive. `fitMean` is 0 false or 1 true.
Structure estimator is 0 root mean square or 1 mean absolute.
Interpolation mode is 0 first series, 1 second series or 2 both.
Use the numeric enum values in XLL calls.

### `SPECTRALEST.ANALYTIC_SIGNAL`

**In plain words:** Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

**Call:** `=SPECTRALEST.ANALYTIC_SIGNAL(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |

**Result:** The analytic signal of real samples. Units: signal unit. One row for each sample. Columns: real part, imaginary part.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.ANALYTIC_SIGNAL({1,2,4,2,0,1,3,2})
1, -0.103553390593; 2, -1.5; 4, 0.103553390593; 2, 2.20710678119; 0, 0.603553390593; 1, -1.5; 3, -0.603553390593; 2, 0.792893218813
```

**Method:** Calls `rm_spectralest_analytic_signal` in the C library. See the [analytic_signal method](pages/functions.md#analytic_signal) for the rule and its limits.

### `SPECTRALEST.ANALYTIC_SIGNAL_U`

**In plain words:** Does what [analytic_signal](pages/functions.md#analytic_signal) does, and also gives the variance of each output when the samples have independent errors.

**Call:** `=SPECTRALEST.ANALYTIC_SIGNAL_U(x,stdDev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |

**Result:** The analytic signal with its variances. Units: signal unit. One row for each sample. Columns: real part, imaginary part, real variance, imaginary variance, covariance.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.ANALYTIC_SIGNAL_U({1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1})
1, -0.103553390593, 0.01, 0.0075, 0; 2, -1.5, 0.01, 0.0075, 0; 4, 0.103553390593, 0.01, 0.0075, 0; 2, 2.20710678119, 0.01, 0.0075, 0; 0, 0.603553390593, 0.01, 0.0075, 0; 1, -1.5, 0.01, 0.0075, 0; 3, -0.603553390593, 0.01, 0.0075, 0; 2, 0.792893218813, 0.01, 0.0075, 0
```

**Method:** Calls `rm_spectralest_analytic_signal_u` in the C library. See the [analytic_signal method](pages/functions.md#analytic_signal) for the rule and its limits.

### `SPECTRALEST.BENDING_POWER_LAW`

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `=SPECTRALEST.BENDING_POWER_LAW(frequency,amplitude,bendFrequency,slopeLow,slopeHigh)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number | cycles per day | Frequency, more than 0 (cycles per day). | Frequency, more than 0 (cycles per day); finite numeric values only. |
| `amplitude` | Number | power unit | Amplitude, more than 0 (power unit). | Amplitude, more than 0 (power unit); finite numeric values only. |
| `bendFrequency` | Number | cycles per day | Bend frequency, more than 0 (cycles per day). | Bend frequency, more than 0 (cycles per day); finite numeric values only. |
| `slopeLow` | Number | no unit | Slope below the bend (no unit). | Slope below the bend (no unit); finite numeric values only. |
| `slopeHigh` | Number | no unit | Slope above the bend, more than the slope below (no unit). | Slope above the bend, more than the slope below (no unit); finite numeric values only. |

**Result:** A bending power law. Units: the amplitude unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.BENDING_POWER_LAW(0.1,1,0.2,1,2)
1.33333333333
```

**Method:** Calls `rm_spectralest_bending_power_law` in the C library. See the [bending_power_law method](pages/functions.md#bending_power_law) for the rule and its limits.

### `SPECTRALEST.BROKEN_POWER_LAW`

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `=SPECTRALEST.BROKEN_POWER_LAW(frequency,amplitude,breakFrequency,slopeLow,slopeHigh)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number | cycles per day | Frequency, more than 0 (cycles per day). | Frequency, more than 0 (cycles per day); finite numeric values only. |
| `amplitude` | Number | power unit | Amplitude, more than 0 (power unit). | Amplitude, more than 0 (power unit); finite numeric values only. |
| `breakFrequency` | Number | cycles per day | Break frequency, more than 0 (cycles per day). | Break frequency, more than 0 (cycles per day); finite numeric values only. |
| `slopeLow` | Number | no unit | Slope up to the break (no unit). | Slope up to the break (no unit); finite numeric values only. |
| `slopeHigh` | Number | no unit | Slope above the break (no unit). | Slope above the break (no unit); finite numeric values only. |

**Result:** A broken power law. Units: the amplitude unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.BROKEN_POWER_LAW(0.1,1,0.2,1,2)
2
```

**Method:** Calls `rm_spectralest_broken_power_law` in the C library. See the [broken_power_law method](pages/functions.md#broken_power_law) for the rule and its limits.

### `SPECTRALEST.COHERENCE`

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** `=SPECTRALEST.COHERENCE(x,y,rate,window,overlap,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples of the first signal as a range (signal unit). | Real samples of the first signal as a range (signal unit); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Real samples of the second signal as a range, the same length as x (signal unit). | Real samples of the second signal as a range, the same length as x (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `overlap` | Number | samples | Overlap in samples, less than the window length. | Overlap in samples, less than the window length; finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The magnitude-squared coherence of two signals. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.COHERENCE({1,2,4,2,0,1,3,2},{1,2,4,2,0,1,3,2},8,{1,1,1,1},2,0,0)
1; 1; 1
```

**Method:** Calls `rm_spectralest_coherence` in the C library. See the [coherence method](pages/functions.md#coherence) for the rule and its limits.

### `SPECTRALEST.COHERENT_GAIN`

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Call:** `=SPECTRALEST.COHERENT_GAIN(window)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |

**Result:** The coherent gain of a window, which is its mean. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.COHERENT_GAIN({1,1,1,1})
1
```

**Method:** Calls `rm_spectralest_coherent_gain` in the C library. See the [coherent_gain method](pages/functions.md#coherent_gain) for the rule and its limits.

### `SPECTRALEST.CORRELATION_INTERVAL`

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** `=SPECTRALEST.CORRELATION_INTERVAL(coefficient,pairs)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficient` | Number | no unit | Correlation coefficient, between -1 and 1, not equal to either (no unit). | Correlation coefficient, between -1 and 1, not equal to either (no unit); finite numeric values only. |
| `pairs` | Number | samples | Number of pairs, a whole number of 4 or more. | Number of pairs, a whole number of 4 or more; finite numeric values only. |

**Result:** The Fisher z errors of a correlation coefficient. Units: no unit. One row. Columns: lower error, upper error.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.CORRELATION_INTERVAL(0.5,10)
0.294049572702, 0.24173842125
```

**Method:** Calls `rm_spectralest_correlation_interval` in the C library. See the [correlation_interval method](pages/functions.md#correlation_interval) for the rule and its limits.

### `SPECTRALEST.COSINE_WINDOW`

**In plain words:** Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for [welch](pages/functions.md#welch) or [stft](pages/functions.md#stft).

**Call:** `=SPECTRALEST.COSINE_WINDOW(window,symmetry,length)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | Number | no unit | Window number: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop. | Window number: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop; finite numeric values only. |
| `symmetry` | Number | no unit | 0 symmetric, 1 periodic. | 0 symmetric, 1 periodic; finite numeric values only. |
| `length` | Number | samples | Number of samples, a whole number of 1 or more. | Number of samples, a whole number of 1 or more; finite numeric values only. |

**Result:** A cosine-sum window. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.COSINE_WINDOW(1,1,8)
0; 0.146446609407; 0.5; 0.853553390593; 1; 0.853553390593; 0.5; 0.146446609407
```

**Method:** Calls `rm_spectralest_cosine_window` in the C library. See the [cosine_window method](pages/functions.md#cosine_window) for the rule and its limits.

### `SPECTRALEST.CROSS_SPECTRUM`

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** `=SPECTRALEST.CROSS_SPECTRUM(x,y,rate,window,overlap,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples of the first signal as a range (signal unit). | Real samples of the first signal as a range (signal unit); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Real samples of the second signal as a range, the same length as x (signal unit). | Real samples of the second signal as a range, the same length as x (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `overlap` | Number | samples | Overlap in samples, less than the window length. | Overlap in samples, less than the window length; finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The cross spectrum of two signals: the mean of conj(X) times Y. The first signal is conjugated. Units: product of input units per Hz for density. One row for each frequency bin. Columns: real part, imaginary part.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.CROSS_SPECTRUM({1,2,4,2,0,1,3,2},{1,2,4,2,0,1,3,2},8,{1,1,1,1},2,0,0)
1.72916666667, 0; 0.75, 0; 0.0208333333333, 0
```

**Method:** Calls `rm_spectralest_cross_spectrum` in the C library. See the [cross_spectrum method](pages/functions.md#cross_spectrum) for the rule and its limits.

### `SPECTRALEST.CROSS_SPECTRUM_SCRATCH_LEN`

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** `=SPECTRALEST.CROSS_SPECTRUM_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | Number | samples | Segment length in samples, a whole number. | Segment length in samples, a whole number; finite numeric values only. |

**Result:** The scratch length that the cross spectrum needs for one segment. Units: elements.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.CROSS_SPECTRUM_SCRATCH_LEN(8)
16
```

**Method:** Calls `rm_spectralest_cross_spectrum_scratch_len` in the C library. See the [cross_spectrum_scratch_len method](pages/functions.md#cross_spectrum_scratch_len) for the rule and its limits.

### `SPECTRALEST.DISCRETE_CORRELATION`

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Call:** `=SPECTRALEST.DISCRETE_CORRELATION(tA,a,stdDevA,tB,b,stdDevB,lagEdges)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tA` | Numeric range or cell | days | Times of the first series as a range (days). | Times of the first series as a range (days); finite numeric values only. |
| `a` | Numeric range or cell | signal unit | Values of the first series (signal unit). | Values of the first series (signal unit); finite numeric values only. |
| `stdDevA` | Numeric range or cell | signal unit | Standard uncertainty of the first series, one cell or one for each sample (signal unit). | Standard uncertainty of the first series, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `tB` | Numeric range or cell | days | Times of the second series as a range (days). | Times of the second series as a range (days); finite numeric values only. |
| `b` | Numeric range or cell | signal unit | Values of the second series (signal unit). | Values of the second series (signal unit); finite numeric values only. |
| `stdDevB` | Numeric range or cell | signal unit | Standard uncertainty of the second series, one cell or one for each sample (signal unit). | Standard uncertainty of the second series, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `lagEdges` | Numeric range or cell | days | Lag bin edges as a range (days), strictly increasing; a lag is time B minus time A. | Lag bin edges as a range (days), strictly increasing; a lag is time B minus time A; finite numeric values only. |

**Result:** The discrete correlation function of two light curves with noise. Units: no unit. One row for each lag bin. Columns: correlation, standard error, pair count.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DISCRETE_CORRELATION({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{0,2,4,9})
0.585919407133, 0.28027837112, 15; -0.704240178534, 0.295350169131, 11; 0.298749421028, 0.227098669238, 10
```

**Method:** Calls `rm_spectralest_discrete_correlation` in the C library. See the [discrete_correlation method](pages/functions.md#discrete_correlation) for the rule and its limits.

### `SPECTRALEST.DPSS`

**In plain words:** Makes the special windows (tapers) that the [multitaper](pages/functions.md#multitaper) functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

**Call:** `=SPECTRALEST.DPSS(halfBandwidth,count,length)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `halfBandwidth` | Number | bins | Half bandwidth in bins, more than 0. | Half bandwidth in bins, more than 0; finite numeric values only. |
| `count` | Number | samples | Number of tapers, a whole number of 1 or more. | Number of tapers, a whole number of 1 or more; finite numeric values only. |
| `length` | Number | samples | Number of samples of each taper, a whole number of 1 or more. | Number of samples of each taper, a whole number of 1 or more; finite numeric values only. |

**Result:** Slepian (DPSS) tapers. The result has one row for each taper. Its fields are the samples of the taper, then the concentration ratio in the last column. Units: no unit. One row for each taper. Columns: taper samples, then the concentration ratio.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DPSS(1.5,2,8)
0.0898043864679, 0.23795988941, 0.406490148984, 0.519688389308, 0.519688389308, 0.406490148984, 0.23795988941, 0.0898043864679, 0.999300549216; 0.283114377619, 0.452130381669, 0.429066825778, 0.176991599162, -0.176991599162, -0.429066825778, -0.452130381669, -0.283114377619, 0.974565685216
```

**Method:** Calls `rm_spectralest_dpss` in the C library. See the [dpss method](pages/functions.md#dpss) for the rule and its limits.

### `SPECTRALEST.DRW_COVARIANCE`

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** `=SPECTRALEST.DRW_COVARIANCE(lag,walkStdDev,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lag` | Number | days | Time lag (days). | Time lag (days); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The covariance of a damped random walk. Units: signal unit squared.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_COVARIANCE(1,1,3)
0.716531310574
```

**Method:** Calls `rm_spectralest_drw_covariance` in the C library. See the [drw_covariance method](pages/functions.md#drw_covariance) for the rule and its limits.

### `SPECTRALEST.DRW_COVARIANCE_U`

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** `=SPECTRALEST.DRW_COVARIANCE_U(lag,walkStdDev,tau,stdDevU,tauU)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lag` | Number | days | Time lag (days). | Time lag (days); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |
| `stdDevU` | Number | signal unit | Standard uncertainty of the walk standard deviation, 0 or more (signal unit). | Standard uncertainty of the walk standard deviation, 0 or more (signal unit); values are at least 0; finite numeric values only. |
| `tauU` | Number | days | Standard uncertainty of the damping time, 0 or more (days). | Standard uncertainty of the damping time, 0 or more (days); values are at least 0; finite numeric values only. |

**Result:** The covariance of a damped random walk with its uncertainty. Units: signal unit squared. One row. Columns: value, standard uncertainty.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_COVARIANCE_U(1,1,3,0.1,0.1)
0.716531310574, 0.143527243375
```

**Method:** Calls `rm_spectralest_drw_covariance_u` in the C library. See the [drw_covariance method](pages/functions.md#drw_covariance) for the rule and its limits.

### `SPECTRALEST.DRW_FIT_MEAN`

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Call:** `=SPECTRALEST.DRW_FIT_MEAN(t,y,stdDev,walkStdDev,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | days | Sample times as a range (days). | Sample times as a range (days); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The best mean of a light curve under a damped random walk. Units: signal unit for mean and error; no unit for likelihood. One row. Columns: best mean, its standard error, log likelihood.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_FIT_MEAN({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},1,3)
1.73581051737, 0.682367365043, -19.5213860413
```

**Method:** Calls `rm_spectralest_drw_fit_mean` in the C library. See the [drw_fit_mean method](pages/functions.md#drw_fit_mean) for the rule and its limits.

### `SPECTRALEST.DRW_FROM_DRIVING_AMPLITUDE`

**In plain words:** The damped random walk of a driving amplitude.

**Call:** `=SPECTRALEST.DRW_FROM_DRIVING_AMPLITUDE(sigmaHat,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sigmaHat` | Number | signal unit per square root of day | Driving amplitude, more than 0 (signal unit per square root of day). | Driving amplitude, more than 0 (signal unit per square root of day); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The damped random walk of a driving amplitude. Units: signal unit for standard deviation; days for tau. One row. Columns: long-term standard deviation, damping time in days.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_FROM_DRIVING_AMPLITUDE(1,3)
1.22474487139, 3
```

**Method:** Calls `rm_spectralest_drw_from_driving_amplitude` in the C library. See the [drw_from_driving_amplitude method](pages/functions.md#drw_from_driving_amplitude) for the rule and its limits.

### `SPECTRALEST.DRW_FROM_SF_INFINITY`

**In plain words:** The damped random walk of a structure function at infinite lag.

**Call:** `=SPECTRALEST.DRW_FROM_SF_INFINITY(sfInfinity,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sfInfinity` | Number | signal unit | Structure function at infinite lag, more than 0 (signal unit). | Structure function at infinite lag, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The damped random walk of a structure function at infinite lag. Units: signal unit for standard deviation; days for tau. One row. Columns: long-term standard deviation, damping time in days.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_FROM_SF_INFINITY(1,3)
0.707106781187, 3
```

**Method:** Calls `rm_spectralest_drw_from_sf_infinity` in the C library. See the [drw_from_sf_infinity method](pages/functions.md#drw_from_sf_infinity) for the rule and its limits.

### `SPECTRALEST.DRW_LOG_LIKELIHOOD`

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Call:** `=SPECTRALEST.DRW_LOG_LIKELIHOOD(t,y,stdDev,mean,walkStdDev,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | days | Sample times as a range (days). | Sample times as a range (days); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `mean` | Number | signal unit | Mean of the walk (signal unit). | Mean of the walk (signal unit); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The exact log likelihood of an uneven light curve under a damped random walk. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_LOG_LIKELIHOOD({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},0,1,3)
-22.7568617169
```

**Method:** Calls `rm_spectralest_drw_log_likelihood` in the C library. See the [drw_log_likelihood method](pages/functions.md#drw_log_likelihood) for the rule and its limits.

### `SPECTRALEST.DRW_POWER`

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** `=SPECTRALEST.DRW_POWER(frequency,walkStdDev,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number | cycles per day | Frequency, 0 or more (cycles per day). | Frequency, 0 or more (cycles per day); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The one-sided power density of a damped random walk. Units: signal unit squared times days.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_POWER(0.1,1,3)
2.6355915289
```

**Method:** Calls `rm_spectralest_drw_power` in the C library. See the [drw_power method](pages/functions.md#drw_power) for the rule and its limits.

### `SPECTRALEST.DRW_POWER_U`

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** `=SPECTRALEST.DRW_POWER_U(frequency,walkStdDev,tau,stdDevU,tauU)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number | cycles per day | Frequency, 0 or more (cycles per day). | Frequency, 0 or more (cycles per day); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |
| `stdDevU` | Number | signal unit | Standard uncertainty of the walk standard deviation, 0 or more (signal unit). | Standard uncertainty of the walk standard deviation, 0 or more (signal unit); values are at least 0; finite numeric values only. |
| `tauU` | Number | days | Standard uncertainty of the damping time, 0 or more (days). | Standard uncertainty of the damping time, 0 or more (days); values are at least 0; finite numeric values only. |

**Result:** The power density of a damped random walk with its uncertainty. Units: signal unit squared times days. One row. Columns: value, standard uncertainty.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_POWER_U(0.1,1,3,0.1,0.1)
2.6355915289, 0.52941522302
```

**Method:** Calls `rm_spectralest_drw_power_u` in the C library. See the [drw_power method](pages/functions.md#drw_power) for the rule and its limits.

### `SPECTRALEST.DRW_SIMULATE`

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Call:** `=SPECTRALEST.DRW_SIMULATE(t,stdDev,mean,walkStdDev,tau,seed)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | days | Sample times as a range (days). | Sample times as a range (days); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `mean` | Number | signal unit | Mean of the walk (signal unit). | Mean of the walk (signal unit); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |
| `seed` | Number | no unit | Seed, a whole number of 0 or more up to 2^53. | Seed, a whole number of 0 or more up to 2^53; finite numeric values only. |

**Result:** A simulation of a damped random walk at given times. Units: signal unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_SIMULATE({0,1,2,3,4,5,6,7},{.1,.1,.1,.1,.1,.1,.1,.1},0,1,3,42)
0.325531129069; 1.55820791604; 0.145877154854; -0.541101145795; -1.97274833668; -1.24423528606; -1.09580231293; -0.843340798694
```

**Method:** Calls `rm_spectralest_drw_simulate` in the C library. See the [drw_simulate method](pages/functions.md#drw_simulate) for the rule and its limits.

### `SPECTRALEST.DRW_STRUCTURE_FUNCTION`

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** `=SPECTRALEST.DRW_STRUCTURE_FUNCTION(lag,walkStdDev,tau)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lag` | Number | days | Time lag (days). | Time lag (days); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |

**Result:** The structure function of a damped random walk. Units: signal unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_STRUCTURE_FUNCTION(1,1,3)
0.752952441295
```

**Method:** Calls `rm_spectralest_drw_structure_function` in the C library. See the [drw_structure_function method](pages/functions.md#drw_structure_function) for the rule and its limits.

### `SPECTRALEST.DRW_STRUCTURE_FUNCTION_U`

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** `=SPECTRALEST.DRW_STRUCTURE_FUNCTION_U(lag,walkStdDev,tau,stdDevU,tauU)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lag` | Number | days | Time lag (days). | Time lag (days); finite numeric values only. |
| `walkStdDev` | Number | signal unit | Long-term standard deviation of the walk, more than 0 (signal unit). | Long-term standard deviation of the walk, more than 0 (signal unit); finite numeric values only. |
| `tau` | Number | days | Damping time of the walk, more than 0 (days). | Damping time of the walk, more than 0 (days); finite numeric values only. |
| `stdDevU` | Number | signal unit | Standard uncertainty of the walk standard deviation, 0 or more (signal unit). | Standard uncertainty of the walk standard deviation, 0 or more (signal unit); values are at least 0; finite numeric values only. |
| `tauU` | Number | days | Standard uncertainty of the damping time, 0 or more (days). | Standard uncertainty of the damping time, 0 or more (days); values are at least 0; finite numeric values only. |

**Result:** The structure function of a damped random walk with its uncertainty. Units: signal unit. One row. Columns: value, standard uncertainty.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.DRW_STRUCTURE_FUNCTION_U(1,1,3,0.1,0.1)
0.752952441295, 0.0760340447369
```

**Method:** Calls `rm_spectralest_drw_structure_function_u` in the C library. See the [drw_structure_function method](pages/functions.md#drw_structure_function) for the rule and its limits.

### `SPECTRALEST.EXCESS_VARIANCE`

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).

**Call:** `=SPECTRALEST.EXCESS_VARIANCE(y,stdDev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |

**Result:** The excess variance and the fractional variability of a light curve with noise. Units: signal unit for mean; signal unit squared for variances; normalized fields have no unit. One row. Columns: mean, variance, noise variance, excess variance, normalized excess variance, its standard error, fractional variability, its standard error. The last two can be NaN when the excess variance is negative.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.EXCESS_VARIANCE({1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1})
1.875, 1.55357142857, 0.01, 1.54357142857, 0.43906031746, 0.0250292640011, 0.662616267126, 0.018886695998
```

**Method:** Calls `rm_spectralest_excess_variance` in the C library. See the [excess_variance method](pages/functions.md#excess_variance) for the rule and its limits.

### `SPECTRALEST.FALSE_ALARM_PROBABILITY`

**In plain words:** Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

**Call:** `=SPECTRALEST.FALSE_ALARM_PROBABILITY(power,samples,terms,fitMean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | Number | no unit | Normalized power, 0 or more (no unit). | Normalized power, 0 or more (no unit); finite numeric values only. |
| `samples` | Number | samples | Number of samples, a whole number of 3 or more. | Number of samples, a whole number of 3 or more; finite numeric values only. |
| `terms` | Number | no unit | Number of harmonic terms, a whole number of 1 or more. | Number of harmonic terms, a whole number of 1 or more; finite numeric values only. |
| `fitMean` | Number | no unit | TRUE if the mean was fitted. | TRUE if the mean was fitted; finite numeric values only. |

**Result:** The false alarm probability of a normalized Lomb-Scargle power. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.FALSE_ALARM_PROBABILITY(0.4,20,1,1)
0.013010249592
```

**Method:** Calls `rm_spectralest_false_alarm_probability` in the C library. See the [false_alarm_probability method](pages/functions.md#false_alarm_probability) for the rule and its limits.

### `SPECTRALEST.FAST_SCRATCH_LEN`

**In plain words:** Tells you how big the `scratch` buffer for [lomb_scargle_fast](pages/functions.md#lomb_scargle_fast) must be.

**Call:** `=SPECTRALEST.FAST_SCRATCH_LEN(count,terms,fitMean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | Number | samples | Number of frequencies, a whole number of 1 or more. | Number of frequencies, a whole number of 1 or more; finite numeric values only. |
| `terms` | Number | no unit | Number of harmonic terms, a whole number of 1 or more. | Number of harmonic terms, a whole number of 1 or more; finite numeric values only. |
| `fitMean` | Number | no unit | TRUE to fit the mean. | TRUE to fit the mean; finite numeric values only. |

**Result:** The number of scratch values of the fast Lomb-Scargle method. Units: elements.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.FAST_SCRATCH_LEN(2,1,1)
140
```

**Method:** Calls `rm_spectralest_fast_scratch_len` in the C library. See the [fast_scratch_len method](pages/functions.md#fast_scratch_len) for the rule and its limits.

### `SPECTRALEST.INTERPOLATED_CROSS_CORRELATION`

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Call:** `=SPECTRALEST.INTERPOLATED_CROSS_CORRELATION(tA,a,tB,b,lags,mode,minPairs)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tA` | Numeric range or cell | days | Times of the first series as a range (days), strictly increasing. | Times of the first series as a range (days), strictly increasing; finite numeric values only. |
| `a` | Numeric range or cell | signal unit | Values of the first series (signal unit). | Values of the first series (signal unit); finite numeric values only. |
| `tB` | Numeric range or cell | days | Times of the second series as a range (days), strictly increasing. | Times of the second series as a range (days), strictly increasing; finite numeric values only. |
| `b` | Numeric range or cell | signal unit | Values of the second series (signal unit). | Values of the second series (signal unit); finite numeric values only. |
| `lags` | Numeric range or cell | days | Lags as a range (days). | Lags as a range (days); finite numeric values only. |
| `mode` | Number | no unit | 0 interpolate the first series, 1 the second, 2 both. | 0 interpolate the first series, 1 the second, 2 both; finite numeric values only. |
| `minPairs` | Number | samples | Fewest pairs for a lag, a whole number of 3 or more. | Fewest pairs for a lag, a whole number of 3 or more; finite numeric values only. |

**Result:** The correlation of two light curves for each lag, after linear interpolation. Units: no unit. One row for each lag. Columns: correlation, pair count.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.INTERPOLATED_CROSS_CORRELATION({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{0,1},2,3)
1, 8; 0.0959714869937, 7
```

**Method:** Calls `rm_spectralest_interpolated_cross_correlation` in the C library. See the [interpolated_cross_correlation method](pages/functions.md#interpolated_cross_correlation) for the rule and its limits.

### `SPECTRALEST.ISTFT`

**In plain words:** Turns the frames of an [stft](pages/functions.md#stft) back into a signal. Use it after you change the frames, for example to remove a band.

**Call:** `=SPECTRALEST.ISTFT(values,window,hop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `values` | Numeric range or cell | no unit | Frames as a range with two columns: real and imaginary part. | Frames as a range with two columns: real and imaginary part; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `hop` | Number | samples | Step between frames in samples, a whole number of 1 or more. | Step between frames in samples, a whole number of 1 or more; finite numeric values only. |

**Result:** The inverse short-time Fourier transform. Units: signal unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.ISTFT({1,0;0,1;-1,0;0,-1;1,0;0,1},{1,1,1,1},2)
0; 0; 0.25; 0.5; -0.5; 0
```

**Method:** Calls `rm_spectralest_istft` in the C library. See the [istft method](pages/functions.md#istft) for the rule and its limits.

### `SPECTRALEST.KAISER`

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Call:** `=SPECTRALEST.KAISER(beta,length)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | Number | no unit | Shape parameter, at least 0 (no unit). | Shape parameter, at least 0 (no unit); finite numeric values only. |
| `length` | Number | samples | Number of samples, a whole number of 1 or more. | Number of samples, a whole number of 1 or more; finite numeric values only. |

**Result:** A Kaiser window. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.KAISER(2,8)
0.438676279837; 0.681324263016; 0.876839905304; 0.985822506201; 0.985822506201; 0.876839905304; 0.681324263016; 0.438676279837
```

**Method:** Calls `rm_spectralest_kaiser` in the C library. See the [kaiser method](pages/functions.md#kaiser) for the rule and its limits.

### `SPECTRALEST.LOMB_SCARGLE`

**In plain words:** Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

**Call:** `=SPECTRALEST.LOMB_SCARGLE(t,y,stdDev,frequencies,terms,fitMean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | s | Sample times as a range (s). | Sample times as a range (s); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `frequencies` | Numeric range or cell | Hz | Frequencies as a range (Hz), more than 0. | Frequencies as a range (Hz), more than 0; finite numeric values only. |
| `terms` | Number | no unit | Number of harmonic terms, a whole number of 1 or more. | Number of harmonic terms, a whole number of 1 or more; finite numeric values only. |
| `fitMean` | Number | no unit | TRUE to fit the mean. | TRUE to fit the mean; finite numeric values only. |

**Result:** The Lomb-Scargle power of uneven samples. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.LOMB_SCARGLE({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{.1,.2,.3},1,1)
0.0372358632081; 0.746633656144; 0.451842084462
```

**Method:** Calls `rm_spectralest_lomb_scargle` in the C library. See the [lomb_scargle method](pages/functions.md#lomb_scargle) for the rule and its limits.

### `SPECTRALEST.LOMB_SCARGLE_FAST`

**In plain words:** The same result as [lomb_scargle](pages/functions.md#lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

**Call:** `=SPECTRALEST.LOMB_SCARGLE_FAST(t,y,stdDev,frequencies,terms,fitMean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | s | Sample times as a range (s). | Sample times as a range (s); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `frequencies` | Numeric range or cell | Hz | Evenly spaced frequencies as a range (Hz). | Evenly spaced frequencies as a range (Hz); finite numeric values only. |
| `terms` | Number | no unit | Number of harmonic terms, a whole number of 1 or more. | Number of harmonic terms, a whole number of 1 or more; finite numeric values only. |
| `fitMean` | Number | no unit | TRUE to fit the mean. | TRUE to fit the mean; finite numeric values only. |

**Result:** The fast approximate Lomb-Scargle power for evenly spaced frequencies. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.LOMB_SCARGLE_FAST({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{.1,.2,.3},1,1)
0.0372358632081; 0.746633656144; 0.451842084462
```

**Method:** Calls `rm_spectralest_lomb_scargle_fast` in the C library. See the [lomb_scargle_fast method](pages/functions.md#lomb_scargle_fast) for the rule and its limits.

### `SPECTRALEST.LOMB_SCARGLE_U`

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Call:** `=SPECTRALEST.LOMB_SCARGLE_U(t,y,stdDev,frequencies,terms,fitMean)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | s | Sample times as a range (s). | Sample times as a range (s); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `frequencies` | Numeric range or cell | Hz | Frequencies as a range (Hz), more than 0. | Frequencies as a range (Hz), more than 0; finite numeric values only. |
| `terms` | Number | no unit | Number of harmonic terms, a whole number of 1 or more. | Number of harmonic terms, a whole number of 1 or more; finite numeric values only. |
| `fitMean` | Number | no unit | TRUE to fit the mean. | TRUE to fit the mean; finite numeric values only. |

**Result:** The Lomb-Scargle power with its uncertainty. Units: no unit. One row for each frequency. Columns: power, standard uncertainty, degrees of freedom.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.LOMB_SCARGLE_U({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{.1,.2,.3},1,1)
0.0372358632081, 0.0114830175375, 0.285714285714; 0.746633656144, 0.02637810584, 0.285714285714; 0.451842084462, 0.0301829404612, 0.285714285714
```

**Method:** Calls `rm_spectralest_lomb_scargle_u` in the C library. See the [lomb_scargle method](pages/functions.md#lomb_scargle) for the rule and its limits.

### `SPECTRALEST.MULTITAPER`

**In plain words:** Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

**Call:** `=SPECTRALEST.MULTITAPER(x,rate,halfBandwidth,tapers)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `halfBandwidth` | Number | bins | Half bandwidth of the tapers in bins, more than 0. | Half bandwidth of the tapers in bins, more than 0; finite numeric values only. |
| `tapers` | Number | no unit | Number of tapers, a whole number of 1 or more. | Number of tapers, a whole number of 1 or more; finite numeric values only. |

**Result:** The multitaper power spectrum with equal weights. Units: signal unit squared per Hz.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.MULTITAPER({1,2,4,2,0,1,3,2},8,1.5,2)
1.33444062374; 1.54912593588; 0.353400626934; 0.167113330693; 0.01576122238
```

**Method:** Calls `rm_spectralest_multitaper` in the C library. See the [multitaper method](pages/functions.md#multitaper) for the rule and its limits.

### `SPECTRALEST.MULTITAPER_ADAPTIVE`

**In plain words:** The same as [multitaper](pages/functions.md#multitaper), but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Call:** `=SPECTRALEST.MULTITAPER_ADAPTIVE(x,rate,halfBandwidth,tapers)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `halfBandwidth` | Number | bins | Half bandwidth of the tapers in bins, more than 0. | Half bandwidth of the tapers in bins, more than 0; finite numeric values only. |
| `tapers` | Number | no unit | Number of tapers, a whole number of 1 or more. | Number of tapers, a whole number of 1 or more; finite numeric values only. |

**Result:** The multitaper power spectrum with adaptive weights. Units: signal unit squared per Hz.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.MULTITAPER_ADAPTIVE({1,2,4,2,0,1,3,2},8,1.5,2)
1.33321666189; 1.5522983911; 0.361996253189; 0.158583242622; 0.0143707092625
```

**Method:** Calls `rm_spectralest_multitaper_adaptive` in the C library. See the [multitaper_adaptive method](pages/functions.md#multitaper_adaptive) for the rule and its limits.

### `SPECTRALEST.MULTITAPER_F_TEST`

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Call:** `=SPECTRALEST.MULTITAPER_F_TEST(x,rate,halfBandwidth,tapers)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `halfBandwidth` | Number | bins | Half bandwidth of the tapers in bins, more than 0. | Half bandwidth of the tapers in bins, more than 0; finite numeric values only. |
| `tapers` | Number | no unit | Number of tapers, a whole number of 2 or more. | Number of tapers, a whole number of 2 or more; finite numeric values only. |

**Result:** The harmonic F statistic of the multitaper method. Units: no unit.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.MULTITAPER_F_TEST({1,2,4,2,0,1,3,2},8,1.5,2)
25.0148547321; 0.121343224541; 10.8178026713; 0.222029072613; 0.746008425268
```

**Method:** Calls `rm_spectralest_multitaper_f_test` in the C library. See the [multitaper_f_test method](pages/functions.md#multitaper_f_test) for the rule and its limits.

### `SPECTRALEST.MULTITAPER_U`

**In plain words:** Gives the multitaper power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

**Call:** `=SPECTRALEST.MULTITAPER_U(x,stdDev,rate,halfBandwidth,tapers,weighting)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `halfBandwidth` | Number | bins | Half bandwidth of the tapers in bins, more than 0. | Half bandwidth of the tapers in bins, more than 0; finite numeric values only. |
| `tapers` | Number | no unit | Number of tapers, a whole number of 1 or more. | Number of tapers, a whole number of 1 or more; finite numeric values only. |
| `weighting` | Number | no unit | 0 equal, 1 adaptive. | 0 equal, 1 adaptive; finite numeric values only. |

**Result:** The multitaper power spectrum with its uncertainty. Units: signal unit squared per Hz. One row for each frequency bin. Columns: power, standard uncertainty, noise bias, degrees of freedom.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.MULTITAPER_U({1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},8,1.5,2,0)
1.33444062374, 0.0577589954842, 0.00125, 2; 1.54912593588, 0.0519452623621, 0.00125, 4; 0.353400626934, 0.021018670203, 0.00125, 4; 0.167113330693, 0.0156145302224, 0.00125, 4; 0.01576122238, 0.00627718535254, 0.00125, 2
```

**Method:** Calls `rm_spectralest_multitaper_u` in the C library. See the [multitaper method](pages/functions.md#multitaper) for the rule and its limits.

### `SPECTRALEST.NAFF`

**In plain words:** Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

**Call:** `=SPECTRALEST.NAFF(x,count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Complex samples as a range with two columns: real and imaginary part (signal unit). | Complex samples as a range with two columns: real and imaginary part (signal unit); finite numeric values only. |
| `count` | Number | samples | Number of tones, a whole number of 1 or more. | Number of tones, a whole number of 1 or more; finite numeric values only. |

**Result:** The frequencies of several tones, strongest first. Units: cycles per sample.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.NAFF({1,0;0,1;-1,0;0,-1;1,0;0,1;-1,0;0,-1},1)
0.25
```

**Method:** Calls `rm_spectralest_naff` in the C library. See the [naff method](pages/functions.md#naff) for the rule and its limits.

### `SPECTRALEST.NOISE_BANDWIDTH`

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Call:** `=SPECTRALEST.NOISE_BANDWIDTH(window)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |

**Result:** The equivalent noise bandwidth of a window. Units: bins.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.NOISE_BANDWIDTH({1,1,1,1})
1
```

**Method:** Calls `rm_spectralest_noise_bandwidth` in the C library. See the [noise_bandwidth method](pages/functions.md#noise_bandwidth) for the rule and its limits.

### `SPECTRALEST.PERIODOGRAM`

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** `=SPECTRALEST.PERIODOGRAM(x,rate,window,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit); the length equals the window length. | Real samples as a range (signal unit); the length equals the window length; finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The periodogram of one record: the Welch power with one segment. Units: signal unit squared per Hz for density; signal unit squared for spectrum.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.PERIODOGRAM({1,2,4,2},8,{1,1,1,1},0,0)
2.53125; 0.5625; 0.03125
```

**Method:** Calls `rm_spectralest_periodogram` in the C library. See the [periodogram method](pages/functions.md#periodogram) for the rule and its limits.

### `SPECTRALEST.POLAR`

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Call:** `=SPECTRALEST.POLAR(re,im,varRe,varIm,covariance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | Number | signal unit | Real part (signal unit). | Real part (signal unit); finite numeric values only. |
| `im` | Number | signal unit | Imaginary part (signal unit). | Imaginary part (signal unit); finite numeric values only. |
| `varRe` | Number | signal unit squared | Variance of the real part (signal unit squared). | Variance of the real part (signal unit squared); finite numeric values only. |
| `varIm` | Number | signal unit squared | Variance of the imaginary part (signal unit squared). | Variance of the imaginary part (signal unit squared); finite numeric values only. |
| `covariance` | Number | signal unit squared | Covariance of the two parts (signal unit squared). | Covariance of the two parts (signal unit squared); finite numeric values only. |

**Result:** The amplitude and phase of a complex value, with uncertainties. Units: signal unit for amplitude; radians for phase. One row. Columns: amplitude, amplitude standard uncertainty, phase, phase standard uncertainty.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.POLAR(2,1,0.01,0.01,0)
2.2360679775, 0.1, 0.463647609001, 0.04472135955
```

**Method:** Calls `rm_spectralest_polar` in the C library. See the [polar method](pages/functions.md#polar) for the rule and its limits.

### `SPECTRALEST.STFT`

**In plain words:** Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

**Call:** `=SPECTRALEST.STFT(x,window,hop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `hop` | Number | samples | Step between frames in samples, a whole number of 1 or more. | Step between frames in samples, a whole number of 1 or more; finite numeric values only. |

**Result:** The short-time Fourier transform with a hop. Units: signal unit. One row for each frequency bin of each frame, with frames in time order. Columns: real part, imaginary part.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.STFT({1,2,4,2,0,1,3,2},{1,1,1,1},2)
9, 0; -3, 0; 1, 0; 7, 0; 4, -1; 1, 0; 6, 0; -3, 1; 0, 0
```

**Method:** Calls `rm_spectralest_stft` in the C library. See the [stft method](pages/functions.md#stft) for the rule and its limits.

### `SPECTRALEST.STFT_U`

**In plain words:** Does what [stft](pages/functions.md#stft) does, and also gives the variance of each bin when the samples have independent errors.

**Call:** `=SPECTRALEST.STFT_U(x,stdDev,window,hop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `hop` | Number | samples | Step between frames in samples, a whole number of 1 or more. | Step between frames in samples, a whole number of 1 or more; finite numeric values only. |

**Result:** The short-time Fourier transform with its variances. Units: signal unit. One row for each frequency bin of each frame, with frames in time order. Columns: real part, imaginary part, real variance, imaginary variance, covariance.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.STFT_U({1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{1,1,1,1},2)
9, 0, 0.04, 0, 0; -3, 0, 0.02, 0.02, 0; 1, 0, 0.04, 0, 0; 7, 0, 0.04, 0, 0; 4, -1, 0.02, 0.02, 0; 1, 0, 0.04, 0, 0; 6, 0, 0.04, 0, 0; -3, 1, 0.02, 0.02, 0; 0, 0, 0.04, 0, 0
```

**Method:** Calls `rm_spectralest_stft_u` in the C library. See the [stft method](pages/functions.md#stft) for the rule and its limits.

### `SPECTRALEST.STRUCTURE_FUNCTION`

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Call:** `=SPECTRALEST.STRUCTURE_FUNCTION(t,y,stdDev,lagEdges,estimator)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | Numeric range or cell | days | Sample times as a range (days). | Sample times as a range (days); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Sample values as a range (signal unit). | Sample values as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `lagEdges` | Numeric range or cell | days | Lag bin edges as a range (days), 0 or more, strictly increasing. | Lag bin edges as a range (days), 0 or more, strictly increasing; finite numeric values only. |
| `estimator` | Number | no unit | 0 root mean square, 1 mean absolute. | 0 root mean square, 1 mean absolute; finite numeric values only. |

**Result:** The first-order structure function of a light curve, with the noise taken out. Units: signal unit squared. One row for each lag bin. Columns: squared structure function, pair count.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.STRUCTURE_FUNCTION({0,1,2,3,4,5,6,7},{1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},{0,2,4,9},0)
2.69428571429, 7; 4.98, 11; 1.28, 10
```

**Method:** Calls `rm_spectralest_structure_function` in the C library. See the [structure_function method](pages/functions.md#structure_function) for the rule and its limits.

### `SPECTRALEST.TONE_FREQUENCY`

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Call:** `=SPECTRALEST.TONE_FREQUENCY(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Complex samples as a range with two columns: real and imaginary part (signal unit). | Complex samples as a range with two columns: real and imaginary part (signal unit); finite numeric values only. |

**Result:** The frequency of the strongest tone in complex samples. Units: cycles per sample.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.TONE_FREQUENCY({1,0;0,1;-1,0;0,-1;1,0;0,1;-1,0;0,-1})
0.25
```

**Method:** Calls `rm_spectralest_tone_frequency` in the C library. See the [tone_frequency method](pages/functions.md#tone_frequency) for the rule and its limits.

### `SPECTRALEST.TONE_FREQUENCY_U`

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Call:** `=SPECTRALEST.TONE_FREQUENCY_U(x,stdDev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Complex samples as a range with two columns: real and imaginary part (signal unit). | Complex samples as a range with two columns: real and imaginary part (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty: one cell, or two columns for real and imaginary part (signal unit). | Standard uncertainty: one cell, or two columns for real and imaginary part (signal unit); values are at least 0; finite numeric values only. |

**Result:** The frequency of the strongest tone with its uncertainty. Units: cycles per sample. One row. Columns: frequency, standard uncertainty.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.TONE_FREQUENCY_U({1,0;0,1;-1,0;0,-1;1,0;0,1;-1,0;0,-1},{.01,.01;.01,.01;.01,.01;.01,.01;.01,.01;.01,.01;.01,.01;.01,.01})
0.25, 0.000373967386055
```

**Method:** Calls `rm_spectralest_tone_frequency_u` in the C library. See the [tone_frequency method](pages/functions.md#tone_frequency) for the rule and its limits.

### `SPECTRALEST.TRANSFER_H1`

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** `=SPECTRALEST.TRANSFER_H1(x,y,rate,window,overlap,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples of the input signal as a range (signal unit). | Real samples of the input signal as a range (signal unit); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Real samples of the output signal as a range, the same length as x (signal unit). | Real samples of the output signal as a range, the same length as x (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `overlap` | Number | samples | Overlap in samples, less than the window length. | Overlap in samples, less than the window length; finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The transfer function H1 of two signals: the cross spectrum divided by the power of x. Units: output signal unit per input signal unit. One row for each frequency bin. Columns: real part, imaginary part.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.TRANSFER_H1({1,2,4,2,0,1,3,2},{1,2,4,2,0,1,3,2},8,{1,1,1,1},2,0,0)
1, 0; 1, 0; 1, 0
```

**Method:** Calls `rm_spectralest_transfer_h1` in the C library. See the [transfer_h1 method](pages/functions.md#transfer_h1) for the rule and its limits.

### `SPECTRALEST.TRANSFER_H2`

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** `=SPECTRALEST.TRANSFER_H2(x,y,rate,window,overlap,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples of the input signal as a range (signal unit). | Real samples of the input signal as a range (signal unit); finite numeric values only. |
| `y` | Numeric range or cell | signal unit | Real samples of the output signal as a range, the same length as x (signal unit). | Real samples of the output signal as a range, the same length as x (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `overlap` | Number | samples | Overlap in samples, less than the window length. | Overlap in samples, less than the window length; finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The transfer function H2 of two signals: the power of y divided by the cross spectrum. Units: output signal unit per input signal unit. One row for each frequency bin. Columns: real part, imaginary part.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.TRANSFER_H2({1,2,4,2,0,1,3,2},{1,2,4,2,0,1,3,2},8,{1,1,1,1},2,0,0)
1, 0; 1, 0; 1, 0
```

**Method:** Calls `rm_spectralest_transfer_h2` in the C library. See the [transfer_h2 method](pages/functions.md#transfer_h2) for the rule and its limits.

### `SPECTRALEST.WELCH`

**In plain words:** Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

**Call:** `=SPECTRALEST.WELCH(x,rate,window,overlap,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `overlap` | Number | samples | Overlap in samples, less than the window length. | Overlap in samples, less than the window length; finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The Welch power spectrum. Units: signal unit squared per Hz for density; signal unit squared for spectrum.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.WELCH({1,2,4,2,0,1,3,2},8,{1,1,1,1},2,0,0)
1.72916666667; 0.75; 0.0208333333333
```

**Method:** Calls `rm_spectralest_welch` in the C library. See the [welch method](pages/functions.md#welch) for the rule and its limits.

### `SPECTRALEST.WELCH_U`

**In plain words:** Does what [welch](pages/functions.md#welch) does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Call:** `=SPECTRALEST.WELCH_U(x,stdDev,rate,window,overlap,detrend,scaling)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | Numeric range or cell | signal unit | Real samples as a range (signal unit). | Real samples as a range (signal unit); finite numeric values only. |
| `stdDev` | Numeric range or cell | signal unit | Standard uncertainty of the samples, one cell or one for each sample (signal unit). | Standard uncertainty of the samples, one cell or one for each sample (signal unit); values are at least 0; finite numeric values only. |
| `rate` | Number | Hz | Sample rate in Hz, more than 0. | Sample rate in Hz, more than 0; finite numeric values only. |
| `window` | Numeric range or cell | no unit | The window samples as a range (no unit). | The window samples as a range (no unit); finite numeric values only. |
| `overlap` | Number | samples | Overlap in samples, less than the window length. | Overlap in samples, less than the window length; finite numeric values only. |
| `detrend` | Number | no unit | 0 none, 1 constant. | 0 none, 1 constant; finite numeric values only. |
| `scaling` | Number | no unit | 0 density, 1 spectrum. | 0 density, 1 spectrum; finite numeric values only. |

**Result:** The Welch power spectrum with its uncertainty. Units: signal unit squared per Hz for density; signal unit squared for spectrum. One row for each frequency bin. Columns: power, standard uncertainty, noise bias, degrees of freedom.

**Errors:** `#NUM!`: an input value, enum or length is invalid. Use the limits in the input table. `#VALUE!`: a range contains text or the call cannot allocate its buffers. Use numeric cells and a smaller range.

**Example:** Enter the formula. The next line gives the printed result. Commas separate columns; semicolons separate rows.

```text
=SPECTRALEST.WELCH_U({1,2,4,2,0,1,3,2},{.1,.1,.1,.1,.1,.1,.1,.1},8,{1,1,1,1},2,0,0)
1.72916666667, 0.0685919901381, 0.00125, 2.25; 0.75, 0.0460223375716, 0.0025, 4.5; 0.0208333333333, 0.00721687836487, 0.00125, 2.25
```

**Method:** Calls `rm_spectralest_welch_u` in the C library. See the [welch method](pages/functions.md#welch) for the rule and its limits.

## Errors

| Excel error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | Invalid numeric input, enum, length, fractional count or count above 2^53. C status 1 or 2. | Check each input limit and the size of each range. |
| `#VALUE!` | Text, blank or error cells in a numeric range; failed coercion or allocation; C status 3, 4 or 5. | Supply numeric cells. Reduce the range size. Check the C API limits. |

Keep one time unit in each call. For the light-curve and damped random walk examples, that unit is days. A power density then has the signal unit squared times days.

A range can hold at most 16777216 cells. A result can hold at most 1048576 cells.
A dimension used to allocate an output cannot exceed 1048576.
A count must be a whole number from 0 to 9007199254740992, with any stricter function limits above.
The harness checks these bounds and compares the exported calls with the C library.

## Number types

Excel numbers use binary64 (`double`). The XLL calls the double C exports.
It does not offer a separate single precision route.
Use numeric 0 or 1 for flags. Input uncertainties are standard uncertainties, not variances.
For complex uncertainty results, the variance columns are real variance,
imaginary variance and covariance, after the real and imaginary value columns.

## Accuracy

The XLL uses the C library for each numeric result.
The harness compares result bits with the C library and replays the generated fixtures.
The examples print 12 significant digits; cells retain binary64 precision.
See the [validation report](validation-report.md) and the function method pages for measured error.
Fast Lomb-Scargle uses an approximation. Use the direct function to check a result.

## Release notes

The XLL is not published. It has 49 registered functions.
This page includes checked calls for all registered functions.
The add-in is never signed.

## Help

Check the input units and limits above first.
For the C interface, see [C API](c-api.md).
For the Office.js route, see [Excel add-in](excel.md).
For function meanings, see [the function guide](pages/functions.md).
Use the project issue tracker to report a reproducible input and the Excel error.

## Technical notes

### Build

Run from the repository root. Install mingw-w64, the Rust `x86_64-pc-windows-gnu`
target, Wine, clang-tidy and cppcheck, plus the tools required by the full gate.
Run the offline build and tests:

```sh
tools/gate.sh
```

The gate builds the Windows C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-spectral-est-capi
```

It links `excel-xll/src/xll.c` against that library with mingw-w64 and `-static-libgcc`.
The output is `target/xll/ricemath_spectral_est.xll`.
The gate finishes with `GATE GREEN` when all checks pass.

### The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations of the public
Excel C API interoperability facts. No Microsoft SDK file is in the tree or fetched.
The declarations use the public reference as recorded in the provenance register.
Compile-time size checks pin `XLOPER12` to 32 bytes, its value union to 24 bytes,
and the type word to offset 24 on 64-bit Windows.
The harness supplies the Excel callback and checks the registration names and signatures.

### Lint and tests

The gate uses gcc with C11, `-O2`, `-Wall`, `-Wextra`, `-Wpedantic`, `-Werror`,
`-Wconversion`, `-Wsign-conversion`, `-Wshadow`, `-Wstrict-prototypes`,
`-Wmissing-prototypes`, `-Wcast-qual`, `-Wcast-align`, `-Wformat=2`, `-Wundef`,
`-Wnull-dereference`, `-Wdouble-promotion` and `-Wvla`.
It runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck with
`--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1`.
A local exception uses `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.
The harness includes its replay and document test units with documented include exceptions.

The gate creates the Wine prefix in `target/xll/wine` and uses
`WINEDLLOVERRIDES="mscoree,mshtml="` and `WINEDEBUG=-all`.
Its equivalent harness call from the repository root is:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_spectral_est.xll target/xll/fixture_results.tsv tests/fixtures
```

The document check reads this page relative to that working folder.
It calls the exported UDFs for each formula and compares the next printed line.
It prints the line number and both lines when they differ.
It also requires a function section for every registered Excel name.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

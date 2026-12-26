<!-- user-page -->
# RiceMath.SpectralEst for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)

This library finds which frequencies are in a signal and how much power each one has.
It works on evenly timed samples and on unevenly timed samples.
Each function that takes measured samples can also return the uncertainty of each result.

The assembly `RiceMath.SpectralEst` targets `net10.0`. It calls the C library
`ricemath_spectral_est_capi` with source-generated P/Invoke. It has no other package.

## Install

Until then, build it from the source. The package is not on NuGet yet. These steps work today:

1. Build the C library:

   ```text
   cargo build --release -p ricemath-spectral-est-capi
   ```

2. Build the assembly:

   ```text
   dotnet build csharp/src/RiceMath.SpectralEst.csproj
   ```

3. In your project, add a reference to the assembly project:

   ```text
   dotnet add reference csharp/src/RiceMath.SpectralEst.csproj
   ```

4. Set the environment variable `RICEMATH_SPECTRAL_EST_LIB` to the path of the C library file in `target/release/`.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.SpectralEst
```

The package will hold the C library for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64,
win-x64 and win-arm64. Then you need no other library.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_SPECTRAL_EST_LIB`.
2. The library of the package, in `runtimes/<rid>/native/`.
3. The system library search path.

When none works, the error names the variable and the expected file name:
`libricemath_spectral_est_capi.so` (Linux), `libricemath_spectral_est_capi.dylib` (macOS) or
`ricemath_spectral_est_capi.dll` (Windows).

## Example

```csharp
using System;
using RiceMath.SpectralEst;

double[] window = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4);
Console.WriteLine(string.Join(" ", window));
```

Output:

```text
0 0.5 1 0.5
```

## Errors

A failed call throws `SpectralEstException`. It has `Kind` (an `ErrorKind`: `InvalidInput`, `Length`,
`Overflow`, `NullPointer` or `Internal`), `Argument` (the name of the argument) and `Reason`.
The numeric status of the C library never reaches your code. The process keeps running.

```csharp
try
{
    SpectralEst.Polar(new Complex(0, 0), new ComplexVariance(0, 0, 0));
}
catch (SpectralEstException e)
{
    Console.WriteLine(e.Message);
}
```

Output:

```text
InvalidInput: value: is zero within its uncertainty
```

## Conventions

- Each function has a `double` form. The `float` form has the same name and takes `float`.
  When a function has no `float` input, the `float` form ends in `F`: `CosineWindowF`, `FastScratchLenF`.
- Slices are `ReadOnlySpan<double>` or `ReadOnlySpan<float>`.
- A `std_dev` array has one value for all samples, or one for each sample, in the unit of the samples.
  A function that takes it has the plain name with `U` at the end, as in the Python and WebAssembly packages.
- Results are arrays, or `readonly record struct` values such as `Polar`, `ToneResult` and `Complex`.
- No function of the C library takes a callback, so there is no delegate.
- The functions `welch_new`, `welch_push` and `welch_finish` have no method of that name.
  The class `WelchStream` (and `WelchStreamF` for `float`) offers them as its constructor, `Push` and `Finish`,
  because a stream keeps its samples in managed memory.

## Functions

| Method | Inputs | Result and units |
| --- | --- | --- |
| `CosineWindow` | `Window`, `Symmetry`, length | Dimensionless window values. |
| `Kaiser` | `beta`, length | Dimensionless window values. |
| `Dpss` | `halfBandwidth` (`n*W`), `count`, length | Unit-energy tapers and their band concentration (0 to 1). |
| `CoherentGain` | window | Mean window value. |
| `NoiseBandwidth` | window | Equivalent noise bandwidth in bins. |
| `Polar` | complex value, its variance | Amplitude, phase in radians, and their standard uncertainties. Zero within its uncertainty is an error. |
| `Welch` | samples, rate, window, overlap, `Detrend`, `Scaling` | One-sided power. Density is sample units squared per rate unit. Spectrum is sample units squared. |
| `WelchU` | `Welch` inputs and `stdDev` | Power, standard uncertainty, noise bias and degrees of freedom. |
| `WelchStream` | the settings of `Welch`; `Push` blocks; `Finish` | The same power as `Welch` on all samples. |
| `Stft` | samples, window, hop in samples | Complex frames, each with `n/2 + 1` bins. |
| `StftU` | `Stft` inputs and `stdDev` | Frames and the complex variance of each bin. |
| `Istft` | complex frames, window, hop | Real samples by overlap-add. |
| `AnalyticSignal` | real samples | Complex analytic samples, in sample units. |
| `AnalyticSignalU` | samples and `stdDev` | The same values and the complex variance of each. |
| `Multitaper` | samples, rate, `halfBandwidth`, `taperCount` | Equal-weight one-sided power density. |
| `MultitaperAdaptive` | the same inputs | Adaptive one-sided power density. |
| `MultitaperFTest` | the same inputs, at least two tapers | Dimensionless F statistic of a line at each bin. |
| `MultitaperU` | the same inputs, `stdDev`, `Weighting` | Power, standard uncertainty, noise bias and degrees of freedom. |
| `LombScargle` | times, values, `stdDev`, frequencies, terms, `fitMean` | Dimensionless normalized power. Frequencies are cycles per time unit. |
| `LombScargleFast` | the same inputs, evenly spaced frequencies | The same normalization, fast approximation. |
| `LombScargleU` | the same inputs | Power, standard uncertainty and bias. |
| `FastScratchLen` | frequency count, terms, `fitMean` | Number of doubles of scratch that the fast method needs. |
| `FalseAlarmProbability` | power, samples, terms, `fitMean` | Dimensionless probability. |
| `ToneFrequency` | complex samples | Frequency in cycles per sample. |
| `ToneFrequencyU` | complex samples, complex `stdDev` | Frequency and standard uncertainty in cycles per sample. |
| `Naff` | complex samples, count | Frequencies in cycles per sample, strongest first. |
| `Periodogram` | x, rate, window, detrend, scaling | The power spectrum of one short record, with no averaging. |
| `CrossSpectrum` | x, y, rate, window, overlap, detrend, scaling | The power that two signals share at each frequency, with their phase. |
| `Coherence` | x, y, rate, window, overlap, detrend, scaling | How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1. |
| `TransferH1` | x, y, rate, window, overlap, detrend, scaling | The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output. |
| `TransferH2` | x, y, rate, window, overlap, detrend, scaling | The same system estimate, best when noise is in the input. |
| `CrossSpectrumScratchLen` | n | How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows. |
| `StructureFunction` | t, y, std_dev, lag_edges, estimator | Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order. |
| `InterpolatedCrossCorrelation` | t_a, a, t_b, b, lags, mode, min_pairs | For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`. |
| `DiscreteCorrelation` | t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges | Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products. |
| `ExcessVariance` | y, std_dev | Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2). |
| `CorrelationInterval` | r, pairs | None |
| `DrwCovariance` | lag, std_dev, tau | The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`. |
| `DrwStructureFunction` | lag, std_dev, tau | The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0. |
| `DrwPower` | frequency, std_dev, tau | The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty. |
| `BendingPowerLaw` | frequency, amplitude, knee_frequency, slope_low, slope_high | `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum. |
| `BrokenPowerLaw` | frequency, amplitude, knee_frequency, slope_low, slope_high | `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum. |
| `DrwLogLikelihood` | t, y, std_dev, mean, walk_std_dev, tau | The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample. |
| `DrwFitMean` | t, y, std_dev, walk_std_dev, tau | The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time. |
| `DrwSimulate` | t, std_dev, mean, walk_std_dev, tau, seed | One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise. |

### periodogram

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** `double[] Periodogram(ReadOnlySpan<double> x, double rate, ReadOnlySpan<double> window, Detrend detrend, Scaling scaling)`. The `float` form has the same name with `float` types.

**Inputs and units:** `x`: real samples, any unit U; `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `detrend`: `Detrend.None` or `Detrend.Constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The power values, `floor(length(window) / 2) + 1` of them, from 0 to the Nyquist frequency.

**It fails when:** the length of `x` differs from the window, `rate` is not above 0, a value is not finite, or an option is wrong. It throws `SpectralEstException` (see Errors).

### cross_spectrum

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** `Complex[] CrossSpectrum(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double rate, ReadOnlySpan<double> window, int overlap, Detrend detrend, Scaling scaling)`. The `float` form has the same name with `float` types.

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.None` or `Detrend.Constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The complex cross power `mean(conj(X) * Y)`, `floor(length(window) / 2) + 1` bins. A `y` that lags `x` has a negative phase.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### coherence

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** `double[] Coherence(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double rate, ReadOnlySpan<double> window, int overlap, Detrend detrend, Scaling scaling)`. The `float` form has the same name with `float` types.

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.None` or `Detrend.Constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** Real values from 0 to 1, with no unit, one for each bin. A bin with zero power gives 0.

**It fails when:** fewer than two segments fit (one segment always gives 1), or for a reason of `cross_spectrum`. It throws `SpectralEstException` (see Errors).

### transfer_h1

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** `Complex[] TransferH1(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double rate, ReadOnlySpan<double> window, int overlap, Detrend detrend, Scaling scaling)`. The `float` form has the same name with `float` types.

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.None` or `Detrend.Constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The complex transfer function `Pxy / Pxx`, in unit of `y` per unit of `x`. A bin with `Pxx = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### transfer_h2

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** `Complex[] TransferH2(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double rate, ReadOnlySpan<double> window, int overlap, Detrend detrend, Scaling scaling)`. The `float` form has the same name with `float` types.

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.None` or `Detrend.Constant`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The complex transfer function `Pyy / Pyx`, in unit of `y` per unit of `x`. A bin with `Pxy = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### cross_spectrum_scratch_len

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** `int CrossSpectrumScratchLen(int n)`. The `float` form has the same name with `float` types.

**Inputs and units:** `n`: segment length, a whole number.

**Result:** The number of work values that the cross spectrum functions need for a segment of length `n`: `2 n` for double precision.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### structure_function

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Call:** `StructureFunction<double> StructureFunction(ReadOnlySpan<double> t, ReadOnlySpan<double> y, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> lagEdges, StructureEstimator estimator)`. The `float` form has the same name with `float` types.

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `lag_edges`: lag bin edges in the time unit, finite, 0 or more, strictly increasing; m + 1 edges give m bins; `estimator`: `root_mean_square` or `mean_absolute`.

**Result:** The squared structure function of each lag bin, in the unit of `y` squared (noise taken out; it can be negative), and the number of pairs of each bin. A bin with no pair gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### interpolated_cross_correlation

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Call:** `InterpolatedCorrelation<double> InterpolatedCrossCorrelation(ReadOnlySpan<double> tA, ReadOnlySpan<double> a, ReadOnlySpan<double> tB, ReadOnlySpan<double> b, ReadOnlySpan<double> lags, Interpolate mode, int minPairs)`. The `float` form has the same name with `float` types.

**Inputs and units:** `t_a`: times of series a; `a`: samples of series a; `t_b`: times of series b; `b`: samples of series b; `lags`: lags in the time unit; `mode`: `first`, `second` or `both`; `min_pairs`: least number of pairs for a lag, 3 or more.

**Result:** The correlation at each lag (no unit, -1 to 1) and the number of pairs. A positive lag means that `b` follows `a`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### discrete_correlation

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Call:** `DiscreteCorrelation<double> DiscreteCorrelation(ReadOnlySpan<double> tA, ReadOnlySpan<double> a, ReadOnlySpan<double> stdDevA, ReadOnlySpan<double> tB, ReadOnlySpan<double> b, ReadOnlySpan<double> stdDevB, ReadOnlySpan<double> lagEdges)`. The `float` form has the same name with `float` types.

**Inputs and units:** `t_a`: times of series a; `a`: samples of series a; `std_dev_a`: errors of a; `t_b`: times of series b; `b`: samples of series b; `std_dev_b`: errors of b; `lag_edges`: lag bin edges in the time unit, finite, 0 or more, strictly increasing; m + 1 edges give m bins.

**Result:** The correlation of each lag bin (no unit), its standard error and the number of pairs.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### excess_variance

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).

**Call:** `ExcessVariance<double> ExcessVariance(ReadOnlySpan<double> y, ReadOnlySpan<double> stdDev)`. The `float` form has the same name with `float` types.

**Inputs and units:** `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more.

**Result:** The mean, the variance, the noise variance, the excess variance (unit of `y` squared), the normalized excess variance with its error, and the fractional variability with its error. The fractional variability is missing when the excess variance is not above 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### correlation_interval

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** `CorrelationInterval<double> CorrelationInterval(double r, int pairs)`. The `float` form has the same name with `float` types.

**Inputs and units:** `r`: correlation coefficient, finite, with |r| below 1; `pairs`: number of pairs, 4 or more.

**Result:** The lower error and the upper error of `r`, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_covariance

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** `double DrwCovariance(double lag, double stdDev, double tau)`. The `float` form has the same name with `float` types.

**Inputs and units:** `lag`: lag, 0 or more, in the time unit of `tau`; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit.

**Result:** The covariance `std_dev^2 exp(-lag / tau)`, in the unit of `y` squared.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_structure_function

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** `double DrwStructureFunction(double lag, double stdDev, double tau)`. The `float` form has the same name with `float` types.

**Inputs and units:** `lag`: lag, 0 or more, in the time unit of `tau`; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit.

**Result:** The structure function of the walk at `lag`, in the unit of `y`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_power

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** `double DrwPower(double frequency, double stdDev, double tau)`. The `float` form has the same name with `float` types.

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit.

**Result:** The power spectrum of the walk at `frequency`, in the unit of `y` squared times the time unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### bending_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `double BendingPowerLaw(double frequency, double amplitude, double kneeFrequency, double slopeLow, double slopeHigh)`. The `float` form has the same name with `float` types.

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law; `knee_frequency`: knee or break frequency, above 0; `slope_low`: slope below the knee; `slope_high`: slope above the knee.

**Result:** The bending power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### broken_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `double BrokenPowerLaw(double frequency, double amplitude, double kneeFrequency, double slopeLow, double slopeHigh)`. The `float` form has the same name with `float` types.

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law; `knee_frequency`: knee or break frequency, above 0; `slope_low`: slope below the knee; `slope_high`: slope above the knee.

**Result:** The broken power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_log_likelihood

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Call:** `double DrwLogLikelihood(ReadOnlySpan<double> t, ReadOnlySpan<double> y, ReadOnlySpan<double> stdDev, double mean, double walkStdDev, double tau)`. The `float` form has the same name with `float` types.

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `mean`: mean of the light curve, in the unit of `y`; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit.

**Result:** The log-likelihood of the light curve, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_fit_mean

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Call:** `DrwMean<double> DrwFitMean(ReadOnlySpan<double> t, ReadOnlySpan<double> y, ReadOnlySpan<double> stdDev, double walkStdDev, double tau)`. The `float` form has the same name with `float` types.

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit.

**Result:** The best constant mean, its standard error and the log-likelihood.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_simulate

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Call:** `double[] DrwSimulate(ReadOnlySpan<double> t, ReadOnlySpan<double> stdDev, double mean, double walkStdDev, double tau, ulong seed)`. The `float` form has the same name with `float` types.

**Inputs and units:** `t`: times, finite, in one time unit; `std_dev`: standard deviation of each sample, 0 or more; `mean`: mean of the light curve, in the unit of `y`; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit; `seed`: whole number, 0 to 2^53; the same seed gives the same values.

**Result:** One simulated light curve at the times `t`; the same seed gives the same values.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### Example of the new functions

```csharp
double[] w = { 1, 1, 1, 1 };
Console.WriteLine(string.Join(", ", SpectralEst.Periodogram(new double[] { 1, 1, 1, 1 }, 2.0, w, Detrend.None, Scaling.Density)));
Console.WriteLine(SpectralEst.CrossSpectrumScratchLen(8));
Console.WriteLine(SpectralEst.DrwCovariance(0.0, 1.0, 4.0));
```

```text
2, 0, 0
16
1
```

## F# and Visual Basic

F#:

```fsharp
open RiceMath.SpectralEst

let window = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4)
printfn "%A" window
```

Visual Basic:

```vb
Imports RiceMath.SpectralEst

Module Demo
    Sub Main()
        Dim window = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4)
        Console.WriteLine(String.Join(" ", window))
    End Sub
End Module
```

## Release notes

Version 0.1.0 adds the C# assembly. It has both precisions, sample uncertainty and streaming Welch.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/csharp)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

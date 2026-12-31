<!-- user-page -->
# ricemath-spectral-est for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

This library finds which frequencies are in a signal and how much power each one has.
It works on evenly timed samples and on unevenly timed samples.
Each function that takes measured samples can also return the uncertainty of each result.

This page is for VB.NET on .NET 10 or newer. Visual Basic has no second wrapper.
Your program calls the assembly `RiceMath.SpectralEst` of the [C# and .NET page](../csharp/README.md).
That assembly calls the C library `ricemath_spectral_est_capi`.
VBA in Office is not covered. For Excel, use the [Excel page](../docs/excel.md).

## Install

```text
dotnet add package RiceMath.SpectralEst --version 0.1.0
```

If the registry does not have this version, build it from the source:

1. Build the C library:

   ```text
   cargo build --release -p ricemath-spectral-est-capi
   ```

2. In your `.vbproj` file, add a reference to the C# project:

   ```xml
   <ItemGroup>
     <ProjectReference Include="csharp/src/RiceMath.SpectralEst.csproj" />
   </ItemGroup>
   ```

   Use the path from your project to the source folder of this library.

3. Set the environment variable `RICEMATH_SPECTRAL_EST_LIB` to the path of the C library file in `target/release/`:
   `libricemath_spectral_est_capi.so` (Linux), `libricemath_spectral_est_capi.dylib` (macOS) or
   `ricemath_spectral_est_capi.dll` (Windows).

## Example

The names of the assembly are `Window`, `Symmetry` and `SpectralEst`. Visual Basic does not care about case,
so do not name a variable `window`. It hides the type `Window`.

```vb
Imports System
Imports RiceMath.SpectralEst

Module Program
    Sub Main()
        Dim weights As Double() = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4)
        Console.WriteLine(String.Join(" ", weights))
    End Sub
End Module
```

Output:

```text
0 0.5 1 0.5
```

## Errors

A failed call throws `SpectralEstException`. It has `Kind` (an `ErrorKind`: `InvalidInput`, `Length`,
`Overflow`, `NullPointer` or `Internal`), `Argument` (the name of the argument) and `Reason`.
The process keeps running.

```vb
Imports System
Imports RiceMath.SpectralEst

Module Program
    Sub Main()
        Try
            SpectralEst.Polar(New Complex(0, 0), New ComplexVariance(0, 0, 0))
        Catch e As SpectralEstException
            Console.WriteLine(e.Kind.ToString())
            Console.WriteLine(e.Argument)
            Console.WriteLine(e.Message)
        End Try
    End Sub
End Module
```

Output:

```text
InvalidInput
value
InvalidInput: value: is zero within its uncertainty
```

## Results with a standard deviation

A function with `U` at the end of its name takes the standard deviation of the samples.
`stdDev` has one value for all samples, or one value for each sample, in the unit of the samples.
The result has the power, `UncertaintyStdDev` (the standard uncertainty of each power value),
`Bias` (the noise bias of each value) and `DegreesOfFreedom`.
The power is the same as the power of the function without `U`.

```vb
Imports System
Imports System.Globalization
Imports RiceMath.SpectralEst

Module Program
    Sub Main()
        Dim samples As Double() = {1, 2, 3, 4, 3, 2, 1, 0}
        Dim weights As Double() = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4)
        Dim result As PowerUncertainty = SpectralEst.WelchU(samples, New Double() {0.1}, 8.0, weights, 2, Detrend.Constant, Scaling.Density)
        Console.WriteLine(result.Power.Length)
        Console.WriteLine(result.Power(0).ToString("F4", CultureInfo.InvariantCulture))
        Console.WriteLine(result.UncertaintyStdDev(0).ToString("F4", CultureInfo.InvariantCulture))
    End Sub
End Module
```

Output:

```text
3
0.0556
0.0056
```

## Conventions

- Each function has a `Double` form. The `Single` form has the same name and takes `Single`.
  When a function has no `Single` input, the `Single` form ends in `F`: `CosineWindowF`, `FastScratchLenF`.
- An array of `Double` or `Single` goes to each parameter that takes samples.
- Results are arrays, or structures such as `Polar`, `ToneResult` and `Complex`.
- The functions `welch_new`, `welch_push` and `welch_finish` have no method of that name.
  The class `WelchStream` (and `WelchStreamF` for `Single`) offers them as its constructor, `Push` and `Finish`.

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
| `CrossSpectrumScratchLen` | n | How many `scratch` entries the cross spectrum functions need for segments of length `n`: `2n` for `Double`, `6n` for `Single`. |
| `StructureFunction` | t, y, stdDev, lagEdges, estimator | How much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order. |
| `InterpolatedCrossCorrelation` | tA, a, tB, b, lags, mode, minPairs | For each lag, how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`. |
| `DiscreteCorrelation` | tA, a, stdDevA, tB, b, stdDevB, lagEdges | The correlation of two uneven series without interpolation. Each pair of samples falls in a lag bin. |
| `ExcessVariance` | y, stdDev | How much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var`. |
| `CorrelationInterval` | r, pairs | The lower error and the upper error of a correlation coefficient, with no unit. |
| `DrwCovariance` | lag, stdDev, tau | The covariance `sigma^2 exp(-abs(lag) / tau)` of the damped random walk at a lag. |
| `DrwStructureFunction` | lag, stdDev, tau | The structure function `sqrt(2) sigma sqrt(1 - exp(-abs(lag) / tau))`. At lag 0 it is 0. |
| `DrwPower` | frequency, stdDev, tau | The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`. |
| `BendingPowerLaw` | frequency, amplitude, kneeFrequency, slopeLow, slopeHigh | The bending power law. At the bend it is `amplitude / 2`. A positive slope is a falling spectrum. |
| `BrokenPowerLaw` | frequency, amplitude, kneeFrequency, slopeLow, slopeHigh | The broken power law: a straight line in a log plot, with a break at the knee. |
| `DrwLogLikelihood` | t, y, stdDev, mean, walkStdDev, tau | The natural logarithm of the Gaussian likelihood of samples at uneven times, in O(n) time. |
| `DrwFitMean` | t, y, stdDev, walkStdDev, tau | The best constant mean for a given walk, its standard error and the log-likelihood there. |
| `DrwSimulate` | t, stdDev, mean, walkStdDev, tau, seed | One light curve of the walk at the given times. The same seed gives the same numbers in each language. |

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- user-page -->
# RiceMath.SpectralEst for C# and .NET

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

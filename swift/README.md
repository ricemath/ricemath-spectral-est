<!-- user-page -->
# ricemath-spectral-est for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

This package calls the C library of this project from Swift 6 on Linux. It finds the spectrum of a signal: windows, Welch, short-time Fourier transform, multitaper, Lomb-Scargle for uneven samples, tone frequency, light-curve statistics and damped random walk models. Each function has a `Double` form and a `Float` form, and most have a form that gives the uncertainty of each result.

The parts for iPhone and Mac are not in this release. This release is for Linux only.

## Install

The package is not on a package index. Build the C library, then add the `swift/` folder of this repository as a path dependency. You need Swift 6 or later.

1. Build the C library:

   ```text
   cargo build --release -p ricemath-spectral-est-capi
   ```

2. In the `Package.swift` of your program, add the folder `swift/` as a path dependency:

   ```swift
   dependencies: [.package(path: "../ricemath-spectral-est/swift")],
   targets: [
       .executableTarget(
           name: "YourProgram",
           dependencies: [.product(name: "RiceMathSpectralEst", package: "swift")]
       )
   ]
   ```

3. Build and run. Tell the linker where the C library is:

   ```text
   swift run -Xlinker -L -Xlinker ../ricemath-spectral-est/target/release -Xlinker -rpath -Xlinker ../ricemath-spectral-est/target/release
   ```

Write `import RiceMathSpectralEst` in your source file.

## Example

This program makes a sine wave, finds its power spectrum, finds the standard deviation of the result and shows an error. It is the program `RiceMathSpectralEstExample` of the package. The gate runs it and compares its output with this page.

```swift
import Foundation
import RiceMathSpectralEst

// A sine wave of 1 Hz, sampled at 8 Hz, with an amplitude of 2 volts.
let rate = 8.0
let samples = (0..<64).map { 2.0 * sin(2.0 * Double.pi * 1.0 * Double($0) / rate) }

do {
    let window = try cosineWindow(window: .hann, symmetry: .periodic, length: 16)
    let power = try welch(x: samples, rate: rate, window: window, overlap: 8)
    let peak = power.indices.max { power[$0] < power[$1] }!
    print("bins: \(power.count)")
    print(String(format: "peak at %.2f Hz: %.3f V^2/Hz", Double(peak) * rate / 16.0, power[peak]))

    // A result with a standard deviation: each sample is known to 0.1 V.
    let result = try welchU(x: samples, stdDev: [0.1], rate: rate, window: window, overlap: 8)
    print(String(format: "power %.3f, standard deviation %.4f, bias %.4f, degrees of freedom %.1f",
        result.power[peak], result.uncertaintyStdDev[peak], result.bias[peak], result.degreesOfFreedom[peak]))

    // An error: the window is empty.
    _ = try welch(x: samples, rate: rate, window: [])
} catch let error as SpectralEstError {
    print("error: kind \(error.kind), argument \(error.argument), reason \(error.reason)")
} catch {
    print("unexpected error: \(error)")
}
```

The output:

```text
bins: 9
peak at 1.00 Hz: 2.667 V^2/Hz
power 2.667, standard deviation 0.0495, bias 0.0025, degrees of freedom 13.4
error: kind invalidInput, argument window, reason length must be in 1..=u32::MAX
```

## Arrays, units and names

Each function takes `[Double]` or `[Float]` arrays. The `Float` form has the same name with `Float` arguments. When a function has no `Float` argument, the `Float` form ends in `F`, for example `cosineWindowF`.
A function that takes measured samples has a form with `U` at the end (for example `welchU`). It also takes the standard deviation of each sample, and it gives the uncertainty of each output.
A function with one result gives that result. A function with more than one result gives a value with named fields. Read each field by its name, for example `result.power`.
Some arguments have a default: `overlap` is 0, `detrend` is `.none`, `scaling` is `.density`, `symmetry` is `.periodic`, `weighting` is `.equal`, `terms` is 1 and `fitMean` is true. Use the argument names to skip an argument.
A complex number is `Complex<Double>` or `Complex<Float>` with the fields `re` and `im`.

## Errors

A bad input throws `SpectralEstError`. Read `kind`, `argument` and `reason`. The kind is one of `.invalidInput`, `.length`, `.overflow`, `.nullPointer` or `.internalError`. The process does not stop, and the next call works.

```swift
do {
    _ = try welch(x: samples, rate: 8.0, window: [])
} catch let error as SpectralEstError {
    print(error.kind, error.argument, error.reason)
}
```

An output of length 0 is also an error: for example `kaiser(beta: 1.0, length: 0)` throws the kind `.length`.

## Uncertainty

A function with `U` at the end takes the standard deviation of the samples `stdDev` (one number for all samples, or one for each sample, in the unit of the samples). It gives the value and its uncertainty. For `welchU` the result has these fields:

- `power`: the power of each bin.
- `uncertaintyStdDev`: the standard deviation of the power of each bin, in the unit of the power.
- `bias`: the power that the noise alone gives. The library does not subtract it. Subtract it when you need the power of the signal only.
- `degreesOfFreedom`: the degrees of freedom of the estimate of each bin.

In the example, the line that starts with `power` shows one bin of this result. The functions `drwCovarianceU`, `drwStructureFunctionU` and `drwPowerU` give an array of two numbers: the value and its standard deviation.

## Threads

The functions are safe to call from many threads. Each call uses its own memory. The tests call `welch` from four threads at the same time.

## Functions

The table has one line for each function. The `Float` form and the uncertain form share the line of the function. U is the unit of the samples. The C library has no `bulk` or `batch` call.
The C functions `welch_new`, `welch_push` and `welch_finish` (and their `Float` forms) keep a state between calls. They are not in this release: use `welch` on the whole series. They are lines in `swift/not-in-this-package.tsv`.

<!-- functions:begin (written by tools/gen_swift.py) -->

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `cosineWindow`, `cosineWindowF` | `window`: the window shape; `symmetry`: symmetric or periodic; `length`: the number of samples | `[Double]`: the window values The `Float` form takes and gives `Float`. |
| `polar` | `value`: the complex value; `variance`: the variance of the value | `Polar`: the amplitude and the phase in radians The `Float` form takes and gives `Float`. |
| `kaiser` | `beta`: the shape number; `length`: the number of samples | `[Double]`: the window values The `Float` form takes and gives `Float`. |
| `coherentGain` | `window`: the window values | `Double`: the mean of the window The `Float` form takes and gives `Float`. |
| `noiseBandwidth` | `window`: the window values | `Double`: the noise bandwidth in bins The `Float` form takes and gives `Float`. |
| `dpss` | `halfBandwidth`: the time-half-bandwidth product (no unit); `count`: the number of tapers; `length`: the number of samples of each taper | `DpssOutput`: the tapers and their energy ratios The `Float` form takes and gives `Float`. |
| `welch`, `welchU` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density (U squared per hertz) or spectrum (U squared); `stdDev`: one standard deviation, or one for each sample, in U | `[Double]`: the power of each bin The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `stft`, `stftU` | `x`: the samples, in any unit U; `window`: the frame window; `hop`: the step between frames in samples; `stdDev`: one standard deviation, or one for each sample, in U | `StftOutput`: the frames; each has length/2+1 values in U The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `istft` | `x`: the frames, each with length/2+1 values; `window`: the frame window; `hop`: the step between frames in samples | `IstftOutput`: the samples, in the unit of the values of x The `Float` form takes and gives `Float`. |
| `analyticSignal`, `analyticSignalU` | `x`: the samples; `stdDev`: one standard deviation, or one for each sample, in U | `[Complex]`: the complex samples The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `multitaper`, `multitaperU` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `halfBandwidth`: the time-half-bandwidth product; `taperCount`: the number of tapers; `stdDev`: one standard deviation, or one for each sample, in U; `weighting`: equal or adaptive | `[Double]`: the power in U squared per hertz The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `multitaperAdaptive` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `halfBandwidth`: the time-half-bandwidth product; `taperCount`: the number of tapers | `[Double]`: the power in U squared per hertz The `Float` form takes and gives `Float`. |
| `multitaperFTest` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `halfBandwidth`: the time-half-bandwidth product; `taperCount`: the number of tapers | `[Double]`: the F value of each bin The `Float` form takes and gives `Float`. |
| `lombScargle`, `lombScargleU` | `t`: the times in seconds; `y`: the values, in any unit U; `stdDev`: one standard deviation, or one for each sample, in U; `frequencies`: the frequencies in hertz; `terms`: the number of harmonics; `fitMean`: true to fit a mean | `[Double]`: the power at each frequency The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `fastScratchLen`, `fastScratchLenF` | `count`: the number of frequencies; `terms`: the number of harmonics; `fitMean`: true to fit a mean | `Int`: the length in numbers The `Float` form takes and gives `Float`. |
| `lombScargleFast` | `t`: the times in seconds; `y`: the values, in any unit U; `stdDev`: one standard deviation, or one for each sample, in U; `frequencies`: the frequencies in hertz; `terms`: the number of harmonics; `fitMean`: true to fit a mean | `[Double]`: the power at each frequency The `Float` form takes and gives `Float`. |
| `falseAlarmProbability` | `power`: the power; `samples`: the number of samples; `terms`: the number of harmonics; `fitMean`: true if a mean was fitted | `Double`: a probability from 0 to 1 The `Float` form takes and gives `Float`. |
| `toneFrequency`, `toneFrequencyU` | `x`: the complex samples, in any unit U; `stdDev`: one standard deviation, or one for each sample, in U | `Double`: the frequency in cycles per sample The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `naff` | `x`: the complex samples, in any unit U; `count`: the number of tones | `[Double]`: the frequencies in cycles per sample The `Float` form takes and gives `Float`. |
| `periodogram` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `window`: the window; `detrend`: none or constant; `scaling`: density (U squared per hertz) or spectrum (U squared) | `[Double]`: the power of each bin The `Float` form takes and gives `Float`. |
| `crossSpectrum` | `x`: the first samples, in any unit U; `y`: the second samples, in any unit V, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density (U times V per hertz) or spectrum (U times V) | `CrossSpectrumOutput`: the complex cross power of each bin The `Float` form takes and gives `Float`. |
| `transferH1` | `x`: the input samples; `y`: the output samples, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum | `TransferH1Output`: the complex gain of each bin The `Float` form takes and gives `Float`. |
| `transferH2` | `x`: the input samples; `y`: the output samples, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum | `TransferH2Output`: the complex gain of each bin The `Float` form takes and gives `Float`. |
| `coherence` | `x`: the first samples; `y`: the second samples, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum | `CoherenceOutput`: the coherence of each bin The `Float` form takes and gives `Float`. |
| `crossSpectrumScratchLen`, `crossSpectrumScratchLenF` | `n`: the window length in samples | `Int`: the length in numbers The `Float` form takes and gives `Float`. |
| `excessVariance` | `y`: the samples, at least 2, with a mean that is not 0; `stdDev`: the error of each sample, one for each sample | `[Double]`: the mean, variance, noise variance, excess variance and the normalized forms The `Float` form takes and gives `Float`. |
| `structureFunction` | `t`: the times, in any time unit; `y`: the samples; `stdDev`: the error of each sample; `lagEdges`: the edges of the lag bins, at least 2, strictly increasing, 0 or more, in the time unit; `estimator`: the way to sum the pairs | `StructureFunctionOutput`: the squared structure function of each bin and the pair counts The `Float` form takes and gives `Float`. |
| `interpolatedCrossCorrelation` | `tA`: the times of the first curve, strictly increasing; `a`: the first curve; `tB`: the times of the second curve, strictly increasing; `b`: the second curve; `lags`: the lags, in the time unit; `mode`: which curve to interpolate; `minPairs`: the least number of pairs for a lag, 3 or more | `InterpolatedCrossCorrelationOutput`: the correlation at each lag and the pair counts The `Float` form takes and gives `Float`. |
| `discreteCorrelation` | `tA`: the times of the first curve; `a`: the first curve; `stdDevA`: the error of each sample of the first curve; `tB`: the times of the second curve; `b`: the second curve; `stdDevB`: the error of each sample of the second curve; `lagEdges`: the edges of the lag bins, at least 2, strictly increasing, in the time unit | `DiscreteCorrelationOutput`: the correlation of each bin, its standard error and the pair counts The `Float` form takes and gives `Float`. |
| `correlationInterval` | `r`: the coefficient, finite, with an absolute value below 1; `pairs`: the number of pairs, 4 or more | `[Double]`: the lower and upper error The `Float` form takes and gives `Float`. |
| `drwCovariance`, `drwCovarianceU` | `x`: the lag, or the frequency for the power, in one time unit; `stdDev`: the long-term standard deviation of the walk; `tau`: the damping time; `stdDevU`: Double; `tauU`: Double | `Double`: the value The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `drwStructureFunction`, `drwStructureFunctionU` | `x`: the lag, or the frequency for the power, in one time unit; `stdDev`: the long-term standard deviation of the walk; `tau`: the damping time; `stdDevU`: Double; `tauU`: Double | `Double`: the value The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `drwPower`, `drwPowerU` | `x`: the lag, or the frequency for the power, in one time unit; `stdDev`: the long-term standard deviation of the walk; `tau`: the damping time; `stdDevU`: Double; `tauU`: Double | `Double`: the value The `U` form also gives the standard deviation and the note on each value. The `Float` form takes and gives `Float`. |
| `bendingPowerLaw` | `frequency`: the frequency; `amplitude`: the amplitude; `kneeFrequency`: the bend or break frequency, in the unit of frequency; `slopeLow`: the slope below the knee; `slopeHigh`: the slope above the knee | `Double`: the value The `Float` form takes and gives `Float`. |
| `brokenPowerLaw` | `frequency`: the frequency; `amplitude`: the amplitude; `kneeFrequency`: the bend or break frequency, in the unit of frequency; `slopeLow`: the slope below the knee; `slopeHigh`: the slope above the knee | `Double`: the value The `Float` form takes and gives `Float`. |
| `drwFromDrivingAmplitude` | `amplitude`: the driving amplitude; `tau`: the damping time | `[Double]`: the long-term standard deviation and the damping time The `Float` form takes and gives `Float`. |
| `drwFromSfInfinity` | `amplitude`: the structure function at infinite lag; `tau`: the damping time | `[Double]`: the long-term standard deviation and the damping time The `Float` form takes and gives `Float`. |
| `drwLogLikelihood` | `t`: the times, strictly increasing; `y`: the samples; `stdDev`: the error of each sample; `mean`: the mean of the walk; `walkStdDev`: the long-term standard deviation; `tau`: the damping time | `Double`: the log-likelihood, with no unit The `Float` form takes and gives `Float`. |
| `drwFitMean` | `t`: the times, strictly increasing; `y`: the samples; `stdDev`: the error of each sample; `walkStdDev`: the long-term standard deviation; `tau`: the damping time | `[Double]`: the mean, its standard error and the log-likelihood The `Float` form takes and gives `Float`. |
| `drwSimulate` | `t`: the times, strictly increasing; `stdDev`: the error that is added to each sample; `mean`: the mean of the walk; `walkStdDev`: the long-term standard deviation; `tau`: the damping time; `seed`: the seed, from 0 to 2^53 | `[Double]`: the samples The `Float` form takes and gives `Float`. |
| `welchNew`, `welchPush`, `welchFinish` | not in this release | Use `welch` on the whole series: the same power. |

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

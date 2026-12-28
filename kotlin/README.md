<!-- user-page -->
# ricemath-spectral-est for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

Spectrum estimation with stated statistics. The Kotlin package is a thin layer over the Java package. It has named and default arguments, and results with field names. It does no calculation. Each call goes to the Java class, which calls the C library.

It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build from the source folder with `javac` and `kotlinc`. You need a JDK 22 or later and `kotlinc`.

1. Build the C library:

   ```text
   cargo build --release -p ricemath-spectral-est-capi
   ```

2. Compile the Java classes:

   ```text
   javac --release 22 -d kotlin/target/java $(find java/src/main/java -name '*.java')
   ```

3. Compile the Kotlin package together with your program (here `YourProgram.kt`):

   ```text
   kotlinc -jvm-target 22 -cp kotlin/target/java -d kotlin/target/classes kotlin/src/main/kotlin YourProgram.kt
   ```

4. Start the program. The class path has the two class folders and `kotlin-stdlib.jar` of your Kotlin installation. The system property names the C library:

   ```text
   java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-est.lib=target/release/libricemath_spectral_est_capi.so -cp kotlin/target/classes:kotlin/target/java:/path/to/kotlin-stdlib.jar YourProgramKt
   ```

   On macOS the file ends in `.dylib`. On Windows the file is `ricemath_spectral_est_capi.dll` and the class path separator is `;`.

The package is in the Kotlin package `com.ricemath.spectralest.kotlin`. Write `import com.ricemath.spectralest.kotlin.*`.

## Example

The example makes a window and prints it.

```kotlin
import com.ricemath.spectralest.kotlin.*

fun main() {
    val window = cosineWindow(Window.HANN, Symmetry.SYMMETRIC, 4)
    println(window.joinToString(prefix = "[", postfix = "]"))
}
```

Output:

```text
[0.0, 0.75, 0.75, 0.0]
```

## Arrays, units and names

Each function takes `DoubleArray` or `FloatArray`. The `float` form has the same name with `Float` arguments. Some `float` forms end in `F`, for example `cosineWindowF`.
A function that takes measured samples has a form with `U` at the end (for example `welchU`). It also takes the standard deviation of each sample, and it gives the uncertainty of each output.
A result with more than one number is a Java `record`. Read each field by its name, for example `result.power`.
Some arguments have a default: `overlap` is 0, `detrend` is `Detrend.NONE`, `scaling` is `Scaling.DENSITY`, `terms` is 1 and `fitMean` is true. Use the argument names to skip an argument:

```text
welch(x, rate = 2.0, window = window, overlap = 4)
```

## Errors

A bad input throws `SpectralEstException`. It is an unchecked exception. Read `kind()`, `argument()` and `reason()`. The kind is one of `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER`, `INTERNAL` or `LIBRARY`. The process does not stop.

```kotlin
import com.ricemath.spectralest.kotlin.*

fun main() {
    try {
        welch(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 1.0, DoubleArray(0))
    } catch (e: SpectralEstException) {
        println("${e.kind()} ${e.argument()} ${e.reason()}")
    }
}
```

Output:

```text
INVALID_INPUT window length must be in 1..=u32::MAX
```

## Uncertainty

A function with `U` at the end gives a record with the value and its uncertainty. For `welchU` the record is `PowerUncertainty`:

- `power`: the power of each bin.
- `stdDev`: the standard deviation of the power of each bin, in the unit of the power.
- `bias`: the power that the noise alone gives. The library does not subtract it. Subtract it when you need the power of the signal only.
- `degreesOfFreedom`: the number of independent pieces of information behind each value.

The `stdDev` input has one value for all samples, or one value for each sample.

```kotlin
import com.ricemath.spectralest.kotlin.*
import java.util.Locale

fun main() {
    val x = DoubleArray(16) { Math.sin(0.7 * it) + 0.1 * it }
    val window = DoubleArray(8) { 1.0 }
    val r = welchU(x, doubleArrayOf(0.1), 2.0, window, 4, Detrend.CONSTANT, Scaling.DENSITY)
    for (i in r.power.indices) {
        println(String.format(Locale.ROOT, "bin %d: power %.3f, stdDev %.3f, bias %.3f", i, r.power[i], r.stdDev[i], r.bias[i]))
    }
}
```

Output:

```text
bin 0: power 0.000, stdDev 0.000, bias 0.000
bin 1: power 1.806, stdDev 0.138, bias 0.010
bin 2: power 0.044, stdDev 0.020, bias 0.010
bin 3: power 0.023, stdDev 0.008, bias 0.010
bin 4: power 0.010, stdDev 0.010, bias 0.005
```

## Threads

The functions are safe to call from many threads. A `WelchStream` object is for one thread at a time.

## Functions

Every function of the Java package has a Kotlin function with the same name. The table has one line for each function. The `float` form and the uncertain form share the line of the function. The units: U is the unit of the samples `x`, and V is the unit of the samples `y`.
The C functions `welch_new`, `welch_push` and `welch_finish` (and their `float` forms) are the class `WelchStream`, because an object holds the state between calls.
A C function that the Java package does not have is a line in `kotlin/not-in-this-package.tsv`. There is no such function now.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `cosineWindow` | `window`: the window shape; `symmetry`: symmetric or periodic; `length`: the number of samples | `DoubleArray`: the window values |
| `kaiser` | `beta`: the shape number; `length`: the number of samples | `DoubleArray`: the window values |
| `coherentGain` | `window`: the window values | `Double`: the mean of the window |
| `noiseBandwidth` | `window`: the window values | `Double`: the noise bandwidth in bins |
| `dpss` | `halfBandwidth`: the time-half-bandwidth product (no unit); `count`: the number of tapers; `length`: the number of samples of each taper | `Dpss`: the tapers and their energy ratios |
| `polar` | `value`: the complex value; `variance`: the variance of the value | `Polar`: the amplitude and the phase in radians |
| `welch`, `welchU` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density (U squared per hertz) or spectrum (U squared) | `DoubleArray`: the power of each bin `welchU` also takes `stdDev` and gives `PowerUncertainty`: the power with its uncertainty |
| `crossSpectrumScratchLen` | `n`: the window length in samples | `Long`: the length in numbers |
| `periodogram` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `window`: the window; `detrend`: none or constant; `scaling`: density (U squared per hertz) or spectrum (U squared) | `DoubleArray`: the power of each bin |
| `crossSpectrum` | `x`: the first samples, in any unit U; `y`: the second samples, in any unit V, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density (U times V per hertz) or spectrum (U times V) | `Array<Complex>`: the complex cross power of each bin |
| `transferH1` | `x`: the input samples; `y`: the output samples, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum | `Array<Complex>`: the complex gain of each bin |
| `transferH2` | `x`: the input samples; `y`: the output samples, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum | `Array<Complex>`: the complex gain of each bin |
| `coherence` | `x`: the first samples; `y`: the second samples, with the length of x; `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum | `DoubleArray`: the coherence of each bin |
| `stft`, `stftU` | `x`: the samples, in any unit U; `window`: the frame window; `hop`: the step between frames in samples | `Array<Array<Complex>>`: the frames; each has length/2+1 values in U `stftU` also takes `stdDev` and gives `StftUncertainty`: the frames and their variances |
| `istft` | `x`: the frames, each with length/2+1 values; `window`: the frame window; `hop`: the step between frames in samples | `DoubleArray`: the samples, in the unit of the values of x |
| `analyticSignal`, `analyticSignalU` | `x`: the samples | `Array<Complex>`: the complex samples `analyticSignalU` also takes `stdDev` and gives `AnalyticUncertainty`: the samples and their variances |
| `multitaper`, `multitaperU` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `halfBandwidth`: the time-half-bandwidth product; `taperCount`: the number of tapers | `DoubleArray`: the power in U squared per hertz `multitaperU` also takes `stdDev`, `weighting` and gives `PowerUncertainty`: the power with its uncertainty |
| `multitaperAdaptive` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `halfBandwidth`: the time-half-bandwidth product; `taperCount`: the number of tapers | `DoubleArray`: the power in U squared per hertz |
| `multitaperFTest` | `x`: the samples, in any unit U; `rate`: the sample rate in samples per second; `halfBandwidth`: the time-half-bandwidth product; `taperCount`: the number of tapers | `DoubleArray`: the F value of each bin |
| `lombScargle`, `lombScargleU` | `t`: the times in seconds; `y`: the values, in any unit U; `frequencies`: the frequencies in hertz; `terms`: the number of harmonics; `fitMean`: true to fit a mean | `DoubleArray`: the power at each frequency `lombScargleU` also takes `stdDev` and gives `LombScargleUncertainty`: the power with its uncertainty |
| `fastScratchLen` | `count`: the number of frequencies; `terms`: the number of harmonics; `fitMean`: true to fit a mean | `Long`: the length in numbers |
| `lombScargleFast` | `t`: the times in seconds; `y`: the values, in any unit U; `frequencies`: the frequencies in hertz; `terms`: the number of harmonics; `fitMean`: true to fit a mean | `DoubleArray`: the power at each frequency |
| `falseAlarmProbability` | `power`: the power; `samples`: the number of samples; `terms`: the number of harmonics; `fitMean`: true if a mean was fitted | `Double`: a probability from 0 to 1 |
| `toneFrequency`, `toneFrequencyU` | `x`: the complex samples, in any unit U | `Double`: the frequency in cycles per sample `toneFrequencyU` also takes `stdDev` and gives `ToneResult`: the frequency and its standard uncertainty |
| `naff` | `x`: the complex samples, in any unit U; `count`: the number of tones | `DoubleArray`: the frequencies in cycles per sample |
| `excessVariance` | `y`: the samples, at least 2, with a mean that is not 0; `stdDev`: the error of each sample, one for each sample | `ExcessVariance`: the mean, variance, noise variance, excess variance and the normalized forms |
| `structureFunction` | `t`: the times, in any time unit; `y`: the samples; `stdDev`: the error of each sample; `lagEdges`: the edges of the lag bins, at least 2, strictly increasing, 0 or more, in the time unit; `estimator`: the way to sum the pairs | `StructureFunction`: the squared structure function of each bin and the pair counts |
| `interpolatedCrossCorrelation` | `tA`: the times of the first curve, strictly increasing; `a`: the first curve; `tB`: the times of the second curve, strictly increasing; `b`: the second curve; `lags`: the lags, in the time unit; `mode`: which curve to interpolate; `minPairs`: the least number of pairs for a lag, 3 or more | `InterpolatedCorrelation`: the correlation at each lag and the pair counts |
| `discreteCorrelation` | `tA`: the times of the first curve; `a`: the first curve; `stdDevA`: the error of each sample of the first curve; `tB`: the times of the second curve; `b`: the second curve; `stdDevB`: the error of each sample of the second curve; `lagEdges`: the edges of the lag bins, at least 2, strictly increasing, in the time unit | `DiscreteCorrelation`: the correlation of each bin, its standard error and the pair counts |
| `correlationInterval` | `r`: the coefficient, finite, with an absolute value below 1; `pairs`: the number of pairs, 4 or more | `CorrelationInterval`: the lower and upper error |
| `drwCovariance`, `drwCovarianceU` | `x`: the lag, or the frequency for the power, in one time unit; `stdDev`: the long-term standard deviation of the walk; `tau`: the damping time | `Double`: the value `drwCovarianceU` also takes `stdDevU`, `tauU` and gives `ValueU`: the value and its uncertainty |
| `drwStructureFunction`, `drwStructureFunctionU` | `x`: the lag, or the frequency for the power, in one time unit; `stdDev`: the long-term standard deviation of the walk; `tau`: the damping time | `Double`: the value `drwStructureFunctionU` also takes `stdDevU`, `tauU` and gives `ValueU`: the value and its uncertainty |
| `drwPower`, `drwPowerU` | `x`: the lag, or the frequency for the power, in one time unit; `stdDev`: the long-term standard deviation of the walk; `tau`: the damping time | `Double`: the value `drwPowerU` also takes `stdDevU`, `tauU` and gives `ValueU`: the value and its uncertainty |
| `bendingPowerLaw` | `frequency`: the frequency; `amplitude`: the amplitude; `kneeFrequency`: the bend or break frequency, in the unit of frequency; `slopeLow`: the slope below the knee; `slopeHigh`: the slope above the knee | `Double`: the value |
| `brokenPowerLaw` | `frequency`: the frequency; `amplitude`: the amplitude; `kneeFrequency`: the bend or break frequency, in the unit of frequency; `slopeLow`: the slope below the knee; `slopeHigh`: the slope above the knee | `Double`: the value |
| `drwFromDrivingAmplitude` | `amplitude`: the driving amplitude; `tau`: the damping time | `Walk`: the long-term standard deviation and the damping time |
| `drwFromSfInfinity` | `amplitude`: the structure function at infinite lag; `tau`: the damping time | `Walk`: the long-term standard deviation and the damping time |
| `drwLogLikelihood` | `t`: the times, strictly increasing; `y`: the samples; `stdDev`: the error of each sample; `mean`: the mean of the walk; `walkStdDev`: the long-term standard deviation; `tau`: the damping time | `Double`: the log-likelihood, with no unit |
| `drwFitMean` | `t`: the times, strictly increasing; `y`: the samples; `stdDev`: the error of each sample; `walkStdDev`: the long-term standard deviation; `tau`: the damping time | `DrwMean`: the mean, its standard error and the log-likelihood |
| `drwSimulate` | `t`: the times, strictly increasing; `stdDev`: the error that is added to each sample; `mean`: the mean of the walk; `walkStdDev`: the long-term standard deviation; `tau`: the damping time; `seed`: the seed, from 0 to 2^53 | `DoubleArray`: the samples |
| `WelchStream`, `welch_new`, `welch_push`, `welch_finish` | `rate`: the sample rate in samples per second; `window`: the segment window; `overlap`: the overlap in samples; `detrend`: none or constant; `scaling`: density or spectrum; `push(block)`: the next samples, in any unit U | `finish()` gives `DoubleArray`: the power of each bin, in the unit U squared per hertz (or U squared) |

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

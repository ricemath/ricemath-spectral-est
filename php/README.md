<!-- user-page -->
# ricemath-spectral-est for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

Spectrum estimation with stated statistics: windows, Welch, short-time Fourier transform, multitaper, Lomb-Scargle for uneven samples, tones, light-curve statistics and damped random walk models. Each result can have a standard deviation.

This package calls the C library of this project with the FFI extension of PHP. It has no other package. The C library does the work. The PHP code only moves the data.

PHP 8.2 or later is needed, with the extension `ffi`. The code runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and gives no message.

The package is not on Packagist yet. These steps work today.

## Install

1. Copy the `php/` folder of this repository to your project. For example to `libs/spectral-est/`.
2. Build the C library with cargo:

   ```text
   cargo build --release -p ricemath-spectral-est-capi
   ```

   The file is `target/release/libricemath_spectral_est_capi.so`. On macOS it ends in `.dylib`. On Windows it is `ricemath_spectral_est_capi.dll`.
3. In the `composer.json` of your project, add the folder as a path repository, then require the package:

   ```json
   {
       "repositories": [{"type": "path", "url": "libs/spectral-est"}],
       "require": {"ricemath/spectral-est": "*@dev"}
   }
   ```

   Then run `composer update ricemath/spectral-est`. Composer links the folder into `vendor/`.
4. Tell the package where the C library is. Set the variable `RICEMATH_SPECTRAL_EST_LIB` to the path of the file, or copy the file to `libs/spectral-est/lib/`.
5. Start PHP with the FFI extension on. For the command line: `php -d ffi.enable=1 your-program.php`.

Without Composer, use `require 'libs/spectral-est/src/autoload.php';`.

## Example

This program makes a Hann window, estimates a Welch spectrum with its uncertainty, and shows one error.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\SpectralEst\Detrend;
use RiceMath\SpectralEst\Scaling;
use RiceMath\SpectralEst\SpectralEst;
use RiceMath\SpectralEst\SpectralEstException;
use RiceMath\SpectralEst\Symmetry;
use RiceMath\SpectralEst\Window;

$window = SpectralEst::cosineWindow(Window::Hann, Symmetry::Periodic, 8);
$x = [1.0, 3.0, 2.0, 5.0, 4.0, 6.0, 5.0, 8.0, 7.0, 9.0, 8.0, 11.0, 10.0, 12.0, 11.0, 14.0];
$r = SpectralEst::welchU($x, [0.1], 2.0, $window, 4, Detrend::Constant, Scaling::Density);
foreach ($r->power as $i => $p) {
    printf(
        "bin %d: power %.4f, std dev %.4f, bias %.4f, dof %.2f\n",
        $i,
        $p,
        $r->uncertaintyStdDev[$i],
        $r->bias[$i],
        $r->degreesOfFreedom[$i],
    );
}
try {
    SpectralEst::welch($x, 2.0, [], 0, Detrend::None, Scaling::Density);
} catch (SpectralEstException $e) {
    printf("%s %s %s\n", $e->kind->name, $e->argument, $e->reason);
}
```

Output:

```text
bin 0: power 0.3750, std dev 0.0167, bias 0.0017, dof 2.25
bin 1: power 2.6238, std dev 0.0935, bias 0.0083, dof 5.01
bin 2: power 0.0882, std dev 0.0268, bias 0.0100, dof 5.79
bin 3: power 0.7978, std dev 0.0737, bias 0.0100, dof 5.59
bin 4: power 2.0417, std dev 0.1290, bias 0.0050, dof 2.89
InvalidInput window length must be in 1..=u32::MAX
```

## Arrays, units and floats

A PHP `array` of `float` is a signal. A complex signal is an array of `Complex` objects. A result is a list, a number, a readonly object, or a readonly result object with one field for each output.

Each method has a form with `F32` at the end (for example `welchF32`). It runs the `float` form of the C library: the C library works in single precision, and the result has about 7 digits. All other methods work in `double`.

A method with `U` in its name (for example `welchU`) also takes `stdDev`, the standard deviation of each sample. It returns the uncertainty of each output. `stdDev` has one value for all samples, or one value for each sample. For a complex signal, `stdDev` has an object `Complex` where `re` is the deviation of the real part and `im` is the deviation of the imaginary part.

Time, rate and frequency use one unit system. If the samples are in volts and the rate is in hertz, a power density is in volts squared per hertz.

## How to read a result with a standard deviation and its note

`welchU` and `multitaperU` return an object with four lists:

- `power`: the estimate of each bin, in the unit of the signal squared (per rate unit for a density).
- `uncertaintyStdDev`: the standard deviation of that estimate, from the standard deviation that you gave for the samples. It has the same unit as `power`.
- `bias`: the note. It is the noise bias of the estimate. The method does not take it out of `power`. Subtract it yourself if you want it removed.
- `degreesOfFreedom`: the number of independent averages. A larger number means less scatter.

A call with `stdDev` of zeros gives `uncertaintyStdDev` of zero. The value part is the same as in the call without `U`. The errors of two samples are independent.

## Errors

A bad input throws `SpectralEstException`. The process does not stop. Read these fields:

- `kind`: a case of `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer`, `Internal` or `Library`.
- `argument`: the name of the argument that has the fault.
- `reason`: the rule that the argument broke.
- `status`: the error code of the C library, or 0 for the kind `Library`.

The last line of the example above shows one error. The kind `Library` means that the C library did not load.

## Load the C library

The loader tries these places in this order:

1. The file that the environment variable `RICEMATH_SPECTRAL_EST_LIB` names.
2. The folder `lib/` of the package.
3. The system search of the operating system, with the file name `libricemath_spectral_est_capi.so` (`.dylib` on macOS, `ricemath_spectral_est_capi.dll` on Windows).

When no place works, the error has the kind `Library` and names each place that it tried.

## Web server and `ffi.enable`

The setting `ffi.enable` has three values. The default is `preload`. With `preload`, only the command line and the files that `opcache.preload` loads can use FFI. A web request cannot.

- For a command line program: `php -d ffi.enable=1 program.php`.
- For PHP-FPM or Apache: set `ffi.enable=1` in `php.ini`, or `ffi.enable=true`. Do this only on a server where you trust all PHP code, because FFI can call any C function.
- To make start faster, turn on `opcache` and put `vendor/autoload.php` in `opcache.preload`. PHP then loads the classes one time when the server starts. The C library is loaded when the first call is made in a request process.

## Functions

Each C function has a static method of the class `RiceMath\SpectralEst\SpectralEst`. The `F32` and `U` forms share a line. The streaming Welch estimate is the class `WelchStream`, because an object keeps the state between calls. Each `bulk` or `batch` call, if the library has one, has its own line.

The input names are the PHP argument names. A window is an array of `float` with no unit. A sample has the unit of your signal. A `rate` is in samples per time unit, and a frequency is in cycles per time unit. Where the C page says `scalar result`, the PHP method returns the number. Where it says `out`, `power` or another name of a buffer, the PHP method returns a list, or an object with a field of that name.

<!-- functions:begin -->

| PHP methods | Inputs and units | Result and unit |
| --- | --- | --- |
| `cosineWindow`, `cosineWindowF32` | window, symmetry; output length sets size | Dimensionless window. |
| `polar`, `polarF32` | complex value and variance | Amplitude in sample units and phase in radians, with standard uncertainties. Zero within uncertainty is an input error. |
| `kaiser`, `kaiserF32` | beta; output length sets size | Dimensionless window. |
| `coherentGain`, `coherentGainF32` | window | Mean window value in scalar result. |
| `noiseBandwidth`, `noiseBandwidthF32` | window | Equivalent noise bandwidth in bins in scalar result. |
| `dpss`, `dpssF32` | halfBandwidth (`n*W`), count | Unit-energy tapers in `out`; concentration in `ratios`; work needs `3*n` doubles. |
| `welch`, `welchU`, `welchF32`, `welchUF32` | samples, rate, window, overlap, detrend, scaling; the `U` forms add `stdDev`, the standard uncertainty of each input | One-sided power in `power`. Density is sample units squared per rate unit; spectrum is sample units squared. |
| `stft`, `stftU`, `stftF32`, `stftUF32` | samples, window, hop in samples; the `U` forms add `stdDev`, the standard uncertainty of each input | Complex windowed DFT in `out`; scalar result is frame count. |
| `istft`, `istftF32` | complex frames, window, hop | Real samples in `out`; scalar result is covered sample count. |
| `analyticSignal`, `analyticSignalU`, `analyticSignalF32`, `analyticSignalUF32` | real samples; the `U` forms add `stdDev`, the standard uncertainty of each input | Complex analytic samples in sample units. |
| `multitaper`, `multitaperU`, `multitaperF32`, `multitaperUF32` | samples, rate, halfBandwidth, taperCount; the `U` forms add `stdDev`, the standard uncertainty of each input | Equal-weight one-sided density in `power`. |
| `multitaperAdaptive`, `multitaperAdaptiveF32` | same inputs | Adaptive one-sided density in `power`. |
| `multitaperFTest`, `multitaperFTestF32` | same inputs, at least two tapers | Dimensionless line F statistic in `f`. |
| `lombScargle`, `lombScargleU`, `lombScargleF32`, `lombScargleUF32` | times, samples, stdDev, frequencies, terms, fitMean; the `U` forms add `stdDev`, the standard uncertainty of each input | Dimensionless normalized power per frequency. Frequencies are cycles per time unit. |
| `fastScratchLen`, `fastScratchLenF32` | frequency count, terms, fitMean | Required number of doubles in scalar result. |
| `lombScargleFast`, `lombScargleFastF32` | same inputs, uniformly spaced frequencies, scratch | Same normalization, fast approximation. |
| `falseAlarmProbability`, `falseAlarmProbabilityF32` | power, samples, terms, fitMean | Dimensionless probability in scalar result. |
| `toneFrequency`, `toneFrequencyU`, `toneFrequencyF32`, `toneFrequencyUF32` | complex samples and complex work; the `U` forms add `stdDev`, the standard uncertainty of each input | Cycles per sample in scalar result. |
| `naff`, `naffF32` | complex samples, count, complex work | Frequencies in cycles per sample in `out`, strongest first. |
| `WelchStream::__construct` (class `WelchStream`) | rate, window, overlap, detrend, scaling | A stream object. It starts an empty spectrum. |
| `WelchStream::push` | a block of samples in the unit of the signal | Nothing. The stream adds the block to its sums. |
| `WelchStream::finish` | none | One-sided power in the unit of the first stream, and the segment count. |
| `periodogram`, `periodogramF32` | samples, rate, window, detrend, scaling | One-sided power of one segment in `out`. `scratch` needs `3*n` values for `f64` and `7*n` for `f32`. |
| `crossSpectrum`, `crossSpectrumF32` | x, y, rate, window, overlap, detrend, scaling | Complex cross power `mean(conj(X)*Y)` in `out` (`n/2+1` entries); scalar result is the segment count. `scratch` has `rmSpectralestCrossSpectrumScratchLen` values. |
| `transferH1`, `transferH1F32` | crossSpectrum inputs | Complex transfer function `Pxy/Pxx` (H1) or `Pyy/Pyx` (H2) in `out`. A bin with zero power gives 0. |
| `transferH2`, `transferH2F32` | crossSpectrum inputs | Complex transfer function `Pxy/Pxx` (H1) or `Pyy/Pyx` (H2) in `out`. A bin with zero power gives 0. |
| `coherence`, `coherenceF32` | crossSpectrum inputs | Real value from 0 to 1 in `out`. One segment is an input error. |
| `crossSpectrumScratchLen`, `crossSpectrumScratchLenF32` | n | Scratch length in elements in scalar result. |
| `excessVariance`, `excessVarianceF32` | y, stdDev | `out` has 8 values: mean, variance, noise variance, excess variance, normalized excess variance, its standard error, fractional variability and its standard error. The last two are NaN when the excess variance is not above 0. |
| `structureFunction`, `structureFunctionF32` | t, y, stdDev, lagEdges, estimator (0 root mean square, 1 mean absolute) | `squared` (one value for each bin), `pairs` (`uint64T`, one for each bin) and `work` (`double`, `3 m` values for `m` bins). |
| `interpolatedCrossCorrelation`, `interpolatedCrossCorrelationF32` | tA, a, tB, b, lags, mode (0 first, 1 second, 2 both), minPairs | `correlation` and `pairs` (`sizeT`) have one value for each lag. `minPairs` is 3 or more. |
| `discreteCorrelation`, `discreteCorrelationF32` | tA, a, stdDevA, tB, b, stdDevB, lagEdges | `correlation`, `stdErr`, `pairs` (`uint64T`) have one value for each bin. `work` has `2 m` `double` values. |
| `correlationInterval`, `correlationIntervalF32` | r, pairs | `out` has 2 values: lower and upper error of the correlation `r`. |
| `drwCovariance`, `drwCovarianceU`, `drwCovarianceF32`, `drwCovarianceUF32` | x (lag or frequency), stdDev, tau; the `U` forms add `stdDev`, the standard uncertainty of each input | `out` has 1 value. |
| `drwStructureFunction`, `drwStructureFunctionU`, `drwStructureFunctionF32`, `drwStructureFunctionUF32` | x (lag or frequency), stdDev, tau; the `U` forms add `stdDev`, the standard uncertainty of each input | `out` has 1 value. |
| `drwPower`, `drwPowerU`, `drwPowerF32`, `drwPowerUF32` | x (lag or frequency), stdDev, tau; the `U` forms add `stdDev`, the standard uncertainty of each input | `out` has 1 value. |
| `bendingPowerLaw`, `bendingPowerLawF32` | frequency, amplitude, kneeFrequency, slopeLow, slopeHigh | `out` has 1 value. |
| `brokenPowerLaw`, `brokenPowerLawF32` | frequency, amplitude, kneeFrequency, slopeLow, slopeHigh | `out` has 1 value. |
| `drwFromDrivingAmplitude`, `drwFromDrivingAmplitudeF32` | amplitude, tau | `out` has 2 values: the long-term standard deviation and tau. |
| `drwFromSfInfinity`, `drwFromSfInfinityF32` | amplitude, tau | `out` has 2 values: the long-term standard deviation and tau. |
| `drwLogLikelihood`, `drwLogLikelihoodF32` | t, y, stdDev, mean, walkStdDev, tau | `out` has 1 value. |
| `drwFitMean`, `drwFitMeanF32` | t, y, stdDev, walkStdDev, tau | `out` has 3 values: best mean, its standard error and the log-likelihood. |
| `drwSimulate`, `drwSimulateF32` | t, stdDev, mean, walkStdDev, tau, seed (`uint64T`) | `out` has one simulated value for each sample time. |

<!-- functions:end -->

## Release notes

No release yet. Version 0.1.0 is the first release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- user-page -->
# ricemath-spectral-est for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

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

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

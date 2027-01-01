# @ricemath/spectral-est

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

Spectrum estimation for web pages and Node. It has windows, Welch, the short-time Fourier
transform, multitaper with the F-test, Lomb-Scargle for uneven samples and tone frequencies.
Each estimate can come with its standard uncertainty. The code is the Rust crate
`ricemath-spectral-est` built to WebAssembly. Results have the same bits on every platform.
There is no wasm-bindgen.

## Install

```text
npm install @ricemath/spectral-est@0.1.0
```

If the registry does not have this version, build it from the source:

Build the wasm file with `cargo build --release --target wasm32-unknown-unknown -p ricemath-spectral-est-wasm`.
Copy `target/wasm32-unknown-unknown/release/ricemath_spectral_est_wasm.wasm` to
`wasm/js/ricemath_spectral_est.wasm`.
Then add the folder `wasm/js` to your project, or pack it with `npm pack`.

## Example

```js
import { init, cosineWindow } from '@ricemath/spectral-est';

await init(); // loads ricemath_spectral_est.wasm next to the module
console.log(cosineWindow('hann', 'periodic', 4));
```

Output:

```text
Float64Array(4) [ 0, 0.5, 1, 0.5 ]
```

`init()` needs a `fetch` for a URL in a browser. In Node it reads the file. You can also call
`initSync(bytes)` with the bytes of the wasm file. Call one of them once before any function.

## Values

- A list of samples is a `number[]` or a typed array. A `Float32Array` is copied to doubles.
- A complex list is one array of interleaved numbers: `re0, im0, re1, im1, ...`.
- Results are `Float64Array` values. No function returns an integer that can be above 2^53,
  in the plain forms. A count argument takes a whole number from 0 to 4294967295
  (a `bigint` in that range is also accepted).
- The plain forms compute in double precision.
- Memory is given back after each call, also after an error. `memoryBytes()` shows the size of the
  wasm memory: it does not grow from call to call.

## Number types

The plain functions take JavaScript numbers. The `F32` ending rounds each real input with
`Math.fround`. It rounds each real result too. The calculation uses the existing double-precision
binding. Lists keep their current result type and contain single-precision values.
Counts, flags and names keep their current types. A non-finite input or an input outside the
single-precision range gives a `SpectralEstError`.

```js
coherentGain([0, 1, 1, 0]);             // 0.5
coherentGainF32([0, 1, 1, 0]);          // 0.5
coherentGainRatio([0n, 1n, 1n, 0n]);    // 0.5
coherentGainRatio([0n, { num: 2n, den: 2n }, 1n, 0n]); // 0.5
```

The `Ratio` ending takes a `bigint` or `{ num, den }` for each real input, including list
items and real fields of a structure. Both parts must be signed 64-bit `bigint` values.
Inputs can mix the two forms. A zero denominator is an error. A ratio is rounded once to a
JavaScript number. An integer that a JavaScript number cannot hold exactly is an error;
this includes `2n ** 53n + 1n`. Integer inputs use this same ending. There is no `I64` ending.
The present form table has only rounded ratio results, so each real result is a number,
or a list or structure of numbers. It has no exact ratio result.

The form table in `docs/number-forms.tsv` controls the generated bindings. A dash means no form.
`toneFrequency`, `naff` and `polar` have no ratio form: their inputs are complex.
`cosineWindow` has no ratio form because its inputs are names and a length.
`fastScratchLen` has no forms. `crossSpectrumScratchLen` has only the F32 ending.
They count buffer slots and keep whole-number arguments and results.
`drwFromDrivingAmplitude` and `drwFromSfInfinity` are convenience conversions with no row in the
form table. They keep their plain names. The three explicit DRW `U` functions also keep their
plain names. Other uncertainty calls use the existing `stdDev` option on the form.
`WelchStream` keeps a double-precision C archive. Its methods have no number form.

The wrapper converts lists and structures in JavaScript. The Rust library still uses caller
buffers and adds no allocation. The fast Lomb-Scargle call still needs an equally spaced grid.
Rounding decimal grid values to single precision can break that rule and give an input error.

## Errors

An error is a `SpectralEstError` with three fields:

- `kind`: `input`, `length`, `overflow`, `null`, `internal` or `init` (no `init()` call yet).
- `argument`: the name of the argument, as in the Rust crate (for example `std_dev`, `window`).
- `reason`: the rule that the argument broke.

```js
try {
  welch(x, 2, window, { stdDev: -1 });
} catch (e) {
  console.log(e.kind, e.argument, e.reason); // input std_dev <the rule>
}
```

## Uncertainty (`stdDev`)

A function that takes measured samples has the option `stdDev`. It is one standard uncertainty for
each sample, in the unit of the sample, or one number for all samples. Each value is finite and not
negative. If not, the error names `std_dev`. For complex samples (`toneFrequency`) it is one number,
or interleaved values for the real and the imaginary part. The errors of two samples are independent.
With `stdDev` the function returns the uncertainty too. The value part has the same bits as without
it, and a `stdDev` of zeros gives an uncertainty of zero.

For a linear transform (`stft`, `analyticSignal`) the variances are exact. A complex output has the
variance of its real part, the variance of its imaginary part and their covariance: three numbers
for each output in `variance`. The power spectra, Lomb-Scargle and tone results use the first
derivative. `polar` turns a complex value and its three variance numbers into amplitude and phase
with their standard uncertainties. It throws an `input` error at a value that is zero within its uncertainty.

## Functions

| Function | Result |
| --- | --- |
| `cosineWindow(window, symmetry, length)` | window values. `window`: `rectangular`, `hann`, `hamming`, `blackman`, `blackmanHarris`, `flatTop`. `symmetry`: `symmetric` or `periodic`. |
| `kaiser(beta, length)` | Kaiser window. |
| `dpss(halfBandwidth, count, length)` | `{ tapers, ratios }`: the tapers one after the other, and their concentration. |
| `coherentGain(window)` | mean of the window. |
| `noiseBandwidth(window)` | equivalent noise bandwidth in bins. |
| `polar(value, variance)` | `{ amplitude, amplitudeStdDev, phase, phaseStdDev }`. `value` is `{ re, im }`, `variance` is `{ re, im, covariance }`. |
| `welch(x, rate, window, options)` | one-sided power, `window.length / 2 + 1` bins. Options: `overlap` (0), `detrend` (`constant` or `none`), `scaling` (`density` or `spectrum`), `stdDev`. With `stdDev`: `{ power, stdDev, bias, degreesOfFreedom }`. |
| `stft(x, window, hop, options)` | `{ frames, values }`: complex frames in time order, `window.length / 2 + 1` bins each. With `stdDev`: also `variance`. |
| `istft(values, window, hop)` | real samples from the frames of `stft`. |
| `analyticSignal(x, options)` | complex analytic signal. With `stdDev`: `{ values, variance }`. |
| `multitaper(x, rate, halfBandwidth, tapers, options)` | equal-weight power. Options: `weighting` (`equal` or `adaptive`), `stdDev`. With `stdDev`: `{ power, stdDev, bias, degreesOfFreedom }`. |
| `multitaperAdaptive(x, rate, halfBandwidth, tapers, options)` | adaptive-weight power. With `stdDev` as `multitaper`. |
| `multitaperFTest(x, rate, halfBandwidth, tapers)` | F statistic of a line, at least two tapers. |
| `lombScargle(t, y, frequencies, options)` | normalized power. Options: `terms` (1), `fitMean` (true), `stdDev` (the weight of each sample, default 1). With `stdDev`: `{ power, stdDev, bias }`. |
| `lombScargleFast(t, y, frequencies, options)` | fast approximation for uniformly spaced frequencies. |
| `fastScratchLen(count, options)` | scratch size of the fast method, in doubles. |
| `falseAlarmProbability(power, samples, options)` | probability of a power by chance. |
| `toneFrequency(x, options)` | frequency in cycles per sample. With `stdDev`: `{ frequency, stdDev }`. |
| `naff(x, count)` | `count` tone frequencies, strongest first. |
| `periodogram(x, rate, window, options)` | power of one segment, no averaging. |
| `crossSpectrum`, `coherence`, `transferH1`, `transferH2` `(x, y, rate, window, options)` | `{ segments, values }`; complex values are interleaved real and imaginary parts. |
| `crossSpectrumScratchLen(n)` | work size of the two-signal functions. |
| `structureFunction(t, y, stdDev, lagEdges, estimator)` | `{ squared, pairs }` of a light curve; `estimator` is `rms` or `mean-abs`. |
| `interpolatedCrossCorrelation(tA, a, tB, b, lags, options)` | `{ correlation, pairs }`. Options: `mode` (`first`, `second`, `both`), `minPairs` (3). |
| `discreteCorrelation(tA, a, stdDevA, tB, b, stdDevB, lagEdges)` | `{ correlation, stdErr, pairs }`. |
| `excessVariance(y, stdDev)`, `correlationInterval(r, pairs)` | excess variance and fractional variability; errors of a correlation. |
| `drwCovariance`, `drwStructureFunction`, `drwPower` (and `...U` forms) | damped random walk with `walk = { stdDev, tau }`; a `U` form gives `{ value, stdDev }`. |
| `bendingPowerLaw`, `brokenPowerLaw`, `drwFromDrivingAmplitude`, `drwFromSfInfinity` | power laws; build a walk. |
| `drwLogLikelihood`, `drwFitMean`, `drwSimulate` | likelihood, best mean `{ mean, stdErr, logLikelihood }`, and a simulated curve (the seed is a `bigint`). |
| `init(source)`, `initSync(bytes)`, `memoryBytes()` | start the library, and the size of its memory. |

The light-curve functions are written in JavaScript and work without `init`. `wasm/tests/lightcurve.mjs` replays `tests/fixtures/drw.tsv` and gives an example for each of them.

The streaming Welch state of the Rust crate is not part of this package.

### periodogram

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** `periodogram(x, rate, window, options?) -> Float64Array`

**Inputs and units:** `x` has the length of `window` (any unit U). `rate` is in hertz. `options`: `detrend` (`constant` or `none`), `scaling` (`density` is U squared per hertz, `spectrum` is U squared).

**Result:** A `Float64Array` of `window.length / 2 + 1` power values, from 0 to the Nyquist frequency.

**It fails when:** the segment length is not valid, `x` and `y` have different lengths, a value is not finite, or the window is wrong. The function throws a `SpectralEstError` (see Errors).

### cross_spectrum

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** `crossSpectrum(x, y, rate, window, options?) -> { segments, values }`

**Inputs and units:** `x` and `y` are real numbers of the same length (any unit U). `rate` is in hertz. `window` has the length of one segment. `options`: `overlap` (0), `detrend` (`constant` or `none`), `scaling` (`density` or `spectrum`). Units: unit of `x` times unit of `y`, per hertz or not.

**Result:** `segments` is the number of segments. `values` is a `Float64Array` of interleaved real and imaginary parts, `window.length / 2 + 1` complex bins. A `y` that lags `x` has a negative phase.

**It fails when:** the segment length is not valid, `x` and `y` have different lengths, a value is not finite, or the window is wrong. The function throws a `SpectralEstError` (see Errors).

### coherence

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** `coherence(x, y, rate, window, options?) -> { segments, values }`

**Inputs and units:** `x` and `y` are real numbers of the same length (any unit U). `rate` is in hertz. `window` has the length of one segment. `options`: `overlap` (0), `detrend` (`constant` or `none`), `scaling` (`density` or `spectrum`).

**Result:** `values` has `window.length / 2 + 1` real numbers from 0 to 1, with no unit. A bin with zero power gives 0.

**It fails when:** At least two segments are needed; one segment is an error. The other errors are those of `crossSpectrum`.

### transfer_h1

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** `transferH1(x, y, rate, window, options?) -> { segments, values }`

**Inputs and units:** `x` and `y` are real numbers of the same length (any unit U). `rate` is in hertz. `window` has the length of one segment. `options`: `overlap` (0), `detrend` (`constant` or `none`), `scaling` (`density` or `spectrum`).

**Result:** `values` has interleaved real and imaginary parts of `Pxy / Pxx`, in unit of `y` per unit of `x`. A bin with zero `Pxx` gives 0.

**It fails when:** The errors of `crossSpectrum`.

### transfer_h2

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** `transferH2(x, y, rate, window, options?) -> { segments, values }`

**Inputs and units:** `x` and `y` are real numbers of the same length (any unit U). `rate` is in hertz. `window` has the length of one segment. `options`: `overlap` (0), `detrend` (`constant` or `none`), `scaling` (`density` or `spectrum`).

**Result:** `values` has interleaved real and imaginary parts of `Pyy / Pyx`, in unit of `y` per unit of `x`. A bin with `Pxy = 0` gives 0.

**It fails when:** The errors of `crossSpectrum`.

### cross_spectrum_scratch_len

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** `crossSpectrumScratchLen(n) -> number`

**Inputs and units:** `n` is the segment length (a whole number).

**Result:** The number of work values that the cross spectrum functions need for one segment. It is `2 n`.

**It fails when:** `n` is not a whole number of 0 or more.

### Example of the two-signal functions

```js
import { initSync, periodogram, crossSpectrum, crossSpectrumScratchLen } from '@ricemath/spectral-est';
import { readFileSync } from 'node:fs';

initSync(readFileSync('ricemath_spectral_est.wasm'));
const window = [1, 1, 1, 1];
console.log(periodogram([1, 1, 1, 1], 2, window, { detrend: 'none' }));
const r = crossSpectrum([1, 1, 1, 1], [2, 2, 2, 2], 2, window, { detrend: 'none' });
console.log(r.segments, r.values);
console.log(crossSpectrumScratchLen(8));
```

```text
Float64Array(3) [ 2, 0, 0 ]
1 Float64Array(6) [ 4, 0, 0, 0, 0, 0 ]
16
```

## Release notes

Version 0.1.0.

## Technical notes

- The gate runs `wasm/build-npm.sh`, then `node --test wasm/tests/package.mjs` and `cargo test -p ricemath-spectral-est-wasm`, which replays the fixtures under Node. A missing `node`, `npm` or wasm target fails the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

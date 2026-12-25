# @ricemath/spectral-est

Spectrum estimation for web pages and Node. It has windows, Welch, the short-time Fourier
transform, multitaper with the F-test, Lomb-Scargle for uneven samples and tone frequencies.
Each estimate can come with its standard uncertainty. The code is the Rust crate
`ricemath-spectral-est` built to WebAssembly. Results have the same bits on every platform.
There is no wasm-bindgen. The package is not published yet.

## Install

Build the wasm file with `cargo build --release --target wasm32-unknown-unknown -p ricemath-spectral-est-wasm`.
Copy `target/wasm32-unknown-unknown/release/ricemath_spectral_est_wasm.wasm` to
`wasm/js/ricemath_spectral_est.wasm`. The gate (`tools/gate.sh`) does both steps.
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
  so the package has no `bigint`. A count argument takes a whole number from 0 to 4294967295
  (a `bigint` in that range is also accepted).
- The package computes in double precision only.
- Memory is given back after each call, also after an error. `memoryBytes()` shows the size of the
  wasm memory: it does not grow from call to call.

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

The gate runs `wasm/build-npm.sh`, then `node --test wasm/tests/package.mjs` and `cargo test -p ricemath-spectral-est-wasm`, which replays the fixtures under Node. A missing `node`, `npm` or wasm target fails the gate.

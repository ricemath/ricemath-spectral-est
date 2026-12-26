# SpectralEst for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)


The Excel add-in gives the functions of SpectralEst as custom functions.
It uses Office.js and the WebAssembly module of this library.
The namespace is `SPECTRALEST`.

## Status

Nothing is published. There is no AppSource entry and no npm package.
The XLL chain (a native add-in file) follows in a later step.

## Functions

Each function has double precision only. A range is a block of cells.
A function that gives many values spills them into the cells below and to the right.
The last column of the table is the Rust function that does the work.

| Excel name | Arguments (unit and range) | Rust function |
| --- | --- | --- |
| `SPECTRALEST.ANALYTIC_SIGNAL` | `x`: Real samples as a range (signal unit) | `analytic_signal` |
| `SPECTRALEST.ANALYTIC_SIGNAL_U` | `x`: Real samples as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit) | `analytic_signal_u` |
| `SPECTRALEST.COHERENT_GAIN` | `window`: The window samples as a range (no unit) | `coherent_gain` |
| `SPECTRALEST.COSINE_WINDOW` | `window`: Window number: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop; `symmetry`: 0 symmetric, 1 periodic; `length`: Number of samples, a whole number of 1 or more | `cosine_window` |
| `SPECTRALEST.DPSS` | `halfBandwidth`: Half bandwidth in bins, more than 0; `count`: Number of tapers, a whole number of 1 or more; `length`: Number of samples of each taper, a whole number of 1 or more | `dpss` |
| `SPECTRALEST.FALSE_ALARM_PROBABILITY` | `power`: Normalized power, 0 or more (no unit); `samples`: Number of samples, a whole number of 3 or more; `terms`: Number of harmonic terms, a whole number of 1 or more; `fitMean`: TRUE if the mean was fitted | `false_alarm_probability` |
| `SPECTRALEST.FAST_SCRATCH_LEN` | `count`: Number of frequencies, a whole number of 1 or more; `terms`: Number of harmonic terms, a whole number of 1 or more; `fitMean`: TRUE to fit the mean | `fast_scratch_len` |
| `SPECTRALEST.ISTFT` | `values`: Frames as a range with two columns: real and imaginary part; `window`: The window samples as a range (no unit); `hop`: Step between frames in samples, a whole number of 1 or more | `istft` |
| `SPECTRALEST.KAISER` | `beta`: Shape parameter, at least 0 (no unit); `length`: Number of samples, a whole number of 1 or more | `kaiser` |
| `SPECTRALEST.LOMB_SCARGLE` | `t`: Sample times as a range (s); `y`: Sample values as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit); `frequencies`: Frequencies as a range (Hz), more than 0; `terms`: Number of harmonic terms, a whole number of 1 or more; `fitMean`: TRUE to fit the mean | `lomb_scargle` |
| `SPECTRALEST.LOMB_SCARGLE_FAST` | `t`: Sample times as a range (s); `y`: Sample values as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit); `frequencies`: Evenly spaced frequencies as a range (Hz); `terms`: Number of harmonic terms, a whole number of 1 or more; `fitMean`: TRUE to fit the mean | `lomb_scargle_fast` |
| `SPECTRALEST.LOMB_SCARGLE_U` | `t`: Sample times as a range (s); `y`: Sample values as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit); `frequencies`: Frequencies as a range (Hz), more than 0; `terms`: Number of harmonic terms, a whole number of 1 or more; `fitMean`: TRUE to fit the mean | `lomb_scargle_u` |
| `SPECTRALEST.MULTITAPER` | `x`: Real samples as a range (signal unit); `rate`: Sample rate in Hz, more than 0; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0; `tapers`: Number of tapers, a whole number of 1 or more | `multitaper` |
| `SPECTRALEST.MULTITAPER_ADAPTIVE` | `x`: Real samples as a range (signal unit); `rate`: Sample rate in Hz, more than 0; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0; `tapers`: Number of tapers, a whole number of 1 or more | `multitaper_adaptive` |
| `SPECTRALEST.MULTITAPER_F_TEST` | `x`: Real samples as a range (signal unit); `rate`: Sample rate in Hz, more than 0; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0; `tapers`: Number of tapers, a whole number of 2 or more | `multitaper_f_test` |
| `SPECTRALEST.MULTITAPER_U` | `x`: Real samples as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit); `rate`: Sample rate in Hz, more than 0; `halfBandwidth`: Half bandwidth of the tapers in bins, more than 0; `tapers`: Number of tapers, a whole number of 1 or more; `weighting`: 0 equal, 1 adaptive | `multitaper_u` |
| `SPECTRALEST.NAFF` | `x`: Complex samples as a range with two columns: real and imaginary part (signal unit); `count`: Number of tones, a whole number of 1 or more | `naff` |
| `SPECTRALEST.NOISE_BANDWIDTH` | `window`: The window samples as a range (no unit) | `noise_bandwidth` |
| `SPECTRALEST.POLAR` | `re`: Real part (signal unit); `im`: Imaginary part (signal unit); `varRe`: Variance of the real part (signal unit squared); `varIm`: Variance of the imaginary part (signal unit squared); `covariance`: Covariance of the two parts (signal unit squared) | `polar` |
| `SPECTRALEST.STFT` | `x`: Real samples as a range (signal unit); `window`: The window samples as a range (no unit); `hop`: Step between frames in samples, a whole number of 1 or more | `stft` |
| `SPECTRALEST.STFT_U` | `x`: Real samples as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit); `window`: The window samples as a range (no unit); `hop`: Step between frames in samples, a whole number of 1 or more | `stft_u` |
| `SPECTRALEST.TONE_FREQUENCY` | `x`: Complex samples as a range with two columns: real and imaginary part (signal unit) | `tone_frequency` |
| `SPECTRALEST.TONE_FREQUENCY_U` | `x`: Complex samples as a range with two columns: real and imaginary part (signal unit); `stdDev`: Standard uncertainty: one cell, or two columns for real and imaginary part (signal unit) | `tone_frequency_u` |
| `SPECTRALEST.WELCH` | `x`: Real samples as a range (signal unit); `rate`: Sample rate in Hz, more than 0; `window`: The window samples as a range (no unit); `overlap`: Overlap in samples, less than the window length; `detrend`: 0 none, 1 constant; `scaling`: 0 density, 1 spectrum | `welch` |
| `SPECTRALEST.WELCH_U` | `x`: Real samples as a range (signal unit); `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit); `rate`: Sample rate in Hz, more than 0; `window`: The window samples as a range (no unit); `overlap`: Overlap in samples, less than the window length; `detrend`: 0 none, 1 constant; `scaling`: 0 density, 1 spectrum | `welch_u` |
| `SPECTRALEST.COHERENCE` | `x`: Real samples of the first signal as a range (signal unit).; `y`: Real samples of the second signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `coherence` |
| `SPECTRALEST.CROSS_SPECTRUM` | `x`: Real samples of the first signal as a range (signal unit).; `y`: Real samples of the second signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `cross_spectrum` |
| `SPECTRALEST.CROSS_SPECTRUM_SCRATCH_LEN` | `n`: Segment length in samples, a whole number. | `cross_spectrum_scratch_len` |
| `SPECTRALEST.PERIODOGRAM` | `x`: Real samples as a range (signal unit); the length equals the window length.; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `periodogram` |
| `SPECTRALEST.TRANSFER_H1` | `x`: Real samples of the input signal as a range (signal unit).; `y`: Real samples of the output signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `transfer_h1` |
| `SPECTRALEST.TRANSFER_H2` | `x`: Real samples of the input signal as a range (signal unit).; `y`: Real samples of the output signal as a range, the same length as x (signal unit).; `rate`: Sample rate in Hz, more than 0.; `window`: The window samples as a range (no unit).; `overlap`: Overlap in samples, less than the window length.; `detrend`: 0 none, 1 constant.; `scaling`: 0 density, 1 spectrum. | `transfer_h2` |
| `SPECTRALEST.BENDING_POWER_LAW` | `frequency`: Frequency, more than 0 (cycles per day).; `amplitude`: Amplitude, more than 0 (power unit).; `bendFrequency`: Bend frequency, more than 0 (cycles per day).; `slopeLow`: Slope below the bend (no unit).; `slopeHigh`: Slope above the bend, more than the slope below (no unit). | `bending_power_law` |
| `SPECTRALEST.BROKEN_POWER_LAW` | `frequency`: Frequency, more than 0 (cycles per day).; `amplitude`: Amplitude, more than 0 (power unit).; `breakFrequency`: Break frequency, more than 0 (cycles per day).; `slopeLow`: Slope up to the break (no unit).; `slopeHigh`: Slope above the break (no unit). | `broken_power_law` |
| `SPECTRALEST.CORRELATION_INTERVAL` | `coefficient`: Correlation coefficient, between -1 and 1, not equal to either (no unit).; `pairs`: Number of pairs, a whole number of 4 or more. | `correlation_interval` |
| `SPECTRALEST.DISCRETE_CORRELATION` | `tA`: Times of the first series as a range (days).; `a`: Values of the first series (signal unit).; `stdDevA`: Standard uncertainty of the first series, one cell or one for each sample (signal unit).; `tB`: Times of the second series as a range (days).; `b`: Values of the second series (signal unit).; `stdDevB`: Standard uncertainty of the second series, one cell or one for each sample (signal unit).; `lagEdges`: Lag bin edges as a range (days), strictly increasing; a lag is time B minus time A. | `discrete_correlation` |
| `SPECTRALEST.DRW_COVARIANCE` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `drw_covariance` |
| `SPECTRALEST.DRW_COVARIANCE_U` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `stdDevU`: Standard uncertainty of the walk standard deviation, 0 or more (signal unit).; `tauU`: Standard uncertainty of the damping time, 0 or more (days). | `drw_covariance_u` |
| `SPECTRALEST.DRW_FIT_MEAN` | `t`: Sample times as a range (days).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `drw_fit_mean` |
| `SPECTRALEST.DRW_FROM_DRIVING_AMPLITUDE` | `sigmaHat`: Driving amplitude, more than 0 (signal unit per square root of day).; `tau`: Damping time of the walk, more than 0 (days). | `drw_from_driving_amplitude` |
| `SPECTRALEST.DRW_FROM_SF_INFINITY` | `sfInfinity`: Structure function at infinite lag, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `drw_from_sf_infinity` |
| `SPECTRALEST.DRW_LOG_LIKELIHOOD` | `t`: Sample times as a range (days).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `mean`: Mean of the walk (signal unit).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `drw_log_likelihood` |
| `SPECTRALEST.DRW_POWER` | `frequency`: Frequency, 0 or more (cycles per day).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `drw_power` |
| `SPECTRALEST.DRW_POWER_U` | `frequency`: Frequency, 0 or more (cycles per day).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `stdDevU`: Standard uncertainty of the walk standard deviation, 0 or more (signal unit).; `tauU`: Standard uncertainty of the damping time, 0 or more (days). | `drw_power_u` |
| `SPECTRALEST.DRW_SIMULATE` | `t`: Sample times as a range (days).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `mean`: Mean of the walk (signal unit).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `seed`: Seed, a whole number of 0 or more up to 2^53. | `drw_simulate` |
| `SPECTRALEST.DRW_STRUCTURE_FUNCTION` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days). | `drw_structure_function` |
| `SPECTRALEST.DRW_STRUCTURE_FUNCTION_U` | `lag`: Time lag (days).; `walkStdDev`: Long-term standard deviation of the walk, more than 0 (signal unit).; `tau`: Damping time of the walk, more than 0 (days).; `stdDevU`: Standard uncertainty of the walk standard deviation, 0 or more (signal unit).; `tauU`: Standard uncertainty of the damping time, 0 or more (days). | `drw_structure_function_u` |
| `SPECTRALEST.EXCESS_VARIANCE` | `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit). | `excess_variance` |
| `SPECTRALEST.INTERPOLATED_CROSS_CORRELATION` | `tA`: Times of the first series as a range (days), strictly increasing.; `a`: Values of the first series (signal unit).; `tB`: Times of the second series as a range (days), strictly increasing.; `b`: Values of the second series (signal unit).; `lags`: Lags as a range (days).; `mode`: 0 interpolate the first series, 1 the second, 2 both.; `minPairs`: Fewest pairs for a lag, a whole number of 3 or more. | `interpolated_cross_correlation` |
| `SPECTRALEST.STRUCTURE_FUNCTION` | `t`: Sample times as a range (days).; `y`: Sample values as a range (signal unit).; `stdDev`: Standard uncertainty of the samples, one cell or one for each sample (signal unit).; `lagEdges`: Lag bin edges as a range (days), 0 or more, strictly increasing.; `estimator`: 0 root mean square, 1 mean absolute. | `structure_function` |

Window numbers: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop.
Symmetry: 0 symmetric, 1 periodic. Detrend: 0 none, 1 constant. Scaling: 0 density, 1 spectrum.
Weighting: 0 equal, 1 adaptive.
Structure function estimator: 0 root mean square, 1 mean absolute. Interpolation mode: 0 first series, 1 second, 2 both.

The light-curve and damped-random-walk functions (`STRUCTURE_FUNCTION` to `DRW_SIMULATE`) take the walk as two cells: `walkStdDev` and `tau`. They are written in JavaScript. `EXCESS_VARIANCE` gives #NUM! in its last two fields when the excess variance is not above 0. The tests in `excel/tests/lightcurve.test.ts` replay `tests/fixtures/drw.tsv`.

The cross-spectrum functions (`PERIODOGRAM`, `CROSS_SPECTRUM`, `COHERENCE`, `TRANSFER_H1`, `TRANSFER_H2`, `CROSS_SPECTRUM_SCRATCH_LEN`) call the wasm module. `CROSS_SPECTRUM`, `TRANSFER_H1` and `TRANSFER_H2` give two columns: real and imaginary part. The first signal is conjugated. The tests in `excel/tests/cross.test.ts` replay `tests/fixtures/cross.tsv`.

## Errors

A bad argument gives an Excel error. The hover message of the cell names the argument and the reason.

| Error kind of the library | Excel error |
| --- | --- |
| `input`, `length` | `#NUM!` |
| `overflow`, `null`, `internal`, `init` | `#VALUE!` |

A whole number argument must be from 0 to 2^53. A bigger number gives `#NUM!`.

## How it works

One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module.
It then links each function id to its code with `CustomFunctions.associate`.
The file `excel/generated/functions.json` comes from the JSDoc of `excel/src/functions.ts`.
The command `node excel/tools/addin.mjs functions-json --check` keeps both in step.
The functions have no mathematics of their own. They call the wrapper in `wasm/js/`,
and the wrapper calls the Rust bits of the library.

## Functions that Excel does not have

The stream functions `welch_new`, `welch_push` and `welch_finish` are not in the add-in. They keep a state between calls, and a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range instead. The JavaScript package has them as the class `WelchStream`.

## Build and sideload

These are owner steps. The gate does not run them.

1. Run `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.

The URLs in the manifest are placeholders. The online check `office-addin-manifest validate` is an owner check.

## Lint and tests

The gate has these Excel steps: the check of `functions.json`, `tsc --strict --noEmit`,
eslint (typescript-eslint strict) and `prettier --check`, the manifest check,
the Node tests (`node --test`, no Excel needed) and the add-in build.
The gate never runs `npm install`. Install the tools once on the host:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception has this form, with a reason:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

## Example

The table shows what a user sees in the cells. The test `excel/tests/docs.test.ts`
runs the example and compares the output with this block.

<!-- expected output of excel/examples/example.ts -->

```text
=SPECTRALEST.COHERENT_GAIN(A1:A8)                      0.5
=SPECTRALEST.NOISE_BANDWIDTH(A1:A8)                    1.5
=SPECTRALEST.TONE_FREQUENCY(B1:C8)                     0.25
=SPECTRALEST.FAST_SCRATCH_LEN(16, 2, TRUE)             1216
=SPECTRALEST.FALSE_ALARM_PROBABILITY(0.5, 20, 1, TRUE) 0.00276213586401
=SPECTRALEST.KAISER(-1, 4)                             #NUM! (beta: must be finite and nonnegative)
=SPECTRALEST.STFT(...) with a full memory              #VALUE! (stft: WebAssembly memory is full)
```

The source is `excel/examples/example.ts`:

```ts
import { readFileSync } from 'node:fs';
import * as wasm from '../../wasm/js/index.js';
import { SpectralEstError } from '../../wasm/js/index.js';
import { call, setEngine } from '../src/engine.ts';
import * as fn from '../src/functions.ts';

/** One cell of the table: the formula as typed and the value or error that Excel shows. */
interface Cell {
  formula: string;
  show: () => string;
}

/** Formats a number with 12 significant digits. */
const digits = (value: number): string => String(Number(value.toPrecision(12)));

/** The error cells: the code and the hover message. */
const cellError = (run: () => unknown): string => {
  try {
    run();
  } catch (error) {
    if (error instanceof Error) {
      return `${error.name} (${error.message.slice(error.name.length + 1)})`;
    }
  }
  return 'no error';
};

const hann = (): number[][] => fn.cosineWindow(1, 1, 8);

const tone = (): number[][] =>
  Array.from({ length: 8 }, (_, k): number[] => [
    Math.cos(0.25 * 2 * Math.PI * k),
    Math.sin(0.25 * 2 * Math.PI * k),
  ]);

const CELLS: Cell[] = [
  {
    formula: '=SPECTRALEST.COHERENT_GAIN(A1:A8)',
    show: () => digits(fn.coherentGain(hann())),
  },
  {
    formula: '=SPECTRALEST.NOISE_BANDWIDTH(A1:A8)',
    show: () => digits(fn.noiseBandwidth(hann())),
  },
  {
    formula: '=SPECTRALEST.TONE_FREQUENCY(B1:C8)',
    show: () => digits(fn.toneFrequency(tone())),
  },
  {
    formula: '=SPECTRALEST.FAST_SCRATCH_LEN(16, 2, TRUE)',
    show: () => digits(fn.fastScratchLen(16, 2, true)),
  },
  {
    formula: '=SPECTRALEST.FALSE_ALARM_PROBABILITY(0.5, 20, 1, TRUE)',
    show: () => digits(fn.falseAlarmProbability(0.5, 20, 1, true)),
  },
  {
    formula: '=SPECTRALEST.KAISER(-1, 4)',
    show: () => cellError(() => fn.kaiser(-1, 4)),
  },
  {
    // No small input fills the memory of the module: the wrapper error is thrown by hand.
    formula: '=SPECTRALEST.STFT(...) with a full memory',
    show: () =>
      cellError(() =>
        call(() => {
          throw new SpectralEstError('overflow', 'stft', 'WebAssembly memory is full');
        }),
      ),
  },
];

/** Builds the table text that the document shows. */
export function table(): string {
  return CELLS.map((cell) => `${cell.formula.padEnd(55)}${cell.show()}`).join('\n');
}

const path = process.argv[2];
if (path !== undefined && process.argv[1]?.endsWith('example.ts') === true) {
  wasm.initSync(readFileSync(path));
  setEngine({ f64: wasm });
  console.log(table());
}
```

## Release notes

Version 0.1.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

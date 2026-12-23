import { SpectralEstError } from '../../wasm/js/index.js';
import type * as wasm from '../../wasm/js/index.js';
import { call, engine } from './engine.ts';

/** The window names of the wrapper, in the order of the number that Excel passes. */
export const WINDOW_NAMES = [
  'rectangular',
  'hann',
  'hamming',
  'blackman',
  'blackmanHarris',
  'flatTop',
] as const;
const SYMMETRY_NAMES = ['symmetric', 'periodic'] as const;
const DETREND_NAMES = ['none', 'constant'] as const;
const SCALING_NAMES = ['density', 'spectrum'] as const;
const WEIGHTING_NAMES = ['equal', 'adaptive'] as const;

/** Checks that `value` is a whole number of 0 or more up to 2^53. */
function whole(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > Number.MAX_SAFE_INTEGER) {
    throw new SpectralEstError('input', name, 'must be a whole number of 0 or more');
  }
  return value;
}

/** Takes the entry of an enum table by its number. */
function pick<T extends string>(name: string, table: readonly T[], value: number): T {
  const entry = table[whole(name, value)];
  if (entry === undefined) {
    throw new SpectralEstError('input', name, `must be 0 to ${String(table.length - 1)}`);
  }
  return entry;
}

/** The uncertainty of samples: one number for a single cell, else a list. */
function spread(range: number[][]): number | number[] {
  const values = range.flat();
  return values.length === 1 ? (values[0] ?? NaN) : values;
}

/** Turns a list into a column. */
function column(values: ArrayLike<number>): number[][] {
  return Array.from(values, (v) => [v]);
}

/** Turns an interleaved list into rows of `width` fields. */
function fields(values: ArrayLike<number>, width: number): number[][] {
  const result: number[][] = [];
  for (let i = 0; i + width <= values.length; i += width) {
    result.push(Array.from({ length: width }, (_, k) => values[i + k] ?? NaN));
  }
  return result;
}

/** The power with its uncertainty as rows: power, standard uncertainty, bias, freedom. */
function powerRows(r: wasm.PowerUncertainty): number[][] {
  return Array.from(r.power, (p, i) => [
    p,
    r.stdDev[i] ?? NaN,
    r.bias[i] ?? NaN,
    r.degreesOfFreedom[i] ?? NaN,
  ]);
}

/** Joins the values and the variances of complex samples into rows of five. */
function withVariance(values: ArrayLike<number>, variance: ArrayLike<number>): number[][] {
  const v = fields(variance, 3);
  return fields(values, 2).map((row, i) => [...row, ...(v[i] ?? [])]);
}

/** Takes the numbers of a range, row by row. */
function flat(range: number[][]): number[] {
  return range.flat();
}

/**
 * A Kaiser window.
 * @customfunction KAISER
 * @param beta Shape parameter, at least 0 (no unit).
 * @param length Number of samples, a whole number of 1 or more.
 * @returns The window as a column (no unit).
 */
export function kaiser(beta: number, length: number): number[][] {
  return call(() => Array.from(engine().f64.kaiser(beta, length), (v) => [v]));
}

/**
 * The coherent gain of a window, which is its mean.
 * @customfunction COHERENT_GAIN
 * @param window The window samples as a range (no unit).
 * @returns The mean of the window (no unit).
 */
export function coherentGain(window: number[][]): number {
  return call(() => engine().f64.coherentGain(flat(window)));
}

/**
 * The equivalent noise bandwidth of a window.
 * @customfunction NOISE_BANDWIDTH
 * @param window The window samples as a range (no unit).
 * @returns The bandwidth in bins.
 */
export function noiseBandwidth(window: number[][]): number {
  return call(() => engine().f64.noiseBandwidth(flat(window)));
}

/**
 * Slepian (DPSS) tapers. The result has one row for each taper. Its fields are the samples
 * of the taper, then the concentration ratio in the last column.
 * @customfunction DPSS
 * @param halfBandwidth Half bandwidth in bins, more than 0.
 * @param count Number of tapers, a whole number of 1 or more.
 * @param length Number of samples of each taper, a whole number of 1 or more.
 * @returns The tapers (no unit), each row ending with its ratio (0 to 1).
 */
export function dpss(halfBandwidth: number, count: number, length: number): number[][] {
  return call(() => {
    const { tapers, ratios } = engine().f64.dpss(halfBandwidth, count, length);
    const rows: number[][] = [];
    for (let i = 0; i < count; i += 1) {
      rows.push([...Array.from(tapers.subarray(i * length, (i + 1) * length)), ratios[i] ?? NaN]);
    }
    return rows;
  });
}

/**
 * A cosine-sum window.
 * @customfunction COSINE_WINDOW
 * @param window Window number: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop.
 * @param symmetry 0 symmetric, 1 periodic.
 * @param length Number of samples, a whole number of 1 or more.
 * @returns The window as a column (no unit).
 */
export function cosineWindow(window: number, symmetry: number, length: number): number[][] {
  return call(() =>
    column(
      engine().f64.cosineWindow(
        pick('window', WINDOW_NAMES, window),
        pick('symmetry', SYMMETRY_NAMES, symmetry),
        whole('length', length),
      ),
    ),
  );
}

/**
 * The multitaper power spectrum with equal weights.
 * @customfunction MULTITAPER
 * @param x Real samples as a range (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param halfBandwidth Half bandwidth of the tapers in bins, more than 0.
 * @param tapers Number of tapers, a whole number of 1 or more.
 * @returns The power of the bins 0 to n/2 as a column (signal unit squared per Hz).
 */
export function multitaper(
  x: number[][],
  rate: number,
  halfBandwidth: number,
  tapers: number,
): number[][] {
  return call(() =>
    column(engine().f64.multitaper(flat(x), rate, halfBandwidth, whole('tapers', tapers))),
  );
}

/**
 * The multitaper power spectrum with adaptive weights.
 * @customfunction MULTITAPER_ADAPTIVE
 * @param x Real samples as a range (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param halfBandwidth Half bandwidth of the tapers in bins, more than 0.
 * @param tapers Number of tapers, a whole number of 1 or more.
 * @returns The power of the bins 0 to n/2 as a column (signal unit squared per Hz).
 */
export function multitaperAdaptive(
  x: number[][],
  rate: number,
  halfBandwidth: number,
  tapers: number,
): number[][] {
  return call(() =>
    column(engine().f64.multitaperAdaptive(flat(x), rate, halfBandwidth, whole('tapers', tapers))),
  );
}

/**
 * The harmonic F statistic of the multitaper method.
 * @customfunction MULTITAPER_F_TEST
 * @param x Real samples as a range (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param halfBandwidth Half bandwidth of the tapers in bins, more than 0.
 * @param tapers Number of tapers, a whole number of 2 or more.
 * @returns The F statistic of the bins 0 to n/2 as a column (no unit).
 */
export function multitaperFTest(
  x: number[][],
  rate: number,
  halfBandwidth: number,
  tapers: number,
): number[][] {
  return call(() =>
    column(engine().f64.multitaperFTest(flat(x), rate, halfBandwidth, whole('tapers', tapers))),
  );
}

/**
 * The multitaper power spectrum with its uncertainty.
 * @customfunction MULTITAPER_U
 * @param x Real samples as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param halfBandwidth Half bandwidth of the tapers in bins, more than 0.
 * @param tapers Number of tapers, a whole number of 1 or more.
 * @param weighting 0 equal, 1 adaptive.
 * @returns One row for each bin: power, standard uncertainty, bias, degrees of freedom.
 */
export function multitaperU(
  x: number[][],
  stdDev: number[][],
  rate: number,
  halfBandwidth: number,
  tapers: number,
  weighting: number,
): number[][] {
  return call(() =>
    powerRows(
      engine().f64.multitaper(flat(x), rate, halfBandwidth, whole('tapers', tapers), {
        stdDev: spread(stdDev),
        weighting: pick('weighting', WEIGHTING_NAMES, weighting),
      }),
    ),
  );
}

/**
 * The frequency of the strongest tone in complex samples.
 * @customfunction TONE_FREQUENCY
 * @param x Complex samples as a range with two columns: real and imaginary part (signal unit).
 * @returns The frequency in cycles per sample, from -0.5 to 0.5.
 */
export function toneFrequency(x: number[][]): number {
  return call(() => engine().f64.toneFrequency(flat(x)));
}

/**
 * The frequency of the strongest tone with its uncertainty.
 * @customfunction TONE_FREQUENCY_U
 * @param x Complex samples as a range with two columns: real and imaginary part (signal unit).
 * @param stdDev Standard uncertainty: one cell, or two columns for real and imaginary part (signal unit).
 * @returns One row: frequency, standard uncertainty (cycles per sample).
 */
export function toneFrequencyU(x: number[][], stdDev: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.toneFrequency(flat(x), { stdDev: spread(stdDev) });
    return [[r.frequency, r.stdDev]];
  });
}

/**
 * The frequencies of several tones, strongest first.
 * @customfunction NAFF
 * @param x Complex samples as a range with two columns: real and imaginary part (signal unit).
 * @param count Number of tones, a whole number of 1 or more.
 * @returns The frequencies as a column (cycles per sample).
 */
export function naff(x: number[][], count: number): number[][] {
  return call(() => column(engine().f64.naff(flat(x), whole('count', count))));
}

/**
 * The amplitude and phase of a complex value, with uncertainties.
 * @customfunction POLAR
 * @param re Real part (signal unit).
 * @param im Imaginary part (signal unit).
 * @param varRe Variance of the real part (signal unit squared).
 * @param varIm Variance of the imaginary part (signal unit squared).
 * @param covariance Covariance of the two parts (signal unit squared).
 * @returns One row: amplitude, amplitude uncertainty, phase, phase uncertainty (phase in rad).
 */
export function polar(
  re: number,
  im: number,
  varRe: number,
  varIm: number,
  covariance: number,
): number[][] {
  return call(() => {
    const r = engine().f64.polar({ re, im }, { re: varRe, im: varIm, covariance });
    return [[r.amplitude, r.amplitudeStdDev, r.phase, r.phaseStdDev]];
  });
}

/**
 * The short-time Fourier transform with a hop.
 * @customfunction STFT
 * @param x Real samples as a range (signal unit).
 * @param window The window samples as a range (no unit).
 * @param hop Step between frames in samples, a whole number of 1 or more.
 * @returns One row for each bin of each frame, in time order: real and imaginary part.
 */
export function stft(x: number[][], window: number[][], hop: number): number[][] {
  return call(() =>
    fields(engine().f64.stft(flat(x), flat(window), whole('hop', hop)).values, 2),
  );
}

/**
 * The inverse short-time Fourier transform.
 * @customfunction ISTFT
 * @param values Frames as a range with two columns: real and imaginary part.
 * @param window The window samples as a range (no unit).
 * @param hop Step between frames in samples, a whole number of 1 or more.
 * @returns The samples as a column (signal unit).
 */
export function istft(values: number[][], window: number[][], hop: number): number[][] {
  return call(() => column(engine().f64.istft(flat(values), flat(window), whole('hop', hop))));
}

/**
 * The analytic signal of real samples.
 * @customfunction ANALYTIC_SIGNAL
 * @param x Real samples as a range (signal unit).
 * @returns One row for each sample: real and imaginary part (signal unit).
 */
export function analyticSignal(x: number[][]): number[][] {
  return call(() => fields(engine().f64.analyticSignal(flat(x)), 2));
}

/**
 * The short-time Fourier transform with its variances.
 * @customfunction STFT_U
 * @param x Real samples as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param window The window samples as a range (no unit).
 * @param hop Step between frames in samples, a whole number of 1 or more.
 * @returns One row for each bin of each frame: re, im, variance of re, of im, covariance.
 */
export function stftU(
  x: number[][],
  stdDev: number[][],
  window: number[][],
  hop: number,
): number[][] {
  return call(() => {
    const r = engine().f64.stft(flat(x), flat(window), whole('hop', hop), {
      stdDev: spread(stdDev),
    });
    return withVariance(r.values, r.variance);
  });
}

/**
 * The analytic signal with its variances.
 * @customfunction ANALYTIC_SIGNAL_U
 * @param x Real samples as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @returns One row for each sample: re, im, variance of re, of im, covariance.
 */
export function analyticSignalU(x: number[][], stdDev: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.analyticSignal(flat(x), { stdDev: spread(stdDev) });
    return withVariance(r.values, r.variance);
  });
}

/**
 * The Lomb-Scargle power of uneven samples.
 * @customfunction LOMB_SCARGLE
 * @param t Sample times as a range (s).
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param frequencies Frequencies as a range (Hz), more than 0.
 * @param terms Number of harmonic terms, a whole number of 1 or more.
 * @param fitMean TRUE to fit the mean.
 * @returns The normalized power of each frequency as a column (no unit).
 */
export function lombScargle(
  t: number[][],
  y: number[][],
  stdDev: number[][],
  frequencies: number[][],
  terms: number,
  fitMean: boolean,
): number[][] {
  return call(() =>
    column(
      engine().f64.lombScargle(flat(t), flat(y), flat(frequencies), {
        terms: whole('terms', terms),
        fitMean,
        stdDev: spread(stdDev),
      }).power,
    ),
  );
}

/**
 * The number of scratch values of the fast Lomb-Scargle method.
 * @customfunction FAST_SCRATCH_LEN
 * @param count Number of frequencies, a whole number of 1 or more.
 * @param terms Number of harmonic terms, a whole number of 1 or more.
 * @param fitMean TRUE to fit the mean.
 * @returns The number of scratch values (count).
 */
export function fastScratchLen(count: number, terms: number, fitMean: boolean): number {
  return call(() =>
    engine().f64.fastScratchLen(whole('count', count), { terms: whole('terms', terms), fitMean }),
  );
}

/**
 * The fast approximate Lomb-Scargle power for evenly spaced frequencies.
 * @customfunction LOMB_SCARGLE_FAST
 * @param t Sample times as a range (s).
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param frequencies Evenly spaced frequencies as a range (Hz).
 * @param terms Number of harmonic terms, a whole number of 1 or more.
 * @param fitMean TRUE to fit the mean.
 * @returns The normalized power of each frequency as a column (no unit).
 */
export function lombScargleFast(
  t: number[][],
  y: number[][],
  stdDev: number[][],
  frequencies: number[][],
  terms: number,
  fitMean: boolean,
): number[][] {
  return call(() =>
    column(
      engine().f64.lombScargleFast(flat(t), flat(y), flat(frequencies), {
        terms: whole('terms', terms),
        fitMean,
        stdDev: spread(stdDev),
      }),
    ),
  );
}

/**
 * The Lomb-Scargle power with its uncertainty.
 * @customfunction LOMB_SCARGLE_U
 * @param t Sample times as a range (s).
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param frequencies Frequencies as a range (Hz), more than 0.
 * @param terms Number of harmonic terms, a whole number of 1 or more.
 * @param fitMean TRUE to fit the mean.
 * @returns One row for each frequency: power, standard uncertainty, bias (no unit).
 */
export function lombScargleU(
  t: number[][],
  y: number[][],
  stdDev: number[][],
  frequencies: number[][],
  terms: number,
  fitMean: boolean,
): number[][] {
  return call(() => {
    const r = engine().f64.lombScargle(flat(t), flat(y), flat(frequencies), {
      terms: whole('terms', terms),
      fitMean,
      stdDev: spread(stdDev),
    });
    return Array.from(r.power, (p, i) => [p, r.stdDev[i] ?? NaN, r.bias[i] ?? NaN]);
  });
}

/**
 * The false alarm probability of a normalized Lomb-Scargle power.
 * @customfunction FALSE_ALARM_PROBABILITY
 * @param power Normalized power, 0 or more (no unit).
 * @param samples Number of samples, a whole number of 3 or more.
 * @param terms Number of harmonic terms, a whole number of 1 or more.
 * @param fitMean TRUE if the mean was fitted.
 * @returns The probability from 0 to 1 (no unit).
 */
export function falseAlarmProbability(
  power: number,
  samples: number,
  terms: number,
  fitMean: boolean,
): number {
  return call(() =>
    engine().f64.falseAlarmProbability(power, whole('samples', samples), {
      terms: whole('terms', terms),
      fitMean,
    }),
  );
}

/**
 * The Welch power spectrum.
 * @customfunction WELCH
 * @param x Real samples as a range (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param overlap Overlap in samples, less than the window length.
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns The power of the bins 0 to length/2 as a column (signal unit squared per Hz for density).
 */
export function welch(
  x: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    column(
      engine().f64.welch(flat(x), rate, flat(window), {
        overlap: whole('overlap', overlap),
        detrend: pick('detrend', DETREND_NAMES, detrend),
        scaling: pick('scaling', SCALING_NAMES, scaling),
      }),
    ),
  );
}

/**
 * The Welch power spectrum with its uncertainty.
 * @customfunction WELCH_U
 * @param x Real samples as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param overlap Overlap in samples, less than the window length.
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns One row for each bin: power, standard uncertainty, bias, degrees of freedom.
 */
export function welchU(
  x: number[][],
  stdDev: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    powerRows(
      engine().f64.welch(flat(x), rate, flat(window), {
        overlap: whole('overlap', overlap),
        detrend: pick('detrend', DETREND_NAMES, detrend),
        scaling: pick('scaling', SCALING_NAMES, scaling),
        stdDev: spread(stdDev),
      }),
    ),
  );
}

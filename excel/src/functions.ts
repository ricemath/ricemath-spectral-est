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
  return call(() => fields(engine().f64.stft(flat(x), flat(window), whole('hop', hop)).values, 2));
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

/**
 * The periodogram of one record: the Welch power with one segment.
 * @customfunction PERIODOGRAM
 * @param x Real samples as a range (signal unit); the length equals the window length.
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns The power of the bins 0 to length/2 as a column (signal unit squared per Hz for density).
 */
export function periodogram(
  x: number[][],
  rate: number,
  window: number[][],
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    column(
      engine().f64.periodogram(flat(x), rate, flat(window), {
        detrend: pick('detrend', DETREND_NAMES, detrend),
        scaling: pick('scaling', SCALING_NAMES, scaling),
      }),
    ),
  );
}

/**
 * The cross spectrum of two signals: the mean of conj(X) times Y. The first signal is conjugated.
 * @customfunction CROSS_SPECTRUM
 * @param x Real samples of the first signal as a range (signal unit).
 * @param y Real samples of the second signal as a range, the same length as x (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param overlap Overlap in samples, less than the window length.
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns One row for each bin 0 to length/2: real part, imaginary part (unit of x times unit of y).
 */
export function crossSpectrum(
  x: number[][],
  y: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    fields(
      engine().f64.crossSpectrum(
        flat(x),
        flat(y),
        rate,
        flat(window),
        twoSignalOptions(overlap, detrend, scaling),
      ).values,
      2,
    ),
  );
}

/**
 * The magnitude-squared coherence of two signals.
 * @customfunction COHERENCE
 * @param x Real samples of the first signal as a range (signal unit).
 * @param y Real samples of the second signal as a range, the same length as x (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param overlap Overlap in samples, less than the window length.
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns The coherence of the bins 0 to length/2 as a column (no unit), from 0 to 1.
 */
export function coherence(
  x: number[][],
  y: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    column(
      engine().f64.coherence(
        flat(x),
        flat(y),
        rate,
        flat(window),
        twoSignalOptions(overlap, detrend, scaling),
      ).values,
    ),
  );
}

/**
 * The transfer function H1 of two signals: the cross spectrum divided by the power of x.
 * @customfunction TRANSFER_H1
 * @param x Real samples of the input signal as a range (signal unit).
 * @param y Real samples of the output signal as a range, the same length as x (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param overlap Overlap in samples, less than the window length.
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns One row for each bin 0 to length/2: real part, imaginary part (unit of y per unit of x).
 */
export function transferH1(
  x: number[][],
  y: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    fields(
      engine().f64.transferH1(
        flat(x),
        flat(y),
        rate,
        flat(window),
        twoSignalOptions(overlap, detrend, scaling),
      ).values,
      2,
    ),
  );
}

/**
 * The transfer function H2 of two signals: the power of y divided by the cross spectrum.
 * @customfunction TRANSFER_H2
 * @param x Real samples of the input signal as a range (signal unit).
 * @param y Real samples of the output signal as a range, the same length as x (signal unit).
 * @param rate Sample rate in Hz, more than 0.
 * @param window The window samples as a range (no unit).
 * @param overlap Overlap in samples, less than the window length.
 * @param detrend 0 none, 1 constant.
 * @param scaling 0 density, 1 spectrum.
 * @returns One row for each bin 0 to length/2: real part, imaginary part (unit of y per unit of x).
 */
export function transferH2(
  x: number[][],
  y: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
): number[][] {
  return call(() =>
    fields(
      engine().f64.transferH2(
        flat(x),
        flat(y),
        rate,
        flat(window),
        twoSignalOptions(overlap, detrend, scaling),
      ).values,
      2,
    ),
  );
}

/**
 * The scratch length that the cross spectrum needs for one segment.
 * @customfunction CROSS_SPECTRUM_SCRATCH_LEN
 * @param n Segment length in samples, a whole number.
 * @returns The number of scratch values (no unit).
 */
export function crossSpectrumScratchLen(n: number): number {
  return call(() => engine().f64.crossSpectrumScratchLen(whole('n', n)));
}

/** The options of the two-signal functions from the numbers of Excel. */
function twoSignalOptions(
  overlap: number,
  detrend: number,
  scaling: number,
): wasm.TwoSignalOptions {
  return {
    overlap: whole('overlap', overlap),
    detrend: pick('detrend', DETREND_NAMES, detrend),
    scaling: pick('scaling', SCALING_NAMES, scaling),
  };
}

const ESTIMATOR_NAMES = ['rms', 'mean-abs'] as const;
const INTERPOLATE_NAMES = ['first', 'second', 'both'] as const;

/**
 * The first-order structure function of a light curve, with the noise taken out.
 * @customfunction STRUCTURE_FUNCTION
 * @param t Sample times as a range (days).
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param lagEdges Lag bin edges as a range (days), 0 or more, strictly increasing.
 * @param estimator 0 root mean square, 1 mean absolute.
 * @returns One row for each bin: squared structure function (signal unit squared), number of pairs.
 */
export function structureFunction(
  t: number[][],
  y: number[][],
  stdDev: number[][],
  lagEdges: number[][],
  estimator: number,
): number[][] {
  return call(() => {
    const r = engine().f64.structureFunction(
      flat(t),
      flat(y),
      flat(stdDev),
      flat(lagEdges),
      pick('estimator', ESTIMATOR_NAMES, estimator),
    );
    return Array.from(r.squared, (s, i) => [s, r.pairs[i] ?? NaN]);
  });
}

/**
 * The correlation of two light curves for each lag, after linear interpolation.
 * @customfunction INTERPOLATED_CROSS_CORRELATION
 * @param tA Times of the first series as a range (days), strictly increasing.
 * @param a Values of the first series (signal unit).
 * @param tB Times of the second series as a range (days), strictly increasing.
 * @param b Values of the second series (signal unit).
 * @param lags Lags as a range (days).
 * @param mode 0 interpolate the first series, 1 the second, 2 both.
 * @param minPairs Fewest pairs for a lag, a whole number of 3 or more.
 * @returns One row for each lag: correlation coefficient (no unit), number of pairs.
 */
export function interpolatedCrossCorrelation(
  tA: number[][],
  a: number[][],
  tB: number[][],
  b: number[][],
  lags: number[][],
  mode: number,
  minPairs: number,
): number[][] {
  return call(() => {
    const r = engine().f64.interpolatedCrossCorrelation(
      flat(tA),
      flat(a),
      flat(tB),
      flat(b),
      flat(lags),
      {
        mode: pick('mode', INTERPOLATE_NAMES, mode),
        minPairs: whole('minPairs', minPairs),
      },
    );
    return Array.from(r.correlation, (c, i) => [c, r.pairs[i] ?? NaN]);
  });
}

/**
 * The discrete correlation function of two light curves with noise.
 * @customfunction DISCRETE_CORRELATION
 * @param tA Times of the first series as a range (days).
 * @param a Values of the first series (signal unit).
 * @param stdDevA Standard uncertainty of the first series, one cell or one for each sample (signal unit).
 * @param tB Times of the second series as a range (days).
 * @param b Values of the second series (signal unit).
 * @param stdDevB Standard uncertainty of the second series, one cell or one for each sample (signal unit).
 * @param lagEdges Lag bin edges as a range (days), strictly increasing; a lag is time B minus time A.
 * @returns One row for each bin: correlation (no unit), standard error (no unit), number of pairs.
 */
export function discreteCorrelation(
  tA: number[][],
  a: number[][],
  stdDevA: number[][],
  tB: number[][],
  b: number[][],
  stdDevB: number[][],
  lagEdges: number[][],
): number[][] {
  return call(() => {
    const r = engine().f64.discreteCorrelation(
      flat(tA),
      flat(a),
      flat(stdDevA),
      flat(tB),
      flat(b),
      flat(stdDevB),
      flat(lagEdges),
    );
    return Array.from(r.correlation, (c, i) => [c, r.stdErr[i] ?? NaN, r.pairs[i] ?? NaN]);
  });
}

/**
 * The excess variance and the fractional variability of a light curve with noise.
 * @customfunction EXCESS_VARIANCE
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @returns One row: mean, variance, noise variance, excess variance, normalized excess variance, its standard error, fractional variability, its standard error. The last two are #NUM! when the excess variance is not above 0.
 */
export function excessVariance(y: number[][], stdDev: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.excessVariance(flat(y), flat(stdDev));
    return [
      [
        r.mean,
        r.variance,
        r.noiseVariance,
        r.excessVariance,
        r.normalized,
        r.normalizedStdErr,
        r.fractionalVariability ?? NaN,
        r.fractionalVariabilityStdErr ?? NaN,
      ],
    ];
  });
}

/**
 * The Fisher z errors of a correlation coefficient.
 * @customfunction CORRELATION_INTERVAL
 * @param coefficient Correlation coefficient, between -1 and 1, not equal to either (no unit).
 * @param pairs Number of pairs, a whole number of 4 or more.
 * @returns One row: lower error, upper error (no unit).
 */
export function correlationInterval(coefficient: number, pairs: number): number[][] {
  return call(() => {
    const r = engine().f64.correlationInterval(coefficient, whole('pairs', pairs));
    return [[r.lowerError, r.upperError]];
  });
}

/**
 * The damped random walk of a driving amplitude.
 * @customfunction DRW_FROM_DRIVING_AMPLITUDE
 * @param sigmaHat Driving amplitude, more than 0 (signal unit per square root of day).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns One row: long-term standard deviation (signal unit), damping time (days).
 */
export function drwFromDrivingAmplitude(sigmaHat: number, tau: number): number[][] {
  return call(() => {
    const w = engine().f64.drwFromDrivingAmplitude(sigmaHat, tau);
    return [[w.stdDev, w.tau]];
  });
}

/**
 * The damped random walk of a structure function at infinite lag.
 * @customfunction DRW_FROM_SF_INFINITY
 * @param sfInfinity Structure function at infinite lag, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns One row: long-term standard deviation (signal unit), damping time (days).
 */
export function drwFromSfInfinity(sfInfinity: number, tau: number): number[][] {
  return call(() => {
    const w = engine().f64.drwFromSfInfinity(sfInfinity, tau);
    return [[w.stdDev, w.tau]];
  });
}

/**
 * The covariance of a damped random walk.
 * @customfunction DRW_COVARIANCE
 * @param lag Time lag (days).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns The covariance (signal unit squared).
 */
export function drwCovariance(lag: number, walkStdDev: number, tau: number): number {
  return call(() => engine().f64.drwCovariance(lag, { stdDev: walkStdDev, tau }));
}

/**
 * The covariance of a damped random walk with its uncertainty.
 * @customfunction DRW_COVARIANCE_U
 * @param lag Time lag (days).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @param stdDevU Standard uncertainty of the walk standard deviation, 0 or more (signal unit).
 * @param tauU Standard uncertainty of the damping time, 0 or more (days).
 * @returns One row: covariance, standard uncertainty (signal unit squared).
 */
export function drwCovarianceU(
  lag: number,
  walkStdDev: number,
  tau: number,
  stdDevU: number,
  tauU: number,
): number[][] {
  return call(() => {
    const r = engine().f64.drwCovarianceU(lag, { stdDev: walkStdDev, tau }, stdDevU, tauU);
    return [[r.value, r.stdDev]];
  });
}

/**
 * The structure function of a damped random walk.
 * @customfunction DRW_STRUCTURE_FUNCTION
 * @param lag Time lag (days).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns The structure function (signal unit).
 */
export function drwStructureFunction(lag: number, walkStdDev: number, tau: number): number {
  return call(() => engine().f64.drwStructureFunction(lag, { stdDev: walkStdDev, tau }));
}

/**
 * The structure function of a damped random walk with its uncertainty.
 * @customfunction DRW_STRUCTURE_FUNCTION_U
 * @param lag Time lag (days).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @param stdDevU Standard uncertainty of the walk standard deviation, 0 or more (signal unit).
 * @param tauU Standard uncertainty of the damping time, 0 or more (days).
 * @returns One row: structure function, standard uncertainty (signal unit).
 */
export function drwStructureFunctionU(
  lag: number,
  walkStdDev: number,
  tau: number,
  stdDevU: number,
  tauU: number,
): number[][] {
  return call(() => {
    const r = engine().f64.drwStructureFunctionU(lag, { stdDev: walkStdDev, tau }, stdDevU, tauU);
    return [[r.value, r.stdDev]];
  });
}

/**
 * The one-sided power density of a damped random walk.
 * @customfunction DRW_POWER
 * @param frequency Frequency, 0 or more (cycles per day).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns The power density (signal unit squared days).
 */
export function drwPower(frequency: number, walkStdDev: number, tau: number): number {
  return call(() => engine().f64.drwPower(frequency, { stdDev: walkStdDev, tau }));
}

/**
 * The power density of a damped random walk with its uncertainty.
 * @customfunction DRW_POWER_U
 * @param frequency Frequency, 0 or more (cycles per day).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @param stdDevU Standard uncertainty of the walk standard deviation, 0 or more (signal unit).
 * @param tauU Standard uncertainty of the damping time, 0 or more (days).
 * @returns One row: power density, standard uncertainty (signal unit squared days).
 */
export function drwPowerU(
  frequency: number,
  walkStdDev: number,
  tau: number,
  stdDevU: number,
  tauU: number,
): number[][] {
  return call(() => {
    const r = engine().f64.drwPowerU(frequency, { stdDev: walkStdDev, tau }, stdDevU, tauU);
    return [[r.value, r.stdDev]];
  });
}

/**
 * A bending power law.
 * @customfunction BENDING_POWER_LAW
 * @param frequency Frequency, more than 0 (cycles per day).
 * @param amplitude Amplitude, more than 0 (power unit).
 * @param bendFrequency Bend frequency, more than 0 (cycles per day).
 * @param slopeLow Slope below the bend (no unit).
 * @param slopeHigh Slope above the bend, more than the slope below (no unit).
 * @returns The power (power unit).
 */
export function bendingPowerLaw(
  frequency: number,
  amplitude: number,
  bendFrequency: number,
  slopeLow: number,
  slopeHigh: number,
): number {
  return call(() =>
    engine().f64.bendingPowerLaw(frequency, amplitude, bendFrequency, slopeLow, slopeHigh),
  );
}

/**
 * A broken power law.
 * @customfunction BROKEN_POWER_LAW
 * @param frequency Frequency, more than 0 (cycles per day).
 * @param amplitude Amplitude, more than 0 (power unit).
 * @param breakFrequency Break frequency, more than 0 (cycles per day).
 * @param slopeLow Slope up to the break (no unit).
 * @param slopeHigh Slope above the break (no unit).
 * @returns The power (power unit).
 */
export function brokenPowerLaw(
  frequency: number,
  amplitude: number,
  breakFrequency: number,
  slopeLow: number,
  slopeHigh: number,
): number {
  return call(() =>
    engine().f64.brokenPowerLaw(frequency, amplitude, breakFrequency, slopeLow, slopeHigh),
  );
}

/**
 * The exact log likelihood of an uneven light curve under a damped random walk.
 * @customfunction DRW_LOG_LIKELIHOOD
 * @param t Sample times as a range (days).
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param mean Mean of the walk (signal unit).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns The log likelihood (no unit).
 */
export function drwLogLikelihood(
  t: number[][],
  y: number[][],
  stdDev: number[][],
  mean: number,
  walkStdDev: number,
  tau: number,
): number {
  return call(() =>
    engine().f64.drwLogLikelihood(flat(t), flat(y), flat(stdDev), mean, {
      stdDev: walkStdDev,
      tau,
    }),
  );
}

/**
 * The best mean of a light curve under a damped random walk.
 * @customfunction DRW_FIT_MEAN
 * @param t Sample times as a range (days).
 * @param y Sample values as a range (signal unit).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @returns One row: mean (signal unit), standard error (signal unit), log likelihood (no unit).
 */
export function drwFitMean(
  t: number[][],
  y: number[][],
  stdDev: number[][],
  walkStdDev: number,
  tau: number,
): number[][] {
  return call(() => {
    const r = engine().f64.drwFitMean(flat(t), flat(y), flat(stdDev), { stdDev: walkStdDev, tau });
    return [[r.mean, r.stdErr, r.logLikelihood]];
  });
}

/**
 * A simulation of a damped random walk at given times.
 * @customfunction DRW_SIMULATE
 * @param t Sample times as a range (days).
 * @param stdDev Standard uncertainty of the samples, one cell or one for each sample (signal unit).
 * @param mean Mean of the walk (signal unit).
 * @param walkStdDev Long-term standard deviation of the walk, more than 0 (signal unit).
 * @param tau Damping time of the walk, more than 0 (days).
 * @param seed Seed, a whole number of 0 or more up to 2^53.
 * @returns The simulated values as a column (signal unit).
 */
export function drwSimulate(
  t: number[][],
  stdDev: number[][],
  mean: number,
  walkStdDev: number,
  tau: number,
  seed: number,
): number[][] {
  return call(() =>
    column(
      engine().f64.drwSimulate(
        flat(t),
        flat(stdDev),
        mean,
        { stdDev: walkStdDev, tau },
        whole('seed', seed),
      ),
    ),
  );
}

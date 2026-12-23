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
    throw new SpectralEstError('input', name, `must be 0 to ${table.length - 1}`);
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
function rows(values: ArrayLike<number>, width: number): number[][] {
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
  const v = rows(variance, 3);
  return rows(values, 2).map((row, i) => [...row, ...(v[i] ?? [])]);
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

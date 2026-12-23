import { call, engine } from './engine.ts';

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

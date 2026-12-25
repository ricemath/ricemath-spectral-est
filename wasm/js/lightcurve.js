// Light-curve statistics and the damped random walk for JavaScript. These functions are
// pure JavaScript ports of the Rust modules `lightcurve` and `drw`: the C API has no
// export for them, so they do not use the wasm file. All sums use 64-bit floats.
import { SpectralEstError } from './index.js';

/** @param {string} name @param {string} reason */
const invalid = (name, reason) => new SpectralEstError('input', name, reason);
/** @param {string} name @param {number} expected @param {number} found */
const wrongLength = (name, expected, found) =>
  new SpectralEstError('length', name, `length ${found}, expected ${expected}`);

/** @param {string} name @param {ArrayLike<number>} v */
function allFinite(name, v) {
  for (let i = 0; i < v.length; i++) {
    if (!Number.isFinite(v[i])) throw invalid(name, 'each value must be finite');
  }
}
/** @param {string} name @param {number} expected @param {number} found */
function sameLength(name, expected, found) {
  if (expected !== found) throw wrongLength(name, expected, found);
}
/** @param {ArrayLike<number>} s @param {number} i */
const sigmaAt = (s, i) => (s.length === 1 ? s[0] : (s[i] ?? 0));

/** @param {string} name @param {ArrayLike<number>} s @param {number} n */
function checkStdDev(name, s, n) {
  if (s.length !== 1 && s.length !== n) throw wrongLength(name, n, s.length);
  for (let i = 0; i < s.length; i++) {
    if (!Number.isFinite(s[i]) || s[i] < 0) throw invalid(name, 'each value must be finite and 0 or more');
  }
}
/** @param {ArrayLike<number>} edges @param {boolean} allowNegative */
function checkEdges(edges, allowNegative) {
  if (edges.length < 2) throw invalid('lag_edges', 'at least 2 edges are needed');
  allFinite('lag_edges', edges);
  if (!allowNegative && edges[0] < 0) throw invalid('lag_edges', 'each edge must be 0 or more');
  for (let i = 0; i + 1 < edges.length; i++) {
    if (!(edges[i] < edges[i + 1])) throw invalid('lag_edges', 'the edges must increase strictly');
  }
}
/** First index with edges[i] > x. @param {ArrayLike<number>} v @param {number} x */
function upperBound(v, x) {
  let lo = 0;
  let hi = v.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (v[mid] <= x) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}
/** @param {ArrayLike<number>} edges @param {number} lag */
function binOf(edges, lag) {
  const p = upperBound(edges, lag);
  return p === 0 || p >= edges.length ? -1 : p - 1;
}

/**
 * First-order structure function with the noise taken out.
 * @param {ArrayLike<number>} t @param {ArrayLike<number>} y @param {ArrayLike<number>} stdDev
 * @param {ArrayLike<number>} lagEdges @param {'rms' | 'mean-abs'} [estimator]
 * @returns {{ squared: Float64Array, pairs: Float64Array }}
 */
export function structureFunction(t, y, stdDev, lagEdges, estimator = 'rms') {
  sameLength('y', t.length, y.length);
  if (t.length < 2) throw invalid('t', 'at least 2 samples are needed');
  allFinite('t', t);
  allFinite('y', y);
  checkStdDev('std_dev', stdDev, t.length);
  checkEdges(lagEdges, false);
  const m = lagEdges.length - 1;
  const sums = new Float64Array(3 * m);
  const pairs = new Float64Array(m);
  for (let i = 0; i < t.length; i++) {
    const si = sigmaAt(stdDev, i);
    for (let j = i + 1; j < t.length; j++) {
      const k = binOf(lagEdges, Math.abs(t[j] - t[i]));
      if (k < 0) continue;
      const d = y[j] - y[i];
      const sj = sigmaAt(stdDev, j);
      pairs[k] += 1;
      sums[3 * k] += d * d;
      sums[3 * k + 1] += Math.abs(d);
      sums[3 * k + 2] += si * si + sj * sj;
    }
  }
  const squared = new Float64Array(m);
  for (let k = 0; k < m; k++) {
    if (pairs[k] === 0) continue;
    const count = pairs[k];
    const noise = sums[3 * k + 2] / count;
    if (estimator === 'mean-abs') {
      const a = sums[3 * k + 1] / count;
      squared[k] = (Math.PI / 2) * a * a - noise;
    } else {
      squared[k] = sums[3 * k] / count - noise;
    }
  }
  return { squared, pairs };
}

/** @param {ArrayLike<number>} ts @param {ArrayLike<number>} ys @param {number} x */
function interpolate(ts, ys, x) {
  if (x < ts[0] || x > ts[ts.length - 1]) return null;
  const p = upperBound(ts, x);
  if (p >= ts.length) return ys[ys.length - 1];
  const i = p - 1;
  return ys[i] + (ys[p] - ys[i]) * ((x - ts[i]) / (ts[p] - ts[i]));
}
/**
 * @param {ArrayLike<number>} ts @param {ArrayLike<number>} ys @param {ArrayLike<number>} tq
 * @param {ArrayLike<number>} yq @param {number} shift @param {number} minPairs
 * @returns {[number, number] | null}
 */
function pass(ts, ys, tq, yq, shift, minPairs) {
  /** @type {number[]} */
  const us = [];
  /** @type {number[]} */
  const vs = [];
  for (let k = 0; k < tq.length; k++) {
    const u = interpolate(ts, ys, tq[k] + shift);
    if (u !== null) {
      us.push(u);
      vs.push(yq[k]);
    }
  }
  const n = us.length;
  if (n < minPairs) return null;
  let su = 0;
  let sv = 0;
  for (let i = 0; i < n; i++) {
    su += us[i];
    sv += vs[i];
  }
  const mu = su / n;
  const mv = sv / n;
  let suu = 0;
  let svv = 0;
  let suv = 0;
  for (let i = 0; i < n; i++) {
    suu += (us[i] - mu) * (us[i] - mu);
    svv += (vs[i] - mv) * (vs[i] - mv);
    suv += (us[i] - mu) * (vs[i] - mv);
  }
  if (suu <= 0 || svv <= 0) return null;
  return [suv / Math.sqrt(suu * svv), n];
}
/** @param {string} tn @param {ArrayLike<number>} t @param {string} yn @param {ArrayLike<number>} y */
function checkSeries(tn, t, yn, y) {
  sameLength(yn, t.length, y.length);
  if (t.length < 2) throw invalid(tn, 'at least 2 samples are needed');
  allFinite(tn, t);
  allFinite(yn, y);
}

/**
 * Pearson correlation after linear interpolation, for each lag.
 * @param {ArrayLike<number>} tA @param {ArrayLike<number>} a @param {ArrayLike<number>} tB
 * @param {ArrayLike<number>} b @param {ArrayLike<number>} lags
 * @param {{ mode?: 'first' | 'second' | 'both', minPairs?: number }} [options]
 * @returns {{ correlation: Float64Array, pairs: Float64Array }}
 */
export function interpolatedCrossCorrelation(tA, a, tB, b, lags, options = {}) {
  const { mode = 'both', minPairs = 3 } = options;
  checkSeries('t_a', tA, 'a', a);
  checkSeries('t_b', tB, 'b', b);
  for (const [name, t] of /** @type {[string, ArrayLike<number>][]} */ ([['t_a', tA], ['t_b', tB]])) {
    for (let i = 0; i + 1 < t.length; i++) {
      if (!(t[i] < t[i + 1])) throw invalid(name, 'the times must increase strictly');
    }
  }
  allFinite('lags', lags);
  if (minPairs < 3) throw invalid('min_pairs', 'must be 3 or more');
  const correlation = new Float64Array(lags.length);
  const pairs = new Float64Array(lags.length);
  for (let i = 0; i < lags.length; i++) {
    const lag = lags[i];
    const one = (/** @type {boolean} */ first) =>
      first ? pass(tA, a, tB, b, -lag, minPairs) : pass(tB, b, tA, a, lag, minPairs);
    /** @type {[number, number] | null} */
    let result;
    if (mode === 'first') result = one(true);
    else if (mode === 'second') result = one(false);
    else {
      const r1 = one(true);
      const r2 = one(false);
      result = r1 && r2 ? [(r1[0] + r2[0]) / 2, Math.min(r1[1], r2[1])] : null;
    }
    const [r, n] = result ?? [0, 0];
    correlation[i] = r;
    pairs[i] = n;
  }
  return { correlation, pairs };
}

/** @param {string} name @param {ArrayLike<number>} y @param {ArrayLike<number>} s */
function seriesMoments(name, y, s) {
  const n = y.length;
  let sum = 0;
  for (let i = 0; i < n; i++) sum += y[i];
  const mean = sum / n;
  let vs = 0;
  let ns = 0;
  for (let i = 0; i < n; i++) {
    vs += (y[i] - mean) * (y[i] - mean);
    ns += sigmaAt(s, i) * sigmaAt(s, i);
  }
  const net = vs / n - ns / n;
  if (!(net > 0)) throw invalid(name, 'the variance minus the noise variance must be above 0');
  return [mean, Math.sqrt(net)];
}

/**
 * Discrete correlation function of two series with noise. A lag is `tB - tA`.
 * @param {ArrayLike<number>} tA @param {ArrayLike<number>} a @param {ArrayLike<number>} stdDevA
 * @param {ArrayLike<number>} tB @param {ArrayLike<number>} b @param {ArrayLike<number>} stdDevB
 * @param {ArrayLike<number>} lagEdges
 * @returns {{ correlation: Float64Array, stdErr: Float64Array, pairs: Float64Array }}
 */
export function discreteCorrelation(tA, a, stdDevA, tB, b, stdDevB, lagEdges) {
  checkSeries('t_a', tA, 'a', a);
  checkSeries('t_b', tB, 'b', b);
  checkStdDev('std_dev_a', stdDevA, a.length);
  checkStdDev('std_dev_b', stdDevB, b.length);
  checkEdges(lagEdges, true);
  const m = lagEdges.length - 1;
  const [abar, da] = seriesMoments('a', a, stdDevA);
  const [bbar, db] = seriesMoments('b', b, stdDevB);
  const scale = da * db;
  const work = new Float64Array(2 * m);
  const pairs = new Float64Array(m);
  for (let i = 0; i < tA.length; i++) {
    const x = a[i] - abar;
    for (let j = 0; j < tB.length; j++) {
      const k = binOf(lagEdges, tB[j] - tA[i]);
      if (k < 0) continue;
      const u = (x * (b[j] - bbar)) / scale;
      pairs[k] += 1;
      // Welford update of the mean and of the sum of squares about the mean.
      const delta = u - work[2 * k];
      work[2 * k] += delta / pairs[k];
      work[2 * k + 1] += delta * (u - work[2 * k]);
    }
  }
  const correlation = new Float64Array(m);
  const stdErr = new Float64Array(m);
  for (let k = 0; k < m; k++) {
    if (pairs[k] < 2) continue;
    correlation[k] = work[2 * k];
    stdErr[k] = Math.sqrt(work[2 * k + 1] / (pairs[k] * (pairs[k] - 1)));
  }
  return { correlation, stdErr, pairs };
}

/**
 * Excess variance and fractional variability of a series with noise.
 * @param {ArrayLike<number>} y @param {ArrayLike<number>} stdDev
 */
export function excessVariance(y, stdDev) {
  const len = y.length;
  if (len < 2) throw invalid('y', 'at least 2 samples are needed');
  allFinite('y', y);
  checkStdDev('std_dev', stdDev, len);
  const n = len;
  let sum = 0;
  for (let i = 0; i < len; i++) sum += y[i];
  const mean = sum / n;
  if (mean === 0) throw invalid('y', 'the mean must not be 0');
  let vs = 0;
  let ms = 0;
  for (let i = 0; i < len; i++) {
    vs += (y[i] - mean) * (y[i] - mean);
    ms += sigmaAt(stdDev, i) * sigmaAt(stdDev, i);
  }
  const variance = vs / (n - 1);
  const noiseVariance = ms / n;
  const excess = variance - noiseVariance;
  const m2 = mean * mean;
  const normalized = excess / m2;
  const f2 = Math.max(normalized, 0);
  const q1 = (Math.sqrt(2 / n) * noiseVariance) / m2;
  const q2 = (Math.sqrt(noiseVariance / n) * 2 * Math.sqrt(f2)) / Math.abs(mean);
  const normalizedStdErr = Math.sqrt(q1 * q1 + q2 * q2);
  /** @type {number | null} */
  let fractionalVariability = null;
  /** @type {number | null} */
  let fractionalVariabilityStdErr = null;
  if (excess > 0) {
    const f = Math.sqrt(normalized);
    const a = (Math.sqrt(1 / (2 * n)) * noiseVariance) / (m2 * f);
    const b = Math.sqrt(noiseVariance / n) / Math.abs(mean);
    fractionalVariability = f;
    fractionalVariabilityStdErr = Math.sqrt(a * a + b * b);
  }
  return {
    mean, variance, noiseVariance, excessVariance: excess, normalized, normalizedStdErr,
    fractionalVariability, fractionalVariabilityStdErr,
  };
}

/**
 * Fisher z errors of a correlation coefficient (Alexander 2013, Eq. 5 to 8).
 * @param {number} r @param {number} pairs
 */
export function correlationInterval(r, pairs) {
  if (!Number.isFinite(r) || Math.abs(r) >= 1) throw invalid('r', '|r| must be finite and below 1');
  if (!(pairs >= 4)) throw invalid('pairs', 'at least 4 pairs are needed');
  const m = pairs - 1;
  const r2 = r * r;
  const z = 0.5 * Math.log((1 + r) / (1 - r));
  const zbar = z + (r / (2 * m)) * (1 + (5 + r2) / (4 * m) + (11 + 2 * r2 + 3 * r2 * r2) / (8 * m * m));
  const sz2 = (1 / m) * (1 + (4 - r2) / (2 * m) + (22 - 6 * r2 - 3 * r2 * r2) / (6 * m * m));
  const sz = Math.sqrt(sz2);
  return {
    lowerError: Math.abs(Math.tanh(zbar - sz) - r),
    upperError: Math.abs(Math.tanh(zbar + sz) - r),
  };
}

// ---- damped random walk ----

/** @typedef {{ stdDev: number, tau: number }} Walk */

/** @param {string} name @param {number} v */
function positive(name, v) {
  if (!(Number.isFinite(v) && v > 0)) throw invalid(name, 'must be finite and above 0');
  return v;
}
/** @param {string} name @param {number} v */
function nonNegative(name, v) {
  if (!(Number.isFinite(v) && v >= 0)) throw invalid(name, 'must be finite and not negative');
  return v;
}
/** @param {number} sigmaHat @param {number} tau @returns {Walk} */
export function drwFromDrivingAmplitude(sigmaHat, tau) {
  const s = positive('sigma_hat', sigmaHat);
  const tau64 = positive('tau', tau);
  return { stdDev: s * Math.sqrt(tau64 / 2), tau };
}
/** @param {number} sfInfinity @param {number} tau @returns {Walk} */
export function drwFromSfInfinity(sfInfinity, tau) {
  const s = positive('sf_infinity', sfInfinity);
  positive('tau', tau);
  return { stdDev: s / Math.SQRT2, tau };
}
/** @param {Walk} walk */
const parts = (walk) => [positive('walk.std_dev', walk.stdDev), positive('walk.tau', walk.tau)];
/**
 * Checks a lag (the absolute value comes back) or a frequency, the walk and the uncertainties.
 * @param {number} x @param {Walk} walk @param {boolean} isLag @param {number} [stdDevU] @param {number} [tauU]
 */
function setup(x, walk, isLag, stdDevU, tauU) {
  if (isLag && !Number.isFinite(x)) throw invalid('lag', 'must be finite');
  const xv = isLag ? Math.abs(x) : nonNegative('frequency', x);
  const [s, tau] = parts(walk);
  if (stdDevU === undefined || tauU === undefined) return [xv, s, tau, 0, 0];
  return [xv, s, tau, nonNegative('std_dev_u', stdDevU), nonNegative('tau_u', tauU)];
}

/** Covariance sigma^2 exp(-|lag| / tau). @param {number} lag @param {Walk} walk */
export function drwCovariance(lag, walk) {
  const [l, s, tau] = setup(lag, walk, true);
  return s * s * Math.exp(-l / tau);
}
/** @param {number} lag @param {Walk} walk @param {number} stdDevU @param {number} tauU */
export function drwCovarianceU(lag, walk, stdDevU, tauU) {
  const [l, s, tau, us, ut] = setup(lag, walk, true, stdDevU, tauU);
  const e = Math.exp(-l / tau);
  const ds = 2 * s * e;
  const dt = (s * s * e * l) / (tau * tau);
  return { value: s * s * e, stdDev: Math.hypot(ds * us, dt * ut) };
}
/** @param {number} lag @param {Walk} walk */
export function drwStructureFunction(lag, walk) {
  const [l, s, tau] = setup(lag, walk, true);
  return Math.SQRT2 * s * Math.sqrt(-Math.expm1(-l / tau));
}
/** @param {number} lag @param {Walk} walk @param {number} stdDevU @param {number} tauU */
export function drwStructureFunctionU(lag, walk, stdDevU, tauU) {
  const l = lagOf(lag);
  const [s, tau] = parts(walk);
  const [us, ut] = uncertainties(stdDevU, tauU);
  const u = -Math.expm1(-l / tau);
  if (u === 0) return { value: 0, stdDev: 0 };
  const root = Math.sqrt(u);
  const r2 = Math.SQRT2;
  const ds = r2 * root;
  const dt = (-r2 * s * Math.exp(-l / tau) * l) / (tau * tau) / (2 * root);
  return { value: r2 * s * root, stdDev: Math.hypot(ds * us, dt * ut) };
}
/** One-sided power density. @param {number} frequency @param {Walk} walk */
export function drwPower(frequency, walk) {
  const f = nonNegative('frequency', frequency);
  const [s, tau] = parts(walk);
  const a = 2 * Math.PI * tau * f;
  return (4 * s * s * tau) / (1 + a * a);
}
/** @param {number} frequency @param {Walk} walk @param {number} stdDevU @param {number} tauU */
export function drwPowerU(frequency, walk, stdDevU, tauU) {
  const f = nonNegative('frequency', frequency);
  const [s, tau] = parts(walk);
  const [us, ut] = uncertainties(stdDevU, tauU);
  const a = 2 * Math.PI * tau * f;
  const d = 1 + a * a;
  const ds = (8 * s * tau) / d;
  const dt = (4 * s * s * (1 - a * a)) / (d * d);
  return { value: (4 * s * s * tau) / d, stdDev: Math.hypot(ds * us, dt * ut) };
}
/** @param {number} frequency @param {number} amplitude @param {number} bend @param {number} lo @param {number} hi */
function powerLawArgs(frequency, amplitude, bend, lo, hi) {
  positive('frequency', frequency);
  positive('amplitude', amplitude);
  positive('bend_frequency', bend);
  if (!(Number.isFinite(lo) && Number.isFinite(hi))) throw invalid('slope', 'must be finite');
  return frequency / bend;
}
/** @param {number} frequency @param {number} amplitude @param {number} bendFrequency @param {number} slopeLow @param {number} slopeHigh */
export function bendingPowerLaw(frequency, amplitude, bendFrequency, slopeLow, slopeHigh) {
  const x = powerLawArgs(frequency, amplitude, bendFrequency, slopeLow, slopeHigh);
  if (slopeHigh <= slopeLow) throw invalid('slope_high', 'must be above slope_low');
  return (amplitude * Math.pow(x, -slopeLow)) / (1 + Math.pow(x, slopeHigh - slopeLow));
}
/** @param {number} frequency @param {number} amplitude @param {number} breakFrequency @param {number} slopeLow @param {number} slopeHigh */
export function brokenPowerLaw(frequency, amplitude, breakFrequency, slopeLow, slopeHigh) {
  const x = powerLawArgs(frequency, amplitude, breakFrequency, slopeLow, slopeHigh);
  return amplitude * Math.pow(x, -(x <= 1 ? slopeLow : slopeHigh));
}

/**
 * @param {ArrayLike<number>} t @param {ArrayLike<number> | null} y @param {ArrayLike<number>} s
 */
function samples(t, y, s) {
  const n = t.length;
  if (n === 0) throw invalid('t', 'needs at least 1 sample');
  if (y && y.length !== n) throw wrongLength('y', n, y.length);
  if (s.length !== 1 && s.length !== n) throw wrongLength('std_dev', n, s.length);
  let bad = false;
  for (let i = 0; i < n; i++) if (!Number.isFinite(t[i]) || (i + 1 < n && !(t[i] < t[i + 1]))) bad = true;
  if (bad) throw invalid('t', 'must be finite and strictly increasing');
  if (y) for (let i = 0; i < n; i++) if (!Number.isFinite(y[i])) throw invalid('y', 'must be finite');
  for (let i = 0; i < s.length; i++) {
    if (!(Number.isFinite(s[i]) && s[i] >= 0)) throw invalid('std_dev', 'each value must be finite and not negative');
  }
}
/** @param {number} p @param {number} f @param {number} s2 @param {number} sigma2 @param {number} dt @param {number} tau */
function stepState(p, f, s2, sigma2, dt, tau) {
  const r = Math.exp(-dt / tau);
  const oneMinusR2 = -Math.expm1((-2 * dt) / tau);
  return [r, sigma2 * oneMinusR2 + (r * r * p * s2) / f];
}
/** @param {number} f */
function checkF(f) {
  if (!(Number.isFinite(f) && f > 0)) throw new SpectralEstError('overflow', 'drw_log_likelihood', 'the value does not fit');
  return f;
}
/** @param {ArrayLike<number>} t @param {ArrayLike<number>} y @param {ArrayLike<number>} s @param {number} mean @param {number} sigma @param {number} tau */
function likelihood64(t, y, s, mean, sigma, tau) {
  const sigma2 = sigma * sigma;
  let h = 0;
  let p = sigma2;
  let sum = 0;
  for (let i = 0; i < t.length; i++) {
    const si = sigmaAt(s, i);
    const f = checkF(p + si * si);
    const v = y[i] - mean - h;
    sum -= (Math.log(2 * Math.PI * f) + (v * v) / f) / 2;
    if (i + 1 < t.length) {
      const [r, pn] = stepState(p, f, si * si, sigma2, t[i + 1] - t[i], tau);
      h = r * (h + (p / f) * v);
      p = pn;
    }
  }
  return sum;
}
/** @param {number} mean */
function meanArg(mean) {
  if (!Number.isFinite(mean)) throw invalid('mean', 'must be finite');
  return mean;
}
/** Exact log likelihood of an uneven light curve. @param {ArrayLike<number>} t @param {ArrayLike<number>} y @param {ArrayLike<number>} stdDev @param {number} mean @param {Walk} walk */
export function drwLogLikelihood(t, y, stdDev, mean, walk) {
  samples(t, y, stdDev);
  const m = meanArg(mean);
  const [sigma, tau] = parts(walk);
  return likelihood64(t, y, stdDev, m, sigma, tau);
}
/** Best mean, its standard error and the log likelihood. @param {ArrayLike<number>} t @param {ArrayLike<number>} y @param {ArrayLike<number>} stdDev @param {Walk} walk */
export function drwFitMean(t, y, stdDev, walk) {
  samples(t, y, stdDev);
  const [sigma, tau] = parts(walk);
  const sigma2 = sigma * sigma;
  let hy = 0;
  let hw = 0;
  let p = sigma2;
  let a = 0;
  let b = 0;
  for (let i = 0; i < t.length; i++) {
    const s = sigmaAt(stdDev, i);
    const f = checkF(p + s * s);
    const v = y[i] - hy;
    const w = 1 - hw;
    a += (w * w) / f;
    b += (w * v) / f;
    if (i + 1 < t.length) {
      const [r, pn] = stepState(p, f, s * s, sigma2, t[i + 1] - t[i], tau);
      hy = r * (hy + (p / f) * v);
      hw = r * (hw + (p / f) * w);
      p = pn;
    }
  }
  const mean = b / a;
  return { mean, stdErr: 1 / Math.sqrt(a), logLikelihood: likelihood64(t, y, stdDev, mean, sigma, tau) };
}

/**
 * Exact simulation of the walk (SplitMix64 and Box-Muller, the cosine value).
 * @param {ArrayLike<number>} t @param {ArrayLike<number>} stdDev @param {number} mean
 * @param {Walk} walk @param {bigint | number} seed
 * @returns {Float64Array}
 */
export function drwSimulate(t, stdDev, mean, walk, seed) {
  samples(t, null, stdDev);
  const m = meanArg(mean);
  const [sigma, tau] = parts(walk);
  let state = BigInt.asUintN(64, BigInt(seed));
  const next = () => {
    state = BigInt.asUintN(64, state + 0x9e3779b97f4a7c15n);
    let z = state;
    z = BigInt.asUintN(64, (z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n);
    z = BigInt.asUintN(64, (z ^ (z >> 27n)) * 0x94d049bb133111ebn);
    return z ^ (z >> 31n);
  };
  const normal = () => {
    const w1 = next();
    const w2 = next();
    const scale = 1 / 9007199254740992;
    const u1 = Number((w1 >> 11n) + 1n) * scale;
    const u2 = Number(w2 >> 11n) * scale;
    return Math.sqrt(-2 * Math.log(u1)) * Math.cos(2 * Math.PI * u2);
  };
  const out = new Float64Array(t.length);
  let q = 0;
  for (let i = 0; i < t.length; i++) {
    const g = normal();
    const e = normal();
    if (i === 0) q = sigma * g;
    else {
      const dt = t[i] - t[i - 1];
      q = Math.exp(-dt / tau) * q + sigma * Math.sqrt(-Math.expm1((-2 * dt) / tau)) * g;
    }
    out[i] = m + q + sigmaAt(stdDev, i) * e;
  }
  return out;
}

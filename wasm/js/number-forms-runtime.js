// Checked conversions shared by the generated number forms.
import { SpectralEstError } from './index.js';

/** @param {string} name @param {string} reason @returns {never} */
function refused(name, reason) {
  throw new SpectralEstError('input', name, reason);
}

/** @param {any} value @param {string} name @returns {bigint} */
function integer(value, name) {
  if (typeof value !== 'bigint' || value < -(2n ** 63n) || value >= 2n ** 63n) {
    return refused(name, 'must be a signed 64-bit bigint');
  }
  return value;
}

/** Round a fraction once to binary64, with ties to even.
 * @param {any} value @param {string} name @returns {number}
 */
function ratio(value, name) {
  let num = integer(typeof value === 'bigint' ? value : value?.num, name);
  let den = typeof value === 'bigint' ? 1n : integer(value?.den, name);
  if (den === 0n) return refused(name, 'denominator must not be zero');
  if (num % den === 0n) {
    const n = num / den;
    const result = Number(n);
    if (BigInt(result) !== n) return refused(name, 'integer must be exactly representable in float64');
    return result;
  }
  const negative = (num < 0n) !== (den < 0n);
  num = num < 0n ? -num : num;
  den = den < 0n ? -den : den;
  let exponent = num.toString(2).length - den.toString(2).length;
  if (exponent >= 0 ? num < (den << BigInt(exponent)) : (num << BigInt(-exponent)) < den) exponent--;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? num << BigInt(shift) : num;
  const denominator = shift >= 0 ? den : den << BigInt(-shift);
  let bits = numerator / denominator;
  const remainder = numerator % denominator;
  if (2n * remainder > denominator || (2n * remainder === denominator && bits % 2n !== 0n)) bits++;
  return (negative ? -1 : 1) * Number(bits) * 2 ** (exponent - 52);
}

/** @param {any} value @param {string} name @returns {number} */
function single(value, name) {
  if (typeof value !== 'number' || !Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
    return refused(name, 'must be finite and in the float32 range');
  }
  return Math.fround(value);
}

/** Convert real fields, while preserving counts, flags and enumeration values.
 * @param {any} value @param {string} mode @param {string} name @returns {any}
 */
export function convert(value, mode, name) {
  if (value === undefined || value === null || typeof value === 'string' || typeof value === 'boolean') return value;
  const scalar = mode === 'F32' ? single : ratio;
  if (Array.isArray(value) || ArrayBuffer.isView(value)) {
    return Array.from(/** @type {ArrayLike<any>} */ (value), item => convert(item, mode, name));
  }
  if (typeof value === 'object' && !('num' in value || 'den' in value)) {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key,
      ['overlap', 'terms', 'fitMean', 'count', 'minPairs'].includes(key) ? item : convert(item, mode, name + '.' + key)]));
  }
  return scalar(value, name);
}

/** Round each real result and retain counts and null results.
 * @param {any} value @returns {any}
 */
export function rounded(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (value instanceof Float64Array) return value.map(Math.fround);
  if (Array.isArray(value)) return value.map(rounded);
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key,
      ['frames', 'segments', 'pairs'].includes(key) ? item : rounded(item)]));
  }
  return value;
}

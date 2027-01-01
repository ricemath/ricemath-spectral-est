// Number forms must follow the table and reject loss of integer precision.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as api from '../js/index.js';

const allRows = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trim().split('\n').slice(1).map(line => line.split('\t'));
// Table calls are for Rust, C and Python; see docs/language-coverage.md.
const table = allRows.filter(row => row[0] !== 'batch');
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

test('batch forms use the documented scalar calls', () => {
  const coverage = readFileSync(new URL('../../docs/language-coverage.md', import.meta.url), 'utf8');
  assert.ok(coverage.includes('| wasm | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |'));
  const batches = allRows.filter(row => row[0] === 'batch');
  assert.equal(batches.length, 3);
  for (const row of batches) {
    const name = camel(row[1]);
    const scalar = name.replace(/Batch$/, '');
    assert.notEqual(scalar, name);
    for (const suffix of ['', 'F32', 'Ratio']) {
      assert.equal(api[name + suffix], undefined, name + suffix);
      assert.equal(typeof api[scalar + suffix], 'function', scalar + suffix);
    }
  }
});

test('every table form has a public function and declaration', () => {
  const types = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  for (const row of table) {
    for (const [column, suffix] of [[3, 'F32'], [5, 'Ratio']]) {
      const name = camel(row[1]) + suffix;
      if (row[column] === '-') {
        assert.equal(api[name], undefined, name);
      } else {
        assert.equal(typeof api[name], 'function', name);
        assert.ok(types.includes(`function ${name}(`), name);
      }
    }
  }
});

test('rounded ratio forms reject integers lost by float64 and invalid fractions', () => {
  assert.throws(() => api.bendingPowerLawRatio(2n ** 53n + 1n, 3n, 1n, 0n, 2n));
  assert.throws(() => api.bendingPowerLawRatio({ num: 1n, den: 0n }, 3n, 1n, 0n, 2n));
  assert.throws(() => api.bendingPowerLawRatio(2n ** 63n, 3n, 1n, 0n, 2n));
  assert.equal(api.bendingPowerLawRatio(1n, { num: 6n, den: 2n }, 1n, 0n, 2n),
    api.bendingPowerLaw(1, 3, 1, 0, 2));
});

test('f32 rounds inputs and results and rejects overflow', () => {
  const x = 1 + 2 ** -25;
  assert.equal(api.bendingPowerLawF32(x, 3, 1, 0, 2),
    Math.fround(api.bendingPowerLaw(Math.fround(x), 3, 1, 0, 2)));
  assert.throws(() => api.bendingPowerLawF32(2 ** 128, 3, 1, 0, 2));
});

// Parse the small Rust expression vocabulary used by the table examples.
function split(text) {
  let depth = 0;
  let start = 0;
  const parts = [];
  for (let i = 0; i < text.length; i++) {
    if ('([{'.includes(text[i])) depth++;
    if (')]}'.includes(text[i])) depth--;
    if (text[i] === ',' && depth === 0) {
      parts.push(text.slice(start, i).trim());
      start = i + 1;
    }
  }
  parts.push(text.slice(start).trim());
  return parts;
}

function expression(text) {
  text = text.replace(/^&(?:mut )?/, '').replace(/f64\b/g, '').trim();
  if (text.startsWith('[')) {
    const inner = text.slice(1, -1);
    const repeat = inner.match(/^(.*); (\d+)$/);
    return repeat ? Array.from({ length: Number(repeat[2]) }, () => expression(repeat[1])) : split(inner).flatMap(expression);
  }
  if (text === 'Complex::ZERO') return [0, 0];
  if (text.startsWith('Complex::new(')) return split(text.slice(13, -1)).map(expression);
  if (text.endsWith('::default()')) return {};
  if (text.includes('{')) {
    return Object.fromEntries(split(text.slice(text.indexOf('{') + 1, -1)).map(field => {
      const colon = field.indexOf(':');
      return [camel(field.slice(0, colon).trim()), expression(field.slice(colon + 1))];
    }));
  }
  const enums = { 'Scaling::Density': 'density', 'Detrend::None': 'none',
    'StructureEstimator::RootMeanSquare': 'rms', 'Interpolate::Both': 'both' };
  if (text in enums) return enums[text];
  if (text === 'true' || text === 'false') return text === 'true';
  const value = Number(text);
  assert.ok(Number.isFinite(value), `unparsed example: ${text}`);
  return value;
}

function example(row) {
  const name = row[1];
  if (!row[8]) {
    const x = [1, 0, 0, 1, -1, 0, 0, -1];
    if (name === 'polar') return [{ re: 3, im: 4 }, { re: 0, im: 0, covariance: 0 }];
    if (name === 'cross_spectrum_scratch_len') return [4];
    if (name === 'cosine_window') return ['hann', 'periodic', 4];
    return name === 'naff' ? [x, 1] : [x];
  }
  const a = split(row[8]).map(expression);
  switch (name) {
    case 'kaiser': return [a[0], a[1].length];
    case 'dpss': return [a[0], a[1], a[2].length / a[1]];
    case 'periodogram': return [...a.slice(0, 3), { scaling: a[3], detrend: a[4] }];
    case 'cross_spectrum': case 'coherence': case 'transfer_h1': case 'transfer_h2':
      return a.slice(0, 5);
    case 'welch': return a.slice(0, 4);
    case 'stft': case 'istft': return a.slice(0, 3);
    case 'analytic_signal': return a.slice(0, 1);
    case 'multitaper': case 'multitaper_adaptive': case 'multitaper_f_test':
      return [a[0], a[1], a[2].halfBandwidth, a[2].count];
    case 'lomb_scargle': case 'lomb_scargle_fast':
      return [a[0], a[1], a[3], a[4]];
    case 'structure_function': return a.slice(0, 5);
    case 'interpolated_cross_correlation':
      return [...a.slice(0, 5), { mode: a[5], minPairs: a[6] }];
    case 'discrete_correlation': return a.slice(0, 7);
    case 'drw_simulate': return a.slice(0, 5);
    default: return a;
  }
}

const whole = new Set(['length', 'count', 'hop', 'tapers', 'samples', 'pairs', 'seed', 'n',
  'overlap', 'terms', 'fitMean', 'minPairs', 'frames', 'segments']);
function mapReal(value, operation, key = '') {
  if (whole.has(key) && typeof value === 'number') return value;
  if (typeof value === 'number') return operation(value);
  if (Array.isArray(value) || value instanceof Float64Array) return Array.from(value, item => mapReal(item, operation));
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value)
    .map(([k, item]) => [k, mapReal(item, operation, k)]));
  return value;
}

// Decimal examples become exact fractions from their printed decimal value.
function exact(value) {
  const fraction = String(value).split('.');
  const den = 10n ** BigInt(fraction[1]?.length ?? 0);
  const num = BigInt(String(value).replace('.', ''));
  return den === 1n ? num : { num, den };
}

await api.init();

const declarations = readFileSync(new URL('../js/index.d.ts', import.meta.url), 'utf8');
for (const row of table) {
  for (const [column, suffix] of [[3, 'F32'], [5, 'Ratio']]) {
    if (row[column] === '-') continue;
    const name = camel(row[1]);
    test(`${name}${suffix} runs the table example`, async () => {
      // The wasm file is built by the package step before these tests.
      if (name === 'cosineWindow') await api.init();
      const args = example(row);
      const params = declarations.match(new RegExp(`export function ${name}\\((.*)\\):`))[1];
      const keys = split(params).map(part => part.split(':')[0].replace('?', ''));
      const roundedArgs = args.map((arg, i) => mapReal(arg, Math.fround, keys[i]));
      const exactArgs = args.map((arg, i) => mapReal(arg, exact, keys[i]));
      let expected;
      try {
        expected = api[name](...(suffix === 'F32' ? roundedArgs : args));
      } catch (error) {
        // Compare existing binding errors too: the table uses minPairs=2,
        // while JavaScript requires 3. A rounded decimal grid can also lose equal steps.
        const grid = name + suffix === 'lombScargleFastF32';
        assert.ok(grid || name === 'interpolatedCrossCorrelation', error.message);
        assert.equal(error.argument, grid ? 'frequencies' : 'min_pairs');
        assert.throws(() => api[name + suffix](...(suffix === 'F32' ? args : exactArgs)), other =>
          other.kind === error.kind && other.argument === error.argument && other.reason === error.reason);
        const valid = [...args];
        if (grid) valid[2] = [0.125, 0.25, 0.375, 0.5];
        else valid[5] = { ...valid[5], minPairs: 3 };
        const realArgs = valid.map((arg, i) => mapReal(arg, Math.fround, keys[i]));
        const ratioArgs = valid.map((arg, i) => mapReal(arg, exact, keys[i]));
        assert.deepEqual(mapReal(api[name + suffix](...(suffix === 'F32' ? valid : ratioArgs)), x => x),
          mapReal(api[name](...(suffix === 'F32' ? realArgs : valid)), suffix === 'F32' ? Math.fround : x => x));
        return;
      }
      const result = api[name + suffix](...(suffix === 'F32' ? args : exactArgs));
      assert.deepEqual(mapReal(result, x => x), mapReal(expected, suffix === 'F32' ? Math.fround : x => x));
    });
  }
}

test('ratio inputs check signed range and preserve exactly representable large integers', () => {
  for (const bad of [-(2n ** 63n) - 1n, 2n ** 63n, 1, null, '1']) {
    assert.throws(() => api.coherentGainRatio([bad]), api.SpectralEstError);
  }
  for (const bad of [{ num: 1n, den: 2n ** 63n }, { num: 2n ** 63n, den: 1n },
    { num: 1n, den: 0n }, { num: 2n ** 53n + 1n, den: 1n }]) {
    assert.throws(() => api.coherentGainRatio([bad]), api.SpectralEstError);
  }
  assert.equal(api.coherentGainRatio([2n ** 53n]), 2 ** 53);
  assert.equal(api.coherentGainRatio([-(2n ** 63n)]), -(2 ** 63));
  assert.equal(api.coherentGainRatio(new BigInt64Array([1n, 2n])), 1.5);
  assert.equal(api.coherentGainRatio([{ num: 1n, den: -2n }, 1n]), 0.25);
});

test('f32 applies to array and structure fields without rounding counts', () => {
  assert.throws(() => api.coherentGainF32([2 ** 128]), api.SpectralEstError);
  assert.throws(() => api.drwCovarianceF32(1, { stdDev: 1, tau: 2 ** 128 }), api.SpectralEstError);
  assert.equal(api.crossSpectrumScratchLenF32(2 ** 24 + 1), api.crossSpectrumScratchLen(2 ** 24 + 1));
  for (const value of [NaN, Infinity, -Infinity]) {
    assert.throws(() => api.coherentGainF32([value]), api.SpectralEstError);
  }
});

test('F32 and Ratio retain uncertainty overloads', () => {
  const x = [1, 2, 3, 5, 2, 4, 1, 3];
  const window = [1, 1, 1, 1];
  const options = { stdDev: 0.125, overlap: 2 };
  assert.deepEqual(api.welchF32(x, 1, window, options),
    Object.fromEntries(Object.entries(api.welch(x, 1, window, options))
      .map(([key, value]) => [key, value.map(Math.fround)])));
  assert.deepEqual(api.welchRatio(x.map(BigInt), 1n, window.map(BigInt),
    { stdDev: { num: 1n, den: 8n }, overlap: 2 }), api.welch(x, 1, window, options));
});

test('fractions round once with ties to even', () => {
  const unit = 2n ** 53n;
  assert.equal(api.coherentGainRatio([{ num: unit, den: unit + 1n }]), 1 - 2 ** -53);
  assert.equal(api.coherentGainRatio([{ num: unit + 1n, den: unit }]), 1);
  assert.equal(api.coherentGainRatio([{ num: unit + 3n, den: unit }]), 1 + 2 ** -51);
  assert.equal(api.coherentGainRatio([{ num: -unit, den: unit + 1n }]), -(1 - 2 ** -53));
});

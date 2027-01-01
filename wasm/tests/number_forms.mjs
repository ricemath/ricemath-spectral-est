// Number forms must follow the table and reject loss of integer precision.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as api from '../js/index.js';

const table = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trim().split('\n').slice(1).map(line => line.split('\t'));
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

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

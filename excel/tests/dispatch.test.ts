import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as wasm from '../../wasm/js/index.js';
import { engine, setEngine } from '../src/engine.ts';
import { coherentGain, dpss, kaiser, noiseBandwidth } from '../src/functions.ts';

const path = process.env.RICEMATH_SPECTRAL_EST_WASM;

await test('engine() before setEngine throws', (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test('the module loads from RICEMATH_SPECTRAL_EST_WASM', (): void => {
  assert.ok(path !== undefined && path !== '', 'RICEMATH_SPECTRAL_EST_WASM is not set');
  wasm.initSync(readFileSync(path));
  setEngine({ f64: wasm });
});

await test('each function equals the wrapper member bit for bit', (): void => {
  const window = Array.from(wasm.kaiser(8, 16));
  const column = window.map((v) => [v]);
  assert.deepEqual(kaiser(8, 16), column);
  assert.equal(Object.is(coherentGain(column), wasm.coherentGain(window)), true);
  assert.equal(Object.is(noiseBandwidth(column), wasm.noiseBandwidth(window)), true);
  const direct = wasm.dpss(2.5, 3, 32);
  const rows = dpss(2.5, 3, 32);
  assert.equal(rows.length, 3);
  rows.forEach((row, i): void => {
    assert.deepEqual(row.slice(0, 32), Array.from(direct.tapers.subarray(i * 32, (i + 1) * 32)));
    assert.equal(row[32], direct.ratios[i]);
  });
});

await test('an invalid input throws #NUM! naming the input', (): void => {
  assert.throws(
    () => kaiser(8, 0),
    (error: Error): boolean => error.name === '#NUM!' && error.message.includes('length'),
  );
});

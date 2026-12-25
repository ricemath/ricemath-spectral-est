// Given blocks of samples, when WelchStream pushes and finishes them, then the power is the power
// of welch() on the whole record. Run: node --test wasm/tests/welch_stream.mjs (needs the wasm file).
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { test } from 'node:test';
import * as lib from '../js/index.js';

const wasm = new URL('../js/ricemath_spectral_est.wasm', import.meta.url);
const skip = !fs.existsSync(wasm);
if (!skip) lib.initSync(fs.readFileSync(wasm));

test('welch push and finish match welch on the whole record', { skip }, () => {
  const x = Array.from({ length: 24 }, (_, k) => Math.sin(0.7 * k) + 0.1 * k);
  const window = lib.cosineWindow('hann', 'periodic', 8);
  const stream = new lib.WelchStream(1, window, { overlap: 4 });
  stream.push(x.slice(0, 5));
  stream.push(x.slice(5, 17));
  stream.push(x.slice(17));
  const got = stream.finish();
  const want = lib.welch(x, 1, window, { overlap: 4 });
  assert.ok(got.segments > 0);
  assert.equal(got.power.length, want.length);
  want.forEach((w, k) => assert.ok(Math.abs(got.power[k] - w) <= 1e-12 * (1 + Math.abs(w)), `bin ${k}`));
});

test('welch push and finish give the library error for an invalid input', { skip }, () => {
  const window = lib.cosineWindow('hann', 'periodic', 8);
  assert.throws(() => new lib.WelchStream(-1, window), lib.SpectralEstError);
  const stream = new lib.WelchStream(1, window);
  assert.throws(() => stream.push([Number.NaN]), lib.SpectralEstError);
  assert.throws(() => stream.finish(), lib.SpectralEstError);
});

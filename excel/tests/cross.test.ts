import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as wasm from '../../wasm/js/index.js';
import { setEngine } from '../src/engine.ts';
import * as fn from '../src/functions.ts';
import { list } from './lib/fixtures.ts';

const path = process.env.RICEMATH_SPECTRAL_EST_WASM;
assert.ok(path !== undefined && path !== '', 'RICEMATH_SPECTRAL_EST_WASM is not set');
wasm.initSync(readFileSync(path));
setEngine({ f64: wasm });

const col = (values: ArrayLike<number>): number[][] => Array.from(values, (v) => [v]);
const rows = readFileSync(new URL('../../tests/fixtures/cross.tsv', import.meta.url), 'utf8')
  .split('\n')
  .filter((line) => line !== '' && !line.startsWith('#'))
  .slice(1)
  .map((line) => line.split('\t'));

type Call = (
  x: number[][],
  y: number[][],
  rate: number,
  window: number[][],
  overlap: number,
  detrend: number,
  scaling: number,
) => number[][];

/** Runs `run` on each reference row of `name` with the arguments of the row. */
function replay(
  name: string,
  run: Call,
  check: (got: number[][], value: string, scale: number) => void,
): number {
  let count = 0;
  for (const [row = '', argText = '', , value = '', scaleText = ''] of rows) {
    if (row !== name) continue;
    const a = argText.split(';');
    const n = Number(a[1]);
    const window = col(wasm.cosineWindow(a[3] === 'hann' ? 'hann' : 'rectangular', 'periodic', n));
    const got = run(
      col(list(a[6] ?? '')),
      col(list(a[7] ?? '')),
      Number(a[0]),
      window,
      Number(a[2]),
      a[4] === 'none' ? 0 : 1,
      a[5] === 'density' ? 0 : 1,
    );
    check(got, value, Number(scaleText));
    count += 1;
  }
  return count;
}

const complexCheck =
  (name: string) =>
  (got: number[][], value: string, scale: number): void => {
    const [re = '', im = ''] = value.split('|');
    const wantRe = list(re);
    const wantIm = list(im);
    wantRe.forEach((w, k): void => {
      if (name === 'cross' || w !== 0 || wantIm[k] !== 0) {
        assert.ok(Math.abs((got[k]?.[0] ?? NaN) - w) <= 1e-10 * scale, `${name} re[${String(k)}]`);
        assert.ok(
          Math.abs((got[k]?.[1] ?? NaN) - (wantIm[k] ?? NaN)) <= 1e-10 * scale,
          `${name} im[${String(k)}]`,
        );
      }
    });
  };

await test('the cross spectrum and the transfer functions equal the reference file', (): void => {
  assert.ok(replay('cross', fn.crossSpectrum, complexCheck('cross')) > 0);
  assert.ok(replay('h1', fn.transferH1, complexCheck('h1')) > 0);
  assert.ok(replay('h2', fn.transferH2, complexCheck('h2')) > 0);
});

await test('the coherence equals the reference file', (): void => {
  const count = replay('coherence', fn.coherence, (got, value): void => {
    list(value).forEach((w, k): void => {
      const g = got[k]?.[0] ?? NaN;
      assert.ok(g >= 0 && g <= 1);
      if (w !== 0) assert.ok(Math.abs(g - w) <= 1e-10, `coherence[${String(k)}]`);
    });
  });
  assert.ok(count > 0);
});

await test('the periodogram, the scratch length and an invalid input', (): void => {
  const window = col(wasm.cosineWindow('hann', 'periodic', 16));
  const x = col(Array.from({ length: 16 }, (_, t) => Math.sin(0.37 * t)));
  assert.deepEqual(fn.periodogram(x, 2, window, 0, 0), fn.welch(x, 2, window, 0, 0, 0));
  assert.equal(fn.crossSpectrumScratchLen(16), 32);
  assert.throws(
    () => fn.coherence(x, x.slice(1), 2, window, 0, 0, 0),
    (error: Error): boolean => error.name === '#NUM!',
  );
  assert.throws(
    () => fn.crossSpectrum(x, x, 2, window, 0, 5, 0),
    (error: Error): boolean => error.name === '#NUM!',
  );
});

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as wasm from '../../wasm/js/index.js';
import { setEngine } from '../src/engine.ts';
import * as fn from '../src/functions.ts';
import { list } from './lib/fixtures.ts';

// The light-curve functions are plain JavaScript: no wasm file is needed.
setEngine({ f64: wasm });

const col = (values: ArrayLike<number>): number[][] => Array.from(values, (v) => [v]);
const rows = readFileSync(new URL('../../tests/fixtures/drw.tsv', import.meta.url), 'utf8')
  .split('\n')
  .filter((line) => line !== '' && !line.startsWith('#'))
  .slice(1)
  .map((line) => line.split('\t'));

const near = (got: number, want: number, scale: number, tol: number): void => {
  assert.ok(Math.abs(got - want) <= tol * scale, `${String(got)} vs ${String(want)}`);
};

await test('the log likelihood and the best mean equal the reference file', (): void => {
  let count = 0;
  for (const [name = '', argText = '', , value = '', scaleText = ''] of rows) {
    const a = argText.split(';');
    const scale = Math.max(Number(scaleText), 1);
    if (name === 'log_likelihood') {
      const got = fn.drwLogLikelihood(
        col(list(a[0] ?? '')),
        col(list(a[1] ?? '')),
        col(list(a[2] ?? '')),
        Number(a[3]),
        Number(a[4]),
        Number(a[5]),
      );
      near(got, Number(value), scale, 1e-11);
      count += 1;
    } else if (name === 'fit_mean') {
      const got = fn.drwFitMean(
        col(list(a[0] ?? '')),
        col(list(a[1] ?? '')),
        col(list(a[2] ?? '')),
        Number(a[3]),
        Number(a[4]),
      )[0];
      const want = list(value);
      [0, 1, 2].forEach((i) => {
        near(got?.[i] ?? NaN, want[i] ?? NaN, scale, 1e-10);
      });
      count += 1;
    }
  }
  assert.equal(count, 24);
});

await test('the model functions and the simulation equal the reference file', (): void => {
  let count = 0;
  for (const [name = '', argText = '', , value = '', scaleText = ''] of rows) {
    const a = argText.split(';');
    if (name === 'covariance' || name === 'structure_function' || name === 'power') {
      const call =
        name === 'covariance'
          ? fn.drwCovariance
          : name === 'power'
            ? fn.drwPower
            : fn.drwStructureFunction;
      near(call(Number(a[0]), Number(a[1]), Number(a[2])), Number(value), Number(scaleText), 1e-14);
      count += 1;
    } else if (name === 'simulate') {
      const got = fn.drwSimulate(
        col(list(a[0] ?? '')),
        col(list(a[1] ?? '')),
        Number(a[2]),
        Number(a[3]),
        Number(a[4]),
        Number(a[5]),
      );
      list(value).forEach((v, i) => {
        near(got[i]?.[0] ?? NaN, v, 1, 1e-12);
      });
      count += 1;
    }
  }
  assert.equal(count, 33);
});

await test('the statistics give the rows of the wrapper', (): void => {
  const t = col([0, 1, 2, 3, 4]);
  const y = col([1, 3, 2, 5, 4]);
  const sf = fn.structureFunction(t, y, [[0]], col([0.5, 1.5, 2.5, 4.5]), 0);
  assert.deepEqual(
    sf.map((r) => r[1]),
    [4, 3, 3],
  );
  const ev = fn.excessVariance(y, [[0]])[0];
  assert.equal(ev?.[0], 3);
  assert.equal(ev?.[1], 2.5);
  const self = fn.interpolatedCrossCorrelation(t, y, t, y, [[0]], 2, 3);
  near(self[0]?.[0] ?? NaN, 1, 1, 1e-14);
  assert.equal(self[0]?.[1], 5);
  const ci = fn.correlationInterval(0.5, 20)[0];
  assert.ok((ci?.[0] ?? 0) > 0 && (ci?.[1] ?? 0) > 0);
  assert.deepEqual(fn.drwFromDrivingAmplitude(2, 8), [[4, 8]]);
  assert.ok(
    fn.discreteCorrelation(t, y, [[0.1]], t, y, [[0.1]], col([-0.5, 0.5, 1.5])).length === 2,
  );
});

await test('a bad input gives #NUM! naming the input', (): void => {
  for (const call of [
    (): unknown => fn.drwCovariance(1, -1, 1),
    (): unknown => fn.correlationInterval(1, 10),
    (): unknown => fn.structureFunction(col([0, 1]), col([1, 2]), [[0]], col([1, 1]), 0),
    (): unknown => fn.drwSimulate(col([0, 1]), [[0]], 0, 1, 1, -1),
    (): unknown => fn.structureFunction(col([0, 1]), col([1, 2]), [[0]], col([0, 1]), 5),
  ]) {
    assert.throws(call, (e: Error): boolean => e.name === '#NUM!');
  }
});

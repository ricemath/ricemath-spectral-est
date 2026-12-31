// D5.6, D5.14, D5.15 under Node: shared fresh points, reachable error kinds, and the
// uncertainty of the damped random walk, each compared with the Rust result.
// Usage: node wasm/tests/binding.mjs expected.json
import assert from 'node:assert/strict';
import fs from 'node:fs';
import * as lib from '../js/index.js';

// Given an uninitialized module, when a wasm call runs, then all error fields survive.
assert.throws(() => lib.kaiser(1, 3), (e) => {
  assert.ok(e instanceof lib.SpectralEstError);
  assert.equal(e.kind, 'init');
  assert.equal(e.argument, 'rm_spectralest_kaiser');
  assert.equal(e.reason, 'call init() or initSync() first');
  return true;
});

lib.initSync(fs.readFileSync(new URL('../js/ricemath_spectral_est.wasm', import.meta.url)));
const expected = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const unbits = (h) => new DataView(new BigUint64Array([BigInt(`0x${h}`)]).buffer).getFloat64(0, true);

// Given one fresh point per function, when wasm answers it, then it agrees with the oracle.
const points = (name) => fs.readFileSync(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8')
  .split('\n').filter((l) => l.startsWith(`${name}\t`)).map((l) => l.split('\t'));
const first = (name) => {
  const c = points(name)[0];
  return { inputs: c.slice(1, -2).map(Number), want: c[c.length - 2].split(',').map(Number) };
};
const agree = (got, want, label) => {
  assert.equal(got.length, want.length, label);
  const scale = Math.max(1, ...want.map(Math.abs));
  want.forEach((w, i) => assert.ok(Math.abs(got[i] - w) <= 1e-12 * scale, `${label}[${i}]: ${got[i]} != ${w}`));
};
let p = first('kaiser');
agree(lib.kaiser(p.inputs[0], p.inputs[1]), p.want, 'kaiser');
p = first('polar');
const r = lib.polar({ re: p.inputs[0], im: p.inputs[1] }, { re: p.inputs[2], im: p.inputs[3], covariance: p.inputs[4] });
agree([r.amplitude, r.amplitudeStdDev, r.phase, r.phaseStdDev], p.want, 'polar');
p = first('false_alarm_probability');
agree([lib.falseAlarmProbability(p.inputs[0], p.inputs[1], { terms: p.inputs[2], fitMean: p.inputs[3] === 1 })], p.want, 'false_alarm_probability');
p = first('drw_power');
agree([lib.drwPower(p.inputs[0], { stdDev: p.inputs[1], tau: p.inputs[2] })], p.want, 'drw_power');

// Given an invalid call, when wasm throws, then kind, argument and reason are the Rust ones.
const calls = {
  kaiserBeta: () => lib.kaiser(-1, 3),
  kaiserLength: () => lib.kaiser(1, 0),
  polarValue: () => lib.polar({ re: NaN, im: 0 }, { re: 1, im: 1, covariance: 0 }),
  falseAlarmPower: () => lib.falseAlarmProbability(1.5, 20),
  drwPowerWalk: () => lib.drwPower(0.1, { stdDev: 0, tau: 1 }),
  drwPowerUStdDev: () => lib.drwPowerU(0.1, { stdDev: 1, tau: 1 }, -1, 0.1),
  drwLikelihoodOverflow: () => lib.drwLogLikelihood([0, 1], [0, 0], [0, 0], 0, { stdDev: 1e200, tau: 1 }),
  welchOverlap: () => lib.welch([1, 2, 3, 4], 1, [1, 1], { overlap: 5 }),
  welchLength: () => lib.welch([1, 2, 3, 4], 1, [1, 1, 1, 1, 1, 1], {}),
};
for (const [name, call] of Object.entries(calls)) {
  const want = expected.errors[name];
  assert.ok(want, `no Rust error for ${name}`);
  assert.throws(call, (e) => {
    assert.equal(e.kind, want.kind, `${name} kind`);
    assert.equal(e.argument, want.argument, `${name} argument`);
    assert.equal(typeof e.reason, 'string', `${name} reason type`);
    assert.ok(e.reason.length > 0, `${name} reason`);
    if (want.reason !== null) assert.equal(e.reason, want.reason, `${name} reason`);
    return true;
  });
}

// Given the stdDev paths of the damped random walk, when wasm runs them, then the results agree with Rust to 1e-14.
const walk = { stdDev: 1.5, tau: 2 };
for (const [name, fn] of [['covariance', lib.drwCovarianceU], ['structure', lib.drwStructureFunctionU], ['power', lib.drwPowerU]]) {
  const got = fn(0.75, walk, 0.125, 0.25);
  const [v, u] = expected.drw[name].map(unbits);
  // The light-curve functions are plain JavaScript, so Math.exp may differ from libm by an ulp.
  assert.ok(Math.abs(got.value - v) <= 1e-14 * Math.abs(v), `${name} value`);
  assert.ok(Math.abs(got.stdDev - u) <= 1e-14 * Math.abs(u), `${name} stdDev`);
}
console.log('binding checks ok');

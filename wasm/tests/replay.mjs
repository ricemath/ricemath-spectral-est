// Replays tests/fixtures/values.tsv through the wasm package, and compares the uncertainty
// functions with the Rust results bit by bit. Usage: node wasm/tests/replay.mjs expected.json
import assert from 'node:assert/strict';
import fs from 'node:fs';
import * as lib from '../js/index.js';

lib.initSync(fs.readFileSync(new URL('../js/ricemath_spectral_est.wasm', import.meta.url)));
const EPS = Number.EPSILON;

const rows = (name) => {
  const found = fs.readFileSync(new URL('../../tests/fixtures/values.tsv', import.meta.url), 'utf8')
    .split('\n').slice(2).filter((l) => l.startsWith(`${name}\t`)).map((l) => l.split('\t'))
    .map((c) => ({ args: c[1].split(';'), error: c[2], value: c[3], scale: Number(c[4]) }));
  assert.ok(found.length > 0, `no fixture rows for ${name}`);
  return found;
};
const list = (text) => text.split(',').filter((t) => t !== '').map(Number);
const counts = {};
const close = (got, want, limit, label) => {
  assert.equal(got.length, want.length, `${label}: length`);
  assert.ok(want.length > 0 && limit > 0, `${label}: a replay needs values and a route bound`);
  counts[label] = (counts[label] ?? 0) + want.length;
  want.forEach((w, k) => assert.ok(Math.abs(got[k] - w) <= limit, `${label}[${k}]: ${got[k]} != ${w}`));
};
const camel = (s) => s.replace(/_(.)/g, (_, c) => c.toUpperCase());
const hann = (n) => lib.cosineWindow('hann', 'periodic', n);

// Given the fixtures, when Node replays them, then the results are the Rust results.
for (const r of rows('cosine_window')) {
  close(lib.cosineWindow(camel(r.args[0]), r.args[1], Number(r.args[2])), list(r.value), 8 * EPS * r.scale, 'window');
}
for (const r of rows('kaiser')) {
  close(lib.kaiser(Number(r.args[0]), Number(r.args[1])), list(r.value), 128 * EPS * r.scale, 'kaiser');
}
for (const name of ['dpss', 'dpss_ratios']) {
  for (const r of rows(name)) {
    const got = lib.dpss(Number(r.args[1]), Number(r.args[2]), Number(r.args[0]));
    close(name === 'dpss' ? got.tapers : got.ratios, list(r.value), 256 * EPS * r.scale, name);
  }
}
for (const r of rows('polar')) {
  const v = r.args.map(Number);
  const p = lib.polar({ re: v[0], im: v[1] }, { re: v[2], im: v[3], covariance: v[4] });
  close([p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev], list(r.value), 1e-14 * (1 + 10), 'polar');
}
for (const r of rows('welch')) {
  const n = Number(r.args[1]);
  const window = r.args[3] === 'hann' ? hann(n) : lib.cosineWindow('rectangular', 'periodic', n);
  const power = lib.welch(list(r.args[6]), Number(r.args[0]), window, {
    overlap: Number(r.args[2]), detrend: r.args[4], scaling: r.args[5],
  });
  const want = list(r.value);
  close(power, want.slice(power.length), 64 * EPS * r.scale, 'welch');
}
for (const r of rows('stft')) {
  const n = Number(r.args[0]);
  const got = lib.stft(list(r.args[2]), hann(n), Number(r.args[1]));
  close(got.values, list(r.value), 128 * EPS * r.scale, 'stft');
  const rect = lib.cosineWindow('rectangular', 'periodic', n);
  const signal = list(r.args[2]);
  const frames = lib.stft(signal, rect, Number(r.args[1]));
  const back = lib.istft(frames.values, rect, Number(r.args[1]));
  close(back, signal.slice(0, back.length), 1e-12, 'istft');
}
for (const r of rows('analytic_signal')) {
  close(lib.analyticSignal(list(r.args[0])), list(r.value), 128 * EPS * r.scale, 'analytic');
}
const taper = {
  multitaper: lib.multitaper, multitaper_adaptive: lib.multitaperAdaptive, multitaper_f_test: lib.multitaperFTest,
};
for (const [name, f] of Object.entries(taper)) {
  for (const r of rows(name)) {
    const got = f(list(r.args[3]), Number(r.args[0]), Number(r.args[1]), Number(r.args[2]));
    close(got, list(r.value), 64 * EPS * r.scale, name);
  }
}
for (const r of rows('lomb_scargle')) {
  const o = { terms: Number(r.args[0]), fitMean: r.args[1] === '1' };
  const got = lib.lombScargle(list(r.args[2]), list(r.args[3]), list(r.args[5]), { ...o, stdDev: list(r.args[4]) });
  close(got.power, list(r.value), 64 * EPS * r.scale, 'lomb');
}
for (const r of rows('tone')) {
  const [n, amplitude, phase] = r.args.map(Number);
  const want = Number(r.value);
  const x = [];
  for (let j = 0; j < n; j += 1) {
    const a = 2 * Math.PI * (want * j + phase);
    x.push(amplitude * Math.cos(a), amplitude * Math.sin(a));
  }
  const got = lib.toneFrequency(x);
  assert.ok(Math.abs(got - want) <= 1e-10, `tone ${r.args}`);
  assert.equal(lib.naff(x, 1)[0], got);
}

// Given std_dev values, when each uncertainty function runs, then the bits are the Rust bits.
const expected = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const decode = (hex) => {
  const words = BigUint64Array.from(hex.map((h) => BigInt(`0x${h}`)));
  return new Float64Array(words.buffer);
};
const same = (got, want, label) => {
  const g = new BigUint64Array(Float64Array.from(got).buffer);
  const w = new BigUint64Array(decode(want).buffer);
  assert.deepEqual(g, w, `${label}: bits differ`);
};
const x = decode(expected.x);
const std = decode(expected.std);
const window = decode(expected.window);
const plain = lib.welch(x, 2, window, { overlap: 4 });
let u = lib.welch(x, 2, window, { overlap: 4, stdDev: std });
same(u.power, expected.welch[0], 'welch power');
same(plain, expected.welch[0], 'welch plain');
same(u.stdDev, expected.welch[1], 'welch stdDev');
same(u.bias, expected.welch[2], 'welch bias');
same(u.degreesOfFreedom, expected.welch[3], 'welch dof');
const s = lib.stft(x, window, 4, { stdDev: std });
same(s.values, expected.stft[0], 'stft values');
same(s.variance, expected.stft[1], 'stft variance');
const a = lib.analyticSignal(x, { stdDev: std });
same(a.values, expected.analytic[0], 'analytic values');
same(a.variance, expected.analytic[1], 'analytic variance');
same(lib.analyticSignal(x), expected.analytic[0], 'analytic plain');
u = lib.multitaper(x, 1, 2.5, 3, { stdDev: std, weighting: 'adaptive' });
same(u.power, expected.multitaper[0], 'multitaper power');
same(u.stdDev, expected.multitaper[1], 'multitaper stdDev');
same(u.bias, expected.multitaper[2], 'multitaper bias');
same(u.degreesOfFreedom, expected.multitaper[3], 'multitaper dof');
same(lib.multitaperAdaptive(x, 1, 2.5, 3), expected.multitaper[0], 'multitaper plain');
const ad = lib.multitaperAdaptive(x, 1, 2.5, 3, { stdDev: std });
same(ad.power, expected.multitaper[0], 'multitaperAdaptive stdDev power');
same(ad.stdDev, expected.multitaper[1], 'multitaperAdaptive stdDev stdDev');
same(ad.bias, expected.multitaper[2], 'multitaperAdaptive stdDev bias');
same(ad.degreesOfFreedom, expected.multitaper[3], 'multitaperAdaptive stdDev dof');
const eq = lib.multitaper(x, 1, 2.5, 3, { stdDev: std, weighting: 'equal' });
same(eq.power, expected.multitaperEqual[0], 'multitaper equal power');
same(eq.stdDev, expected.multitaperEqual[1], 'multitaper equal stdDev');
same(eq.bias, expected.multitaperEqual[2], 'multitaper equal bias');
same(eq.degreesOfFreedom, expected.multitaperEqual[3], 'multitaper equal dof');
const l = lib.lombScargle(decode(expected.t), x, decode(expected.freqs), { stdDev: std });
same(l.power, expected.lomb[0], 'lomb power');
same(l.stdDev, expected.lomb[1], 'lomb stdDev');
same(l.bias, expected.lomb[2], 'lomb bias');
const tone = lib.toneFrequency(decode(expected.tone[0]), { stdDev: [0.01, 0.02] });
same([tone.frequency, tone.stdDev], expected.tone[1], 'tone');
const zero = lib.welch(x, 2, window, { overlap: 4, stdDev: 0 });
assert.ok(zero.stdDev.every((v) => v === 0), 'zero std_dev gives zero uncertainty');

// Given a wrong std_dev, then the error names std_dev.
for (const bad of [-1, Number.NaN, [1, 2, 3], [Number.POSITIVE_INFINITY]]) {
  assert.throws(() => lib.welch(x, 2, window, { stdDev: bad }), (e) => {
    assert.ok(e instanceof lib.SpectralEstError);
    assert.equal(e.argument, 'std_dev');
    assert.ok(e.reason.length > 0 && e.kind.length > 0);
    return true;
  });
}

// Given an input that Rust rejects, then an exception names the argument and the reason.
assert.throws(() => lib.kaiser(Number.NaN, 4), (e) => e instanceof lib.SpectralEstError && e.argument === 'beta' && e.reason !== '');
assert.throws(() => lib.cosineWindow('nope', 'periodic', 4), (e) => e instanceof lib.SpectralEstError && e.argument === 'window');
assert.throws(() => lib.welch(x, 2, [], {}), (e) => e instanceof lib.SpectralEstError && e.argument !== '' && e.reason !== '');
assert.throws(() => lib.naff(new Float64Array(8), 0), (e) => e instanceof lib.SpectralEstError && e.argument === 'count');

// Given many calls, also failed ones, then the memory does not grow.
const before = lib.memoryBytes();
for (let i = 0; i < 300; i += 1) {
  lib.welch(x, 2, window, { stdDev: std });
  assert.throws(() => lib.welch(x, 2, window, { stdDev: -1 }));
}
assert.equal(lib.memoryBytes(), before);
process.stdout.write('node replay ok\n');
// Given the fixture replay, then the actual value comparisons are reported per function. Rows of
// text, error and stream kinds are not numeric replays and are not counted.
process.stdout.write(`value comparisons: ${JSON.stringify(counts)}; total ${Object.values(counts).reduce((a, b) => a + b, 0)}\n`);

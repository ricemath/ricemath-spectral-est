// Cross-spectrum checks against the reference file tests/fixtures/cross.tsv (the data of the Rust tests).
// Run: node --test wasm/tests/cross.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import * as lib from "../js/index.js";

const here = dirname(fileURLToPath(import.meta.url));
lib.initSync(readFileSync(join(here, "..", "js", "ricemath_spectral_est.wasm")));
const lines = readFileSync(join(here, "..", "..", "tests", "fixtures", "cross.tsv"), "utf8").split("\n").slice(2);
const rows = (fn) => lines.map((l) => l.split("\t")).filter((c) => c[0] === fn).map((c) => ({ a: c[1].split(";"), want: c[3], scale: Number(c[4]) }));
const list = (s) => s.split(",").map(Number);
const setup = ({ a }) => ({
  x: list(a[6]), y: list(a[7]), n: Number(a[1]),
  window: lib.cosineWindow(a[3], "periodic", Number(a[1])),
  options: { overlap: Number(a[2]), detrend: a[4], scaling: a[5] },
});
const interleave = (got) => ({ re: Array.from(got).filter((_, i) => i % 2 === 0), im: Array.from(got).filter((_, i) => i % 2 === 1) });

// Given the reference rows, when Node replays them, then the results equal the Rust results.
test("cross spectrum replays the reference rows", () => {
  const found = rows("cross");
  assert.ok(found.length > 0);
  for (const r of found) {
    const s = setup(r);
    const got = lib.crossSpectrum(s.x, s.y, 8, s.window, s.options);
    const [re, im] = r.want.split("|").map(list);
    const v = interleave(got.values);
    assert.ok(got.segments >= 1);
    re.forEach((w, k) => assert.ok(Math.abs(v.re[k] - w) <= 1e-10 * r.scale, `re[${k}]`));
    im.forEach((w, k) => assert.ok(Math.abs(v.im[k] - w) <= 1e-10 * r.scale, `im[${k}]`));
  }
});

test("coherence replays the reference rows", () => {
  for (const r of rows("coherence")) {
    const s = setup(r);
    const got = lib.coherence(s.x, s.y, 8, s.window, s.options);
    list(r.want).forEach((w, k) => {
      assert.ok(got.values[k] >= 0 && got.values[k] <= 1);
      if (w !== 0) assert.ok(Math.abs(got.values[k] - w) <= 1e-10, `coherence[${k}]`);
    });
  }
});

test("transfer functions replay the reference rows", () => {
  for (const [name, fn] of [["h1", lib.transferH1], ["h2", lib.transferH2]]) {
    for (const r of rows(name)) {
      const s = setup(r);
      const v = interleave(fn(s.x, s.y, 8, s.window, s.options).values);
      const [re, im] = r.want.split("|").map(list);
      re.forEach((w, k) => {
        if (w !== 0 || im[k] !== 0) {
          assert.ok(Math.abs(v.re[k] - w) <= 1e-10 * r.scale, `${name} re[${k}]`);
          assert.ok(Math.abs(v.im[k] - im[k]) <= 1e-10 * r.scale, `${name} im[${k}]`);
        }
      });
    }
  }
});

test("identities, the periodogram, the scratch length and invalid input", () => {
  const x = Array.from({ length: 96 }, (_, t) => Math.sin(0.37 * t) + 0.5 * Math.cos(1.3 * t + 0.4));
  const window = lib.cosineWindow("hann", "periodic", 16);
  const options = { overlap: 8 };
  // Given y equal to x, the cross spectrum is the Welch power with zero imaginary part.
  const c = lib.crossSpectrum(x, x, 2, window, options);
  const p = lib.welch(x, 2, window, options);
  p.forEach((w, k) => {
    assert.ok(Math.abs(c.values[2 * k] - w) <= 1e-12 * Math.max(Math.abs(w), 1e-30) + 1e-18);
    assert.equal(c.values[2 * k + 1], 0);
  });
  // Given y = -2.5 x, the coherence is 1 and both transfer functions are -2.5.
  const y = x.map((v) => -2.5 * v);
  const coh = lib.coherence(x, y, 1, window, options);
  for (let k = 1; k < 8; k++) assert.ok(Math.abs(coh.values[k] - 1) < 1e-12);
  for (const fn of [lib.transferH1, lib.transferH2]) {
    const h = fn(x, y, 1, window, options).values;
    for (let k = 1; k < 8; k++) assert.ok(Math.abs(h[2 * k] + 2.5) < 1e-10 && Math.abs(h[2 * k + 1]) < 1e-10);
  }
  // One segment: the periodogram is the Welch power.
  const seg = x.slice(0, 16);
  assert.deepEqual([...lib.periodogram(seg, 2, window)], [...lib.welch(seg, 2, window)]);
  assert.equal(lib.crossSpectrumScratchLen(16), 32);
  assert.throws(() => lib.crossSpectrum(x, x.slice(1), 2, window), (e) => e.kind === "length" || e.kind === "input");
  assert.throws(() => lib.coherence(x, x, 2, window, { detrend: "bad" }), (e) => e.argument === "detrend");
});

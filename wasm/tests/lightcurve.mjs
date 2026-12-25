// Light-curve and damped-random-walk checks against the common reference file tests/fixtures/drw.tsv.
// Run: node --test wasm/tests/lightcurve.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import * as lc from "../js/index.js";

const path = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "tests", "fixtures", "drw.tsv");
const lines = readFileSync(path, "utf8").split("\n").slice(2);
const rows = (fn) => lines.map((l) => l.split("\t")).filter((c) => c[0] === fn).map((c) => ({ a: c[1].split(";"), want: c[3], scale: Number(c[4]) }));
const list = (s) => s.split(",").map(Number);
const near = (got, want, scale, tol) => assert.ok(Math.abs(got - want) <= tol * scale, `${got} vs ${want}`);

test("likelihood and best mean match the reference", () => {
  for (const { a, want, scale } of rows("log_likelihood")) {
    const got = lc.drwLogLikelihood(list(a[0]), list(a[1]), list(a[2]), Number(a[3]), { stdDev: Number(a[4]), tau: Number(a[5]) });
    near(got, Number(want), Math.max(scale, 1), 1e-11);
  }
  for (const { a, want, scale } of rows("fit_mean")) {
    const fit = lc.drwFitMean(list(a[0]), list(a[1]), list(a[2]), { stdDev: Number(a[3]), tau: Number(a[4]) });
    const v = list(want);
    near(fit.mean, v[0], Math.max(scale, 1), 1e-10);
    near(fit.stdErr, v[1], Math.max(scale, 1), 1e-10);
    near(fit.logLikelihood, v[2], Math.max(scale, 1), 1e-10);
  }
});

test("covariance, structure function and power match the reference", () => {
  const fns = { covariance: lc.drwCovariance, structure_function: lc.drwStructureFunction, power: lc.drwPower };
  for (const [name, fn] of Object.entries(fns)) {
    for (const { a, want, scale } of rows(name)) {
      near(fn(Number(a[0]), { stdDev: Number(a[1]), tau: Number(a[2]) }), Number(want), scale, 1e-14);
    }
  }
});

test("simulation matches the reference", () => {
  for (const { a, want } of rows("simulate")) {
    const out = lc.drwSimulate(list(a[0]), list(a[1]), Number(a[2]), { stdDev: Number(a[3]), tau: Number(a[4]) }, BigInt(a[5]));
    list(want).forEach((w, i) => near(out[i], w, 1, 1e-12));
  }
});

test("light-curve identities and invalid input", () => {
  const t = [0, 1, 2, 3];
  const sf = lc.structureFunction(t, t, [0], [0.5, 1.5, 3.5]);
  assert.deepEqual([...sf.pairs], [3, 3]);
  near(sf.squared[1], 17 / 3, 1, 1e-14);
  const y = [1, 3, 2, 5, 4];
  const tt = [0, 1, 2, 3, 4];
  near(lc.interpolatedCrossCorrelation(tt, y, tt, y, [0]).correlation[0], 1, 1, 1e-14);
  near(lc.discreteCorrelation(tt, y, [0], tt, y, [0], [-0.5, 0.5]).correlation[0], 1, 1, 1e-14);
  const ev = lc.excessVariance([1, 3], [0]);
  assert.equal(ev.variance, 2);
  assert.equal(ev.normalized, 0.5);
  assert.ok(lc.correlationInterval(0.5, 20).upperError > 0);
  assert.throws(() => lc.correlationInterval(1, 20), { kind: "input" });
  assert.throws(() => lc.drwCovariance(1, { stdDev: 0, tau: 1 }), { kind: "input" });
  assert.throws(() => lc.structureFunction(t, [1, 2], [0], [0, 1]), { kind: "length" });
  near(lc.drwFromSfInfinity(Math.SQRT2, 3).stdDev, 1, 1, 1e-15);
  assert.ok(lc.drwPowerU(0.1, { stdDev: 1, tau: 1 }, 0.1, 0.1).stdDev > 0);
  near(lc.brokenPowerLaw(0.5, 2, 1, 1, 2), 4, 1, 1e-15);
  assert.ok(lc.bendingPowerLaw(1, 2, 1, 0, 2) > 0);
  assert.equal(lc.drwStructureFunctionU(0, { stdDev: 1, tau: 1 }, 0.1, 0.1).value, 0);
  assert.ok(lc.drwCovarianceU(1, { stdDev: 1, tau: 1 }, 0.1, 0.1).stdDev > 0);
});

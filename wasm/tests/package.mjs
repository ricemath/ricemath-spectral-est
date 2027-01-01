// Package test: npm pack lists the files of the package, and the package has the fields that npm needs.
// Run: node --test wasm/tests/package.mjs (after wasm/build-npm.sh, which makes the wasm file).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const jsDir = join(dirname(fileURLToPath(import.meta.url)), "..", "js");
const pkg = JSON.parse(readFileSync(join(jsDir, "package.json"), "utf8"));

test("package.json names the package and its files", () => {
  assert.equal(pkg.name, "@ricemath/spectral-est");
  assert.match(pkg.version, /^\d+\.\d+\.\d+/);
  assert.ok(pkg.files.includes("ricemath_spectral_est.wasm"));
});

test("npm pack lists every file of the package", { skip: !existsSync(join(jsDir, "ricemath_spectral_est.wasm")) }, () => {
  const out = execFileSync("npm", ["pack", "--dry-run", "--json", "--ignore-scripts"], { cwd: jsDir, encoding: "utf8" });
  const names = JSON.parse(out)[0].files.map((f) => f.path);
  for (const want of ["index.js", "index.d.ts", "number-forms.js", "number-forms.d.ts", "number-forms-runtime.js", "ricemath_spectral_est.wasm", "package.json"]) {
    assert.ok(names.includes(want), `${want} is not in the package`);
  }
});

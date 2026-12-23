import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const excel = join(import.meta.dirname, '..');
const tool = join(excel, 'tools/addin.mjs');

function run(...args: string[]): { status: number | null; text: string } {
  const r = spawnSync(process.execPath, [tool, ...args], { encoding: 'utf8' });
  return { status: r.status, text: String(r.stdout) + String(r.stderr) };
}

function ids(text: string): string[] {
  return [...text.matchAll(/"id": "(\w+)"/g)].map((m) => m[1] ?? '').sort();
}

await test('functions.json is current and holds 25 functions', (): void => {
  const r = run('functions-json', '--check');
  assert.equal(r.status, 0, r.text);
  assert.equal(ids(readFileSync(join(excel, 'generated/functions.json'), 'utf8')).length, 25);
});

await test('one changed @param makes --check fail naming the function', (): void => {
  const dir = mkdtempSync(join(tmpdir(), 'addin-'));
  const source = readFileSync(join(excel, 'src/functions.ts'), 'utf8');
  const changed = source.replace('Shape parameter, at least 0', 'Shape value, at least 0');
  assert.notEqual(changed, source);
  writeFileSync(join(dir, 'functions.ts'), changed);
  const r = run('functions-json', '--check', '--src', dir);
  assert.notEqual(r.status, 0);
  assert.match(r.text, /function KAISER/);
});

await test('a block without a @param text fails and names the function', (): void => {
  const dir = mkdtempSync(join(tmpdir(), 'addin-'));
  const source = readFileSync(join(excel, 'src/functions.ts'), 'utf8');
  writeFileSync(join(dir, 'functions.ts'), source.replace(/@param beta .*\n/, '@param beta\n'));
  const r = run('functions-json', '--src', dir, '--out', join(dir, 'out.json'));
  assert.notEqual(r.status, 0);
  assert.match(r.text, /KAISER/);
});

await test('check-manifest passes on the manifest', (): void => {
  const r = run('check-manifest');
  assert.equal(r.status, 0, r.text);
});

await test('a wrong namespace or a missing resource fails check-manifest', (): void => {
  const dir = mkdtempSync(join(tmpdir(), 'addin-'));
  const xml = readFileSync(join(excel, 'manifest.xml'), 'utf8');
  const bad = [
    xml.replace('DefaultValue="SPECTRALEST"', 'DefaultValue="OTHER"'),
    xml.replace('excel/src/register.js', 'excel/src/missing.js'),
  ];
  bad.forEach((text, i): void => {
    assert.notEqual(text, xml);
    const path = join(dir, `m${String(i)}.xml`);
    writeFileSync(path, text);
    assert.notEqual(run('check-manifest', '--manifest', path).status, 0);
  });
});

await test('the map of register.ts holds every id of functions.json and no other', (): void => {
  const register = readFileSync(join(excel, 'src/register.ts'), 'utf8');
  const map = /FUNCTION_MAP = \{([\s\S]*?)\n\};/.exec(register)?.[1] ?? '';
  const mapped = [...map.matchAll(/^\s+(\w+): fn\./gm)].map((m) => m[1] ?? '').sort();
  assert.deepEqual(mapped, ids(readFileSync(join(excel, 'generated/functions.json'), 'utf8')));
});

await test('the build writes the compiled sources, the page and the metadata', (): void => {
  const out = join(mkdtempSync(join(tmpdir(), 'addin-')), 'dist');
  const r = run('build', out);
  assert.equal(r.status, 0, r.text);
  for (const f of [
    'excel/src/register.js',
    'excel/src/functions.html',
    'functions.json',
    'manifest.xml',
  ]) {
    assert.ok(readFileSync(join(out, f)).length > 0, f);
  }
});

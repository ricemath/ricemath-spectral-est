import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

// A name of the C header that has no Excel function, and why.
const EXCEPTION: Record<string, string> = {
  welch_new: 'The stream keeps a state between calls. A cell function has no state.',
  welch_push: 'The stream keeps a state between calls. A cell function has no state.',
  welch_finish: 'The stream keeps a state between calls. A cell function has no state.',
};

/** The C names of the header, without the prefix and without the single-precision twins. */
function headerNames(text: string): string[] {
  const names = new Set<string>();
  for (const m of text.matchAll(/rm_spectralest_(\w+)\(/g)) {
    const name = m[1] ?? '';
    if (!name.endsWith('_f32')) names.add(name);
  }
  // The forms of this language come with its own task.
  return [...names]
    .filter((name) => !(/_(ratio|i64)$/.test(name) && names.has(name.replace(/_(ratio|i64)$/, ''))))
    .sort();
}

/** The C names that the list of ids does not cover and the exceptions do not name. */
function missing(names: string[], ids: Set<string>): string[] {
  return names.filter((n) => !ids.has(n.toUpperCase()) && !(n in EXCEPTION));
}

const header = readFileSync(
  new URL('../../capi/include/ricemath_spectral_est.h', import.meta.url),
  'utf8',
);
const json = JSON.parse(
  readFileSync(new URL('../generated/functions.json', import.meta.url), 'utf8'),
) as { functions: { id: string }[] };
const ids = new Set(json.functions.map((f) => f.id));
const doc = readFileSync(new URL('../../docs/excel.md', import.meta.url), 'utf8');

await test('each C function has an Excel function or an exception', (): void => {
  const names = headerNames(header);
  assert.ok(names.length > 50, 'the header gave too few functions');
  assert.deepEqual(missing(names, ids), []);
});

await test('the check names a function that is not there', (): void => {
  const copy = new Set(ids);
  copy.delete('COHERENCE');
  assert.deepEqual(missing(headerNames(header), copy), ['coherence']);
});

await test('each exception has a reason and is named on the page', (): void => {
  for (const [name, reason] of Object.entries(EXCEPTION)) {
    assert.ok(reason.length > 10, `${name} has no reason`);
    assert.ok(doc.includes(`\`${name}\``), `docs/excel.md does not name ${name}`);
  }
});

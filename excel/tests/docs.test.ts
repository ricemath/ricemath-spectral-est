import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const path = process.env.RICEMATH_SPECTRAL_EST_WASM;
const doc = String(readFileSync(new URL('../../docs/excel.md', import.meta.url), 'utf8'));
const source = String(readFileSync(new URL('../examples/example.ts', import.meta.url), 'utf8'));
const MARKER = '<!-- expected output of excel/examples/example.ts -->';

/** The text of the first fenced block with `lang` after `from`. */
function block(lang: string, from: number): string {
  const open = '```' + lang + '\n';
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `no ${lang} block after position ${String(from)}`);
  const end = doc.indexOf('\n```', start + open.length);
  return doc.slice(start + open.length, end);
}

await test('the example output equals the block after the marker', (): void => {
  assert.ok(path !== undefined && path !== '', 'RICEMATH_SPECTRAL_EST_WASM is not set');
  const marker = doc.indexOf(MARKER);
  assert.ok(marker >= 0, 'the marker line is missing');
  const expected = block('text', marker).split('\n');
  const actual = String(
    execFileSync(
      process.execPath,
      [
        '--experimental-strip-types',
        new URL('../examples/example.ts', import.meta.url).pathname,
        path,
      ],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] },
    ),
  )
    .trimEnd()
    .split('\n');
  assert.ok(actual.length >= 5, 'the example gives too few lines');
  actual.forEach((line, i): void => {
    assert.equal(
      expected[i],
      line,
      `line ${String(i + 1)} of the output differs from the document`,
    );
  });
  assert.equal(expected.length, actual.length, 'the line count differs from the document');
});

await test('the ts block equals the source of the example', (): void => {
  const marker = doc.indexOf(MARKER);
  assert.equal(block('ts', marker).trimEnd(), source.trimEnd());
});

await test('the document names every id of functions.json', (): void => {
  const json = JSON.parse(
    readFileSync(new URL('../generated/functions.json', import.meta.url), 'utf8'),
  ) as { functions: { id: string }[] };
  assert.ok(json.functions.length > 0);
  json.functions.forEach((f): void => {
    assert.ok(doc.includes(`SPECTRALEST.${f.id}`), `the document does not name ${f.id}`);
  });
});

await test('the document has its sections, owner steps and no TODO', (): void => {
  for (const h of [
    'Status',
    'Functions',
    'Errors',
    'How it works',
    'Build and sideload',
    'Lint and tests',
    'Example',
  ]) {
    assert.ok(doc.includes(`\n## ${h}\n`), `section ${h} is missing`);
  }
  assert.ok(doc.includes('owner steps'));
  assert.ok(!doc.includes('TODO'));
});

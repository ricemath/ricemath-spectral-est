// Add-in tool: functions.json from the JSDoc, manifest check, add-in build. Standard library only.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const excel = resolve(import.meta.dirname, '..');
const root = resolve(excel, '..');
const BASE_URL = 'https://localhost:3000/';
// The files that the build writes below the output folder, and that the manifest may name.
const BUILD_FILES = [
  'functions.json',
  'manifest.xml',
  'excel/src/functions.html',
  'excel/src/register.js',
  'excel/src/functions.js',
  'excel/src/engine.js',
  'wasm/js/index.js',
];
const WASM_FILE = 'wasm/js/ricemath_spectral_est.wasm';

/** Reads `--name value` from the arguments. */
function option(args, name, fallback) {
  const at = args.indexOf(name);
  return at >= 0 && args[at + 1] !== undefined ? resolve(args[at + 1]) : fallback;
}

function fail(message) {
  process.stderr.write(`FAILED: ${message}\n`);
  process.exit(1);
}

/** Maps a TypeScript type of a function signature to the metadata type and dimensionality. */
function kind(type, where) {
  if (type === 'number') return { type: 'number', dimensionality: 'scalar' };
  if (type === 'boolean') return { type: 'boolean', dimensionality: 'scalar' };
  if (type === 'number[][]') return { type: 'number', dimensionality: 'matrix' };
  return fail(`${where}: the type ${type} has no metadata form`);
}

/** Parses one JSDoc block and the signature after it. */
function parseBlock(comment, signature) {
  const lines = comment.split('\n').map((l) => l.replace(/^\s*\*? ?/, '').trimEnd());
  const id = lines.map((l) => /^@customfunction\s+(\S+)/.exec(l)).find(Boolean)?.[1];
  if (id === undefined) return fail('a @customfunction block has no id');
  const description = [];
  for (const line of lines) {
    if (line.startsWith('@')) break;
    if (line !== '') description.push(line);
  }
  if (description.length === 0) return fail(`${id}: the block has no description`);
  const texts = new Map();
  let result = '';
  for (const line of lines) {
    const p = /^@param\s+(\w+)\s*(.*)$/.exec(line);
    if (p) texts.set(p[1], p[2].trim());
    const r = /^@returns\s+(.*)$/.exec(line);
    if (r) result = r[1].trim();
  }
  const parts = /export function (\w+)\(([\s\S]*?)\):\s*([^{]+?)\s*\{/.exec(signature);
  if (!parts) return fail(`${id}: the signature is not found`);
  const parameters = parts[2]
    .split(',')
    .map((p) => p.trim())
    .filter((p) => p !== '')
    .map((p) => {
      const [name, type] = p.split(/\s*:\s*/);
      const text = texts.get(name);
      if (text === undefined || text === '') return fail(`${id}: @param ${name} has no text`);
      return { name, description: text, ...kind(type, `${id} ${name}`) };
    });
  for (const name of texts.keys()) {
    if (!parameters.some((p) => p.name === name)) fail(`${id}: @param ${name} is not an argument`);
  }
  return {
    id,
    name: id,
    description: description.join(' '),
    parameters,
    result: { ...kind(parts[3], `${id} result`), description: result },
  };
}

/** Builds the text of functions.json from the `.ts` files of `dir`. */
function functionsJson(dir) {
  const functions = [];
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith('.ts'))
    .sort()) {
    const text = readFileSync(join(dir, file), 'utf8');
    for (const m of text.matchAll(
      /\/\*\*((?:(?!\*\/)[\s\S])*?@customfunction[\s\S]*?)\*\/\s*(export function[\s\S]*?\{)/g,
    )) {
      functions.push(parseBlock(m[1], m[2]));
    }
  }
  functions.sort((a, b) => (a.id < b.id ? -1 : 1));
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}

function commandFunctionsJson(args) {
  const text = functionsJson(option(args, '--src', join(excel, 'src')));
  const out = option(args, '--out', join(excel, 'generated/functions.json'));
  if (!args.includes('--check')) {
    mkdirSync(dirname(out), { recursive: true });
    writeFileSync(out, text);
    return;
  }
  const have = existsSync(out) ? readFileSync(out, 'utf8').split('\n') : [];
  const want = text.split('\n');
  for (let i = 0; i < Math.max(have.length, want.length); i += 1) {
    if (have[i] === want[i]) continue;
    const owner = want
      .slice(0, i + 1)
      .reverse()
      .map((l) => /"id": "(\w+)"/.exec(l))
      .find(Boolean);
    fail(
      `functions.json differs at line ${String(i + 1)} (function ${owner?.[1] ?? '?'}):\n` +
        `  file:      ${have[i] ?? '(end)'}\n  generated: ${want[i] ?? '(end)'}`,
    );
  }
  const count = (text.match(/"id":/g) ?? []).length;
  process.stdout.write(`functions.json is current: ${String(count)} functions\n`);
}

/** Checks that the tags of `xml` open and close in order. */
function wellFormed(xml) {
  const stack = [];
  const body = xml.replace(/<!--[\s\S]*?-->/g, '').replace(/<\?[\s\S]*?\?>/g, '');
  for (const m of body.matchAll(/<(\/?)([\w:.]+)((?:"[^"]*"|'[^']*'|[^>"'])*?)(\/?)>/g)) {
    if (m[4] === '/') continue;
    if (m[1] === '') stack.push(m[2]);
    else if (stack.pop() !== m[2]) return `the tag ${m[2]} closes out of order`;
  }
  return stack.length === 0 ? '' : `the tag ${stack.at(-1)} is not closed`;
}

function commandCheckManifest(args) {
  const path = option(args, '--manifest', join(excel, 'manifest.xml'));
  const xml = readFileSync(path, 'utf8');
  const problem = wellFormed(xml);
  if (problem) fail(`manifest: ${problem}`);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? '';
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail(`manifest: Id "${id}" is not a GUID`);
  }
  const space = /<Namespace\s+resid="([^"]+)"/.exec(xml)?.[1] ?? '';
  const spaceValue = new RegExp(`<bt:String id="${space}"[^>]*DefaultValue="([^"]*)"`).exec(
    xml,
  )?.[1];
  if (spaceValue !== 'SPECTRALEST')
    fail(`manifest: the namespace is "${spaceValue ?? ''}", not SPECTRALEST`);
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const pkg = JSON.parse(readFileSync(join(excel, 'package.json'), 'utf8'));
  if (version !== `${pkg.version}.0`) fail(`manifest: Version ${version} is not ${pkg.version}.0`);
  for (const m of xml.matchAll(/DefaultValue="(https?:[^"]*)"/g)) {
    const file = m[1].startsWith(BASE_URL) ? m[1].slice(BASE_URL.length) : '';
    if (!BUILD_FILES.includes(file))
      fail(`manifest: the resource ${m[1]} is not a file of the build`);
  }
  process.stdout.write('manifest is valid\n');
}

function commandBuild(args) {
  const out = resolve(args[0] ?? fail('build needs an output folder'));
  const tsc = spawnSync(
    'tsc',
    ['-p', join(excel, 'tsconfig.json'), '--noEmit', 'false', '--outDir', out, '--rootDir', root],
    { stdio: 'inherit' },
  );
  if (tsc.status !== 0) fail('tsc did not build the sources');
  const copies = [
    ['wasm/js/index.js', 'wasm/js/index.js'],
    ['excel/src/functions.html', 'excel/src/functions.html'],
    ['excel/generated/functions.json', 'functions.json'],
    ['excel/manifest.xml', 'manifest.xml'],
  ];
  for (const [from, to] of copies) {
    mkdirSync(dirname(join(out, to)), { recursive: true });
    cpSync(join(root, from), join(out, to));
  }
  if (existsSync(join(root, WASM_FILE))) cpSync(join(root, WASM_FILE), join(out, WASM_FILE));
  else process.stdout.write(`SKIPPED: ${WASM_FILE} is not built, the module is not copied\n`);
  const missing = BUILD_FILES.filter((f) => !existsSync(join(out, f)));
  if (missing.length > 0) fail(`the build lacks ${missing.join(', ')}`);
  process.stdout.write(`add-in built in ${out}\n`);
}

const [command, ...rest] = process.argv.slice(2);
if (command === 'functions-json') commandFunctionsJson(rest);
else if (command === 'check-manifest') commandCheckManifest(rest);
else if (command === 'build') commandBuild(rest);
else fail('use: functions-json [--check] | check-manifest | build <out>');

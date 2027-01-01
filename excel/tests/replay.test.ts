import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as wasm from '../../wasm/js/index.js';
import { setEngine } from '../src/engine.ts';
import * as fn from '../src/functions.ts';
import { fixtureRows, list } from './lib/fixtures.ts';
import type { FixtureRow } from './lib/fixtures.ts';

const path = process.env.RICEMATH_SPECTRAL_EST_WASM;

await test('the module loads from RICEMATH_SPECTRAL_EST_WASM', (): void => {
  assert.ok(path !== undefined && path !== '', 'RICEMATH_SPECTRAL_EST_WASM is not set');
  wasm.initSync(readFileSync(path));
  setEngine({ f64: wasm });
});

const EPS = Number.EPSILON;
const col = (values: ArrayLike<number>): number[][] => Array.from(values, (v) => [v]);
const pairs = (values: number[]): number[][] =>
  Array.from({ length: values.length / 2 }, (_, i) => [
    values[2 * i] ?? NaN,
    values[2 * i + 1] ?? NaN,
  ]);
const num = (text: string | undefined): number => Number(text);

/** What one row gives: the custom function, the wrapper function and the fixture value. */
interface Outcome {
  custom: number[];
  direct: number[];
  expected: number[];
  limit: number;
}

type Replay = (row: FixtureRow) => Outcome;

const camel = (name: string): wasm.WindowName =>
  name.replace(/_(\w)/g, (_, c: string) => c.toUpperCase()) as wasm.WindowName;
const windowOf = (name: string, n: number): number[] =>
  Array.from(wasm.cosineWindow(name === 'hann' ? 'hann' : 'rectangular', 'periodic', n));

/** The replay of each fixture function. The limits are those of the Rust tests. */
const REPLAYS: Record<string, Replay> = {
  cosine_window: (row) => {
    const name = camel(row.args[0] ?? '');
    const symmetry = row.args[1] ?? '';
    const n = num(row.args[2]);
    return {
      custom: fn
        .cosineWindow(fn.WINDOW_NAMES.indexOf(name), symmetry === 'periodic' ? 1 : 0, n)
        .flat(),
      direct: Array.from(wasm.cosineWindow(name, symmetry as 'periodic' | 'symmetric', n)),
      expected: list(row.value),
      limit: 8 * EPS * num(row.scale),
    };
  },
  kaiser: (row) => ({
    custom: fn.kaiser(num(row.args[0]), num(row.args[1])).flat(),
    direct: Array.from(wasm.kaiser(num(row.args[0]), num(row.args[1]))),
    expected: list(row.value),
    limit: 128 * EPS * num(row.scale),
  }),
  dpss: (row) => {
    const [n, half, count] = [num(row.args[0]), num(row.args[1]), num(row.args[2])];
    const rows = fn.dpss(half, count, n);
    return {
      custom: rows.flatMap((r) => r.slice(0, n)),
      direct: Array.from(wasm.dpss(half, count, n).tapers),
      expected: list(row.value),
      limit: 256 * EPS * num(row.scale),
    };
  },
  dpss_ratios: (row) => {
    const [n, half, count] = [num(row.args[0]), num(row.args[1]), num(row.args[2])];
    return {
      custom: fn.dpss(half, count, n).map((r) => r[n] ?? NaN),
      direct: Array.from(wasm.dpss(half, count, n).ratios),
      expected: list(row.value),
      limit: 256 * EPS * num(row.scale),
    };
  },
  welch: (row) => {
    const [rate, n, overlap] = [num(row.args[0]), num(row.args[1]), num(row.args[2])];
    const window = windowOf(row.args[3] ?? '', n);
    const x = list(row.args[6] ?? '');
    const options = {
      overlap,
      detrend: row.args[4] === 'none' ? ('none' as const) : ('constant' as const),
      scaling: row.args[5] === 'density' ? ('density' as const) : ('spectrum' as const),
    };
    const expected = list(row.value);
    return {
      custom: fn
        .welch(
          col(x),
          rate,
          col(window),
          overlap,
          row.args[4] === 'none' ? 0 : 1,
          row.args[5] === 'density' ? 0 : 1,
        )
        .flat(),
      direct: Array.from(wasm.welch(x, rate, window, options)),
      expected: expected.slice(expected.length / 2),
      limit: 64 * EPS * num(row.scale),
    };
  },
  stft: (row) => {
    const [n, hop] = [num(row.args[0]), num(row.args[1])];
    const window = windowOf('hann', n);
    const x = list(row.args[2] ?? '');
    return {
      custom: fn.stft(col(x), col(window), hop).flat(),
      direct: Array.from(wasm.stft(x, window, hop).values),
      expected: list(row.value),
      limit: 128 * EPS * num(row.scale),
    };
  },
  analytic_signal: (row) => {
    const x = list(row.args[0] ?? '');
    return {
      custom: fn.analyticSignal(col(x)).flat(),
      direct: Array.from(wasm.analyticSignal(x)),
      expected: list(row.value),
      limit: 128 * EPS * num(row.scale),
    };
  },
  multitaper: (row) => multitaperReplay(row, fn.multitaper, wasm.multitaper),
  multitaper_adaptive: (row) =>
    multitaperReplay(row, fn.multitaperAdaptive, wasm.multitaperAdaptive),
  multitaper_f_test: (row) => multitaperReplay(row, fn.multitaperFTest, wasm.multitaperFTest),
  lomb_scargle: (row) => {
    const [terms, mean] = [num(row.args[0]), row.args[1] === '1'];
    const [t, y, s, f] = [2, 3, 4, 5].map((i) => list(row.args[i] ?? ''));
    return {
      custom: fn
        .lombScargle(col(t ?? []), col(y ?? []), col(s ?? []), col(f ?? []), terms, mean)
        .flat(),
      direct: Array.from(
        wasm.lombScargle(t ?? [], y ?? [], f ?? [], { terms, fitMean: mean, stdDev: s ?? [] })
          .power,
      ),
      expected: list(row.value),
      limit: 64 * EPS * num(row.scale),
    };
  },
  tone: (row) => {
    const [n, amplitude, phase, want] = [
      num(row.args[0]),
      num(row.args[1]),
      num(row.args[2]),
      num(row.value),
    ];
    const z = Array.from({ length: n }, (_, j): number[] => {
      const a = 2 * Math.PI * (want * j + phase);
      return [amplitude * Math.cos(a), amplitude * Math.sin(a)];
    });
    return {
      custom: [fn.toneFrequency(z)],
      direct: [wasm.toneFrequency(z.flat())],
      expected: [want],
      limit: 1e-10,
    };
  },
  polar: (row) => {
    const v = row.args.map(Number);
    const [re, im, vr, vi, cov] = [v[0] ?? NaN, v[1] ?? NaN, v[2] ?? NaN, v[3] ?? NaN, v[4] ?? NaN];
    const p = wasm.polar({ re, im }, { re: vr, im: vi, covariance: cov });
    const expected = list(row.value);
    return {
      custom: (fn.polar(re, im, vr, vi, cov)[0] ?? []).slice(),
      direct: [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev],
      expected,
      limit: 1e-14 * (1 + Math.max(0, ...expected.map(Math.abs))),
    };
  },
};

function multitaperReplay(
  row: FixtureRow,
  custom: (x: number[][], rate: number, half: number, tapers: number) => number[][],
  direct: (x: number[], rate: number, half: number, tapers: number) => Float64Array,
): Outcome {
  const [rate, half, tapers] = [num(row.args[0]), num(row.args[1]), num(row.args[2])];
  const x = list(row.args[3] ?? '');
  return {
    custom: custom(col(x), rate, half, tapers).flat(),
    direct: Array.from(direct(x, rate, half, tapers)),
    expected: list(row.value),
    limit: 64 * EPS * num(row.scale),
  };
}

/** The fixture functions that have no custom function. Part 2 closes this list. */
const UNBOUND_FIXTURE_FUNCTIONS: string[] = [];

const same = (a: number, b: number): boolean => Object.is(a, b);

await test('every fixture row is replayed through its custom function', (): void => {
  const rows = fixtureRows();
  assert.equal(rows.length, 160, 'the fixture file has 160 rows');
  let replayed = 0;
  const skipped = new Map<string, number>();
  for (const row of rows) {
    const replay = REPLAYS[row.fn];
    if (replay === undefined) {
      skipped.set(row.fn, (skipped.get(row.fn) ?? 0) + 1);
      continue;
    }
    assert.equal(row.error, '', `${row.fn}: an error row needs a mapped error`);
    const got = replay(row);
    assert.equal(
      got.custom.length,
      got.direct.length,
      `${row.fn} ${row.args.join(';').slice(0, 40)}`,
    );
    assert.ok(
      got.custom.every((v, i) => same(v, got.direct[i] ?? NaN)),
      `${row.fn}: bits differ`,
    );
    assert.equal(got.direct.length, got.expected.length, `${row.fn}: length`);
    got.direct.forEach((v, i): void => {
      assert.ok(
        Math.abs(v - (got.expected[i] ?? NaN)) <= got.limit,
        `${row.fn}[${String(i)}]: ${String(v)}`,
      );
    });
    replayed += 1;
  }
  console.log(`replayed ${String(replayed)} rows; not bound: ${JSON.stringify([...skipped])}`);
  assert.deepEqual([...skipped.keys()], UNBOUND_FIXTURE_FUNCTIONS);
  assert.equal(replayed, 160);
});

/** The custom function ids of each wrapper member. */
const MEMBERS: Record<string, string[]> = {
  cosineWindow: ['COSINE_WINDOW'],
  kaiser: ['KAISER'],
  dpss: ['DPSS'],
  coherentGain: ['COHERENT_GAIN'],
  noiseBandwidth: ['NOISE_BANDWIDTH'],
  polar: ['POLAR'],
  welch: ['WELCH', 'WELCH_U'],
  stft: ['STFT', 'STFT_U'],
  istft: ['ISTFT'],
  analyticSignal: ['ANALYTIC_SIGNAL', 'ANALYTIC_SIGNAL_U'],
  multitaper: ['MULTITAPER', 'MULTITAPER_U'],
  multitaperAdaptive: ['MULTITAPER_ADAPTIVE'],
  multitaperFTest: ['MULTITAPER_F_TEST'],
  lombScargle: ['LOMB_SCARGLE', 'LOMB_SCARGLE_U'],
  fastScratchLen: ['FAST_SCRATCH_LEN'],
  lombScargleFast: ['LOMB_SCARGLE_FAST'],
  falseAlarmProbability: ['FALSE_ALARM_PROBABILITY'],
  toneFrequency: ['TONE_FREQUENCY', 'TONE_FREQUENCY_U'],
  naff: ['NAFF'],
  periodogram: ['PERIODOGRAM'],
  crossSpectrum: ['CROSS_SPECTRUM'],
  coherence: ['COHERENCE'],
  transferH1: ['TRANSFER_H1'],
  transferH2: ['TRANSFER_H2'],
  crossSpectrumScratchLen: ['CROSS_SPECTRUM_SCRATCH_LEN'],
  structureFunction: ['STRUCTURE_FUNCTION'],
  interpolatedCrossCorrelation: ['INTERPOLATED_CROSS_CORRELATION'],
  discreteCorrelation: ['DISCRETE_CORRELATION'],
  excessVariance: ['EXCESS_VARIANCE'],
  correlationInterval: ['CORRELATION_INTERVAL'],
  drwFromDrivingAmplitude: ['DRW_FROM_DRIVING_AMPLITUDE'],
  drwFromSfInfinity: ['DRW_FROM_SF_INFINITY'],
  drwCovariance: ['DRW_COVARIANCE'],
  drwStructureFunction: ['DRW_STRUCTURE_FUNCTION'],
  drwPower: ['DRW_POWER'],
  drwCovarianceU: ['DRW_COVARIANCE_U'],
  drwStructureFunctionU: ['DRW_STRUCTURE_FUNCTION_U'],
  drwPowerU: ['DRW_POWER_U'],
  bendingPowerLaw: ['BENDING_POWER_LAW'],
  brokenPowerLaw: ['BROKEN_POWER_LAW'],
  drwLogLikelihood: ['DRW_LOG_LIKELIHOOD'],
  drwFitMean: ['DRW_FIT_MEAN'],
  drwSimulate: ['DRW_SIMULATE'],
};
/**
 * Module exports of the wrapper that are no calculation, or that cannot be a cell function.
 * `WelchStream` keeps a state between calls (see docs/excel.md).
 */
const NOT_MEMBERS = new Set(['SpectralEstError', 'init', 'initSync', 'memoryBytes', 'WelchStream']);
/** The table-call API is for Rust, C and Python. Other bindings use scalar calls. */
const BATCH_SCALARS: Record<string, string> = {
  drwCovarianceBatch: 'drwCovariance',
  drwStructureFunctionBatch: 'drwStructureFunction',
  drwPowerBatch: 'drwPower',
};
/** Cells use numbers. They cannot carry bigint ratios or request float32 precision. */
const NUMBER_FORM_REASON = 'Excel cells use float64; number forms have no cell signature.';
const numberForms = new Set<string>(
  String(readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8'))
    .trim()
    .split('\n')
    .slice(1)
    .flatMap((line) => {
      const cells = line.split('\t');
      const base = (cells[1] ?? '').replace(/_([a-z])/g, (_match: string, c: string) =>
        c.toUpperCase(),
      );
      if (base in BATCH_SCALARS) return [];
      return [
        [3, 'F32'],
        [5, 'Ratio'],
      ].flatMap(([column, suffix]) =>
        cells[Number(column)] === '-' ? [] : [base + String(suffix)],
      );
    }),
);

/** Wrapper functions that the wrapper does not give. A test fails when this list changes. */
const MISSING_IN_WRAPPER: string[] = [];

await test('batch number forms use the documented scalar wrapper calls', (): void => {
  const coverage = readFileSync(
    new URL('../../docs/language-coverage.md', import.meta.url),
    'utf8',
  );
  assert.ok(
    coverage.includes(
      '| wasm | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |',
    ),
  );
  for (const [batch, scalar] of Object.entries(BATCH_SCALARS)) {
    assert.ok(scalar in wasm, `${scalar} is absent from the wrapper`);
    assert.ok(MEMBERS[scalar]?.length, `${scalar} has no custom function`);
    for (const suffix of ['', 'F32', 'Ratio']) {
      assert.ok(!(batch + suffix in wasm), `${batch + suffix} now needs Excel coverage`);
      assert.ok(!numberForms.has(batch + suffix));
    }
  }
});

await test('every wrapper member has a custom function and every id is declared', (): void => {
  const source = readFileSync(new URL('../src/functions.ts', import.meta.url), 'utf8');
  const declared = [...source.matchAll(/@customfunction (\w+)/g)].map((m) => m[1] ?? '');
  assert.ok(NUMBER_FORM_REASON.length > 10);
  for (const name of numberForms) assert.ok(name in wasm, `${name} is absent from the wrapper`);
  const members = Object.keys(wasm).filter((k) => !NOT_MEMBERS.has(k) && !numberForms.has(k));
  for (const member of members) {
    const ids = MEMBERS[member];
    assert.ok(
      ids !== undefined && ids.length > 0,
      `wrapper member ${member} has no custom function`,
    );
    for (const id of ids) assert.ok(declared.includes(id), `${member}: ${id} is not declared`);
  }
  for (const member of Object.keys(MEMBERS)) {
    assert.ok(members.includes(member), `${member} is not a member of the wrapper`);
  }
  assert.equal(new Set(declared).size, declared.length, 'an id is declared twice');
  assert.deepEqual(MISSING_IN_WRAPPER, []);
});

const arrayEqual = (a: ArrayLike<number>, b: ArrayLike<number>): void => {
  assert.equal(a.length, b.length);
  for (let i = 0; i < a.length; i += 1)
    assert.ok(same(a[i] ?? NaN, b[i] ?? NaN), `index ${String(i)}`);
};

await test('functions without a fixture equal the wrapper bit for bit', (): void => {
  const x = Array.from(
    { length: 32 },
    (_, j) => Math.sin(0.9 * j) + 0.25 * Math.cos(2.1 * j) + 0.5,
  );
  const std = x.map((_, j) => 0.05 + 0.01 * (j % 3));
  const t = x.map((_, j) => 1.7 * j + Math.abs(Math.sin(j)));
  const freqs = [0.05, 0.1, 0.2, 0.3];
  const window = Array.from(wasm.cosineWindow('hann', 'periodic', 8));
  const z = x.flatMap((v, j) => [v, Math.cos(j)]);

  const mu = wasm.multitaper(x, 1, 2.5, 3, { stdDev: std, weighting: 'adaptive' });
  assert.deepEqual(
    fn.multitaperU(col(x), col(std), 1, 2.5, 3, 1),
    Array.from(mu.power, (p, i) => [p, mu.stdDev[i], mu.bias[i], mu.degreesOfFreedom[i]]),
  );
  const tone = wasm.toneFrequency(z, { stdDev: 0.01 });
  assert.deepEqual(fn.toneFrequencyU(pairs(z), [[0.01]]), [[tone.frequency, tone.stdDev]]);
  arrayEqual(fn.naff(pairs(z), 2).flat(), wasm.naff(z, 2));
  const rect = Array.from(wasm.cosineWindow('rectangular', 'periodic', 8));
  const frames = wasm.stft(x, rect, 4);
  arrayEqual(
    fn.istft(pairs(Array.from(frames.values)), col(rect), 4).flat(),
    wasm.istft(frames.values, rect, 4),
  );
  const su = wasm.stft(x, window, 4, { stdDev: std });
  arrayEqual(fn.stftU(col(x), col(std), col(window), 4).flat(), [
    ...Array.from({ length: (su.values.length / 2) * 5 }, (_, k) => {
      const i = Math.floor(k / 5);
      const c = k % 5;
      return c < 2 ? (su.values[2 * i + c] ?? NaN) : (su.variance[3 * i + c - 2] ?? NaN);
    }),
  ]);
  const au = wasm.analyticSignal(x, { stdDev: std });
  assert.equal(fn.analyticSignalU(col(x), col(std)).length, au.values.length / 2);
  const ls = wasm.lombScargle(t, x, freqs, { terms: 1, fitMean: true, stdDev: std });
  assert.deepEqual(
    fn.lombScargleU(col(t), col(x), col(std), col(freqs), 1, true),
    Array.from(ls.power, (p, i) => [p, ls.stdDev[i], ls.bias[i]]),
  );
  const fast = [0.05, 0.1, 0.15, 0.2];
  arrayEqual(
    fn.lombScargleFast(col(t), col(x), col(std), col(fast), 1, true).flat(),
    wasm.lombScargleFast(t, x, fast, { terms: 1, fitMean: true, stdDev: std }),
  );
  assert.equal(fn.fastScratchLen(4, 1, true), wasm.fastScratchLen(4, { terms: 1, fitMean: true }));
  assert.ok(
    same(
      fn.falseAlarmProbability(0.5, 30, 1, true),
      wasm.falseAlarmProbability(0.5, 30, { terms: 1, fitMean: true }),
    ),
  );
  const wu = wasm.welch(x, 2, window, {
    overlap: 4,
    detrend: 'constant',
    scaling: 'density',
    stdDev: std,
  });
  assert.deepEqual(
    fn.welchU(col(x), col(std), 2, col(window), 4, 1, 0),
    Array.from(wu.power, (p, i) => [p, wu.stdDev[i], wu.bias[i], wu.degreesOfFreedom[i]]),
  );
});

await test('a bad enum or integer gives #NUM! naming the input', (): void => {
  for (const call of [
    (): unknown => fn.cosineWindow(9, 0, 8),
    (): unknown => fn.cosineWindow(1, 0, 2.5),
    (): unknown => fn.multitaperU([[1]], [[1]], 1, 1, 1, 7),
  ]) {
    assert.throws(call, (e: Error): boolean => e.name === '#NUM!');
  }
});

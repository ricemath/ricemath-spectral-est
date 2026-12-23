import { readFileSync } from 'node:fs';

/** One data row of `tests/fixtures/values.tsv`. */
export interface FixtureRow {
  readonly fn: string;
  readonly args: readonly string[];
  readonly error: string;
  readonly value: string;
  readonly scale: string;
}

const path = new URL('../../../tests/fixtures/values.tsv', import.meta.url);

/** Reads the fixture rows. Lines that start with `#` and the header line are skipped. */
export function fixtureRows(): FixtureRow[] {
  const lines = readFileSync(path, 'utf8')
    .split('\n')
    .filter((line) => line !== '' && !line.startsWith('#'));
  return lines.slice(1).map((line): FixtureRow => {
    const [fn = '', args = '', error = '', value = '', scale = ''] = line.split('\t');
    return { fn, args: args.split(';'), error, value, scale };
  });
}

/** The numbers of a list with commas. */
export function list(text: string): number[] {
  return text
    .split(',')
    .filter((item) => item !== '')
    .map(Number);
}

/** The double that has the given 64 bits as 16 hex digits. A `-` field is none. */
export function fromBits(hex: string): number | undefined {
  if (hex === '-') return undefined;
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

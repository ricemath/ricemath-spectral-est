import { readFileSync } from 'node:fs';
import * as wasm from '../../wasm/js/index.js';
import { SpectralEstError } from '../../wasm/js/index.js';
import { call, setEngine } from '../src/engine.ts';
import * as fn from '../src/functions.ts';

/** One cell of the table: the formula as typed and the value or error that Excel shows. */
interface Cell {
  formula: string;
  show: () => string;
}

/** Formats a number with 12 significant digits. */
const digits = (value: number): string => String(Number(value.toPrecision(12)));

/** The error cells: the code and the hover message. */
const cellError = (run: () => unknown): string => {
  try {
    run();
  } catch (error) {
    if (error instanceof Error) {
      return `${error.name} (${error.message.slice(error.name.length + 1)})`;
    }
  }
  return 'no error';
};

const hann = (): number[][] => fn.cosineWindow(1, 1, 8);

const tone = (): number[][] =>
  Array.from({ length: 8 }, (_, k): number[] => [
    Math.cos(0.25 * 2 * Math.PI * k),
    Math.sin(0.25 * 2 * Math.PI * k),
  ]);

const CELLS: Cell[] = [
  {
    formula: '=SPECTRALEST.COHERENT_GAIN(A1:A8)',
    show: () => digits(fn.coherentGain(hann())),
  },
  {
    formula: '=SPECTRALEST.NOISE_BANDWIDTH(A1:A8)',
    show: () => digits(fn.noiseBandwidth(hann())),
  },
  {
    formula: '=SPECTRALEST.TONE_FREQUENCY(B1:C8)',
    show: () => digits(fn.toneFrequency(tone())),
  },
  {
    formula: '=SPECTRALEST.FAST_SCRATCH_LEN(16, 2, TRUE)',
    show: () => digits(fn.fastScratchLen(16, 2, true)),
  },
  {
    formula: '=SPECTRALEST.FALSE_ALARM_PROBABILITY(0.5, 20, 1, TRUE)',
    show: () => digits(fn.falseAlarmProbability(0.5, 20, 1, true)),
  },
  {
    formula: '=SPECTRALEST.KAISER(-1, 4)',
    show: () => cellError(() => fn.kaiser(-1, 4)),
  },
  {
    // No small input fills the memory of the module: the wrapper error is thrown by hand.
    formula: '=SPECTRALEST.STFT(...) with a full memory',
    show: () =>
      cellError(() =>
        call(() => {
          throw new SpectralEstError('overflow', 'stft', 'WebAssembly memory is full');
        }),
      ),
  },
];

/** Builds the table text that the document shows. */
export function table(): string {
  return CELLS.map((cell) => `${cell.formula.padEnd(55)}${cell.show()}`).join('\n');
}

const path = process.argv[2];
if (path !== undefined && process.argv[1]?.endsWith('example.ts') === true) {
  wasm.initSync(readFileSync(path));
  setEngine({ f64: wasm });
  console.log(table());
}

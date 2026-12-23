import type * as Wasm from '../../wasm/js/index.js';
import { SpectralEstError } from '../../wasm/js/index.js';

/** The Excel error codes that the functions return. */
export type ExcelErrorCode = '#NUM!' | '#N/A' | '#VALUE!';

/** The started wrapper. `f64` is the module of the wrapper. */
export interface Engine {
  readonly f64: typeof Wasm;
}

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Engine | undefined;

/** The default error: an Error whose name is the Excel error code. */
let factory: ErrorFactory = (code, message) => {
  const error = new Error(`${code} ${message}`);
  error.name = code;
  return error;
};

/** Stores the started wrapper. */
export function setEngine(engine: Engine): void {
  current = engine;
}

/** Gives the started wrapper. It throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) throw new Error('the engine is not set: call setEngine first');
  return current;
}

/** Sets the error maker. The add-in passes `CustomFunctions.Error`. */
export function setErrorFactory(make: ErrorFactory): void {
  factory = make;
}

/** Runs `fn`. A wrapper error becomes an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof SpectralEstError) {
      const code: ExcelErrorCode =
        error.kind === 'input' || error.kind === 'length' ? '#NUM!' : '#VALUE!';
      throw factory(code, `${error.argument}: ${error.reason}`);
    }
    throw error;
  }
}

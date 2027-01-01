// Spectrum estimation for JavaScript. Each call builds the C request struct of the Rust
// library in WebAssembly memory, calls the export, copies the results and frees the memory.
// There is no wasm-bindgen. The sizes follow the 32-bit WebAssembly C layout.

/** @typedef {{ memory: WebAssembly.Memory, rm_wasm_alloc: (bytes: number) => number, rm_wasm_free: (p: number, bytes: number) => void, [name: string]: any }} Exports */

/** The failure classes of the C status codes 1 to 5. */
const KINDS = ['', 'input', 'length', 'overflow', 'null', 'internal'];

/** An error of the library. It has the kind, the argument name and the reason. */
export class SpectralEstError extends Error {
  /**
   * @param {string} kind `input`, `length`, `overflow`, `null`, `internal` or `init`.
   * @param {string} argument The name of the argument.
   * @param {string} reason The rule that the argument broke.
   */
  constructor(kind, argument, reason) {
    super(`${kind} error in ${argument}: ${reason}`);
    this.name = 'SpectralEstError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** @type {Exports | null} */
let wasm = null;

/**
 * Starts the library from the bytes of the wasm file. It is synchronous.
 * @param {BufferSource | WebAssembly.Module} source
 * @returns {void}
 */
export function initSync(source) {
  const module = source instanceof WebAssembly.Module ? source : new WebAssembly.Module(source);
  const instance = new WebAssembly.Instance(module, {});
  wasm = /** @type {Exports} */ (/** @type {unknown} */ (instance.exports));
}

/**
 * Starts the library. Without a source it loads `ricemath_spectral_est.wasm` next to this file.
 * @param {BufferSource | WebAssembly.Module | Response | URL | string | Promise<Response>} [source]
 * @returns {Promise<void>}
 */
export async function init(source) {
  let from = source ?? new URL('./ricemath_spectral_est.wasm', import.meta.url);
  if (from instanceof URL || typeof from === 'string') {
    const node = /** @type {any} */ (globalThis).process?.versions?.node;
    const url = new URL(from, import.meta.url);
    if (node && url.protocol === 'file:') {
      const name = 'node:fs/promises';
      const fs = await import(name);
      from = await fs.readFile(url);
    } else {
      from = await fetch(url);
    }
  }
  from = await from;
  if (from instanceof Response) {
    const bytes = await from.arrayBuffer();
    initSync(bytes);
    return;
  }
  initSync(from);
}

// Struct field kinds: [size, alignment].
const LAYOUT = /** @type {Record<string, [number, number]>} */ ({
  f: [8, 8], u: [4, 4], z: [4, 4], c: [16, 8], cv: [24, 8],
});
/** Number of f64 or u32 components in one element of a buffer type. */
const WIDTH = /** @type {Record<string, number>} */ ({ f: 1, z: 1, c: 2, v: 3, p: 4, t: 2 });

/**
 * @param {string} name
 * @param {number} value
 * @returns {number}
 */
function whole(name, value) {
  const n = typeof value === 'bigint' ? Number(value) : value;
  if (typeof n !== 'number' || !Number.isInteger(n) || n < 0 || n > 4294967295) {
    throw new SpectralEstError('input', name, 'must be a whole number from 0 to 4294967295');
  }
  return n;
}

/**
 * @param {string} name
 * @param {any} value
 * @returns {Float64Array}
 */
function reals(name, value) {
  if (value instanceof Float64Array) return value;
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Float64Array.from(/** @type {ArrayLike<number>} */ (value));
  throw new SpectralEstError('input', name, 'must be an array of numbers or a typed array');
}

/**
 * Runs one export. `schema` lists the fields of the request struct as `[name, kind]`:
 * `f` double, `u` u32, `z` size_t, `c` complex, `cv` complex variance, `V<t>` view and
 * `B<t>` buffer of element type `t` (`f`, `z`, `c`, `v` variance, `p` polar, `t` tone).
 * Views take arrays of components. Buffers take an element count and come back as arrays.
 * @param {string} exportName
 * @param {Array<[string, string]>} schema
 * @param {Record<string, any>} values
 * @returns {Record<string, Float64Array | Uint32Array>}
 */
function call(exportName, schema, values) {
  const w = wasm;
  if (w === null) throw new SpectralEstError('init', exportName, 'call init() or initSync() first');
  /** @type {Array<[number, number]>} */
  const blocks = [];
  /** @param {number} bytes */
  const grab = (bytes) => {
    if (bytes === 0) return 0;
    const p = w.rm_wasm_alloc(bytes);
    if (p === 0) throw new SpectralEstError('overflow', exportName, 'WebAssembly memory is full');
    blocks.push([p, bytes]);
    return p;
  };
  try {
    // Layout of the request struct.
    let offset = 0;
    let align = 4;
    const at = schema.map(([, kind]) => {
      const [size, a] = LAYOUT[kind] ?? (kind[0] === 'V' ? [8, 4] : [12, 4]);
      offset = Math.ceil(offset / a) * a;
      align = Math.max(align, a);
      const here = offset;
      offset += size;
      return here;
    });
    const total = Math.ceil(offset / align) * align;
    const request = grab(total);
    const detail = grab(324);
    /** @type {Array<[string, number, string, number]>} */
    const outputs = [];
    const view = () => new DataView(w.memory.buffer);
    schema.forEach(([name, kind], i) => {
      const base = request + (at[i] ?? 0);
      const value = values[name];
      if (kind === 'f') {
        view().setFloat64(base, Number(value), true);
      } else if (kind === 'u') {
        view().setUint32(base, whole(name, value), true);
      } else if (kind === 'z') {
        view().setUint32(base, whole(name, value), true);
      } else if (kind === 'c' || kind === 'cv') {
        const parts = kind === 'c' ? [value.re, value.im] : [value.re, value.im, value.covariance];
        parts.forEach((part, k) => view().setFloat64(base + 8 * k, Number(part), true));
      } else if (kind[0] === 'V') {
        const data = reals(name, value ?? []);
        const bytes = data.length * (kind[1] === 'z' ? 4 : 8);
        const p = grab(bytes);
        if (kind[1] === 'z') new Uint32Array(w.memory.buffer, p, data.length).set(data);
        else new Float64Array(w.memory.buffer, p, data.length).set(data);
        view().setUint32(base, p, true);
        view().setUint32(base + 4, data.length / (WIDTH[kind[1] ?? 'f'] ?? 1), true);
      } else {
        const type = kind[1] ?? 'f';
        // A buffer that gets an array starts with these numbers (the archive of a Welch stream).
        const initial = typeof value === 'number' || value === undefined ? null : reals(name, value);
        const count = initial === null ? whole(name, value ?? 0) : initial.length / (WIDTH[type] ?? 1);
        const parts = count * (WIDTH[type] ?? 1);
        const bytes = parts * (type === 'z' ? 4 : 8);
        const p = grab(bytes);
        const s = grab(bytes);
        if (initial !== null && type === 'z') new Uint32Array(w.memory.buffer, p, parts).set(initial);
        else if (initial !== null) new Float64Array(w.memory.buffer, p, parts).set(initial);
        view().setUint32(base, p, true);
        view().setUint32(base + 4, count, true);
        view().setUint32(base + 8, s, true);
        outputs.push([name, p, type, parts]);
      }
    });
    const status = w[exportName](request, detail);
    if (status !== 0) {
      const bytes = new Uint8Array(w.memory.buffer, detail, 324);
      const text = (/** @type {number} */ from, /** @type {number} */ length) => {
        const part = bytes.subarray(from, from + length);
        const end = part.indexOf(0);
        return new TextDecoder().decode(end < 0 ? part : part.subarray(0, end));
      };
      throw new SpectralEstError(KINDS[status] ?? 'internal', text(4, 64), text(68, 256));
    }
    /** @type {Record<string, Float64Array | Uint32Array>} */
    const result = {};
    for (const [name, p, type, parts] of outputs) {
      result[name] = type === 'z'
        ? Uint32Array.from(new Uint32Array(w.memory.buffer, p, parts))
        : Float64Array.from(new Float64Array(w.memory.buffer, p, parts));
    }
    return result;
  } finally {
    for (const [p, bytes] of blocks) w.rm_wasm_free(p, bytes);
  }
}

/**
 * The size of the WebAssembly memory in bytes. It does not grow when every call gives back its
 * memory, so a test can use it to find a leak.
 * @returns {number}
 */
export function memoryBytes() {
  if (wasm === null) throw new SpectralEstError('init', 'memoryBytes', 'call init() or initSync() first');
  return wasm.memory.buffer.byteLength;
}

const WINDOWS = ['rectangular', 'hann', 'hamming', 'blackman', 'blackmanHarris', 'flatTop'];

/**
 * @param {string} name
 * @param {any} value
 * @param {string[]} names
 * @param {number} [fallback]
 * @returns {number}
 */
function choose(name, value, names, fallback) {
  if (value === undefined && fallback !== undefined) return fallback;
  const i = names.indexOf(value);
  if (i < 0) throw new SpectralEstError('input', name, `must be one of ${names.join(', ')}`);
  return i;
}

/**
 * The std_dev of real samples: one number or one value for each sample.
 * @param {any} std
 * @returns {Float64Array}
 */
function spread(std) {
  return typeof std === 'number' ? Float64Array.of(std) : reals('stdDev', std);
}

/**
 * The std_dev of complex samples: one number, or interleaved re and im values.
 * @param {any} std
 * @returns {Float64Array}
 */
function spreadComplex(std) {
  return typeof std === 'number' ? Float64Array.of(std, std) : reals('stdDev', std);
}

/**
 * A cosine-sum window.
 * @param {string} window
 * @param {string} symmetry `symmetric` or `periodic`.
 * @param {number} length
 */
export function cosineWindow(window, symmetry, length) {
  const r = call('rm_spectralest_cosine_window', [['window', 'u'], ['symmetry', 'u'], ['out', 'Bf']], {
    window: choose('window', window, WINDOWS),
    symmetry: choose('symmetry', symmetry, ['symmetric', 'periodic']),
    out: length,
  });
  return /** @type {Float64Array} */ (r.out);
}

/**
 * A Kaiser window.
 * @param {number} beta
 * @param {number} length
 */
export function kaiser(beta, length) {
  const r = call('rm_spectralest_kaiser', [['beta', 'f'], ['out', 'Bf']], { beta, out: length });
  return /** @type {Float64Array} */ (r.out);
}

/**
 * Slepian tapers, one after the other, and their concentration ratios.
 * @param {number} halfBandwidth
 * @param {number} count
 * @param {number} length
 */
export function dpss(halfBandwidth, count, length) {
  const n = whole('length', length);
  const r = call(
    'rm_spectralest_dpss',
    [['half_bandwidth', 'f'], ['count', 'z'], ['out', 'Bf'], ['ratios', 'Bf'], ['work', 'Bf']],
    { half_bandwidth: halfBandwidth, count, out: whole('count', count) * n, ratios: count, work: 3 * n },
  );
  return { tapers: /** @type {Float64Array} */ (r.out), ratios: /** @type {Float64Array} */ (r.ratios) };
}

/**
 * The mean of a window.
 * @param {number[] | Float64Array} window
 */
export function coherentGain(window) {
  const r = call('rm_spectralest_coherent_gain', [['window', 'Vf'], ['result', 'Bf']], { window, result: 1 });
  return /** @type {Float64Array} */ (r.result)[0] ?? NaN;
}

/**
 * The equivalent noise bandwidth of a window, in bins.
 * @param {number[] | Float64Array} window
 */
export function noiseBandwidth(window) {
  const r = call('rm_spectralest_noise_bandwidth', [['window', 'Vf'], ['result', 'Bf']], { window, result: 1 });
  return /** @type {Float64Array} */ (r.result)[0] ?? NaN;
}

/**
 * Amplitude and phase, each with its standard uncertainty.
 * @param {{ re: number, im: number }} value
 * @param {{ re: number, im: number, covariance: number }} variance
 */
export function polar(value, variance) {
  const r = call('rm_spectralest_polar', [['value', 'c'], ['variance', 'cv'], ['result', 'Bp']], {
    value, variance, result: 1,
  });
  const p = /** @type {Float64Array} */ (r.result);
  return { amplitude: p[0] ?? NaN, amplitudeStdDev: p[1] ?? NaN, phase: p[2] ?? NaN, phaseStdDev: p[3] ?? NaN };
}

const DETREND = ['none', 'constant'];
const SCALING = ['density', 'spectrum'];

/**
 * The Welch power spectrum. With `stdDev` the result also has the uncertainty, the noise bias
 * and the degrees of freedom of each bin.
 * @param {number[] | Float64Array} x
 * @param {number} rate
 * @param {number[] | Float64Array} window
 * @param {{ overlap?: number, detrend?: string, scaling?: string, stdDev?: number | number[] | Float64Array }} [options]
 */
export function welch(x, rate, window, options = {}) {
  const xs = reals('x', x);
  const ws = reals('window', window);
  const bins = Math.floor(ws.length / 2) + 1;
  const common = {
    x: xs, rate, window: ws, overlap: options.overlap ?? 0,
    detrend: choose('detrend', options.detrend, DETREND, 1),
    scaling: choose('scaling', options.scaling, SCALING, 0),
    power: bins,
  };
  if (options.stdDev === undefined) {
    const r = call(
      'rm_spectralest_welch',
      [['x', 'Vf'], ['rate', 'f'], ['window', 'Vf'], ['overlap', 'z'], ['detrend', 'u'], ['scaling', 'u'],
        ['power', 'Bf'], ['scratch', 'Bf']],
      { ...common, scratch: xs.length + 4 * ws.length },
    );
    return /** @type {Float64Array} */ (r.power);
  }
  const r = call(
    'rm_spectralest_welch_u',
    [['x', 'Vf'], ['std_dev', 'Vf'], ['rate', 'f'], ['window', 'Vf'], ['overlap', 'z'], ['detrend', 'u'],
      ['scaling', 'u'], ['power', 'Bf'], ['uncertainty_std_dev', 'Bf'], ['bias', 'Bf'],
      ['degrees_of_freedom', 'Bf'], ['scratch', 'Bf']],
    {
      ...common, std_dev: spread(options.stdDev), uncertainty_std_dev: bins, bias: bins,
      degrees_of_freedom: bins, scratch: xs.length + 4 * ws.length,
    },
  );
  return {
    power: r.power, stdDev: r.uncertainty_std_dev, bias: r.bias, degreesOfFreedom: r.degrees_of_freedom,
  };
}

/**
 * A Welch average that takes its samples in blocks. `push` adds a block and `finish` gives the mean
 * power. The stream keeps the samples; each call replays them through the library (see docs/c-api.md).
 */
export class WelchStream {
  /**
   * @param {number} rate
   * @param {number[] | Float64Array} window
   * @param {{ overlap?: number, detrend?: string, scaling?: string }} [options]
   */
  constructor(rate, window, options = {}) {
    this.rate = rate;
    this.window = reals('window', window);
    this.overlap = options.overlap ?? 0;
    this.detrend = choose('detrend', options.detrend, DETREND, 1);
    this.scaling = choose('scaling', options.scaling, SCALING, 0);
    /** @type {Float64Array} */
    this.samples = new Float64Array(0);
    this.run('rm_spectralest_welch_new', new Float64Array(0), this.samples);
  }

  /**
   * @param {string} exportName
   * @param {Float64Array} block
   * @param {Float64Array} archive
   * @returns {Record<string, Float64Array | Uint32Array>}
   */
  run(exportName, block, archive) {
    return call(
      exportName,
      [['rate', 'f'], ['overlap', 'z'], ['detrend', 'u'], ['scaling', 'u'], ['window', 'Vf'], ['x', 'Vf'],
        ['archive', 'Bf'], ['used', 'Bz'], ['result', 'Bz'], ['power', 'Bf'], ['scratch', 'Bf']],
      {
        rate: this.rate, overlap: this.overlap, detrend: this.detrend, scaling: this.scaling,
        window: this.window, x: block, archive, used: Uint32Array.of(this.samples.length), result: 1,
        power: Math.floor(this.window.length / 2) + 1, scratch: 8 * this.window.length,
      },
    );
  }

  /**
   * Adds a block of samples, in time order.
   * @param {number[] | Float64Array} block
   * @returns {void}
   */
  push(block) {
    const xs = reals('x', block);
    const all = new Float64Array(this.samples.length + xs.length);
    all.set(this.samples);
    all.set(xs, this.samples.length);
    this.run('rm_spectralest_welch_push', xs, all);
    this.samples = all;
  }

  /**
   * Ends the series and gives the mean power of each bin.
   * @returns {{ segments: number, power: Float64Array }}
   */
  finish() {
    const r = this.run('rm_spectralest_welch_finish', new Float64Array(0), this.samples);
    return { segments: r.result[0] ?? 0, power: /** @type {Float64Array} */ (r.power) };
  }
}

/**
 * The periodogram of one record: the Welch power with one segment. `x` has the length of the window.
 * @param {number[] | Float64Array} x
 * @param {number} rate
 * @param {number[] | Float64Array} window
 * @param {{ detrend?: string, scaling?: string }} [options]
 */
export function periodogram(x, rate, window, options = {}) {
  const xs = reals('x', x);
  const ws = reals('window', window);
  const r = call(
    'rm_spectralest_periodogram',
    [['x', 'Vf'], ['rate', 'f'], ['window', 'Vf'], ['detrend', 'u'], ['scaling', 'u'], ['out', 'Bf'],
      ['scratch', 'Bf']],
    {
      x: xs, rate, window: ws, detrend: choose('detrend', options.detrend, DETREND, 1),
      scaling: choose('scaling', options.scaling, SCALING, 0),
      out: Math.floor(ws.length / 2) + 1, scratch: 3 * ws.length,
    },
  );
  return /** @type {Float64Array} */ (r.out);
}

/**
 * Runs one of the two-signal exports. `kind` is `Bc` for a complex result and `Bf` for a real one.
 * @param {string} exportName
 * @param {string} kind
 * @param {any} x
 * @param {any} y
 * @param {number} rate
 * @param {any} window
 * @param {{ overlap?: number, detrend?: string, scaling?: string }} options
 */
function twoSignals(exportName, kind, x, y, rate, window, options) {
  const xs = reals('x', x);
  const ys = reals('y', y);
  const ws = reals('window', window);
  const r = call(
    exportName,
    [['x', 'Vf'], ['y', 'Vf'], ['rate', 'f'], ['window', 'Vf'], ['overlap', 'z'], ['detrend', 'u'],
      ['scaling', 'u'], ['out', kind], ['scratch', 'Bf'], ['result', 'Bz']],
    {
      x: xs, y: ys, rate, window: ws, overlap: options.overlap ?? 0,
      detrend: choose('detrend', options.detrend, DETREND, 1),
      scaling: choose('scaling', options.scaling, SCALING, 0),
      out: Math.floor(ws.length / 2) + 1, scratch: 2 * ws.length, result: 1,
    },
  );
  return { segments: r.result[0] ?? 0, values: /** @type {Float64Array} */ (r.out) };
}

/**
 * The cross spectrum `mean(conj(X) * Y)` as interleaved re and im numbers. `x` is conjugated.
 * @param {number[] | Float64Array} x
 * @param {number[] | Float64Array} y
 * @param {number} rate
 * @param {number[] | Float64Array} window
 * @param {{ overlap?: number, detrend?: string, scaling?: string }} [options]
 */
export function crossSpectrum(x, y, rate, window, options = {}) {
  return twoSignals('rm_spectralest_cross_spectrum', 'Bc', x, y, rate, window, options);
}

/**
 * The magnitude-squared coherence of two signals, from 0 to 1 for each bin.
 * @param {number[] | Float64Array} x
 * @param {number[] | Float64Array} y
 * @param {number} rate
 * @param {number[] | Float64Array} window
 * @param {{ overlap?: number, detrend?: string, scaling?: string }} [options]
 */
export function coherence(x, y, rate, window, options = {}) {
  return twoSignals('rm_spectralest_coherence', 'Bf', x, y, rate, window, options);
}

/**
 * The transfer function H1 = Pxy / Pxx as interleaved re and im numbers.
 * @param {number[] | Float64Array} x
 * @param {number[] | Float64Array} y
 * @param {number} rate
 * @param {number[] | Float64Array} window
 * @param {{ overlap?: number, detrend?: string, scaling?: string }} [options]
 */
export function transferH1(x, y, rate, window, options = {}) {
  return twoSignals('rm_spectralest_transfer_h1', 'Bc', x, y, rate, window, options);
}

/**
 * The transfer function H2 = Pyy / Pyx as interleaved re and im numbers.
 * @param {number[] | Float64Array} x
 * @param {number[] | Float64Array} y
 * @param {number} rate
 * @param {number[] | Float64Array} window
 * @param {{ overlap?: number, detrend?: string, scaling?: string }} [options]
 */
export function transferH2(x, y, rate, window, options = {}) {
  return twoSignals('rm_spectralest_transfer_h2', 'Bc', x, y, rate, window, options);
}

/**
 * The scratch length that `crossSpectrum` needs for a segment of `n` samples, in numbers.
 * @param {number} n
 * @returns {number}
 */
export function crossSpectrumScratchLen(n) {
  const r = call('rm_spectralest_cross_spectrum_scratch_len', [['n', 'z'], ['result', 'Bz']], { n, result: 1 });
  return r.result[0] ?? 0;
}

/**
 * The short-time Fourier transform. `values` has the frames in time order, each with
 * `window.length / 2 + 1` bins, as interleaved re and im numbers. With `stdDev` the result also
 * has `variance`: for each bin the variance of re, the variance of im and their covariance.
 * @param {number[] | Float64Array} x
 * @param {number[] | Float64Array} window
 * @param {number} hop
 * @param {{ stdDev?: number | number[] | Float64Array }} [options]
 */
export function stft(x, window, hop, options = {}) {
  const xs = reals('x', x);
  const ws = reals('window', window);
  const n = ws.length;
  const frames = n > 0 && hop > 0 && xs.length >= n ? 1 + Math.floor((xs.length - n) / hop) : 0;
  const size = frames * (Math.floor(n / 2) + 1);
  if (options.stdDev === undefined) {
    const r = call(
      'rm_spectralest_stft',
      [['x', 'Vf'], ['window', 'Vf'], ['hop', 'z'], ['out', 'Bc'], ['scratch', 'Bc'], ['result', 'Bz']],
      { x: xs, window: ws, hop, out: size, scratch: 2 * n, result: 1 },
    );
    return { frames: r.result[0] ?? 0, values: r.out };
  }
  const r = call(
    'rm_spectralest_stft_u',
    [['x', 'Vf'], ['std_dev', 'Vf'], ['window', 'Vf'], ['hop', 'z'], ['out', 'Bc'], ['variance', 'Bv'],
      ['scratch', 'Bc'], ['result', 'Bz']],
    { x: xs, std_dev: spread(options.stdDev), window: ws, hop, out: size, variance: size, scratch: 2 * n, result: 1 },
  );
  return { frames: r.result[0] ?? 0, values: r.out, variance: r.variance };
}

/**
 * The inverse of `stft`: overlap-add of the frames in `values` (interleaved re and im).
 * @param {number[] | Float64Array} values
 * @param {number[] | Float64Array} window
 * @param {number} hop
 */
export function istft(values, window, hop) {
  const vs = reals('values', values);
  const ws = reals('window', window);
  const bins = Math.floor(ws.length / 2) + 1;
  const frames = Math.floor(vs.length / 2 / bins);
  const covered = frames > 0 ? (frames - 1) * hop + ws.length : 0;
  const r = call(
    'rm_spectralest_istft',
    [['x', 'Vc'], ['window', 'Vf'], ['hop', 'z'], ['out', 'Bf'], ['scratch', 'Bc'], ['result', 'Bz']],
    { x: vs, window: ws, hop, out: covered, scratch: 2 * ws.length, result: 1 },
  );
  return /** @type {Float64Array} */ (r.out).subarray(0, r.result[0] ?? 0);
}

/**
 * The analytic signal as interleaved re and im numbers. With `stdDev` the result also has
 * `variance`: for each sample the variance of re, the variance of im and their covariance.
 * @param {number[] | Float64Array} x
 * @param {{ stdDev?: number | number[] | Float64Array }} [options]
 */
export function analyticSignal(x, options = {}) {
  const xs = reals('x', x);
  if (options.stdDev === undefined) {
    const r = call(
      'rm_spectralest_analytic_signal',
      [['x', 'Vf'], ['out', 'Bc'], ['scratch', 'Bc']],
      { x: xs, out: xs.length, scratch: 2 * xs.length },
    );
    return r.out;
  }
  const r = call(
    'rm_spectralest_analytic_signal_u',
    [['x', 'Vf'], ['std_dev', 'Vf'], ['out', 'Bc'], ['variance', 'Bv'], ['scratch', 'Bc']],
    { x: xs, std_dev: spread(options.stdDev), out: xs.length, variance: xs.length, scratch: 3 * xs.length },
  );
  return { values: r.out, variance: r.variance };
}

const TAPER_FIELDS = /** @type {Array<[string, string]>} */ ([['x', 'Vf'], ['rate', 'f'], ['half_bandwidth', 'f'], ['taper_count', 'z']]);

/**
 * @param {string} exportName
 * @param {number[] | Float64Array} x
 * @param {number} rate
 * @param {number} halfBandwidth
 * @param {number} tapers
 * @param {string} output
 */
function taperCall(exportName, x, rate, halfBandwidth, tapers, output) {
  const xs = reals('x', x);
  const n = xs.length;
  const r = call(
    exportName,
    [...TAPER_FIELDS, [output, 'Bf'], ['scratch', 'Bf']],
    {
      x: xs, rate, half_bandwidth: halfBandwidth, taper_count: tapers, [output]: Math.floor(n / 2) + 1,
      scratch: whole('tapers', tapers) * (n + 4) + 5 * n,
    },
  );
  return /** @type {Float64Array} */ (r[output]);
}

/**
 * The multitaper power with equal weights. With `stdDev` the result also has the uncertainty,
 * the noise bias and the degrees of freedom. `weighting` is `equal` or `adaptive`.
 * @param {number[] | Float64Array} x
 * @param {number} rate
 * @param {number} halfBandwidth
 * @param {number} tapers
 * @param {{ stdDev?: number | number[] | Float64Array, weighting?: string }} [options]
 */
export function multitaper(x, rate, halfBandwidth, tapers, options = {}) {
  if (options.stdDev === undefined) {
    if (options.weighting === 'adaptive') return multitaperAdaptive(x, rate, halfBandwidth, tapers);
    choose('weighting', options.weighting, ['equal'], 0);
    return taperCall('rm_spectralest_multitaper', x, rate, halfBandwidth, tapers, 'power');
  }
  const xs = reals('x', x);
  const bins = Math.floor(xs.length / 2) + 1;
  const r = call(
    'rm_spectralest_multitaper_u',
    [['x', 'Vf'], ['std_dev', 'Vf'], ['rate', 'f'], ['half_bandwidth', 'f'], ['taper_count', 'z'],
      ['weighting', 'u'], ['power', 'Bf'], ['uncertainty_std_dev', 'Bf'], ['bias', 'Bf'],
      ['degrees_of_freedom', 'Bf'], ['scratch', 'Bf']],
    {
      x: xs, std_dev: spread(options.stdDev), rate, half_bandwidth: halfBandwidth, taper_count: tapers,
      weighting: choose('weighting', options.weighting, ['equal', 'adaptive'], 0),
      power: bins, uncertainty_std_dev: bins, bias: bins, degrees_of_freedom: bins,
      scratch: whole('tapers', tapers) * (xs.length + 4) + 5 * xs.length,
    },
  );
  return {
    power: r.power, stdDev: r.uncertainty_std_dev, bias: r.bias, degreesOfFreedom: r.degrees_of_freedom,
  };
}

/**
 * The multitaper power with adaptive weights. With `stdDev` it is `multitaper` with
 * `weighting: 'adaptive'`.
 * @param {number[] | Float64Array} x
 * @param {number} rate
 * @param {number} halfBandwidth
 * @param {number} tapers
 * @param {{ stdDev?: number | number[] | Float64Array }} [options]
 */
export function multitaperAdaptive(x, rate, halfBandwidth, tapers, options = {}) {
  if (options.stdDev !== undefined) {
    return multitaper(x, rate, halfBandwidth, tapers, { stdDev: options.stdDev, weighting: 'adaptive' });
  }
  return taperCall('rm_spectralest_multitaper_adaptive', x, rate, halfBandwidth, tapers, 'power');
}

/**
 * The F statistic for a line, at least two tapers.
 * @param {number[] | Float64Array} x
 * @param {number} rate
 * @param {number} halfBandwidth
 * @param {number} tapers
 */
export function multitaperFTest(x, rate, halfBandwidth, tapers) {
  return taperCall('rm_spectralest_multitaper_f_test', x, rate, halfBandwidth, tapers, 'f');
}

/** @typedef {{ terms?: number, fitMean?: boolean, stdDev?: number | number[] | Float64Array }} LombOptions */

/**
 * @param {string} exportName
 * @param {number[] | Float64Array} t
 * @param {number[] | Float64Array} y
 * @param {number[] | Float64Array} frequencies
 * @param {LombOptions} options
 * @param {number} [scratch]
 */
function lomb(exportName, t, y, frequencies, options, scratch) {
  const fs = reals('frequencies', frequencies);
  const std = options.stdDev === undefined ? Float64Array.of(1) : spread(options.stdDev);
  const fields = /** @type {Array<[string, string]>} */ ([
    ['t', 'Vf'], ['y', 'Vf'], ['std_dev', 'Vf'], ['frequencies', 'Vf'], ['terms', 'z'], ['fit_mean', 'u'],
    ['power', 'Bf']]);
  const values = {
    t: reals('t', t), y: reals('y', y), std_dev: std, frequencies: fs, terms: options.terms ?? 1,
    fit_mean: options.fitMean === false ? 0 : 1, power: fs.length,
  };
  if (exportName.endsWith('_u')) {
    return call(exportName, [...fields, ['uncertainty_std_dev', 'Bf'], ['bias', 'Bf']],
      { ...values, uncertainty_std_dev: fs.length, bias: fs.length });
  }
  if (scratch !== undefined) return call(exportName, [...fields, ['scratch', 'Bf']], { ...values, scratch });
  return call(exportName, fields, values);
}

/**
 * Lomb-Scargle power for uneven samples. `stdDev` is the weight of each sample (one value or
 * one for each sample, default 1). When it is given, the result also has the standard
 * uncertainty and the noise bias of each power.
 * @param {number[] | Float64Array} t
 * @param {number[] | Float64Array} y
 * @param {number[] | Float64Array} frequencies
 * @param {LombOptions} [options]
 */
export function lombScargle(t, y, frequencies, options = {}) {
  if (options.stdDev === undefined) {
    return /** @type {Float64Array} */ (lomb('rm_spectralest_lomb_scargle', t, y, frequencies, options).power);
  }
  const r = lomb('rm_spectralest_lomb_scargle_u', t, y, frequencies, options);
  return { power: r.power, stdDev: r.uncertainty_std_dev, bias: r.bias };
}

/**
 * The number of scratch doubles of the fast method.
 * @param {number} count
 * @param {{ terms?: number, fitMean?: boolean }} [options]
 */
export function fastScratchLen(count, options = {}) {
  const r = call(
    'rm_spectralest_fast_scratch_len',
    [['count', 'z'], ['terms', 'z'], ['fit_mean', 'u'], ['result', 'Bz']],
    { count, terms: options.terms ?? 1, fit_mean: options.fitMean === false ? 0 : 1, result: 1 },
  );
  return r.result[0] ?? 0;
}

/**
 * The fast approximate Lomb-Scargle power for uniformly spaced frequencies.
 * @param {number[] | Float64Array} t
 * @param {number[] | Float64Array} y
 * @param {number[] | Float64Array} frequencies
 * @param {{ terms?: number, fitMean?: boolean, stdDev?: number | number[] | Float64Array }} [options]
 */
export function lombScargleFast(t, y, frequencies, options = {}) {
  const count = reals('frequencies', frequencies).length;
  const r = lomb('rm_spectralest_lomb_scargle_fast', t, y, frequencies, options, fastScratchLen(count, options));
  return /** @type {Float64Array} */ (r.power);
}

/**
 * The false alarm probability of a normalized power.
 * @param {number} power
 * @param {number} samples
 * @param {{ terms?: number, fitMean?: boolean }} [options]
 */
export function falseAlarmProbability(power, samples, options = {}) {
  const r = call(
    'rm_spectralest_false_alarm_probability',
    [['power', 'f'], ['samples', 'z'], ['terms', 'z'], ['fit_mean', 'u'], ['result', 'Bf']],
    { power, samples, terms: options.terms ?? 1, fit_mean: options.fitMean === false ? 0 : 1, result: 1 },
  );
  return /** @type {Float64Array} */ (r.result)[0] ?? NaN;
}

/**
 * The frequency of the strongest tone, in cycles per sample. `x` is interleaved re and im.
 * With `stdDev` (a number, or interleaved re and im values) the result is
 * `{ frequency, stdDev }`.
 * @param {number[] | Float64Array} x
 * @param {{ stdDev?: number | number[] | Float64Array }} [options]
 */
export function toneFrequency(x, options = {}) {
  const xs = reals('x', x);
  const n = Math.floor(xs.length / 2);
  if (options.stdDev === undefined) {
    const r = call('rm_spectralest_tone_frequency', [['x', 'Vc'], ['work', 'Bc'], ['result', 'Bf']], {
      x: xs, work: n, result: 1,
    });
    return /** @type {Float64Array} */ (r.result)[0] ?? NaN;
  }
  const r = call(
    'rm_spectralest_tone_frequency_u',
    [['x', 'Vc'], ['std_dev', 'Vc'], ['work', 'Bc'], ['result', 'Bt']],
    { x: xs, std_dev: spreadComplex(options.stdDev), work: n, result: 1 },
  );
  const p = /** @type {Float64Array} */ (r.result);
  return { frequency: p[0] ?? NaN, stdDev: p[1] ?? NaN };
}

/**
 * The frequencies of `count` tones, strongest first, in cycles per sample.
 * @param {number[] | Float64Array} x Interleaved re and im.
 * @param {number} count
 */
export function naff(x, count) {
  const xs = reals('x', x);
  const r = call('rm_spectralest_naff', [['x', 'Vc'], ['count', 'z'], ['out', 'Bf'], ['work', 'Bc']], {
    x: xs, count, out: count, work: Math.floor(xs.length / 2),
  });
  return /** @type {Float64Array} */ (r.out);
}

export * from './lightcurve.js';

export * from './number-forms.js';

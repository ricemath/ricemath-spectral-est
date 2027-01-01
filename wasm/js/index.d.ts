/** A list of numbers: an array or a typed array. Typed arrays of other types are copied. */
export type Reals = number[] | Float64Array | Float32Array;
/** The standard uncertainty of each sample, or one value for all samples. */
export type StdDev = number | number[] | Float64Array;

/** The failure classes of the library. */
export type ErrorKind = 'input' | 'length' | 'overflow' | 'null' | 'internal' | 'init';

/** An error of the library. It has the kind, the argument name and the reason. */
export class SpectralEstError extends Error {
  constructor(kind: ErrorKind | string, argument: string, reason: string);
  readonly kind: ErrorKind | string;
  readonly argument: string;
  readonly reason: string;
}

/** Starts the library from the bytes of the wasm file. */
export function initSync(source: BufferSource | WebAssembly.Module): void;
/** Starts the library. Without a source it loads `ricemath_spectral_est.wasm` next to the module. */
export function init(source?: BufferSource | WebAssembly.Module | Response | URL | string | Promise<Response>): Promise<void>;

/** The size of the WebAssembly memory in bytes. It stays constant when each call frees its memory. */
export function memoryBytes(): number;

export type WindowName = 'rectangular' | 'hann' | 'hamming' | 'blackman' | 'blackmanHarris' | 'flatTop';

export interface Complex { re: number; im: number }
export interface ComplexVariance { re: number; im: number; covariance: number }
export interface PolarResult { amplitude: number; amplitudeStdDev: number; phase: number; phaseStdDev: number }

/** A power spectrum with its uncertainty. */
export interface PowerUncertainty {
  power: Float64Array;
  stdDev: Float64Array;
  bias: Float64Array;
  degreesOfFreedom: Float64Array;
}

export function cosineWindow(window: WindowName, symmetry: 'symmetric' | 'periodic', length: number): Float64Array;
export function kaiser(beta: number, length: number): Float64Array;
export function dpss(halfBandwidth: number, count: number, length: number): { tapers: Float64Array; ratios: Float64Array };
export function coherentGain(window: Reals): number;
export function noiseBandwidth(window: Reals): number;
export function polar(value: Complex, variance: ComplexVariance): PolarResult;

export interface WelchOptions {
  overlap?: number;
  detrend?: 'none' | 'constant';
  scaling?: 'density' | 'spectrum';
  stdDev?: undefined;
}
export interface WelchOptionsU extends Omit<WelchOptions, 'stdDev'> { stdDev: StdDev }
export function welch(x: Reals, rate: number, window: Reals, options?: WelchOptions): Float64Array;
export function welch(x: Reals, rate: number, window: Reals, options: WelchOptionsU): PowerUncertainty;

export class WelchStream {
  constructor(rate: number, window: Reals, options?: { overlap?: number; detrend?: 'none' | 'constant'; scaling?: 'density' | 'spectrum' });
  push(block: Reals): void;
  finish(): { segments: number; power: Float64Array };
}

export interface StftResult { frames: number; values: Float64Array }
export interface StftResultU extends StftResult { variance: Float64Array }
export function stft(x: Reals, window: Reals, hop: number, options?: { stdDev?: undefined }): StftResult;
export function stft(x: Reals, window: Reals, hop: number, options: { stdDev: StdDev }): StftResultU;
export function istft(values: Reals, window: Reals, hop: number): Float64Array;
export function analyticSignal(x: Reals, options?: { stdDev?: undefined }): Float64Array;
export function analyticSignal(x: Reals, options: { stdDev: StdDev }): { values: Float64Array; variance: Float64Array };

export function multitaper(x: Reals, rate: number, halfBandwidth: number, tapers: number, options?: { weighting?: 'equal' | 'adaptive'; stdDev?: undefined }): Float64Array;
export function multitaper(x: Reals, rate: number, halfBandwidth: number, tapers: number, options: { weighting?: 'equal' | 'adaptive'; stdDev: StdDev }): PowerUncertainty;
export function multitaperAdaptive(x: Reals, rate: number, halfBandwidth: number, tapers: number, options?: { stdDev?: undefined }): Float64Array;
export function multitaperAdaptive(x: Reals, rate: number, halfBandwidth: number, tapers: number, options: { stdDev: StdDev }): PowerUncertainty;
export function multitaperFTest(x: Reals, rate: number, halfBandwidth: number, tapers: number): Float64Array;

export interface LombOptions { terms?: number; fitMean?: boolean; stdDev?: undefined }
export interface LombOptionsU { terms?: number; fitMean?: boolean; stdDev: StdDev }
export function lombScargle(t: Reals, y: Reals, frequencies: Reals, options?: LombOptions): Float64Array;
export function lombScargle(t: Reals, y: Reals, frequencies: Reals, options: LombOptionsU): { power: Float64Array; stdDev: Float64Array; bias: Float64Array };
export function lombScargleFast(t: Reals, y: Reals, frequencies: Reals, options?: { terms?: number; fitMean?: boolean; stdDev?: StdDev }): Float64Array;
export function fastScratchLen(count: number, options?: { terms?: number; fitMean?: boolean }): number;
export function falseAlarmProbability(power: number, samples: number, options?: { terms?: number; fitMean?: boolean }): number;

export function toneFrequency(x: Reals, options?: { stdDev?: undefined }): number;
export function toneFrequency(x: Reals, options: { stdDev: StdDev }): { frequency: number; stdDev: number };
export function naff(x: Reals, count: number): Float64Array;

// Light-curve statistics and the damped random walk (pure JavaScript, no init needed).
export interface Walk { stdDev: number; tau: number }
export interface Valued { value: number; stdDev: number }
export function structureFunction(t: Reals, y: Reals, stdDev: Reals, lagEdges: Reals, estimator?: 'rms' | 'mean-abs'): { squared: Float64Array; pairs: Float64Array };
export function interpolatedCrossCorrelation(tA: Reals, a: Reals, tB: Reals, b: Reals, lags: Reals, options?: { mode?: 'first' | 'second' | 'both'; minPairs?: number }): { correlation: Float64Array; pairs: Float64Array };
export function discreteCorrelation(tA: Reals, a: Reals, stdDevA: Reals, tB: Reals, b: Reals, stdDevB: Reals, lagEdges: Reals): { correlation: Float64Array; stdErr: Float64Array; pairs: Float64Array };
export function excessVariance(y: Reals, stdDev: Reals): { mean: number; variance: number; noiseVariance: number; excessVariance: number; normalized: number; normalizedStdErr: number; fractionalVariability: number | null; fractionalVariabilityStdErr: number | null };
export function correlationInterval(r: number, pairs: number): { lowerError: number; upperError: number };
export function drwFromDrivingAmplitude(sigmaHat: number, tau: number): Walk;
export function drwFromSfInfinity(sfInfinity: number, tau: number): Walk;
export function drwCovariance(lag: number, walk: Walk): number;
export function drwCovarianceU(lag: number, walk: Walk, stdDevU: number, tauU: number): Valued;
export function drwStructureFunction(lag: number, walk: Walk): number;
export function drwStructureFunctionU(lag: number, walk: Walk, stdDevU: number, tauU: number): Valued;
export function drwPower(frequency: number, walk: Walk): number;
export function drwPowerU(frequency: number, walk: Walk, stdDevU: number, tauU: number): Valued;
export function bendingPowerLaw(frequency: number, amplitude: number, bendFrequency: number, slopeLow: number, slopeHigh: number): number;
export function brokenPowerLaw(frequency: number, amplitude: number, breakFrequency: number, slopeLow: number, slopeHigh: number): number;
export function drwLogLikelihood(t: Reals, y: Reals, stdDev: Reals, mean: number, walk: Walk): number;
export function drwFitMean(t: Reals, y: Reals, stdDev: Reals, walk: Walk): { mean: number; stdErr: number; logLikelihood: number };
export function drwSimulate(t: Reals, stdDev: Reals, mean: number, walk: Walk, seed: bigint | number): Float64Array;

export interface TwoSignalOptions { overlap?: number; detrend?: 'none' | 'constant'; scaling?: 'density' | 'spectrum' }
export function periodogram(x: Reals, rate: number, window: Reals, options?: { detrend?: 'none' | 'constant'; scaling?: 'density' | 'spectrum' }): Float64Array;
export function crossSpectrum(x: Reals, y: Reals, rate: number, window: Reals, options?: TwoSignalOptions): { segments: number; values: Float64Array };
export function coherence(x: Reals, y: Reals, rate: number, window: Reals, options?: TwoSignalOptions): { segments: number; values: Float64Array };
export function transferH1(x: Reals, y: Reals, rate: number, window: Reals, options?: TwoSignalOptions): { segments: number; values: Float64Array };
export function transferH2(x: Reals, y: Reals, rate: number, window: Reals, options?: TwoSignalOptions): { segments: number; values: Float64Array };
export function crossSpectrumScratchLen(n: number): number;

export * from './number-forms.js';

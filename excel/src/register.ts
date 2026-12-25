import * as wasm from '../../wasm/js/index.js';
import { setEngine, setErrorFactory } from './engine.ts';
import type { ExcelErrorCode } from './engine.ts';
import * as fn from './functions.ts';

// The few parts of Office.js that this page uses. No typings package is needed.
declare const Office: { onReady: (callback: () => void) => Promise<unknown> };
declare const CustomFunctions: {
  associate: (id: string, implementation: (...args: never[]) => unknown) => void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

/** The function of each id of functions.json. One map: the test compares it to the metadata. */
export const FUNCTION_MAP = {
  ANALYTIC_SIGNAL: fn.analyticSignal,
  ANALYTIC_SIGNAL_U: fn.analyticSignalU,
  COHERENT_GAIN: fn.coherentGain,
  COSINE_WINDOW: fn.cosineWindow,
  DPSS: fn.dpss,
  FALSE_ALARM_PROBABILITY: fn.falseAlarmProbability,
  FAST_SCRATCH_LEN: fn.fastScratchLen,
  ISTFT: fn.istft,
  KAISER: fn.kaiser,
  LOMB_SCARGLE: fn.lombScargle,
  LOMB_SCARGLE_FAST: fn.lombScargleFast,
  LOMB_SCARGLE_U: fn.lombScargleU,
  MULTITAPER: fn.multitaper,
  MULTITAPER_ADAPTIVE: fn.multitaperAdaptive,
  MULTITAPER_F_TEST: fn.multitaperFTest,
  MULTITAPER_U: fn.multitaperU,
  NAFF: fn.naff,
  NOISE_BANDWIDTH: fn.noiseBandwidth,
  POLAR: fn.polar,
  STFT: fn.stft,
  STFT_U: fn.stftU,
  TONE_FREQUENCY: fn.toneFrequency,
  TONE_FREQUENCY_U: fn.toneFrequencyU,
  WELCH: fn.welch,
  WELCH_U: fn.welchU,
  PERIODOGRAM: fn.periodogram,
  CROSS_SPECTRUM: fn.crossSpectrum,
  COHERENCE: fn.coherence,
  TRANSFER_H1: fn.transferH1,
  TRANSFER_H2: fn.transferH2,
  CROSS_SPECTRUM_SCRATCH_LEN: fn.crossSpectrumScratchLen,
  STRUCTURE_FUNCTION: fn.structureFunction,
  INTERPOLATED_CROSS_CORRELATION: fn.interpolatedCrossCorrelation,
  DISCRETE_CORRELATION: fn.discreteCorrelation,
  EXCESS_VARIANCE: fn.excessVariance,
  CORRELATION_INTERVAL: fn.correlationInterval,
  DRW_FROM_DRIVING_AMPLITUDE: fn.drwFromDrivingAmplitude,
  DRW_FROM_SF_INFINITY: fn.drwFromSfInfinity,
  DRW_COVARIANCE: fn.drwCovariance,
  DRW_COVARIANCE_U: fn.drwCovarianceU,
  DRW_STRUCTURE_FUNCTION: fn.drwStructureFunction,
  DRW_STRUCTURE_FUNCTION_U: fn.drwStructureFunctionU,
  DRW_POWER: fn.drwPower,
  DRW_POWER_U: fn.drwPowerU,
  BENDING_POWER_LAW: fn.bendingPowerLaw,
  BROKEN_POWER_LAW: fn.brokenPowerLaw,
  DRW_LOG_LIKELIHOOD: fn.drwLogLikelihood,
  DRW_FIT_MEAN: fn.drwFitMean,
  DRW_SIMULATE: fn.drwSimulate,
};

/** Starts the module next to the page, sets the errors, then associates every id. */
async function start(): Promise<void> {
  await wasm.init(new URL('../../wasm/js/ricemath_spectral_est.wasm', import.meta.url));
  setEngine({ f64: wasm });
  const codes: Record<ExcelErrorCode, string> = {
    '#NUM!': CustomFunctions.ErrorCode.invalidNumber,
    '#N/A': CustomFunctions.ErrorCode.notAvailable,
    '#VALUE!': CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, implementation] of Object.entries(FUNCTION_MAP)) {
    CustomFunctions.associate(id, implementation);
  }
}

if (typeof Office !== 'undefined') {
  void Office.onReady(() => {
    void start();
  });
}

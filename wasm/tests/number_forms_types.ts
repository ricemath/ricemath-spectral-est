// Compile-time calls cover mixed exact inputs, real fields and uncertainty overloads.
import { coherentGainRatio, drwCovarianceRatio, welchRatio, welchF32, polarF32 } from '../js/index.js';
import type { PowerUncertainty, ExactInput } from '../js/index.js';

const mixed: ExactInput[] = [1n, { num: 1n, den: 2n }];
const scalar: number = coherentGainRatio(mixed);
const walk: number = drwCovarianceRatio(1n, { stdDev: 1n, tau: { num: 3n, den: 2n } });
const uncertainty: PowerUncertainty = welchRatio(mixed, 1n, [1n, 1n], { stdDev: 0n, overlap: 1 });
const single: PowerUncertainty = welchF32([1, 2], 1, [1, 1], { stdDev: 0, overlap: 1 });
const amplitude: number = polarF32({ re: 3, im: 4 }, { re: 0, im: 0, covariance: 0 }).amplitude;
void [scalar, walk, uncertainty, single, amplitude];

// @ts-expect-error A real ratio input must be exact.
coherentGainRatio([1]);
// @ts-expect-error Both fraction parts must be bigint.
coherentGainRatio([{ num: 1n, den: 2 }]);
// @ts-expect-error A count keeps its plain number type.
welchRatio(mixed, 1n, [1n], { overlap: 1n });

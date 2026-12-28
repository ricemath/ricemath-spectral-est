<?php
// DO NOT EDIT. Made by tools/gen_php.py from the C header.
declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** The results of `dpss`. */
final readonly class DpssResult
{
    /**
     * @param array|float|int $out the buffer `out`
     * @param array|float|int $ratios the buffer `ratios`
     */
    public function __construct(
        public mixed $out,
        public mixed $ratios,
    ) {
    }
}

/** The results of `welch_u`. */
final readonly class WelchUResult
{
    /**
     * @param array|float|int $power the buffer `power`
     * @param array|float|int $uncertaintyStdDev the buffer `uncertainty_std_dev`
     * @param array|float|int $bias the buffer `bias`
     * @param array|float|int $degreesOfFreedom the buffer `degrees_of_freedom`
     */
    public function __construct(
        public mixed $power,
        public mixed $uncertaintyStdDev,
        public mixed $bias,
        public mixed $degreesOfFreedom,
    ) {
    }
}

/** The results of `stft_u`. */
final readonly class StftUResult
{
    /**
     * @param array|float|int $out the buffer `out`
     * @param array|float|int $variance the buffer `variance`
     */
    public function __construct(
        public mixed $out,
        public mixed $variance,
    ) {
    }
}

/** The results of `analytic_signal_u`. */
final readonly class AnalyticSignalUResult
{
    /**
     * @param array|float|int $out the buffer `out`
     * @param array|float|int $variance the buffer `variance`
     */
    public function __construct(
        public mixed $out,
        public mixed $variance,
    ) {
    }
}

/** The results of `multitaper_u`. */
final readonly class MultitaperUResult
{
    /**
     * @param array|float|int $power the buffer `power`
     * @param array|float|int $uncertaintyStdDev the buffer `uncertainty_std_dev`
     * @param array|float|int $bias the buffer `bias`
     * @param array|float|int $degreesOfFreedom the buffer `degrees_of_freedom`
     */
    public function __construct(
        public mixed $power,
        public mixed $uncertaintyStdDev,
        public mixed $bias,
        public mixed $degreesOfFreedom,
    ) {
    }
}

/** The results of `lomb_scargle_u`. */
final readonly class LombScargleUResult
{
    /**
     * @param array|float|int $power the buffer `power`
     * @param array|float|int $uncertaintyStdDev the buffer `uncertainty_std_dev`
     * @param array|float|int $bias the buffer `bias`
     */
    public function __construct(
        public mixed $power,
        public mixed $uncertaintyStdDev,
        public mixed $bias,
    ) {
    }
}

/** The results of `structure_function`. */
final readonly class StructureFunctionResult
{
    /**
     * @param array|float|int $squared the buffer `squared`
     * @param array|float|int $pairs the buffer `pairs`
     */
    public function __construct(
        public mixed $squared,
        public mixed $pairs,
    ) {
    }
}

/** The results of `interpolated_cross_correlation`. */
final readonly class InterpolatedCrossCorrelationResult
{
    /**
     * @param array|float|int $correlation the buffer `correlation`
     * @param array|float|int $pairs the buffer `pairs`
     */
    public function __construct(
        public mixed $correlation,
        public mixed $pairs,
    ) {
    }
}

/** The results of `discrete_correlation`. */
final readonly class DiscreteCorrelationResult
{
    /**
     * @param array|float|int $correlation the buffer `correlation`
     * @param array|float|int $stdErr the buffer `std_err`
     * @param array|float|int $pairs the buffer `pairs`
     */
    public function __construct(
        public mixed $correlation,
        public mixed $stdErr,
        public mixed $pairs,
    ) {
    }
}

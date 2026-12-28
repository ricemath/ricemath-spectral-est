<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** Amplitude and phase (radians) of a complex value, with their standard deviations. */
final readonly class Polar
{
    public function __construct(
        public float $amplitude,
        public float $amplitudeStdDev,
        public float $phase,
        public float $phaseStdDev,
    ) {
    }
}

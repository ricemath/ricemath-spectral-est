<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** A tone frequency (cycles per sample) and its standard deviation. */
final readonly class ToneResult
{
    public function __construct(public float $frequency, public float $stdDev)
    {
    }
}

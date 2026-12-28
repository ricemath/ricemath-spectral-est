<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** Variance of the real part, variance of the imaginary part and their covariance. */
final readonly class ComplexVariance
{
    public function __construct(public float $re, public float $im, public float $covariance)
    {
    }
}

<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** A complex number: real part and imaginary part, in the unit of the signal. */
final readonly class Complex
{
    public function __construct(public float $re, public float $im)
    {
    }
}

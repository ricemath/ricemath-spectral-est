<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** The one exception of the package. It has the fields of the error detail of the C library. */
final class SpectralEstException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
        public readonly int $status = 0,
    ) {
        $where = $argument === '' ? '' : $argument . ': ';
        parent::__construct($kind->name . ': ' . $where . $reason, $status);
    }
}

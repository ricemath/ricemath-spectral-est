<?php

declare(strict_types=1);

// Errors: a bad input gives the one exception with the fields of the C error detail.
require_once __DIR__ . '/bootstrap.php';

use RiceMath\SpectralEst\Detrend;
use RiceMath\SpectralEst\ErrorKind;
use RiceMath\SpectralEst\Scaling;
use RiceMath\SpectralEst\SpectralEst;
use RiceMath\SpectralEst\SpectralEstException;

/** @return array{0: ErrorKind, 1: string, 2: string} */
function caught(callable $call): array
{
    try {
        $call();
    } catch (SpectralEstException $e) {
        return [$e->kind, $e->argument, $e->reason];
    }
    fail('no exception');
}

[$kind, $argument, $reason] = caught(
    static fn () => SpectralEst::welch([1.0, 2.0, 3.0, 4.0], 1.0, [], 0, Detrend::None, Scaling::Density),
);
check($kind === ErrorKind::InvalidInput || $kind === ErrorKind::Length, "wrong kind {$kind->name}");
check($argument === 'window', "wrong argument '$argument'");
check($reason !== '', 'empty reason');
echo "error example: {$kind->name} $argument $reason\n";

[$kind] = caught(static fn () => SpectralEst::welch(
    [1.0, 2.0, 3.0, 4.0],
    1.0,
    [1.0, 1.0, 1.0, 1.0],
    9,
    Detrend::None,
    Scaling::Density,
));
check($kind === ErrorKind::InvalidInput, "overlap too large: wrong kind {$kind->name}");

[$kind] = caught(static fn () => SpectralEst::crossSpectrum(
    [1.0, 2.0, 3.0, 4.0],
    [1.0, 2.0],
    1.0,
    [1.0, 1.0],
    0,
    Detrend::None,
    Scaling::Density,
));
check($kind === ErrorKind::Length, "different lengths: wrong kind {$kind->name}");

[, $argument] = caught(static fn () => SpectralEst::correlationInterval(1.5, 10));
check($argument !== '', 'correlationInterval: no argument name');

[$kind] = caught(static fn () => SpectralEst::excessVariance([1.0], [0.1]));
check($kind !== ErrorKind::Internal, 'one sample: wrong kind');

// The process is still alive and a good call works.
check(count(SpectralEst::kaiser(0.0, 3)) === 3, 'a call after an error fails');
// The float form gives the same error.
caught(static fn () => SpectralEst::welchF32([1.0, 2.0], 1.0, [], 0, Detrend::None, Scaling::Density));
echo "errors ok\n";

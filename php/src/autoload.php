<?php

declare(strict_types=1);

// Load the package without Composer. Use: require 'php/src/autoload.php';
foreach (['ErrorKind', 'SpectralEstException', 'Complex', 'ComplexVariance', 'Polar', 'ToneResult',
    'Enums', 'Results', 'Native', 'SpectralEst', 'WelchStream'] as $file) {
    require_once __DIR__ . '/' . $file . '.php';
}

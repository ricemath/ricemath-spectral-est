<?php

declare(strict_types=1);

// Loader: RICEMATH_SPECTRAL_EST_LIB, then php/lib, then the system search. A failure names what it tried.
require_once __DIR__ . '/bootstrap.php';

use RiceMath\SpectralEst\ErrorKind;
use RiceMath\SpectralEst\Native;
use RiceMath\SpectralEst\SpectralEstException;

const CHILD = <<<'PHP'
<?php
declare(strict_types=1);
require $argv[1] . '/php/src/autoload.php';
try {
    echo count(RiceMath\SpectralEst\SpectralEst::kaiser(1.0, 4)), "\n";
} catch (RiceMath\SpectralEst\SpectralEstException $e) {
    echo "ERROR ", $e->getMessage(), "\n";
}
PHP;

$root = repoRoot();
$built = getenv('RICEMATH_SPECTRAL_EST_LIB');
check($built !== false && is_file($built), 'RICEMATH_SPECTRAL_EST_LIB must name the built library');
$script = sys_get_temp_dir() . '/spectral_est_loader_' . getmypid() . '.php';
file_put_contents($script, CHILD);
$base = ['PATH' => (string) getenv('PATH')];

try {
    // Given the variable names a good file, when a call runs, then it works.
    [$code, $out] = runPhp($script, [$root], $base + ['RICEMATH_SPECTRAL_EST_LIB' => $built]);
    check($code === 0 && trim($out) === '4', "variable: $out");

    // Given the variable names a missing file, when a call runs, then the error names the tries.
    $missing = '/nonexistent/folder/libricemath_spectral_est_capi.so';
    [, $out] = runPhp($script, [$root], $base + ['RICEMATH_SPECTRAL_EST_LIB' => $missing]);
    check(str_starts_with($out, 'ERROR '), "no error for a missing file: $out");
    foreach ([$missing, 'folder php/lib', 'system search'] as $part) {
        check(str_contains($out, $part), "the error does not name '$part': $out");
    }

    // Given no variable and the library in php/lib, when a call runs, then php/lib is used.
    $target = $root . '/php/lib/' . Native::libraryName();
    check(!file_exists($target), 'php/lib has a library file already');
    try {
        check(copy($built, $target), 'cannot copy the library to php/lib');
        [$code, $out] = runPhp($script, [$root], $base);
        check($code === 0 && trim($out) === '4', "php/lib: $out");
    } finally {
        if (file_exists($target)) {
            unlink($target);
        }
    }

    // Given no variable and no library anywhere, when the loader runs, then the error is a Library error.
    [, $out] = runPhp($script, [$root], $base);
    check(str_contains($out, 'ERROR Library') && str_contains($out, 'Tried'), "no library: $out");
} finally {
    unlink($script);
}

// The kind of a load error in this process.
Native::reset();
putenv('RICEMATH_SPECTRAL_EST_LIB=/nonexistent/lib.so');
try {
    Native::ffi();
    fail('a missing library loaded');
} catch (SpectralEstException $e) {
    check($e->kind === ErrorKind::Library, 'wrong kind for a load error');
}
putenv('RICEMATH_SPECTRAL_EST_LIB=' . $built);
Native::reset();
check(Native::ffi() instanceof FFI, 'the library does not load again');
echo "loader ok\n";

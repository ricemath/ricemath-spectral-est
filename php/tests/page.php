<?php

declare(strict_types=1);

// Page: php/README.md has no "in preparation" line, its example runs and prints the text that the page
// shows, and each function of the C headers has a line in the table.
require_once __DIR__ . '/bootstrap.php';

$root = repoRoot();
$page = (string) file_get_contents($root . '/php/README.md');

check(!str_contains($page, 'package: in preparation'), 'the page still says that the package is in preparation');
foreach (['composer require ricemath/', 'on Maven Central', 'on NuGet', 'Swift Package Index'] as $text) {
    check(!str_contains($page, $text), "the page has the forbidden text: $text");
}

// The example and its output.
check(preg_match('/```php\n(.*?)\n```\n\nOutput:\n\n```text\n(.*?)\n```/s', $page, $m) === 1, 'no example with output');
[, $code, $want] = $m;
check(str_contains($code, "require __DIR__ . '/vendor/autoload.php';"), 'the example has no Composer line');
$code = str_replace("__DIR__ . '/vendor/autoload.php'", "'" . $root . "/php/src/autoload.php'", $code);
$file = sys_get_temp_dir() . '/spectral_est_page_' . getmypid() . '.php';
file_put_contents($file, $code . "\n");
try {
    $library = getenv('RICEMATH_SPECTRAL_EST_LIB');
    $env = ['PATH' => (string) getenv('PATH')] + ($library === false ? [] : ['RICEMATH_SPECTRAL_EST_LIB' => $library]);
    [$status, $out, $err] = runPhp($file, [], $env);
} finally {
    unlink($file);
}
check($status === 0 && $err === '', "the example failed ($status): $err");
check(trim($out) === trim($want), "the example output differs.\nWant:\n$want\nGot:\n$out");

// One table line for each function. A name has the form of the PHP method, with F32 for the float form.
preg_match_all('/\brm_spectralest_(\w+)\s*\(/', (string) file_get_contents($root . '/capi/include/ricemath_spectral_est.h'), $names);
$table = substr($page, (int) strpos($page, '<!-- functions:begin -->'), strlen($page));
$table = substr($table, 0, (int) strpos($table, '<!-- functions:end -->'));
$missing = [];
foreach (array_unique($names[1]) as $name) {
    // The forms of this language come with its own task.
    if (preg_match('/_(ratio|i64)$/', $name) && in_array(preg_replace('/_(ratio|i64)$/', '', $name), $names[1], true)) {
        continue;
    }
    $base = preg_replace('/_f32$/', '', $name);
    if (str_starts_with($base, 'welch_') && $base !== 'welch_u') {
        continue; // the class WelchStream has these three calls
    }
    $method = lcfirst(str_replace('_', '', ucwords($base, '_'))) . ($base === $name ? '' : 'F32');
    if (!str_contains($table, '`' . $method . '`')) {
        $missing[] = "$name ($method)";
    }
}
check($missing === [], 'functions with no line in the table: ' . implode(', ', $missing));
check(str_contains($table, 'WelchStream'), 'the table has no line for WelchStream');
echo "page ok\n";

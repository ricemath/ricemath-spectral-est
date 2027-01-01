<?php

declare(strict_types=1);

// Coverage: each function of the C headers has a call in the wrapper, or a line with a reason in
// php/not-in-this-package.tsv. The names come from the headers when the test runs.
require_once __DIR__ . '/bootstrap.php';

/**
 * Return the functions that have no call and no reason line.
 *
 * @param array<string, string> $reasons function => reason
 * @return list<string>
 */
function missingFunctions(string $header, string $source, array $reasons): array
{
    preg_match_all('/\brm_spectralest_(\w+)\s*\(/', $header, $found);
    $names = array_values(array_unique($found[1]));
    check($names !== [], 'no function name found in the C headers');
    $missing = [];
    foreach ($names as $name) {
        $base = preg_replace('/_f32$/', '', $name);
        $called = str_contains($source, "'rm_spectralest_$name'")
            || (str_starts_with($base, 'welch_') && str_contains($source, "'$base'"));
        if (!$called && !isset($reasons[$name]) && !isset($reasons[$base])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$root = repoRoot();
$headers = glob($root . '/capi/include/*.h') ?: [];
check($headers !== [], 'no C header found');
$header = '';
foreach ($headers as $path) {
    $header .= (string) file_get_contents($path);
}
$source = '';
foreach (glob($root . '/php/src/*.php') ?: [] as $path) {
    $source .= (string) file_get_contents($path);
}
$reasons = [];
foreach (file($root . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if ($line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $reasons[$parts[0]] = $parts[1];
}

$missing = missingFunctions($header, $source, $reasons);
if ($missing !== []) {
    fail('functions with no wrapper call and no reason line: ' . implode(', ', $missing));
}

// Given a function with no PHP call and no reason, when the check runs, then it names the function.
$probe = $header . "\nint32_t rm_spectralest_probe_bulk_call(rm_probeargs a, rm_detail *detail);\n";
check(
    missingFunctions($probe, $source, $reasons) === ['probe_bulk_call'],
    'the check does not name a function that has no call',
);
// Given a reason line for it, then the check passes.
check(
    missingFunctions($probe, $source, $reasons + ['probe_bulk_call' => 'test']) === [],
    'a reason line does not close a function',
);
preg_match_all('/\brm_spectralest_(\w+)\s*\(/', $header, $all);
echo 'coverage ok: ' . count(array_unique($all[1])) . " C functions checked, " . count($reasons) . " with a reason\n";

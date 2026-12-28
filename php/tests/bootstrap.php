<?php

declare(strict_types=1);

// Shared code of the PHP tests. Every test runs with error_reporting(E_ALL) and no message.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP message ($level) $message at $file:$line\n");
    exit(1);
});

require_once __DIR__ . '/../src/autoload.php';

/** Stop with exit code 1 and a message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Fail when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

/** The root folder of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/**
 * Run a PHP file in a child process with the FFI extension enabled.
 *
 * @param array<string, string>|null $env the environment, or null for the current one
 * @param list<string> $args
 * @return array{0: int, 1: string, 2: string} exit code, output, error output
 */
function runPhp(string $file, array $args = [], ?array $env = null): array
{
    $command = array_merge([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file], $args);
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    if (!is_resource($process)) {
        fail("cannot start $file");
    }
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    fclose($pipes[1]);
    fclose($pipes[2]);
    return [proc_close($process), (string) $out, (string) $err];
}

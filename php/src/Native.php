<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** Loads the C library and moves data between PHP and the C structs. */
final class Native
{
    private const OBJECTS = [
        'complex' => [Complex::class, ['re', 'im']],
        'complexvariance' => [ComplexVariance::class, ['re', 'im', 'covariance']],
        'polar' => [Polar::class, ['amplitude', 'amplitude_std_dev', 'phase', 'phase_std_dev']],
        'toneresult' => [ToneResult::class, ['frequency', 'std_dev']],
    ];
    private const SCALAR_TYPES = [
        'f64' => 'double',
        'f32' => 'float',
        'usize' => 'size_t',
        'u64' => 'uint64_t',
    ];
    private static ?\FFI $ffi = null;

    /** Forget the loaded library. A test uses this to try the loader again. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** The file name of the C library on this system. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_spectral_est_capi.dylib',
            'Windows' => 'ricemath_spectral_est_capi.dll',
            default => 'libricemath_spectral_est_capi.so',
        };
    }

    /**
     * Load the C library and return the FFI object.
     * Order: the variable RICEMATH_SPECTRAL_EST_LIB, then the folder php/lib, then the system search.
     *
     * @throws SpectralEstException when no place has the library
     */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi') || !class_exists(\FFI::class)) {
            throw new SpectralEstException(
                ErrorKind::Library,
                'ffi',
                'the PHP extension ffi is not loaded; enable it and set ffi.enable=1',
            );
        }
        $header = file_get_contents(__DIR__ . '/declarations.h');
        if ($header === false) {
            throw new SpectralEstException(ErrorKind::Library, 'declarations.h', 'cannot read the file');
        }
        $tried = [];
        foreach (self::candidates() as $label => $path) {
            try {
                self::$ffi = \FFI::cdef($header, $path);
                return self::$ffi;
            } catch (\FFI\Exception $e) {
                $tried[] = $label . ' (' . $path . '): ' . $e->getMessage();
            }
        }
        throw new SpectralEstException(
            ErrorKind::Library,
            'RICEMATH_SPECTRAL_EST_LIB',
            'the C library did not load. Tried: ' . implode('; ', $tried),
        );
    }

    /** @return array<string, string> the places to try, in order */
    private static function candidates(): array
    {
        $name = self::libraryName();
        $found = [];
        $env = getenv('RICEMATH_SPECTRAL_EST_LIB');
        if ($env !== false && $env !== '') {
            $found['environment RICEMATH_SPECTRAL_EST_LIB'] = $env;
        }
        $found['folder php/lib'] = dirname(__DIR__) . '/lib/' . $name;
        $found['system search'] = $name;
        return $found;
    }

    /**
     * Call one C function with one argument struct.
     *
     * Each field is ['s', value], ['t', type, object], ['v', element, list] or
     * ['b', element, size, optional start list].
     *
     * @param array<string, array<int, mixed>> $fields
     * @return array<string, list<mixed>> the values of each buffer after the call
     * @throws SpectralEstException when the C function gives an error
     */
    public static function call(string $function, string $struct, array $fields): array
    {
        $ffi = self::ffi();
        $arg = $ffi->new($struct);
        $keep = [];
        $buffers = [];
        foreach ($fields as $name => $spec) {
            switch ($spec[0]) {
                case 's':
                    $arg->$name = $spec[1];
                    break;
                case 't':
                    self::setObject($arg->$name, (string) self::objectKey($spec[1]), $spec[2]);
                    break;
                case 'v':
                    $keep[] = self::fillView($ffi, $arg->$name, $spec[1], $spec[2]);
                    break;
                default:
                    $init = $spec[3] ?? [];
                    $buffers[$name] = [$spec[1], $spec[2]];
                    $pair = self::fillBuffer($ffi, $arg->$name, $spec[1], (int) $spec[2], $init);
                    $keep[$name] = $pair[0];
                    $keep[] = $pair[1];
            }
        }
        $detail = $ffi->new('rm_detail');
        $status = $ffi->$function($arg, \FFI::addr($detail));
        if ($status !== 0) {
            throw self::error($status, $detail);
        }
        $result = [];
        foreach ($buffers as $name => [$element, $size]) {
            $result[$name] = self::readList($keep[$name], $element, (int) $size);
        }
        return $result;
    }

    private static function error(int $status, \FFI\CData $detail): SpectralEstException
    {
        $kind = ErrorKind::tryFrom($status) ?? ErrorKind::Internal;
        return new SpectralEstException(
            $kind,
            self::text($detail->argument, 64),
            self::text($detail->reason, 256),
            $status,
        );
    }

    private static function text(\FFI\CData $bytes, int $size): string
    {
        $out = '';
        for ($i = 0; $i < $size && $bytes[$i] !== 0; ++$i) {
            $out .= chr($bytes[$i]);
        }
        return $out;
    }

    private static function elementType(string $element): string
    {
        return self::SCALAR_TYPES[$element] ?? 'rm_' . $element;
    }

    private static function objectKey(string $element): ?string
    {
        $key = preg_replace('/_f(32|64)$/', '', $element);
        return isset(self::OBJECTS[$key]) ? $key : null;
    }

    private static function newArray(\FFI $ffi, string $element, int $size): \FFI\CData
    {
        return $ffi->new(self::elementType($element) . '[' . max($size, 1) . ']');
    }

    private static function pointer(\FFI $ffi, string $element, \FFI\CData $array): \FFI\CData
    {
        return $ffi->cast(self::elementType($element) . '*', $array);
    }

    /** @param list<mixed> $values */
    private static function store(\FFI\CData $array, string $element, array $values): void
    {
        $key = self::objectKey($element);
        $i = 0;
        foreach ($values as $value) {
            if ($key === null) {
                $array[$i] = $value;
            } else {
                self::setObject($array[$i], $key, $value);
            }
            ++$i;
        }
    }

    /** @param list<mixed> $values */
    private static function fillView(\FFI $ffi, \FFI\CData $view, string $element, array $values): \FFI\CData
    {
        $array = self::newArray($ffi, $element, count($values));
        self::store($array, $element, array_values($values));
        $view->data = self::pointer($ffi, $element, $array);
        $view->len = count($values);
        return $array;
    }

    /**
     * @param list<mixed> $start
     * @return array{0: \FFI\CData, 1: \FFI\CData} the data array and the staging array: keep both
     */
    private static function fillBuffer(
        \FFI $ffi,
        \FFI\CData $buffer,
        string $element,
        int $size,
        array $start,
    ): array {
        $array = self::newArray($ffi, $element, $size);
        $staging = self::newArray($ffi, $element, $size);
        self::store($array, $element, $start);
        $buffer->data = self::pointer($ffi, $element, $array);
        $buffer->staging = self::pointer($ffi, $element, $staging);
        $buffer->len = $size;
        return [$array, $staging];
    }

    /** Copy the fields of a PHP value object into a C struct. */
    private static function setObject(\FFI\CData $target, string $key, object $value): void
    {
        foreach (self::OBJECTS[$key][1] as $cName) {
            $prop = self::camel($cName);
            $target->$cName = $value->$prop;
        }
    }

    private static function camel(string $name): string
    {
        return lcfirst(str_replace('_', '', ucwords($name, '_')));
    }

    /** @return list<mixed> */
    private static function readList(\FFI\CData $array, string $element, int $size): array
    {
        $key = self::objectKey($element);
        $out = [];
        for ($i = 0; $i < $size; ++$i) {
            if ($key === null) {
                $out[] = $array[$i];
                continue;
            }
            [$class, $names] = self::OBJECTS[$key];
            $out[] = new $class(...array_map(static fn (string $n) => $array[$i]->$n, $names));
        }
        return $out;
    }

    /**
     * Join frames (lists of values) into one list.
     *
     * @param list<list<mixed>> $frames
     * @return list<mixed>
     */
    public static function flatten(array $frames): array
    {
        return $frames === [] ? [] : array_merge(...array_map('array_values', $frames));
    }

    /**
     * Cut a flat list into the first `$count` rows of `$width` values.
     *
     * @param list<mixed> $flat
     * @return list<list<mixed>>
     */
    public static function rows(array $flat, int $width, int $count): array
    {
        return $width > 0 ? array_chunk(array_slice($flat, 0, $count * $width), $width) : [];
    }

    /** The number of frames of a short-time transform. */
    public static function frameCount(int $samples, int $width, int $hop): int
    {
        return $width > 0 && $hop > 0 && $samples >= $width ? 1 + intdiv($samples - $width, $hop) : 0;
    }

    /** The length of the work buffer of a multitaper call. */
    public static function taperScratch(int $count, int $n): int
    {
        return $count * ($n + 4) + 3 * $n + 2 * $n;
    }
}

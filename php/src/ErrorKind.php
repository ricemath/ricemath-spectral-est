<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** The kind of an error. The values 1 to 5 are the error codes of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Length = 2;
    case Overflow = 3;
    case NullPointer = 4;
    case Internal = 5;
    /** The C library did not load, or the FFI extension is not usable. */
    case Library = 6;
}

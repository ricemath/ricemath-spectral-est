"""The ctypes bridge to the C library. Users do not call it.

Each call builds the C request struct, calls the export, copies the results into Python lists
and drops the buffers. Nothing is shared between calls, so calls are safe from many threads.
"""

from __future__ import annotations

import contextvars
import ctypes
import os
import sys
from collections.abc import Iterable, Sequence
from fractions import Fraction
from pathlib import Path
from typing import Any

KINDS = ("", "input", "length", "overflow", "null", "internal")
_MAX_SIZE = 2**64 - 1
_EXACT = 2**53
_PREFIX = "rm_spectralest_"
_F32_MAX = 3.4028234663852886e38
# The form of the calls that run now: "f64" (plain), "f32" or "ratio". `_dispatch` sets it.
FORM: contextvars.ContextVar[str] = contextvars.ContextVar("pyrmathspectralest_form", default="f64")


class SpectralEstError(ValueError):
    """An error of the library.

    Fields: ``kind`` (``input``, ``length``, ``overflow``, ``null`` or ``internal``), ``name``
    (the argument that broke a rule) and ``reason`` (the rule).
    """

    def __init__(self, kind: str, name: str, reason: str) -> None:
        super().__init__(f"{kind} error in {name}: {reason}")
        self.kind = kind
        self.name = name
        self.reason = reason


class SpectralEstOverflowError(SpectralEstError, OverflowError):
    """A result that does not fit. It is a `SpectralEstError` and an `OverflowError`."""


def make_error(kind: str, name: str, reason: str) -> SpectralEstError:
    """Return the error class that fits the kind."""
    if kind == "overflow":
        return SpectralEstOverflowError(kind, name, reason)
    return SpectralEstError(kind, name, reason)


def _library_names() -> list[str]:
    if sys.platform == "win32":
        return ["ricemath_spectral_est_capi.dll"]
    if sys.platform == "darwin":
        return ["libricemath_spectral_est_capi.dylib"]
    return ["libricemath_spectral_est_capi.so"]


def _load() -> ctypes.CDLL:
    here = Path(__file__).resolve().parent
    places = [here / "_lib" / name for name in _library_names()]
    env = os.environ.get("PYRMATHSPECTRALEST_LIB")
    if env:
        places.append(Path(env))
    for name in _library_names():
        places.append(here.parent.parent / "target" / "release" / name)
    for place in places:
        if place.is_file():
            return ctypes.CDLL(str(place))
    raise ImportError("pyrmathspectralest: the C library was not found; build the capi crate first")


_LIB = _load()


class _Detail(ctypes.Structure):
    _fields_ = [("kind", ctypes.c_int32), ("argument", ctypes.c_char * 64), ("reason", ctypes.c_char * 256)]


class _Complex(ctypes.Structure):
    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double)]


class _ComplexVariance(ctypes.Structure):
    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double), ("covariance", ctypes.c_double)]


class _Complex32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float)]


class _ComplexVariance32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float), ("covariance", ctypes.c_float)]


class _Ratio(ctypes.Structure):
    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


def ratio(name: str, value: Any) -> _Ratio:
    """Check an exact ratio (`int` or `Fraction`) for a rounded ratio form and return the C ratio.

    The numerator and the denominator must be exact in a float64 (`2**53` at most), and the
    denominator is not 0.
    """
    if isinstance(value, bool) or not isinstance(value, (int, Fraction)):
        raise SpectralEstError("input", name, "must be an int or a Fraction")
    fraction = Fraction(value)
    num, den = fraction.numerator, fraction.denominator
    if den == 0:
        raise SpectralEstError("input", name, "the denominator must not be 0")
    if abs(num) > _EXACT or abs(den) > _EXACT:
        raise SpectralEstError("input", name, "the numerator and the denominator must not be above 2**53")
    return _Ratio(num, den)


def _single(name: str, value: float) -> float:
    """Refuse a finite value that the `f32` type cannot hold."""
    if abs(value) > _F32_MAX and value - value == 0.0:
        raise SpectralEstOverflowError("overflow", name, "the value is above the range of f32")
    return value


class _View(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("len", ctypes.c_size_t)]


class _Buffer(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("len", ctypes.c_size_t), ("staging", ctypes.c_void_p)]


_SCALARS: dict[str, Any] = {
    "f": ctypes.c_double,
    "u": ctypes.c_uint32,
    "z": ctypes.c_size_t,
    "q": ctypes.c_uint64,
    "c": _Complex,
    "cv": _ComplexVariance,
}
_SINGLES: dict[str, Any] = {"f": ctypes.c_float, "c": _Complex32, "cv": _ComplexVariance32}
# Number of numbers in one element of a buffer or view, and the C number type.
_WIDTH = {"d": 1, "f": 1, "z": 1, "q": 1, "c": 2, "v": 3, "p": 4, "t": 2}

Schema = Sequence[tuple[str, str]]
_STRUCTS: dict[tuple[str, ...], Any] = {}


def _function(export: str) -> Any:
    try:
        return getattr(_LIB, export)
    except AttributeError:
        raise SpectralEstError("input", export, "this function has no such number form") from None


def _struct(export: str, schema: Schema) -> Any:
    key = (export,)
    form = FORM.get()
    found = _STRUCTS.get(key)
    if found is None:
        fields: list[tuple[str, Any]] = []
        for name, kind in schema:
            if kind == "f" and form == "ratio":
                fields.append((name, _Ratio))
            elif form == "f32" and kind in _SINGLES:
                fields.append((name, _SINGLES[kind]))
            elif kind in _SCALARS:
                fields.append((name, _SCALARS[kind]))
            elif kind[0] == "V":
                fields.append((name, _View))
            else:
                fields.append((name, _Buffer))
        found = type("_Request_" + export, (ctypes.Structure,), {"_fields_": fields})
        function = _function(export)
        function.argtypes = [found, ctypes.POINTER(_Detail)]
        function.restype = ctypes.c_int32
        _STRUCTS[key] = found
    return found


def whole(name: str, value: Any) -> int:
    """Check a whole number that fits `size_t`."""
    if isinstance(value, bool) or not isinstance(value, int) or value < 0 or value > _MAX_SIZE:
        raise SpectralEstError("input", name, "must be a whole number that is not negative")
    return value


def real(name: str, value: Any) -> float:
    """Check one real number."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise SpectralEstError("input", name, "must be a real number")
    return float(value)


def reals(name: str, value: Any) -> list[float]:
    """Check a list of real numbers."""
    if isinstance(value, (str, bytes)) or not isinstance(value, Iterable):
        raise SpectralEstError("input", name, "must be a sequence of real numbers")
    return [real(name, v) for v in value]


def complexes(name: str, value: Any) -> list[float]:
    """Check a list of complex numbers and return re, im pairs flattened."""
    if isinstance(value, (str, bytes)) or not isinstance(value, Iterable):
        raise SpectralEstError("input", name, "must be a sequence of complex numbers")
    out: list[float] = []
    for v in value:
        if isinstance(v, bool) or not isinstance(v, (int, float, complex)):
            raise SpectralEstError("input", name, "must be a sequence of complex numbers")
        z = complex(v)
        out.extend((z.real, z.imag))
    return out


def _ctype(kind: str) -> Any:
    if FORM.get() == "f32" and kind not in ("z", "q", "d"):
        return ctypes.c_float
    return {"z": ctypes.c_size_t, "q": ctypes.c_uint64}.get(kind, ctypes.c_double)


def _array(kind: str, data: Sequence[float]) -> Any:
    if FORM.get() == "f32" and kind not in ("z", "q", "d"):
        data = [_single("input", v) for v in data]
    return (_ctype(kind) * len(data))(*data)


def _zeros(kind: str, length: int) -> Any:
    return (_ctype(kind) * length)()


def _double_fields(export: str) -> set[str]:
    """Return the buffers that stay float64 in a request of the f32 form (the C header says so)."""
    found = {"work"} if export.startswith(("dpss", "structure_function", "discrete_correlation")) else set()
    if export.startswith(("multitaper", "lomb_scargle_fast")):
        found.add("scratch")
    return found


def _wide_scratch(export: str) -> bool:
    return export.removeprefix(_PREFIX).startswith(("welch", "periodogram", "cross_spectrum", "coherence", "transfer"))


def _scalar(request: Any, name: str, kind: str, value: Any) -> None:
    form = FORM.get()
    if kind == "f" and form == "ratio":
        setattr(request, name, ratio(name, value))
    elif kind == "f":
        number = real(name, value)
        setattr(request, name, _single(name, number) if form == "f32" else number)
    elif kind == "c":
        make = _Complex32 if form == "f32" else _Complex
        setattr(request, name, make(value.real, value.imag))
    elif kind == "cv":
        make_variance = _ComplexVariance32 if form == "f32" else _ComplexVariance
        setattr(request, name, make_variance(value[0], value[1], value[2]))
    else:
        setattr(request, name, whole(name, value))


def _buffer(request: Any, export: str, name: str, t: str, value: Any, keep: list[Any]) -> tuple[str, Any, str]:
    if isinstance(value, ctypes.Array):
        data = value
        count = len(value) // _WIDTH[t]
    else:
        count = whole(name, value)
        if FORM.get() == "f32" and name == "scratch" and t == "f" and _wide_scratch(export):
            count *= 3  # these f32 forms need three times the float64 work numbers
        data = _zeros(t, count * _WIDTH[t])
    staging = _zeros(t, count * _WIDTH[t])
    keep.extend((data, staging))
    setattr(request, name, _Buffer(ctypes.cast(data, ctypes.c_void_p), count, ctypes.cast(staging, ctypes.c_void_p)))
    return (name, data, t)


def _fill(
    request: Any, export: str, name: str, kind: str, value: Any, keep: list[Any], outputs: list[tuple[str, Any, str]]
) -> None:
    if kind[0] == "V":
        data = _array(kind[1], value)
        keep.append(data)
        setattr(request, name, _View(ctypes.cast(data, ctypes.c_void_p), len(value) // _WIDTH[kind[1]]))
    elif kind[0] == "B":
        outputs.append(_buffer(request, export, name, kind[1], value, keep))
    else:
        _scalar(request, name, kind, value)


def call(export: str, schema: Schema, values: dict[str, Any]) -> dict[str, list[Any]]:
    """Run one export. Kinds: f u z c cv, ``V<t>`` view, ``B<t>`` buffer (t: f z c v p t).

    A view takes a flat list of numbers. A buffer takes an element count, or a ctypes array
    that stays with the caller. Buffers come back as flat lists.
    """
    form = FORM.get()
    if form != "f64":
        export += "_" + form
    if form == "f32":
        doubles = _double_fields(export.removeprefix(_PREFIX))
        schema = [(n, "Bd" if k == "Bf" and n in doubles else k) for n, k in schema]
    request_type = _struct(export, schema)
    request = request_type()
    keep: list[Any] = []
    outputs: list[tuple[str, Any, str]] = []
    for name, kind in schema:
        _fill(request, export, name, kind, values[name], keep, outputs)
    detail = _Detail()
    status = _function(export)(request, ctypes.byref(detail))
    if status != 0:
        kind_name = KINDS[status] if 0 < status < len(KINDS) else "internal"
        raise make_error(
            kind_name,
            detail.argument.decode("utf-8", "replace"),
            detail.reason.decode("utf-8", "replace"),
        )
    result: dict[str, list[Any]] = {}
    for name, data, t in outputs:
        result[name] = [int(v) for v in data] if t in ("z", "q") else list(data)
    return result

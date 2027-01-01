"""Batch calls over buffers of native doubles, with caller-owned output."""

from __future__ import annotations

import ctypes
import sys
from typing import Any

from . import _native
from ._lightcurve import Walk
from ._native import SpectralEstError


class _Args(ctypes.Structure):
    _fields_ = [
        ("x", _native._View), ("std_dev", ctypes.c_double), ("tau", ctypes.c_double),
        ("out", _native._Buffer), ("first", _native._Buffer), ("error", _native._Buffer),
    ]


def _view(name: str, value: Any, *, writable: bool = False) -> memoryview:
    view = memoryview(value)
    native = "<d" if sys.byteorder == "little" else ">d"
    if view.ndim != 1 or view.format not in ("d", "@d", "=d", native) or view.itemsize != 8:
        raise TypeError(f"{name} must be a one-dimensional buffer of native doubles")
    if writable and view.readonly:
        raise TypeError(f"{name} must be writable")
    return view


def _call(name: str, x: Any, walk: Walk, out: Any) -> tuple[int, SpectralEstError] | None:
    source = _view("x", x)
    target = _view("out", out, writable=True)
    if len(source) != len(target):
        raise SpectralEstError("length", "out", "must have one element for each input")
    n = len(source)
    values = (ctypes.c_double * n).from_buffer_copy(source.tobytes())
    result, staging = (ctypes.c_double * n)(), (ctypes.c_double * n)()
    first, first_stage = ctypes.c_size_t(), ctypes.c_size_t()
    error, error_stage, detail = _native._Detail(), _native._Detail(), _native._Detail()
    args = _Args(
        _native._View(ctypes.addressof(values), n), walk.std_dev, walk.tau,
        _native._Buffer(ctypes.addressof(result), n, ctypes.addressof(staging)),
        _native._Buffer(ctypes.addressof(first), 1, ctypes.addressof(first_stage)),
        _native._Buffer(ctypes.addressof(error), 1, ctypes.addressof(error_stage)),
    )
    export = getattr(_native._LIB, "rm_spectralest_" + name)
    export.argtypes = [_Args, ctypes.POINTER(_native._Detail)]
    export.restype = ctypes.c_int32
    status = export(args, ctypes.byref(detail))
    failure = detail if status else error
    issue = _native.make_error(
        _native.KINDS[failure.kind], failure.argument.decode(), failure.reason.decode()
    ) if failure.kind else None
    if status and issue is not None:
        raise issue
    if target.c_contiguous:
        target.cast("B")[:] = memoryview(result).cast("B")
    else:
        raw = memoryview(result).cast("B")
        for i in range(n):
            target[i:i + 1].cast("B")[:] = raw[8 * i:8 * (i + 1)]
    return (first.value, issue) if issue is not None else None


def drw_covariance_batch(x: Any, walk: Walk, out: Any) -> tuple[int, SpectralEstError] | None:
    """Write scalar covariance bits to out; return the first failed index and error, or None.

    Inputs and output are buffers of native doubles. Length or buffer errors leave out unchanged.
    Invalid elements get NaN. Example: use array('d', [0.0]) for both x and out.
    """
    return _call("drw_covariance_batch", x, walk, out)


def drw_structure_function_batch(x: Any, walk: Walk, out: Any) -> tuple[int, SpectralEstError] | None:
    """Write scalar structure-function bits to out; return the first failed index and error.

    Buffer and error rules are those of drw_covariance_batch. None means all elements succeeded.
    Example: use array('d', [0.0]) for both x and out.
    """
    return _call("drw_structure_function_batch", x, walk, out)


def drw_power_batch(x: Any, walk: Walk, out: Any) -> tuple[int, SpectralEstError] | None:
    """Write scalar power bits to out; return the first failed index and error, or None.

    Buffer and error rules are those of drw_covariance_batch.
    Example: use array('d', [0.0]) for both x and out.
    """
    return _call("drw_power_batch", x, walk, out)

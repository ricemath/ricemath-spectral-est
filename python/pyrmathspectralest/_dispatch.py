"""Choose the number form of a call from the types of its real arguments.

All `float`: the plain form. Only `numpy.float32`: the `f32` form. An `int` or a `Fraction` and no
`float`: the ratio form, when the function has one. A `float` beside an `int`: the plain form, and
an `int` that a float cannot hold is an error. `bool` is refused. Numpy is never imported here: a
`numpy.float32` is found by its type name.
"""

from __future__ import annotations

import functools
import inspect
from collections.abc import Callable, Iterable
from fractions import Fraction
from typing import Any

from . import _native
from ._forms import FORMS
from ._native import SpectralEstError

_EXACT = 2**53


class _Single(float):
    """A number from a float32 array (its type is lost by `tolist`)."""


def _is_single(value: Any) -> bool:
    if isinstance(value, _Single):
        return True
    kind = type(value)
    return kind.__name__ in ("float32", "complex64") and kind.__module__ == "numpy"


def _kind(name: str, value: Any) -> str:
    if isinstance(value, bool) or type(value).__name__ == "bool_":
        raise SpectralEstError("input", name, "must be a real number, not a bool")
    if _is_single(value):
        return "f32"
    if isinstance(value, (float, complex)):
        return "float"
    if isinstance(value, Fraction):
        return "fraction"
    if isinstance(value, int) or (type(value).__module__ == "numpy" and type(value).__name__.startswith(("int", "uint"))):
        return "int"
    return "other"


def _flat(value: Any) -> Iterable[Any]:
    """Yield the numbers of a number or of a list of numbers (a numpy array is a list)."""
    if getattr(value, "ndim", 0) > 0 and hasattr(value, "tolist"):
        if str(getattr(value, "dtype", "")) in ("float32", "complex64"):
            yield from (_Single() for _ in value.flat)
            return
        else:
            value = value.tolist()
    if isinstance(value, (list, tuple)):
        for item in value:
            yield from _flat(item)
    else:
        yield value


def _map(value: Any, action: Callable[[Any], Any]) -> Any:
    if getattr(value, "ndim", 0) > 0 and hasattr(value, "tolist"):
        value = value.tolist()
    if isinstance(value, (list, tuple)):
        return [_map(item, action) for item in value]
    return action(value)


def _plain(name: str, value: Any) -> Any:
    kind = _kind(name, value)
    if kind == "f32":
        return complex(value) if type(value).__name__ == "complex64" else float(value)
    if kind == "fraction":
        return float(value)
    if kind == "int":
        number = int(value)
        if int(float(number)) != number:
            raise SpectralEstError("input", name, "the integer is not exact in a float64: it is above 2**53")
        return number
    return value


def _exact(name: str, value: Any) -> Any:
    return Fraction(int(value)) if _kind(name, value) == "int" else value


def _wrap(function: Callable[..., Any], forms: dict[str, list[str]]) -> Callable[..., Any]:
    signature = inspect.signature(function)
    real = [
        p.name
        for p in signature.parameters.values()
        if isinstance(p.annotation, str) and ("float" in p.annotation or "Reals" in p.annotation or "omplex" in p.annotation or "complex" in p.annotation)
        and "StdDev" not in p.annotation
    ]

    @functools.wraps(function)
    def wrapper(*args: Any, **kwargs: Any) -> Any:
        if _native.FORM.get() != "f64":  # a call from another function of the package keeps its form
            return function(*args, **kwargs)
        try:
            bound = signature.bind(*args, **kwargs)
        except TypeError:
            return function(*args, **kwargs)
        values = {n: bound.arguments[n] for n in real if n in bound.arguments and bound.arguments[n] is not None}
        kinds = {_kind(n, leaf) for n, v in values.items() for leaf in _flat(v)}
        form = "f64"
        if kinds == {"f32"}:
            if "f32" not in forms:
                raise SpectralEstError("input", function.__name__, "this function has no f32 form")
            form = "f32"
        elif "ratio" in forms and kinds <= {"int", "fraction"} and kinds:
            form = "ratio"
        action = (lambda n: lambda v: _exact(n, v)) if form == "ratio" else (lambda n: lambda v: _plain(n, v))
        for n, v in values.items():
            bound.arguments[n] = _map(v, action(n))
        token = _native.FORM.set("ratio" if form == "ratio" else form)
        try:
            return function(*bound.args, **bound.kwargs)
        finally:
            _native.FORM.reset(token)

    return wrapper


def install(namespace: dict[str, Any]) -> None:
    """Replace each public function by its form-choosing wrapper; `_forms` lists the forms."""
    for name in namespace.get("__all__", []):
        if inspect.isfunction(namespace[name]):
            namespace[name] = _wrap(namespace[name], FORMS.get(name, {}))

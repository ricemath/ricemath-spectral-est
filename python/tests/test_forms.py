"""Tests of the number forms. Run: python3 -B -m unittest discover -s python/tests -t python

Given / When / Then of each test is in its docstring. Each example is one call of a function.
"""

from __future__ import annotations

import math
import unittest
from array import array
from fractions import Fraction
from pathlib import Path
from typing import Any

import numpy as np

import pyrmathspectralest as lib
from pyrmathspectralest import _native
from pyrmathspectralest._forms import FORMS

ROOT = Path(__file__).resolve().parents[2]
X8 = [1.0, 2.0, 3.0, 5.0, 2.0, 4.0, 1.0, 3.0]
Y8 = [2.0, 1.0, 4.0, 3.0, 1.0, 5.0, 2.0, 2.0]
BATCH = ("drw_covariance_batch", "drw_structure_function_batch", "drw_power_batch")
T4 = [0.0, 1.0, 2.0, 3.0]
V4 = [1.0, 2.0, 1.5, 3.0]
W4 = [1.0, 1.0, 1.0, 1.0]
T8 = [0.0, 0.7, 1.9, 2.6, 3.8, 4.4, 5.3, 6.1]
V8 = [1.0, 2.0, 1.5, 3.0, 2.0, 1.0, 2.5, 1.5]
# One call of each function that has an f32 form: its arguments, as for the plain form.
EXAMPLES: dict[str, tuple[Any, ...]] = {
    "analytic_signal": ([1.0, 0.0, -1.0, 0.0],),
    "bending_power_law": (1.0, 3.0, 1.0, 0.0, 2.0),
    "broken_power_law": (2.0, 3.0, 1.0, 0.0, 1.0),
    "coherence": (X8, Y8, 1.0, W4),
    "coherent_gain": ([0.0, 1.0, 1.0, 0.0],),
    "correlation_interval": (0.5, 11),
    "cross_spectrum": (X8, Y8, 1.0, W4),
    "discrete_correlation": (T4, V4, [0.1] * 4, T4, [2.0, 1.0, 2.5, 2.0], [0.1] * 4, [-1.5, -0.5, 0.5, 1.5]),
    "dpss": (2.0, 2, 16),
    "drw_covariance": (1.0, 1.0, 2.0),
    "drw_fit_mean": (T4, V4, [0.1] * 4, 1.0, 2.0),
    "drw_from_driving_amplitude": (2.0, 1.0),
    "drw_from_sf_infinity": (2.0, 1.0),
    "drw_log_likelihood": (T4, V4, [0.1] * 4, 0.0, 1.0, 2.0),
    "drw_power": (0.5, 1.0, 2.0),
    "drw_simulate": (T4, [0.1] * 4, 0.0, 1.0, 2.0, 7),
    "drw_structure_function": (1.0, 1.0, 2.0),
    "excess_variance": ([1.0, 3.0, 2.0, 4.0], [0.1] * 4),
    "false_alarm_probability": (0.5, 11),
    "interpolated_cross_correlation": (T4, V4, T4, [2.0, 1.0, 2.5, 2.0], [-1.0, 0.0, 1.0]),
    "istft": ([[4 + 0j, -2 + 0j]], [1.0, 1.0], 2),
    "kaiser": (5.0, 8),
    "lomb_scargle": (T4, V4, [0.5, 1.3]),
    "lomb_scargle_fast": (T8, V8, [0.125, 0.25, 0.375, 0.5]),
    "multitaper": (X8, 1.0, 2.0, 3),
    "multitaper_adaptive": (X8, 1.0, 2.0, 3),
    "multitaper_f_test": (X8, 1.0, 2.0, 3),
    "naff": ([complex(math.cos(0.3 * k), math.sin(0.3 * k)) for k in range(16)], 1),
    "noise_bandwidth": (W4,),
    "periodogram": ([1.0, 2.0, 3.0, 5.0], 1.0, W4),
    "polar": (3 + 4j, (0.25, 0.25, 0.0)),
    "stft": ([1.0, 3.0], [1.0, 1.0], 2),
    "structure_function": (T4, V4, [0.1] * 4, [0.5, 1.5, 3.5]),
    "tone_frequency": ([complex(math.cos(0.3 * k), math.sin(0.3 * k)) for k in range(16)],),
    "transfer_h1": (X8, Y8, 1.0, W4),
    "transfer_h2": (X8, Y8, 1.0, W4),
    "welch": (X8, 1.0, W4),
}
# The arguments of the ratio form: exact integers and fractions that a float holds exactly.
RATIO: dict[str, tuple[Any, ...]] = {
    "bending_power_law": (1, 3, 1, 0, 2),
    "broken_power_law": (2, 3, 1, 0, 1),
    "correlation_interval": (Fraction(1, 2), 11),
    "dpss": (2, 2, 16),
    "drw_covariance": (1, 1, Fraction(1, 2)),
    "drw_power": (Fraction(1, 2), 1, 2),
    "drw_structure_function": (1, 1, 2),
    "false_alarm_probability": (Fraction(1, 2), 11),
    "kaiser": (5, 8),
}


def single(value: Any) -> Any:
    """Return the value with each float as `numpy.float32` and each complex as `numpy.complex64`."""
    if isinstance(value, (list, tuple)):
        return [single(v) for v in value]
    if isinstance(value, float):
        return np.float32(value)
    if isinstance(value, complex):
        return np.complex64(value)
    return value


def close(a: Any, b: Any, tolerance: float) -> bool:
    """Tell whether two results (numbers, tuples, lists or named tuples) agree."""
    if isinstance(a, (list, tuple)):
        return len(a) == len(b) and all(close(p, q, tolerance) for p, q in zip(a, b, strict=True))
    if isinstance(a, (int, float, complex)):
        if isinstance(a, float) and (math.isnan(a) or math.isnan(b)):
            return math.isnan(a) and math.isnan(b)
        return abs(a - b) <= tolerance * max(1.0, abs(a), abs(b))
    return a == b


class NumberForms(unittest.TestCase):
    """The forms of each function."""

    def test_coverage_of_the_list(self) -> None:
        """Given docs/number-forms.tsv, when the forms of the package are read, then none is missing.

        Each function with an f32 or ratio form in the package has an example here; a function of
        the list without a form here has no real number argument, or its page says why not.
        """
        lines = (ROOT / "docs/number-forms.tsv").read_text(encoding="utf-8").splitlines()
        head = lines[0].split("\t")
        rows = {c[1]: dict(zip(head, c, strict=False)) for c in (line.split("\t") for line in lines[1:])}
        page = (ROOT / "python/README.md").read_text(encoding="utf-8")
        for name in FORMS:
            if name in rows or not name.startswith("drw_from"):
                self.assertIn(name, rows)
            self.assertIn(name, EXAMPLES, f"{name} has no f32 example")
            if "ratio" in FORMS[name]:
                self.assertIn(name, RATIO, f"{name} has no ratio example")
        for name, row in rows.items():
            if not hasattr(lib, name):
                continue
            if row["f32"] != "-" and name not in FORMS:
                self.assertIn(name, ("cosine_window", "cross_spectrum_scratch_len", *BATCH))
                if name in BATCH:
                    self.assertIn(f"`{name}`", page)
                    self.assertIn("buffers of native doubles", page)
            if row["ratio"] != "-" and "ratio" not in FORMS.get(name, {}):
                self.assertIn("no ratio form", page, f"{name}: the page gives no reason")
        self.assertIn("Number types", page)

    def test_batch_forms_require_native_doubles(self) -> None:
        """Given batch calls, when buffers hold other number forms, then they fail before writes."""
        walk = lib.Walk(1.5, 7.0)
        for name in BATCH:
            batch = getattr(lib, name)
            scalar = getattr(lib, name.removesuffix("_batch"))
            with self.subTest(name=name):
                self.assertNotIn(name, FORMS)
                for values in ([], [0.0, 0.25, 2.0]):
                    source = array("d", values)
                    output = array("d", [42.0] * len(values))
                    self.assertIsNone(batch(source, walk, output))
                    self.assertEqual(list(output), [scalar(x, *walk) for x in source])
                for source in (
                    np.array([1.0], dtype=np.float32),
                    np.array([1], dtype=np.int64),
                    np.array([Fraction(1, 2)], dtype=object),
                ):
                    output = array("d", [42.0])
                    with self.assertRaises(TypeError):
                        batch(source, walk, output)
                    self.assertEqual(output, array("d", [42.0]))
                output_f32 = array("f", [42.0])
                with self.assertRaises(TypeError):
                    batch(array("d", [1.0]), walk, output_f32)
                self.assertEqual(output_f32, array("f", [42.0]))

    def test_f32_form_of_each_function(self) -> None:
        """Given numpy.float32 arguments, when a function runs, then it equals the plain result."""
        for name, args in EXAMPLES.items():
            with self.subTest(name=name):
                plain = getattr(lib, name)(*args)
                got = getattr(lib, name)(*single(list(args)))
                self.assertTrue(close(got, plain, 2e-3), f"{name}: {got} against {plain}")

    def test_ratio_form_of_each_function(self) -> None:
        """Given int or Fraction arguments, when a function runs, then it equals the float call."""
        for name, args in RATIO.items():
            with self.subTest(name=name):
                floats = [float(a) if not _whole(name, k) else a for k, a in enumerate(args)]
                want = getattr(lib, name)(*floats)
                self.assertEqual(getattr(lib, name)(*args), want)

    def test_plain_form_is_unchanged(self) -> None:
        """Given float arguments, when a function runs, then no form code changes the result."""
        self.assertEqual(lib.kaiser(0.0, 3), [1.0, 1.0, 1.0])
        self.assertEqual(lib.drw_covariance(0.0, 1.0, 4.0), 1.0)
        self.assertEqual(lib.coherent_gain([1, 1]), 1.0)

    def test_int_beside_a_float_is_checked(self) -> None:
        """Given an int beside a float, when it is exact, then the plain form runs; else an error."""
        self.assertEqual(lib.drw_covariance(0, 1.0, 4.0), 1.0)
        with self.assertRaises(lib.SpectralEstError):
            lib.drw_covariance(2**53 + 1, 1.0, 4.0)

    def test_two_to_the_53_plus_1_is_an_error(self) -> None:
        """Given the integer 2^53 + 1, when a ratio form gets it, then the result is an error."""
        with self.assertRaises(lib.SpectralEstError):
            lib.drw_covariance(2**53 + 1, 1, 4)
        self.assertEqual(lib.drw_covariance(2**53, 2**53, 2**53), lib.drw_covariance(2.0**53, 2.0**53, 2.0**53))

    def test_denominator_zero_is_an_error(self) -> None:
        """Given a ratio with the denominator 0, when it is checked, then the result is an error."""
        bad = Fraction(1, 2)
        object.__setattr__(bad, "_denominator", 0)  # a Fraction cannot be made with 0; this is the C request
        with self.assertRaises(lib.SpectralEstError):
            _native.ratio("x", bad)
        with self.assertRaises(ZeroDivisionError):
            Fraction(1, 0)

    def test_value_above_the_f32_range_is_an_error(self) -> None:
        """Given a float above the f32 range, when the f32 form gets it, then the result is an error."""
        token = _native.FORM.set("f32")
        try:
            with self.assertRaises(lib.SpectralEstOverflowError):
                _native._single("x", 1e39)
        finally:
            _native.FORM.reset(token)

    def test_bool_is_refused(self) -> None:
        """Given a bool, when a function gets it as a real number, then the result is an error."""
        with self.assertRaises(lib.SpectralEstError):
            lib.kaiser(True, 3)  # type: ignore[arg-type]


def _whole(name: str, index: int) -> bool:
    """Tell whether argument `index` of the function is a count, not a real number."""
    return (name, index) in {
        ("correlation_interval", 1),
        ("dpss", 1),
        ("dpss", 2),
        ("false_alarm_probability", 1),
        ("kaiser", 1),
    }


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(NumberForms))

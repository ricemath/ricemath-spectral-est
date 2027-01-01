"""Tests of the Python package. Run: python3 -B -m unittest discover -s python/tests -t python

Given / When / Then of each test is in its docstring. The bit-for-bit test needs the JSON file
that `tests/python_replay.rs` writes; it is skipped when the variable
PYRMATHSPECTRALEST_EXPECTED is not set.
"""

from __future__ import annotations

import cmath
import inspect
import json
import math
import os
import re
import struct
import threading
import unittest
from itertools import chain
from pathlib import Path
from typing import Any

import pyrmathspectralest as lib

ROOT = Path(__file__).resolve().parents[2]
EPS = 2.0**-52


def rows(name: str) -> list[tuple[list[str], str, float]]:
    found = []
    for line in (ROOT / "tests" / "fixtures" / "values.tsv").read_text().splitlines()[2:]:
        c = line.split("\t")
        if c[0] == name:
            found.append((c[1].split(";"), c[3], float(c[4]) if c[4] else 1.0))
    assert found, name
    return found


def nums(text: str) -> list[float]:
    return [float(t) for t in text.split(",") if t]


def close(case: unittest.TestCase, got: list[float], want: list[float], limit: float) -> None:
    case.assertEqual(len(got), len(want))
    for k, w in enumerate(want):
        case.assertLessEqual(abs(got[k] - w), limit, f"[{k}] {got[k]} != {w}")


def flat(values: list[complex]) -> list[float]:
    return [part for z in values for part in (z.real, z.imag)]


def decode(hexes: list[str]) -> list[float]:
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in hexes]


def same_bits(case: unittest.TestCase, got: Any, want: list[float], label: str) -> None:
    case.assertEqual(len(got), len(want), label)
    for k, (g, w) in enumerate(zip(got, want, strict=True)):
        case.assertEqual(struct.pack(">d", g), struct.pack(">d", w), f"{label}[{k}]")


def public_functions() -> list[str]:
    """The exports of the C header (double precision), the same set as the public Rust functions."""
    header = (ROOT / "capi" / "include" / "ricemath_spectral_est.h").read_text()
    names = re.findall(r"int32_t rm_spectralest_(\w+)\(", header)
    # The forms of this language come with its own task.
    return [n for n in names if not n.endswith("_f32") and not (
        n.endswith(("_ratio", "_i64")) and n.rsplit("_", 1)[0] in names
    )]


class Coverage(unittest.TestCase):
    def test_each_function_has_hints_and_docstring(self) -> None:
        """Given each public function, when the coverage test runs, then Python has a typed, documented function."""
        stream = {"welch_new", "welch_push", "welch_finish"}
        for name in public_functions():
            if name in stream:
                continue
            base = name[:-2] if name.endswith("_u") and name != "polar" else name
            function = getattr(lib, base, None)
            if function is None:
                self.fail(f"no Python function for {name}")
            self.assertTrue(function.__doc__ and "Example" in function.__doc__, base)
            for p in inspect.signature(function).parameters.values():
                self.assertIsNot(p.annotation, inspect.Parameter.empty, f"{base}({p.name})")
            self.assertIsNot(inspect.signature(function).return_annotation, inspect.Signature.empty, base)
            if name.endswith("_u"):
                self.assertIn("std_dev", inspect.signature(function).parameters, base)
        for method in ("push", "finish"):
            self.assertTrue(getattr(lib.WelchStream, method).__doc__)
        self.assertTrue((ROOT / "python" / "pyrmathspectralest" / "py.typed").is_file())


class Replay(unittest.TestCase):
    def test_fixtures(self) -> None:
        """Given the fixtures, when Python replays them, then the results are the Rust results."""
        for a, v, s in rows("cosine_window"):
            close(self, lib.cosine_window(a[0], a[1], int(a[2])), nums(v), 8 * EPS * s)
        for a, v, s in rows("kaiser"):
            close(self, lib.kaiser(float(a[0]), int(a[1])), nums(v), 128 * EPS * s)
        for a, v, s in rows("dpss"):
            tapers, _ = lib.dpss(float(a[1]), int(a[2]), int(a[0]))
            close(self, list(chain.from_iterable(tapers)), nums(v), 256 * EPS * s)
        for a, v, s in rows("dpss_ratios"):
            close(self, lib.dpss(float(a[1]), int(a[2]), int(a[0]))[1], nums(v), 256 * EPS * s)
        for a, v, s in rows("polar"):
            p = [float(t) for t in a]
            r = lib.polar(complex(p[0], p[1]), (p[2], p[3], p[4]))
            close(self, list(r), nums(v), 1e-14 * (1 + 10))
    def test_fixtures_welch(self) -> None:
        """Given the welch and stft fixtures, when Python replays them, then the results are the Rust results."""
        for a, v, s in rows("welch"):
            n = int(a[1])
            w = lib.cosine_window("hann" if a[3] == "hann" else "rectangular", "periodic", n)
            power = lib.welch(nums(a[6]), float(a[0]), w, overlap=int(a[2]), detrend=a[4], scaling=a[5])
            close(self, power, nums(v)[len(power) :], 64 * EPS * s)  # type: ignore[arg-type]
        for a, v, s in rows("stft"):
            n = int(a[0])
            hann = lib.cosine_window("hann", "periodic", n)
            frames = lib.stft(nums(a[2]), hann, int(a[1]))
            close(self, flat(list(chain.from_iterable(frames))), nums(v), 128 * EPS * s)  # type: ignore[union-attr]
            rect = lib.cosine_window("rectangular", "periodic", n)
            signal = nums(a[2])
            back = lib.istft(lib.stft(signal, rect, int(a[1])), rect, int(a[1]))  # type: ignore[arg-type]
            close(self, back, signal[: len(back)], 1e-12)
    def test_fixtures_cross(self) -> None:
        """Given the cross fixtures, when Python replays them, then the results match Rust; one segment fails."""
        text = (ROOT / "tests" / "fixtures" / "cross.tsv").read_text().splitlines()[2:]
        for line in text:
            c = line.split("\t")
            a = c[1].split(";")
            n = int(a[1])
            w = lib.cosine_window("hann" if a[3] == "hann" else "rectangular", "periodic", n)
            args = (nums(a[6]), nums(a[7]), float(a[0]), w, int(a[2]), a[4], a[5])
            scale = float(c[4])
            if c[0] == "coherence":
                got = lib.coherence(*args)
                want = nums(c[2 + 1])
                for k, g in enumerate(got):
                    if want[k] != 0.0:
                        self.assertLessEqual(abs(g - want[k]), 1e-10)
                continue
            fn = {"cross": lib.cross_spectrum, "h1": lib.transfer_h1, "h2": lib.transfer_h2}[c[0]]
            re, im = (nums(t) for t in c[3].split("|"))
            for k, g in enumerate(fn(*args)):
                if re[k] != 0.0 or im[k] != 0.0:
                    self.assertLessEqual(abs(g.real - re[k]), 1e-10 * scale)
                    self.assertLessEqual(abs(g.imag - im[k]), 1e-10 * scale)
        self.assertEqual(lib.periodogram([1.0] * 4, 2.0, [1.0] * 4, detrend="none"), [2.0, 0.0, 0.0])
        self.assertEqual(lib.cross_spectrum_scratch_len(8), 16)
        with self.assertRaises(lib.SpectralEstError):
            lib.coherence([1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 3.0, 4.0], 1.0, [1.0] * 4)

    def test_fixtures_analytic(self) -> None:
        """Given the analytic and multitaper fixtures, when Python replays them, then they match Rust."""
        for a, v, s in rows("analytic_signal"):
            close(self, flat(lib.analytic_signal(nums(a[0]))), nums(v), 128 * EPS * s)  # type: ignore[arg-type]
        for name in ("multitaper", "multitaper_adaptive", "multitaper_f_test"):
            for a, v, s in rows(name):
                got = getattr(lib, name)(nums(a[3]), float(a[0]), float(a[1]), int(a[2]))
                close(self, got, nums(v), 64 * EPS * s)
    def test_fixtures_lomb_tone(self) -> None:
        """Given the lomb and tone fixtures, when Python replays them, then they match Rust."""
        for a, v, s in rows("lomb_scargle"):
            got = lib.lomb_scargle(
                nums(a[2]), nums(a[3]), nums(a[5]), terms=int(a[0]), fit_mean=a[1] == "1", std_dev=nums(a[4])
            )
            close(self, got.power, nums(v), 64 * EPS * s)  # type: ignore[union-attr]
        for a, v, s in rows("tone"):
            n, amplitude, phase = int(a[0]), float(a[1]), float(a[2])
            want = float(v)
            x = [amplitude * cmath.exp(2j * math.pi * (want * j + phase)) for j in range(n)]
            got = lib.tone_frequency(x)
            self.assertLessEqual(abs(got - want), 1e-10)  # type: ignore[operator]
            self.assertEqual(lib.naff(x, 1)[0], got)

    def test_stream_equals_welch(self) -> None:
        """Given blocks of a series, when the stream finishes, then it equals welch of the whole series."""
        x = [math.sin(0.7 * j) + 0.1 * j for j in range(40)]
        w = lib.cosine_window("hann", "periodic", 8)
        stream = lib.WelchStream(2.0, w, overlap=4)
        for k in range(0, 40, 10):
            stream.push(x[k : k + 10])
        self.assertEqual(stream.finish(), lib.welch(x, 2.0, w, overlap=4))


EXPECTED = os.environ.get("PYRMATHSPECTRALEST_EXPECTED")


@unittest.skipUnless(EXPECTED, "needs the JSON of tests/python_replay.rs")
class Bits(unittest.TestCase):
    def test_uncertainty_bits(self) -> None:
        """Given std_dev values, when each uncertainty function runs, then the bits are the Rust bits."""
        e = json.loads(Path(EXPECTED or "").read_text())
        x, std, window = decode(e["x"]), decode(e["std"]), decode(e["window"])
        u = lib.welch(x, 2.0, window, overlap=4, std_dev=std)
        for got, want, label in zip(u, e["welch"], ("power", "std_dev", "bias", "dof"), strict=True):  # type: ignore[arg-type]
            same_bits(self, got, decode(want), "welch " + label)
        same_bits(self, lib.welch(x, 2.0, window, overlap=4), decode(e["welch"][0]), "welch plain")  # type: ignore[arg-type]
        s = lib.stft(x, window, 4, std_dev=std)
        same_bits(self, flat(list(chain.from_iterable(s.values))), decode(e["stft"][0]), "stft values")  # type: ignore[union-attr]
        same_bits(self, list(chain.from_iterable(chain.from_iterable(s.variance))), decode(e["stft"][1]), "stft variance")  # type: ignore[union-attr]
        a = lib.analytic_signal(x, std_dev=std)
        same_bits(self, flat(a.values), decode(e["analytic"][0]), "analytic values")  # type: ignore[union-attr]
        same_bits(self, list(chain.from_iterable(a.variance)), decode(e["analytic"][1]), "analytic variance")  # type: ignore[union-attr]
        same_bits(self, flat(lib.analytic_signal(x)), decode(e["analytic"][0]), "analytic plain")  # type: ignore[arg-type]
        m = lib.multitaper(x, 1.0, 2.5, 3, weighting="adaptive", std_dev=std)
        for got, want, label in zip(m, e["multitaper"], ("power", "std_dev", "bias", "dof"), strict=True):  # type: ignore[arg-type]
            same_bits(self, got, decode(want), "multitaper " + label)
        same_bits(self, lib.multitaper_adaptive(x, 1.0, 2.5, 3), decode(e["multitaper"][0]), "multitaper plain")  # type: ignore[arg-type]
        lomb = lib.lomb_scargle(decode(e["t"]), x, decode(e["freqs"]), std_dev=std)
        for got, want, label in zip(lomb, e["lomb"], ("power", "std_dev", "bias"), strict=True):  # type: ignore[arg-type]
            same_bits(self, got, decode(want), "lomb " + label)
        z = decode(e["tone"][0])
        tone = lib.tone_frequency([complex(z[k], z[k + 1]) for k in range(0, len(z), 2)], std_dev=[0.01 + 0.02j])
        same_bits(self, list(tone), decode(e["tone"][1]), "tone")  # type: ignore[arg-type]


class Errors(unittest.TestCase):
    x = [math.sin(0.3 * j) for j in range(16)]

    def test_error_fields(self) -> None:
        """Given an input that Rust rejects, when a function is called, then the exception has kind, name and reason."""
        cases = [
            (lambda: lib.kaiser(math.nan, 4), "beta"),
            (lambda: lib.cosine_window("nope", "periodic", 4), "window"),
            (lambda: lib.welch(self.x, 2.0, []), None),
            (lambda: lib.naff([0j] * 8, 0), "count"),
        ]
        for run, name in cases:
            with self.assertRaises(lib.SpectralEstError) as caught:
                run()
            e = caught.exception
            self.assertIsInstance(e, ValueError)
            self.assertTrue(e.kind and e.name and e.reason)
            if name:
                self.assertEqual(e.name, name)

    def test_overflow_is_overflow_error(self) -> None:
        """Given an overflow, when it is raised, then it is also an OverflowError."""
        self.assertTrue(issubclass(lib.SpectralEstOverflowError, OverflowError))
        self.assertTrue(issubclass(lib.SpectralEstOverflowError, lib.SpectralEstError))
        e = lib.SpectralEstOverflowError("overflow", "n", "too big")
        self.assertEqual((e.kind, e.name, e.reason), ("overflow", "n", "too big"))

    def test_wrong_std_dev_names_it(self) -> None:
        """Given a wrong std_dev, when a function runs, then the error names std_dev."""
        w = lib.cosine_window("hann", "periodic", 8)
        for bad in (-1.0, math.nan, [1.0, 2.0, 3.0], [math.inf]):
            with self.assertRaises(lib.SpectralEstError) as caught:
                lib.welch(self.x, 2.0, w, std_dev=bad)
            self.assertEqual(caught.exception.name, "std_dev")
        with self.assertRaises(lib.SpectralEstError):
            lib.analytic_signal(self.x, std_dev=[-0.5])
        with self.assertRaises(lib.SpectralEstError) as caught:
            lib.tone_frequency([1 + 0j] * 8, std_dev=-1.0)
        self.assertEqual(caught.exception.name, "std_dev")

    def test_zero_std_dev_gives_zero_uncertainty(self) -> None:
        """Given std_dev of zeros, when welch runs, then the uncertainty is zero."""
        w = lib.cosine_window("hann", "periodic", 8)
        r = lib.welch(self.x, 2.0, w, std_dev=0.0)
        self.assertTrue(all(v == 0.0 for v in r.std_dev))  # type: ignore[union-attr]
        self.assertEqual(r.power, lib.welch(self.x, 2.0, w))  # type: ignore[union-attr]

    def test_python_input_checks(self) -> None:
        """Given bad Python values, when a function is called, then an input error names the argument."""
        with self.assertRaises(lib.SpectralEstError) as caught:
            lib.kaiser(1.0, -1)
        self.assertEqual(caught.exception.name, "out")
        with self.assertRaises(lib.SpectralEstError) as caught:
            lib.coherent_gain("abc")  # type: ignore[arg-type]
        self.assertEqual(caught.exception.name, "window")


class Threads(unittest.TestCase):
    def test_four_threads(self) -> None:
        """Given 4 threads, when each calls the library many times, then every result equals the single-thread result."""
        x = [math.sin(0.3 * j) + 0.01 * j for j in range(64)]
        w = lib.cosine_window("hann", "periodic", 16)
        want = lib.welch(x, 2.0, w, overlap=8, std_dev=0.1)
        failures: list[str] = []

        def work() -> None:
            for _ in range(50):
                if lib.welch(x, 2.0, w, overlap=8, std_dev=0.1) != want:
                    failures.append("differs")
                try:
                    lib.welch(x, 2.0, w, std_dev=-1.0)
                except lib.SpectralEstError as e:
                    if e.name != "std_dev":
                        failures.append(e.name)

        threads = [threading.Thread(target=work) for _ in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(failures, [])


if __name__ == "__main__":
    unittest.main()

"""D5.15: the Python package answers one shared fresh point per function.

Given the first row of each function in tests/sverif/generated/fresh_points.tsv,
when Python calls the function, then the result agrees with the oracle value of the row.
"""

from __future__ import annotations

import unittest
from pathlib import Path

import pyrmathspectralest as lib

TABLE = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
TOLERANCE = 1e-12
__all__ = ["FreshPoints"]


def point(name: str) -> tuple[list[float], list[float]]:
    """Return the input cells and the oracle values of the first row of `name`."""
    for line in TABLE.read_text().splitlines():
        cells = line.split("\t")
        if cells[0] == name:
            return [float(c) for c in cells[1:-2]], [float(c) for c in cells[-2].split(",")]
    raise AssertionError(f"no fresh point for {name}")


class FreshPoints(unittest.TestCase):
    def agree(self, got: list[float], want: list[float], label: str) -> None:
        self.assertEqual(len(got), len(want), label)
        scale = max([1.0, *map(abs, want)])
        for i, (g, w) in enumerate(zip(got, want, strict=True)):
            self.assertLessEqual(abs(g - w), TOLERANCE * scale, f"{label}[{i}]: {g} != {w}")

    def test_kaiser(self) -> None:
        inputs, want = point("kaiser")
        self.agree(list(lib.kaiser(inputs[0], int(inputs[1]))), want, "kaiser")

    def test_polar(self) -> None:
        a, want = point("polar")
        r = lib.polar(complex(a[0], a[1]), (a[2], a[3], a[4]))
        self.agree([r.amplitude, r.amplitude_std_dev, r.phase, r.phase_std_dev], want, "polar")

    def test_false_alarm_probability(self) -> None:
        a, want = point("false_alarm_probability")
        got = lib.false_alarm_probability(a[0], int(a[1]), int(a[2]), a[3] == 1.0)
        self.agree([got], want, "false_alarm_probability")

    def test_drw_power(self) -> None:
        a, want = point("drw_power")
        got = lib.drw_power(a[0], a[1], a[2])
        assert isinstance(got, float)
        self.agree([got], want, "drw_power")


if __name__ == "__main__":
    unittest.main()

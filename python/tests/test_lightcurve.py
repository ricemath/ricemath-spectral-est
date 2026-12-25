"""Light-curve and damped-random-walk functions: reference file replay and invalid input."""

from __future__ import annotations

import unittest
from pathlib import Path

import pyrmathspectralest as lib

ROOT = Path(__file__).resolve().parents[2]


def rows(name: str) -> list[tuple[list[str], str, float]]:
    found = []
    for line in (ROOT / "tests" / "fixtures" / "drw.tsv").read_text().splitlines()[2:]:
        cells = line.split("\t")
        if cells[0] == name:
            found.append((cells[1].split(";"), cells[3], float(cells[4])))
    return found


def nums(text: str) -> list[float]:
    return [float(v) for v in text.split(",")]


class DampedRandomWalk(unittest.TestCase):
    def check(self, got: float, want: float, scale: float, tol: float) -> None:
        self.assertLessEqual(abs(got - want), tol * max(scale, 1.0), f"{got} vs {want}")

    def test_model_functions_equal_the_oracle(self) -> None:
        """Given the reference file, when Python replays it, then the model functions agree."""
        for name, function in (
            ("covariance", lib.drw_covariance),
            ("structure_function", lib.drw_structure_function),
            ("power", lib.drw_power),
        ):
            found = rows(name)
            self.assertTrue(found)
            for a, want, scale in found:
                self.check(function(*(float(v) for v in a)), float(want), scale, 1e-14)

    def test_likelihood_best_mean_and_simulation_equal_the_oracle(self) -> None:
        """Given the reference file, when Python replays it, then likelihood, best mean and simulation agree."""
        for a, want, scale in rows("log_likelihood"):
            got = lib.drw_log_likelihood(nums(a[0]), nums(a[1]), nums(a[2]), float(a[3]), float(a[4]), float(a[5]))
            self.check(got, float(want), scale, 1e-11)
        for a, want, scale in rows("fit_mean"):
            fit = lib.drw_fit_mean(nums(a[0]), nums(a[1]), nums(a[2]), float(a[3]), float(a[4]))
            for got, expected in zip(fit, nums(want), strict=True):
                self.check(got, expected, scale, 1e-10)
        for a, want, _ in rows("simulate"):
            got = lib.drw_simulate(nums(a[0]), nums(a[1]), float(a[2]), float(a[3]), float(a[4]), int(a[5]))
            for value, expected in zip(got, nums(want), strict=False):
                self.check(value, expected, 1.0, 1e-12)

    def test_invalid_input_raises(self) -> None:
        """Given an invalid walk or argument, when a function runs, then it raises `SpectralEstError`."""
        with self.assertRaises(lib.SpectralEstError):
            lib.drw_covariance(1.0, -1.0, 1.0)
        with self.assertRaises(lib.SpectralEstError):
            lib.bending_power_law(1.0, 3.0, 1.0, 2.0, 2.0)
        with self.assertRaises(lib.SpectralEstError):
            lib.drw_from_driving_amplitude(0.0, 1.0)
        with self.assertRaises(lib.SpectralEstError):
            lib.drw_covariance(1.0, 1.0, 1.0, std_dev_u=0.1)
        with self.assertRaises(lib.SpectralEstError):
            lib.drw_log_likelihood([0.0], [0.0, 1.0], [0.1], 0.0, 1.0, 1.0)

    def test_uncertainty_form_returns_a_pair(self) -> None:
        """Given `std_dev_u` and `tau_u`, when the covariance runs, then the result is a pair."""
        value, uncertainty = lib.drw_covariance(1.0, 2.0, 1.0, 0.1, 0.1)
        self.assertAlmostEqual(value, lib.drw_covariance(1.0, 2.0, 1.0), places=15)
        self.assertGreater(uncertainty, 0.0)


class LightCurve(unittest.TestCase):
    t = (0.0, 1.0, 2.0, 3.0, 4.0, 5.0)
    y = (0.0, 1.0, 0.5, 2.0, 1.5, 3.0)

    def test_structure_function_of_a_ramp(self) -> None:
        """Given a ramp, when the structure function runs, then each bin holds the squared lag."""
        ramp = [0.0, 1.0, 2.0]
        got = lib.structure_function(ramp, ramp, [0.0] * 3, [0.5, 1.5, 2.5])
        self.assertEqual(got.squared, [1.0, 4.0])
        self.assertEqual(got.pairs, [2, 1])
        with self.assertRaises(lib.SpectralEstError):
            lib.structure_function(ramp, ramp, [0.0] * 3, [0.5, 1.5], estimator="other")

    def test_self_correlation_is_one(self) -> None:
        """Given one light curve twice, when the correlation runs, then it is 1 at lag 0."""
        got = lib.interpolated_cross_correlation(self.t, self.y, self.t, self.y, [0.0])
        self.assertAlmostEqual(got.correlation[0], 1.0, places=12)
        with self.assertRaises(lib.SpectralEstError):
            lib.interpolated_cross_correlation(self.t, self.y, self.t, self.y, [0.0], min_pairs=2)
        found = lib.discrete_correlation(self.t, self.y, [0.1] * 6, self.t, self.y, [0.1] * 6, [-0.5, 0.5])
        self.assertEqual(found.pairs, [6])
        with self.assertRaises(lib.SpectralEstError):
            lib.discrete_correlation(self.t, self.y, [0.1] * 6, self.t, self.y, [0.1] * 6, [0.5])

    def test_excess_variance_and_interval(self) -> None:
        """Given a light curve, when the statistics run, then the mean agrees and bad input raises."""
        result = lib.excess_variance([1.0, 3.0, 1.0, 3.0], [0.1] * 4)
        self.assertEqual(result.mean, 2.0)
        self.assertIsNotNone(result.fractional_variability)
        with self.assertRaises(lib.SpectralEstError):
            lib.excess_variance([1.0], [0.1])
        interval = lib.correlation_interval(0.0, 10)
        self.assertEqual(interval.lower_error, interval.upper_error)
        with self.assertRaises(lib.SpectralEstError):
            lib.correlation_interval(1.5, 10)

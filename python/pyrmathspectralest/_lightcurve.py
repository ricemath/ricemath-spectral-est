"""Light-curve statistics and the damped random walk. The package root exports these names."""

from __future__ import annotations

import math
from collections.abc import Sequence
from typing import NamedTuple

from ._native import SpectralEstError, call, reals

Reals = Sequence[float]
_PREFIX = "rm_spectralest_"
_ESTIMATORS = ("rms", "mean_absolute")
_MODES = ("first", "second", "both")


class ExcessVariance(NamedTuple):
    """The excess variance of a light curve. A value that is not defined is `None`."""

    mean: float
    variance: float
    noise_variance: float
    excess_variance: float
    normalized: float
    normalized_std_err: float
    fractional_variability: float | None
    fractional_variability_std_err: float | None


class StructureFunction(NamedTuple):
    """The squared structure function of each lag bin and the number of pairs in it."""

    squared: list[float]
    pairs: list[int]


class InterpolatedCorrelation(NamedTuple):
    """The correlation at each lag and the number of pairs behind it."""

    correlation: list[float]
    pairs: list[int]


class DiscreteCorrelation(NamedTuple):
    """The correlation of each lag bin, its standard error and the number of pairs."""

    correlation: list[float]
    std_err: list[float]
    pairs: list[int]


class CorrelationInterval(NamedTuple):
    """The lower and upper error of a correlation coefficient."""

    lower_error: float
    upper_error: float


class DrwMean(NamedTuple):
    """The best constant mean of a light curve for a walk, its standard error and the log-likelihood."""

    mean: float
    std_err: float
    log_likelihood: float


class Walk(NamedTuple):
    """A damped random walk: the long-term standard deviation and the damping time."""

    std_dev: float
    tau: float


def _choose(name: str, value: str, allowed: Sequence[str]) -> int:
    if value not in allowed:
        raise SpectralEstError("input", name, "must be one of " + ", ".join(allowed))
    return allowed.index(value)


def _none_if_nan(value: float) -> float | None:
    return None if math.isnan(value) else value


def excess_variance(y: Reals, std_dev: Reals) -> ExcessVariance:
    """Return the excess variance of the samples `y` with the errors `std_dev`, in the unit of `y` squared.

    `y` and `std_dev` have the same length, at least 2. The mean of `y` must not be 0. The fractional
    variability is `None` when the excess variance is not above 0.

    Example: ``excess_variance([1.0, 3.0, 1.0, 3.0], [0.1] * 4).mean`` gives ``2.0``.
    """
    schema = [("y", "Vf"), ("std_dev", "Vf"), ("out", "Bf")]
    out = call(_PREFIX + "excess_variance", schema, {"y": reals("y", y), "std_dev": reals("std_dev", std_dev), "out": 8})["out"]
    return ExcessVariance(out[0], out[1], out[2], out[3], out[4], out[5], _none_if_nan(out[6]), _none_if_nan(out[7]))


def structure_function(
    t: Reals, y: Reals, std_dev: Reals, lag_edges: Reals, estimator: str = "rms"
) -> StructureFunction:
    """Return the squared structure function of the bins between `lag_edges`, in the unit of `y` squared.

    `t` is in any time unit, `lag_edges` in the same unit (at least 2, strictly increasing, 0 or more).
    `estimator` is ``"rms"`` or ``"mean_absolute"``. The noise is taken off.

    Example: ``structure_function([0.0, 1.0, 2.0], [0.0, 1.0, 2.0], [0.0] * 3, [0.5, 1.5, 2.5]).squared`` gives ``[1.0, 4.0]``.
    """
    m = max(len(lag_edges) - 1, 0)
    schema = [("t", "Vf"), ("y", "Vf"), ("std_dev", "Vf"), ("lag_edges", "Vf"), ("estimator", "u"),
              ("squared", "Bf"), ("pairs", "Bq"), ("work", "Bf")]
    values = {"t": reals("t", t), "y": reals("y", y), "std_dev": reals("std_dev", std_dev),
              "lag_edges": reals("lag_edges", lag_edges), "squared": m, "pairs": m, "work": 3 * m,
              "estimator": _choose("estimator", estimator, _ESTIMATORS)}
    r = call(_PREFIX + "structure_function", schema, values)
    return StructureFunction(r["squared"], r["pairs"])


def interpolated_cross_correlation(
    t_a: Reals, a: Reals, t_b: Reals, b: Reals, lags: Reals, mode: str = "both", min_pairs: int = 3
) -> InterpolatedCorrelation:
    """Return the correlation of `a` and `b` at each lag (no unit, from -1 to 1) with linear interpolation.

    Each time list must increase strictly. `mode` is ``"first"``, ``"second"`` or ``"both"``.
    `min_pairs` is 3 or more.

    Example: ``interpolated_cross_correlation(t, y, t, y, [0.0]).correlation`` gives ``[1.0]``.
    """
    schema = [("t_a", "Vf"), ("a", "Vf"), ("t_b", "Vf"), ("b", "Vf"), ("lags", "Vf"), ("mode", "u"),
              ("min_pairs", "z"), ("correlation", "Bf"), ("pairs", "Bz")]
    values = {"t_a": reals("t_a", t_a), "a": reals("a", a), "t_b": reals("t_b", t_b), "b": reals("b", b),
              "lags": reals("lags", lags), "mode": _choose("mode", mode, _MODES), "min_pairs": min_pairs,
              "correlation": len(lags), "pairs": len(lags)}
    r = call(_PREFIX + "interpolated_cross_correlation", schema, values)
    return InterpolatedCorrelation(r["correlation"], r["pairs"])


def discrete_correlation(
    t_a: Reals, a: Reals, std_dev_a: Reals, t_b: Reals, b: Reals, std_dev_b: Reals, lag_edges: Reals
) -> DiscreteCorrelation:
    """Return the discrete correlation function of two light curves for the bins between `lag_edges`.

    The correlation has no unit. `lag_edges` has at least 2 strictly increasing values in the time unit.

    Example: ``discrete_correlation(t, y, s, t, y, s, [-0.5, 0.5]).correlation`` gives about ``[1.0]``.
    """
    m = max(len(lag_edges) - 1, 0)
    schema = [("t_a", "Vf"), ("a", "Vf"), ("std_dev_a", "Vf"), ("t_b", "Vf"), ("b", "Vf"), ("std_dev_b", "Vf"),
              ("lag_edges", "Vf"), ("correlation", "Bf"), ("std_err", "Bf"), ("pairs", "Bq"), ("work", "Bf")]
    values = {"t_a": reals("t_a", t_a), "a": reals("a", a), "std_dev_a": reals("std_dev_a", std_dev_a),
              "t_b": reals("t_b", t_b), "b": reals("b", b), "std_dev_b": reals("std_dev_b", std_dev_b),
              "lag_edges": reals("lag_edges", lag_edges), "correlation": m, "std_err": m, "pairs": m, "work": 2 * m}
    r = call(_PREFIX + "discrete_correlation", schema, values)
    return DiscreteCorrelation(r["correlation"], r["std_err"], r["pairs"])


def correlation_interval(r: float, pairs: int) -> CorrelationInterval:
    """Return the lower and upper error of the correlation coefficient `r` found from `pairs` pairs.

    `r` is finite with `|r| < 1`; `pairs` is 4 or more.

    Example: ``correlation_interval(0.0, 10)`` gives two errors that are equal.
    """
    schema = [("r", "f"), ("pairs", "z"), ("out", "Bf")]
    out = call(_PREFIX + "correlation_interval", schema, {"r": r, "pairs": pairs, "out": 2})["out"]
    return CorrelationInterval(out[0], out[1])


def _model(export: str, x: float, std_dev: float, tau: float, std_dev_u: float | None, tau_u: float | None) -> float | tuple[float, float]:
    if (std_dev_u is None) != (tau_u is None):
        raise SpectralEstError("input", "std_dev_u", "give std_dev_u and tau_u together")
    base = [("x", "f"), ("std_dev", "f"), ("tau", "f")]
    values: dict[str, object] = {"x": x, "std_dev": std_dev, "tau": tau}
    if std_dev_u is None:
        out = call(_PREFIX + export, [*base, ("out", "Bf")], {**values, "out": 1})["out"]
        return float(out[0])
    schema = [*base, ("std_dev_u", "f"), ("tau_u", "f"), ("out", "Bf")]
    out = call(_PREFIX + export + "_u", schema, {**values, "std_dev_u": std_dev_u, "tau_u": tau_u, "out": 2})["out"]
    return (out[0], out[1])


def drw_covariance(
    lag: float, std_dev: float, tau: float, std_dev_u: float | None = None, tau_u: float | None = None
) -> float | tuple[float, float]:
    """Return the covariance `std_dev^2 exp(-lag / tau)` of a damped random walk, in the unit of `y` squared.

    `lag` is 0 or more, in the time unit of `tau`. With `std_dev_u` and `tau_u` (the standard
    uncertainties of `std_dev` and `tau`) the result is a pair: the value and its uncertainty.

    Example: ``drw_covariance(0.0, 1.0, 4.0)`` gives ``1.0``.
    """
    return _model("drw_covariance", lag, std_dev, tau, std_dev_u, tau_u)


def drw_structure_function(
    lag: float, std_dev: float, tau: float, std_dev_u: float | None = None, tau_u: float | None = None
) -> float | tuple[float, float]:
    """Return the structure function of a damped random walk at `lag`, in the unit of `y`.

    With `std_dev_u` and `tau_u` the result is a pair: the value and its uncertainty.

    Example: ``drw_structure_function(0.0, 1.0, 4.0)`` gives ``0.0``.
    """
    return _model("drw_structure_function", lag, std_dev, tau, std_dev_u, tau_u)


def drw_power(
    frequency: float, std_dev: float, tau: float, std_dev_u: float | None = None, tau_u: float | None = None
) -> float | tuple[float, float]:
    """Return the power spectrum of a damped random walk at `frequency`, in the unit of `y` squared times the time unit.

    With `std_dev_u` and `tau_u` the result is a pair: the value and its uncertainty.

    Example: ``drw_power(0.0, 1.0, 4.0)`` gives ``16.0``.
    """
    return _model("drw_power", frequency, std_dev, tau, std_dev_u, tau_u)


def _law(export: str, frequency: float, amplitude: float, knee_frequency: float, slope_low: float, slope_high: float) -> float:
    schema = [("frequency", "f"), ("amplitude", "f"), ("knee_frequency", "f"), ("slope_low", "f"),
              ("slope_high", "f"), ("out", "Bf")]
    values = {"frequency": frequency, "amplitude": amplitude, "knee_frequency": knee_frequency,
              "slope_low": slope_low, "slope_high": slope_high, "out": 1}
    return float(call(_PREFIX + export, schema, values)["out"][0])


def bending_power_law(frequency: float, amplitude: float, knee_frequency: float, slope_low: float, slope_high: float) -> float:
    """Return the bending power law at `frequency`; `knee_frequency` is the bend. Frequencies are in one unit.

    Example: ``bending_power_law(1.0, 3.0, 1.0, 1.0, 2.0)`` gives the value at the bend.
    """
    return _law("bending_power_law", frequency, amplitude, knee_frequency, slope_low, slope_high)


def broken_power_law(frequency: float, amplitude: float, knee_frequency: float, slope_low: float, slope_high: float) -> float:
    """Return the broken power law at `frequency`; `knee_frequency` is the break. Frequencies are in one unit.

    Example: ``broken_power_law(1.0, 3.0, 1.0, 1.0, 2.0)`` gives ``3.0``.
    """
    return _law("broken_power_law", frequency, amplitude, knee_frequency, slope_low, slope_high)


def _walk(export: str, amplitude: float, tau: float) -> Walk:
    out = call(_PREFIX + export, [("amplitude", "f"), ("tau", "f"), ("out", "Bf")],
               {"amplitude": amplitude, "tau": tau, "out": 2})["out"]
    return Walk(out[0], out[1])


def drw_from_driving_amplitude(sigma_hat: float, tau: float) -> Walk:
    """Return the walk for the driving amplitude `sigma_hat` and the damping time `tau`.

    Example: ``drw_from_driving_amplitude(2.0, 1.0).tau`` gives ``1.0``.
    """
    return _walk("drw_from_driving_amplitude", sigma_hat, tau)


def drw_from_sf_infinity(sf_infinity: float, tau: float) -> Walk:
    """Return the walk for the structure function at infinite lag `sf_infinity` and the damping time `tau`.

    Example: ``drw_from_sf_infinity(2.0, 1.0).tau`` gives ``1.0``.
    """
    return _walk("drw_from_sf_infinity", sf_infinity, tau)


def drw_log_likelihood(t: Reals, y: Reals, std_dev: Reals, mean: float, walk_std_dev: float, tau: float) -> float:
    """Return the log-likelihood of the samples `y` at the times `t` for a walk with the given `mean`.

    `std_dev` is the error of each sample. `t` is strictly increasing. The result has no unit.

    Example: ``drw_log_likelihood([0.0, 1.0], [0.0, 0.0], [0.1, 0.1], 0.0, 1.0, 2.0)`` gives a finite number.
    """
    schema = [("t", "Vf"), ("y", "Vf"), ("std_dev", "Vf"), ("mean", "f"), ("walk_std_dev", "f"), ("tau", "f"),
              ("out", "Bf")]
    values = {"t": reals("t", t), "y": reals("y", y), "std_dev": reals("std_dev", std_dev), "mean": mean,
              "walk_std_dev": walk_std_dev, "tau": tau, "out": 1}
    return float(call(_PREFIX + "drw_log_likelihood", schema, values)["out"][0])


def drw_fit_mean(t: Reals, y: Reals, std_dev: Reals, walk_std_dev: float, tau: float) -> DrwMean:
    """Return the best constant mean of the light curve for a walk, its standard error and the log-likelihood.

    Example: ``drw_fit_mean([0.0, 1.0], [1.0, 1.0], [0.1, 0.1], 1.0, 2.0).mean`` gives ``1.0``.
    """
    schema = [("t", "Vf"), ("y", "Vf"), ("std_dev", "Vf"), ("walk_std_dev", "f"), ("tau", "f"), ("out", "Bf")]
    values = {"t": reals("t", t), "y": reals("y", y), "std_dev": reals("std_dev", std_dev),
              "walk_std_dev": walk_std_dev, "tau": tau, "out": 3}
    return DrwMean(*call(_PREFIX + "drw_fit_mean", schema, values)["out"])


def drw_simulate(t: Reals, std_dev: Reals, mean: float, walk_std_dev: float, tau: float, seed: int) -> list[float]:
    """Return one simulated light curve at the times `t`; the same `seed` gives the same values.

    `std_dev` is the error that is added to each sample.

    Example: ``len(drw_simulate([0.0, 1.0, 2.0], [0.1] * 3, 0.0, 1.0, 2.0, 7))`` gives ``3``.
    """
    schema = [("t", "Vf"), ("std_dev", "Vf"), ("mean", "f"), ("walk_std_dev", "f"), ("tau", "f"), ("seed", "q"),
              ("out", "Bf")]
    values = {"t": reals("t", t), "std_dev": reals("std_dev", std_dev), "mean": mean,
              "walk_std_dev": walk_std_dev, "tau": tau, "seed": seed, "out": len(t)}
    return call(_PREFIX + "drw_simulate", schema, values)["out"]

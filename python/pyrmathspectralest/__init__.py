"""Spectrum estimation: windows, Welch, short-time Fourier transform, multitaper, Lomb-Scargle.

Every function calls the C library of ricemath-spectral-est. The results have the same bits as
the Rust results. Each function that takes measured samples has the optional argument
``std_dev``. Then it also returns the uncertainty of each output. The errors of two samples are
independent. For a linear transform the variances are exact. A function that is not linear uses
the first derivative.
"""

from __future__ import annotations

from collections.abc import Sequence
from typing import NamedTuple

from . import _dispatch, _native
from ._batch import drw_covariance_batch, drw_power_batch, drw_structure_function_batch
from ._lightcurve import (
    CorrelationInterval,
    DiscreteCorrelation,
    DrwMean,
    ExcessVariance,
    InterpolatedCorrelation,
    StructureFunction,
    Walk,
    bending_power_law,
    broken_power_law,
    correlation_interval,
    discrete_correlation,
    drw_covariance,
    drw_fit_mean,
    drw_from_driving_amplitude,
    drw_from_sf_infinity,
    drw_log_likelihood,
    drw_power,
    drw_simulate,
    drw_structure_function,
    excess_variance,
    interpolated_cross_correlation,
    structure_function,
)
from ._native import SpectralEstError, SpectralEstOverflowError, call, complexes, real, reals, whole

__all__ = [
    "AnalyticUncertainty",
    "ComplexVariance",
    "CorrelationInterval",
    "DiscreteCorrelation",
    "DrwMean",
    "ExcessVariance",
    "InterpolatedCorrelation",
    "LombScargleUncertainty",
    "Polar",
    "PowerUncertainty",
    "SpectralEstError",
    "SpectralEstOverflowError",
    "StftUncertainty",
    "StructureFunction",
    "ToneUncertainty",
    "Walk",
    "WelchStream",
    "analytic_signal",
    "bending_power_law",
    "broken_power_law",
    "coherence",
    "coherent_gain",
    "correlation_interval",
    "cosine_window",
    "cross_spectrum",
    "cross_spectrum_scratch_len",
    "discrete_correlation",
    "dpss",
    "drw_covariance",
    "drw_covariance_batch",
    "drw_fit_mean",
    "drw_from_driving_amplitude",
    "drw_from_sf_infinity",
    "drw_log_likelihood",
    "drw_power",
    "drw_power_batch",
    "drw_simulate",
    "drw_structure_function",
    "drw_structure_function_batch",
    "excess_variance",
    "false_alarm_probability",
    "fast_scratch_len",
    "interpolated_cross_correlation",
    "istft",
    "kaiser",
    "lomb_scargle",
    "lomb_scargle_fast",
    "multitaper",
    "multitaper_adaptive",
    "multitaper_f_test",
    "naff",
    "noise_bandwidth",
    "periodogram",
    "polar",
    "stft",
    "structure_function",
    "tone_frequency",
    "transfer_h1",
    "transfer_h2",
    "welch",
]

__version__ = "0.1.0"

Reals = Sequence[float]
Complexes = Sequence[complex]
StdDev = float | Sequence[float]
StdDevComplex = float | Sequence[float | complex]

_WINDOWS = ("rectangular", "hann", "hamming", "blackman", "blackman_harris", "flat_top")
_SYMMETRY = ("symmetric", "periodic")
_DETREND = ("none", "constant")
_SCALING = ("density", "spectrum")
_WEIGHTING = ("equal", "adaptive")


class ComplexVariance(NamedTuple):
    """The variance of the real part, the variance of the imaginary part and their covariance."""

    re: float
    im: float
    covariance: float


class Polar(NamedTuple):
    """Amplitude and phase (radians), each with its standard uncertainty."""

    amplitude: float
    amplitude_std_dev: float
    phase: float
    phase_std_dev: float


class PowerUncertainty(NamedTuple):
    """A power spectrum with the standard uncertainty, the noise bias and the degrees of freedom."""

    power: list[float]
    std_dev: list[float]
    bias: list[float]
    degrees_of_freedom: list[float]


class StftUncertainty(NamedTuple):
    """Short-time Fourier values (frames of bins) and the `ComplexVariance` of each value."""

    values: list[list[complex]]
    variance: list[list[ComplexVariance]]


class AnalyticUncertainty(NamedTuple):
    """The analytic signal and the `ComplexVariance` of each sample."""

    values: list[complex]
    variance: list[ComplexVariance]


class LombScargleUncertainty(NamedTuple):
    """Lomb-Scargle power with the standard uncertainty and the noise bias of each power."""

    power: list[float]
    std_dev: list[float]
    bias: list[float]


class ToneUncertainty(NamedTuple):
    """A tone frequency (cycles per sample) with its standard uncertainty."""

    frequency: float
    std_dev: float


def _choose(name: str, value: str, names: Sequence[str]) -> int:
    if value not in names:
        raise SpectralEstError("input", name, "must be one of " + ", ".join(names))
    return names.index(value)


def _spread(std_dev: StdDev) -> list[float]:
    if isinstance(std_dev, (int, float)) and not isinstance(std_dev, bool):
        return [float(std_dev)]
    return reals("std_dev", std_dev)


def _spread_complex(std_dev: StdDevComplex) -> list[float]:
    if isinstance(std_dev, (int, float)) and not isinstance(std_dev, bool):
        return [float(std_dev), float(std_dev)]
    return complexes("std_dev", std_dev)


def _pairs(values: Sequence[float]) -> list[complex]:
    return [complex(values[k], values[k + 1]) for k in range(0, len(values), 2)]


def _triples(values: Sequence[float]) -> list[ComplexVariance]:
    return [ComplexVariance(*values[k : k + 3]) for k in range(0, len(values), 3)]


def _frames(flat: list[complex], width: int) -> list[list[complex]]:
    return [flat[k : k + width] for k in range(0, len(flat), width)] if width else []


def cosine_window(window: str, symmetry: str, length: int) -> list[float]:
    """Return a cosine-sum window with `length` points (unit: none, the values are weights).

    `window` is one of ``rectangular``, ``hann``, ``hamming``, ``blackman``, ``blackman_harris``
    and ``flat_top``. `symmetry` is ``symmetric`` or ``periodic``.

    Example: ``cosine_window("rectangular", "periodic", 3)`` gives ``[1.0, 1.0, 1.0]``.
    """
    r = call(
        "rm_spectralest_cosine_window",
        [("window", "u"), ("symmetry", "u"), ("out", "Bf")],
        {
            "window": _choose("window", window, _WINDOWS),
            "symmetry": _choose("symmetry", symmetry, _SYMMETRY),
            "out": length,
        },
    )
    return r["out"]


def kaiser(beta: float, length: int) -> list[float]:
    """Return a Kaiser window with shape `beta` (no unit) and `length` points.

    Example: ``kaiser(0.0, 3)`` gives ``[1.0, 1.0, 1.0]``.
    """
    return call("rm_spectralest_kaiser", [("beta", "f"), ("out", "Bf")], {"beta": beta, "out": length})["out"]


def dpss(half_bandwidth: float, count: int, length: int) -> tuple[list[list[float]], list[float]]:
    """Return `count` Slepian tapers of `length` points and their concentration ratios.

    `half_bandwidth` is the time-half-bandwidth product (no unit). Each taper has a sum of
    squares of 1.

    Example: ``tapers, ratios = dpss(2.5, 2, 16)``.
    """
    n = whole("length", length)
    r = call(
        "rm_spectralest_dpss",
        [("half_bandwidth", "f"), ("count", "z"), ("out", "Bf"), ("ratios", "Bf"), ("work", "Bf")],
        {
            "half_bandwidth": half_bandwidth,
            "count": count,
            "out": whole("count", count) * n,
            "ratios": count,
            "work": 3 * n,
        },
    )
    flat = r["out"]
    return [flat[k * n : (k + 1) * n] for k in range(count)], r["ratios"]


def coherent_gain(window: Reals) -> float:
    """Return the mean of a window (no unit).

    Example: ``coherent_gain([1.0, 1.0])`` gives ``1.0``.
    """
    r = call(
        "rm_spectralest_coherent_gain",
        [("window", "Vf"), ("result", "Bf")],
        {"window": reals("window", window), "result": 1},
    )
    return float(r["result"][0])


def noise_bandwidth(window: Reals) -> float:
    """Return the equivalent noise bandwidth of a window in bins.

    Example: ``noise_bandwidth([1.0, 1.0, 1.0, 1.0])`` gives ``1.0``.
    """
    r = call(
        "rm_spectralest_noise_bandwidth",
        [("window", "Vf"), ("result", "Bf")],
        {"window": reals("window", window), "result": 1},
    )
    return float(r["result"][0])


def polar(value: complex, variance: Sequence[float]) -> Polar:
    """Return amplitude and phase of a complex `value` with their standard uncertainties.

    `variance` is ``(var_re, var_im, covariance)`` in the unit of `value` squared. The phase is in
    radians. At a value that is zero within its uncertainty the phase has no meaning and the
    function raises `SpectralEstError`.

    Example: ``polar(3+4j, (0.25, 0.25, 0.0))`` gives amplitude ``5.0``.
    """
    if isinstance(value, bool) or not isinstance(value, (int, float, complex)):
        raise SpectralEstError("input", "value", "must be a complex number")
    var = reals("variance", variance)
    if len(var) != 3:
        raise SpectralEstError("input", "variance", "must have three numbers: re, im, covariance")
    r = call(
        "rm_spectralest_polar",
        [("value", "c"), ("variance", "cv"), ("result", "Bp")],
        {"value": value, "variance": var, "result": 1},
    )
    return Polar(*r["result"])


def welch(
    x: Reals,
    rate: float,
    window: Reals,
    overlap: int = 0,
    detrend: str = "constant",
    scaling: str = "density",
    std_dev: StdDev | None = None,
) -> list[float] | PowerUncertainty:
    """Return the Welch power spectrum, `len(window) // 2 + 1` bins from 0 to the Nyquist rate.

    `x` has samples in any unit U. `rate` is in samples per second. `window` is the segment
    window. `overlap` counts samples. `detrend` is ``none`` or ``constant``. `scaling` is
    ``density`` (U squared per hertz) or ``spectrum`` (U squared). With `std_dev` (one value or
    one for each sample, in U, independent errors) the result is a `PowerUncertainty`; the power is
    the same bits. The uncertainty uses the first derivative.

    Example: ``welch([1.0, 2.0, 3.0, 4.0], 1.0, [1.0, 1.0, 1.0, 1.0])`` gives three bins.
    """
    xs = reals("x", x)
    ws = reals("window", window)
    bins = len(ws) // 2 + 1
    common = {
        "x": xs,
        "rate": rate,
        "window": ws,
        "overlap": overlap,
        "detrend": _choose("detrend", detrend, _DETREND),
        "scaling": _choose("scaling", scaling, _SCALING),
        "power": bins,
        "scratch": len(xs) + 4 * len(ws),
    }
    base = [("x", "Vf"), ("rate", "f"), ("window", "Vf"), ("overlap", "z"), ("detrend", "u"), ("scaling", "u")]
    if std_dev is None:
        return call("rm_spectralest_welch", [*base, ("power", "Bf"), ("scratch", "Bf")], common)["power"]
    schema = [
        ("x", "Vf"),
        ("std_dev", "Vf"),
        *base[1:],
        ("power", "Bf"),
        ("uncertainty_std_dev", "Bf"),
        ("bias", "Bf"),
        ("degrees_of_freedom", "Bf"),
        ("scratch", "Bf"),
    ]
    r = call(
        "rm_spectralest_welch_u",
        schema,
        common | {"std_dev": _spread(std_dev), "uncertainty_std_dev": bins, "bias": bins, "degrees_of_freedom": bins},
    )
    return PowerUncertainty(r["power"], r["uncertainty_std_dev"], r["bias"], r["degrees_of_freedom"])


def periodogram(x: Reals, rate: float, window: Reals, scaling: str = "density", detrend: str = "constant") -> list[float]:
    """Return the power spectrum of one segment, `len(window) // 2 + 1` bins from 0 to the Nyquist rate.

    `x` has the length of `window` and any unit U. `rate` is in samples per second. `scaling` is
    ``density`` (U squared per hertz) or ``spectrum`` (U squared). `detrend` is ``none`` or ``constant``.

    Example: ``periodogram([1.0] * 4, 2.0, [1.0] * 4, detrend="none")`` gives ``[2.0, 0.0, 0.0]``.
    """
    xs, ws = reals("x", x), reals("window", window)
    sig = [("x", "Vf"), ("rate", "f"), ("window", "Vf"), ("detrend", "u"), ("scaling", "u"), ("out", "Bf"), ("scratch", "Bf")]
    args = {"x": xs, "rate": rate, "window": ws, "detrend": _choose("detrend", detrend, _DETREND)}
    args |= {"scaling": _choose("scaling", scaling, _SCALING), "out": len(ws) // 2 + 1, "scratch": 3 * len(ws)}
    return call("rm_spectralest_periodogram", sig, args)["out"]


def _cross(
    name: str, kind: str, x: Reals, y: Reals, rate: float, window: Reals, overlap: int, detrend: str, scaling: str
) -> list[float]:
    xs, ys, ws = reals("x", x), reals("y", y), reals("window", window)
    sig = [("x", "Vf"), ("y", "Vf"), ("rate", "f"), ("window", "Vf"), ("overlap", "z"), ("detrend", "u"),
           ("scaling", "u"), ("out", kind), ("scratch", "Bf"), ("result", "Bz")]
    args = {"x": xs, "y": ys, "rate": rate, "window": ws, "overlap": overlap, "out": len(ws) // 2 + 1}
    args |= {"detrend": _choose("detrend", detrend, _DETREND), "scaling": _choose("scaling", scaling, _SCALING)}
    args |= {"scratch": 2 * len(ws), "result": 1}
    return call("rm_spectralest_" + name, sig, args)["out"]


def cross_spectrum(
    x: Reals, y: Reals, rate: float, window: Reals, overlap: int = 0, detrend: str = "constant", scaling: str = "density"
) -> list[complex]:
    """Return the cross power spectrum `mean(conj(X) * Y)`, `len(window) // 2 + 1` complex bins.

    `x` and `y` have the same length. Units: unit of `x` times unit of `y`, per hertz (``density``)
    or without the hertz (``spectrum``). A `y` that lags `x` by `d` samples has the phase
    `-2 pi k d / n` at bin `k`.

    Example: ``cross_spectrum([1.0] * 4, [1.0] * 4, 2.0, [1.0] * 4, detrend="none")`` gives ``[2+0j, 0j, 0j]``.
    """
    return _pairs(_cross("cross_spectrum", "Bc", x, y, rate, window, overlap, detrend, scaling))


def coherence(
    x: Reals, y: Reals, rate: float, window: Reals, overlap: int = 0, detrend: str = "constant", scaling: str = "density"
) -> list[float]:
    """Return the magnitude-squared coherence (0 to 1, no unit), `len(window) // 2 + 1` bins.

    At least two segments are needed; one segment raises `SpectralEstError`. A bin with zero power gives 0.

    Example: ``coherence(x, x, 1.0, [1.0] * 4, overlap=2)`` gives ones for a varying `x`.
    """
    return _cross("coherence", "Bf", x, y, rate, window, overlap, detrend, scaling)


def transfer_h1(
    x: Reals, y: Reals, rate: float, window: Reals, overlap: int = 0, detrend: str = "constant", scaling: str = "density"
) -> list[complex]:
    """Return the transfer function `H1 = Pxy / Pxx` from input `x` to output `y`, in unit of `y` per unit of `x`.

    A bin with `Pxx = 0` gives 0.

    Example: ``transfer_h1(x, [2 * v for v in x], 1.0, [1.0] * 4, overlap=2)`` gives about 2 in each bin.
    """
    return _pairs(_cross("transfer_h1", "Bc", x, y, rate, window, overlap, detrend, scaling))


def transfer_h2(
    x: Reals, y: Reals, rate: float, window: Reals, overlap: int = 0, detrend: str = "constant", scaling: str = "density"
) -> list[complex]:
    """Return the transfer function `H2 = Pyy / Pyx`, in unit of `y` per unit of `x`.

    A bin with `Pxy = 0` gives 0.

    Example: ``transfer_h2(x, [2 * v for v in x], 1.0, [1.0] * 4, overlap=2)`` gives about 2 in each bin.
    """
    return _pairs(_cross("transfer_h2", "Bc", x, y, rate, window, overlap, detrend, scaling))


def cross_spectrum_scratch_len(n: int) -> int:
    """Return the number of work numbers that the cross spectrum functions need for segments of length `n`.

    Example: ``cross_spectrum_scratch_len(8)`` gives 16.
    """
    r = call("rm_spectralest_cross_spectrum_scratch_len", [("n", "z"), ("result", "Bz")], {"n": n, "result": 1})
    return int(r["result"][0])


def stft(x: Reals, window: Reals, hop: int, std_dev: StdDev | None = None) -> list[list[complex]] | StftUncertainty:
    """Return the short-time Fourier transform: a list of frames, each with `len(window) // 2 + 1` bins.

    `x` is in any unit U; the values are in U. `hop` counts samples. With `std_dev` (in U,
    independent errors) the result is a `StftUncertainty` with a `ComplexVariance` for each value.
    The transform is linear, so the variances are exact.

    Example: ``stft([0.0] * 8, [1.0] * 4, 2)`` gives 3 frames of 3 bins.
    """
    xs = reals("x", x)
    ws = reals("window", window)
    n = len(ws)
    hop = whole("hop", hop)
    frames = 1 + (len(xs) - n) // hop if n > 0 and hop > 0 and len(xs) >= n else 0
    bins = n // 2 + 1
    size = frames * bins
    if std_dev is None:
        r = call(
            "rm_spectralest_stft",
            [("x", "Vf"), ("window", "Vf"), ("hop", "z"), ("out", "Bc"), ("scratch", "Bc"), ("result", "Bz")],
            {"x": xs, "window": ws, "hop": hop, "out": size, "scratch": 2 * n, "result": 1},
        )
        return _frames(_pairs(r["out"]), bins)[: r["result"][0]]
    r = call(
        "rm_spectralest_stft_u",
        [
            ("x", "Vf"),
            ("std_dev", "Vf"),
            ("window", "Vf"),
            ("hop", "z"),
            ("out", "Bc"),
            ("variance", "Bv"),
            ("scratch", "Bc"),
            ("result", "Bz"),
        ],
        {
            "x": xs,
            "std_dev": _spread(std_dev),
            "window": ws,
            "hop": hop,
            "out": size,
            "variance": size,
            "scratch": 2 * n,
            "result": 1,
        },
    )
    count = r["result"][0]
    return StftUncertainty(
        _frames(_pairs(r["out"]), bins)[:count],
        _frames(_triples(r["variance"]), bins)[:count],  # type: ignore[arg-type]
    )


def istft(x: Sequence[Sequence[complex]], window: Reals, hop: int) -> list[float]:
    """Return the inverse of `stft`: the overlap-add of the frames `x` (list of frames of bins).

    The unit is the unit of the values of `x`.

    Example: ``istft(stft(s, w, h), w, h)`` gives back `s` for a rectangular `w` and ``h == len(w)``.
    """
    ws = reals("window", window)
    flat: list[complex] = []
    for frame in x:
        flat.extend(frame)
    bins = len(ws) // 2 + 1
    frames = len(flat) // bins
    hop = whole("hop", hop)
    covered = (frames - 1) * hop + len(ws) if frames > 0 else 0
    r = call(
        "rm_spectralest_istft",
        [("x", "Vc"), ("window", "Vf"), ("hop", "z"), ("out", "Bf"), ("scratch", "Bc"), ("result", "Bz")],
        {"x": complexes("x", flat), "window": ws, "hop": hop, "out": covered, "scratch": 2 * len(ws), "result": 1},
    )
    return r["out"][: r["result"][0]]


def analytic_signal(x: Reals, std_dev: StdDev | None = None) -> list[complex] | AnalyticUncertainty:
    """Return the analytic signal of the real samples `x` (unit U) as complex numbers.

    With `std_dev` (in U, independent errors) the result is an `AnalyticUncertainty` with a
    `ComplexVariance` for each sample. The transform is linear, so the variances are exact.

    Example: ``analytic_signal([0.5])`` gives ``[(0.5+0j)]``.
    """
    xs = reals("x", x)
    n = len(xs)
    if std_dev is None:
        r = call(
            "rm_spectralest_analytic_signal",
            [("x", "Vf"), ("out", "Bc"), ("scratch", "Bc")],
            {"x": xs, "out": n, "scratch": 2 * n},
        )
        return _pairs(r["out"])
    r = call(
        "rm_spectralest_analytic_signal_u",
        [("x", "Vf"), ("std_dev", "Vf"), ("out", "Bc"), ("variance", "Bv"), ("scratch", "Bc")],
        {"x": xs, "std_dev": _spread(std_dev), "out": n, "variance": n, "scratch": 3 * n},
    )
    return AnalyticUncertainty(_pairs(r["out"]), _triples(r["variance"]))


def _taper(export: str, x: Reals, rate: float, half_bandwidth: float, taper_count: int, name: str) -> list[float]:
    xs = reals("x", x)
    n = len(xs)
    r = call(
        export,
        [("x", "Vf"), ("rate", "f"), ("half_bandwidth", "f"), ("taper_count", "z"), (name, "Bf"), ("scratch", "Bf")],
        {
            "x": xs,
            "rate": rate,
            "half_bandwidth": half_bandwidth,
            "taper_count": taper_count,
            name: n // 2 + 1,
            "scratch": whole("taper_count", taper_count) * (n + 4) + 5 * n,
        },
    )
    return r[name]


def multitaper(
    x: Reals,
    rate: float,
    half_bandwidth: float,
    taper_count: int,
    weighting: str = "equal",
    std_dev: StdDev | None = None,
) -> list[float] | PowerUncertainty:
    """Return the multitaper power spectrum, `len(x) // 2 + 1` bins.

    `x` is in any unit U, `rate` in samples per second, `half_bandwidth` is the time-half-bandwidth
    product. `weighting` is ``equal`` or ``adaptive``. The power is in U squared per hertz. With
    `std_dev` (in U, independent errors) the result is a `PowerUncertainty`.

    Example: ``multitaper(x, 1.0, 2.5, 3)`` where `x` has 32 samples gives 17 bins.
    """
    w = _choose("weighting", weighting, _WEIGHTING)
    if std_dev is None:
        if w == 1:
            return _taper("rm_spectralest_multitaper_adaptive", x, rate, half_bandwidth, taper_count, "power")
        return _taper("rm_spectralest_multitaper", x, rate, half_bandwidth, taper_count, "power")
    xs = reals("x", x)
    bins = len(xs) // 2 + 1
    r = call(
        "rm_spectralest_multitaper_u",
        [
            ("x", "Vf"),
            ("std_dev", "Vf"),
            ("rate", "f"),
            ("half_bandwidth", "f"),
            ("taper_count", "z"),
            ("weighting", "u"),
            ("power", "Bf"),
            ("uncertainty_std_dev", "Bf"),
            ("bias", "Bf"),
            ("degrees_of_freedom", "Bf"),
            ("scratch", "Bf"),
        ],
        {
            "x": xs,
            "std_dev": _spread(std_dev),
            "rate": rate,
            "half_bandwidth": half_bandwidth,
            "taper_count": taper_count,
            "weighting": w,
            "power": bins,
            "uncertainty_std_dev": bins,
            "bias": bins,
            "degrees_of_freedom": bins,
            "scratch": whole("taper_count", taper_count) * (len(xs) + 4) + 5 * len(xs),
        },
    )
    return PowerUncertainty(r["power"], r["uncertainty_std_dev"], r["bias"], r["degrees_of_freedom"])


def multitaper_adaptive(
    x: Reals,
    rate: float,
    half_bandwidth: float,
    taper_count: int,
    std_dev: StdDev | None = None,
) -> list[float] | PowerUncertainty:
    """Return the multitaper power with adaptive weights (same units as `multitaper`).

    With `std_dev` it is `multitaper` with ``weighting="adaptive"``.

    Example: ``multitaper_adaptive(x, 1.0, 2.5, 3)`` where `x` has 32 samples gives 17 bins.
    """
    return multitaper(x, rate, half_bandwidth, taper_count, weighting="adaptive", std_dev=std_dev)


def multitaper_f_test(x: Reals, rate: float, half_bandwidth: float, taper_count: int) -> list[float]:
    """Return the F statistic (no unit) for a line at each bin; `taper_count` is at least 2.

    Example: ``multitaper_f_test(x, 1.0, 2.5, 3)`` where `x` has 32 samples gives 17 values.
    """
    return _taper("rm_spectralest_multitaper_f_test", x, rate, half_bandwidth, taper_count, "f")


def _lomb(
    export: str,
    t: Reals,
    y: Reals,
    frequencies: Reals,
    terms: int,
    fit_mean: bool,
    std_dev: StdDev | None,
    extra: list[tuple[str, str]],
    sizes: dict[str, int],
) -> dict[str, list[float]]:
    fs = reals("frequencies", frequencies)
    std = [1.0] if std_dev is None else _spread(std_dev)
    schema = [
        ("t", "Vf"),
        ("y", "Vf"),
        ("std_dev", "Vf"),
        ("frequencies", "Vf"),
        ("terms", "z"),
        ("fit_mean", "u"),
        ("power", "Bf"),
        *extra,
    ]
    values: dict[str, object] = {
        "t": reals("t", t),
        "y": reals("y", y),
        "std_dev": std,
        "frequencies": fs,
        "terms": terms,
        "fit_mean": 1 if fit_mean else 0,
        "power": len(fs),
    }
    values.update(sizes)
    return call(export, schema, values)


def lomb_scargle(
    t: Reals,
    y: Reals,
    frequencies: Reals,
    terms: int = 1,
    fit_mean: bool = True,
    std_dev: StdDev | None = None,
) -> list[float] | LombScargleUncertainty:
    """Return the normalized Lomb-Scargle power (no unit) at each frequency.

    `t` is in seconds, `y` in any unit U, `frequencies` in hertz. `terms` is the number of
    harmonics. `fit_mean` fits a mean. `std_dev` (in U, independent errors) is the weight of each
    sample; with it the result is a `LombScargleUncertainty`. The uncertainty uses the first
    derivative.

    Example: ``lomb_scargle(t, y, [0.1, 0.2])`` gives two powers.
    """
    if std_dev is None:
        return _lomb("rm_spectralest_lomb_scargle", t, y, frequencies, terms, fit_mean, None, [], {})["power"]
    n = len(reals("frequencies", frequencies))
    r = _lomb(
        "rm_spectralest_lomb_scargle_u",
        t,
        y,
        frequencies,
        terms,
        fit_mean,
        std_dev,
        [("uncertainty_std_dev", "Bf"), ("bias", "Bf")],
        {"uncertainty_std_dev": n, "bias": n},
    )
    return LombScargleUncertainty(r["power"], r["uncertainty_std_dev"], r["bias"])


def fast_scratch_len(count: int, terms: int = 1, fit_mean: bool = True) -> int:
    """Return the number of work numbers that the fast Lomb-Scargle method needs for `count` frequencies.

    Example: ``fast_scratch_len(10)`` gives a whole number.
    """
    r = call(
        "rm_spectralest_fast_scratch_len",
        [("count", "z"), ("terms", "z"), ("fit_mean", "u"), ("result", "Bz")],
        {"count": count, "terms": terms, "fit_mean": 1 if fit_mean else 0, "result": 1},
    )
    return int(r["result"][0])


def lomb_scargle_fast(
    t: Reals,
    y: Reals,
    frequencies: Reals,
    terms: int = 1,
    fit_mean: bool = True,
    std_dev: StdDev | None = None,
) -> list[float]:
    """Return the fast approximate Lomb-Scargle power (no unit) for evenly spaced `frequencies` (hertz).

    Units as in `lomb_scargle`. `std_dev` is the weight of each sample.

    Example: ``lomb_scargle_fast(t, y, [0.1, 0.2, 0.3])`` gives three powers.
    """
    n = len(reals("frequencies", frequencies))
    scratch = fast_scratch_len(n, terms, fit_mean)
    return _lomb(
        "rm_spectralest_lomb_scargle_fast",
        t,
        y,
        frequencies,
        terms,
        fit_mean,
        std_dev,
        [("scratch", "Bf")],
        {"scratch": scratch},
    )["power"]


def false_alarm_probability(power: float, samples: int, terms: int = 1, fit_mean: bool = True) -> float:
    """Return the false alarm probability (0 to 1) of a normalized Lomb-Scargle `power`.

    Example: ``false_alarm_probability(0.5, 20)`` gives a number from 0 to 1.
    """
    r = call(
        "rm_spectralest_false_alarm_probability",
        [("power", "f"), ("samples", "z"), ("terms", "z"), ("fit_mean", "u"), ("result", "Bf")],
        {"power": power, "samples": samples, "terms": terms, "fit_mean": 1 if fit_mean else 0, "result": 1},
    )
    return float(r["result"][0])


def tone_frequency(x: Complexes, std_dev: StdDevComplex | None = None) -> float | ToneUncertainty:
    """Return the frequency of the strongest tone in cycles per sample.

    `x` has complex samples in any unit U. With `std_dev` (one number, or one number for each
    sample; a complex value holds the uncertainty of the real part and of the imaginary part, in U,
    independent errors) the result is a `ToneUncertainty`.

    Example: ``tone_frequency([cmath.exp(2j * math.pi * 0.2 * j) for j in range(64)])`` gives 0.2.
    """
    xs = complexes("x", x)
    n = len(xs) // 2
    if std_dev is None:
        r = call(
            "rm_spectralest_tone_frequency",
            [("x", "Vc"), ("work", "Bc"), ("result", "Bf")],
            {"x": xs, "work": n, "result": 1},
        )
        return float(r["result"][0])
    r = call(
        "rm_spectralest_tone_frequency_u",
        [("x", "Vc"), ("std_dev", "Vc"), ("work", "Bc"), ("result", "Bt")],
        {"x": xs, "std_dev": _spread_complex(std_dev), "work": n, "result": 1},
    )
    return ToneUncertainty(*r["result"])


def naff(x: Complexes, count: int) -> list[float]:
    """Return the frequencies of `count` tones, strongest first, in cycles per sample.

    Example: ``naff(samples, 1)`` gives the same value as `tone_frequency`.
    """
    xs = complexes("x", x)
    r = call(
        "rm_spectralest_naff",
        [("x", "Vc"), ("count", "z"), ("out", "Bf"), ("work", "Bc")],
        {"x": xs, "count": count, "out": count, "work": len(xs) // 2},
    )
    return r["out"]


class WelchStream:
    """A Welch estimate for a long series that arrives in blocks.

    Call `push` for each block and `finish` once. The result is the same as `welch` on the whole
    series. Units as in `welch`.

    Example: ``s = WelchStream(1.0, [1.0] * 4); s.push([1.0] * 8); s.finish()``.
    """

    def __init__(
        self,
        rate: float,
        window: Reals,
        overlap: int = 0,
        detrend: str = "constant",
        scaling: str = "density",
    ) -> None:
        self._rate = real("rate", rate)
        self._window = reals("window", window)
        self._overlap = whole("overlap", overlap)
        self._detrend = _choose("detrend", detrend, _DETREND)
        self._scaling = _choose("scaling", scaling, _SCALING)
        self._samples: list[float] = []
        self._run("rm_spectralest_welch_new", [])

    def _run(self, export: str, block: list[float]) -> list[float]:
        bins = len(self._window) // 2 + 1
        schema = [
            ("rate", "f"),
            ("overlap", "z"),
            ("detrend", "u"),
            ("scaling", "u"),
            ("window", "Vf"),
            ("x", "Vf"),
            ("archive", "Bf"),
            ("used", "Bz"),
            ("result", "Bz"),
            ("power", "Bf"),
            ("scratch", "Bf"),
        ]
        archive = _native._array("f", self._samples + block)
        used = _native._array("z", [len(self._samples)])
        r = call(
            export,
            schema,
            {
                "rate": self._rate,
                "overlap": self._overlap,
                "detrend": self._detrend,
                "scaling": self._scaling,
                "window": self._window,
                "x": [] if export != "rm_spectralest_welch_push" else block,
                "archive": archive,
                "used": used,
                "result": 1,
                "power": bins,
                "scratch": 4 * len(self._window),
            },
        )
        return r["power"]

    def push(self, block: Reals) -> None:
        """Add one block of samples."""
        values = reals("x", block)
        self._run("rm_spectralest_welch_push", values)
        self._samples.extend(values)

    def finish(self) -> list[float]:
        """Return the power spectrum of all the samples that were pushed."""
        return self._run("rm_spectralest_welch_finish", [])


_dispatch.install(globals())

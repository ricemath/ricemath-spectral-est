"""Write tests/sverif/generated/fresh_points.tsv.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH].

Fresh points for the SVERIF check. The inputs are not in tests/fixtures/ (compared after rounding
to f32, which also separates f64). The oracle value (route O) comes from mpmath or numpy least
squares, or from the construction of the input. The upstream value (route X) comes from scipy.
Run with --upstream-src PATH to take scipy from a source tree at PATH. The script imports the
oracle modules of tools/oracle/ and never calls the crate.
Columns: function, one column for each input, oracle (17 significant digits), upstream or "-".
List items are separated by a comma.
"""

import argparse
import datetime as dt
import importlib
import importlib.util
import math
import sys
from pathlib import Path
from types import ModuleType
from typing import Any

import mpmath as mp
import numpy as np
from numpy.typing import ArrayLike

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures"


def load(name: str) -> ModuleType:
    """Import one oracle module of tools/oracle/ by its path."""
    spec = importlib.util.spec_from_file_location(
        name, ROOT / "tools" / "oracle" / f"{name}.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def args_of() -> argparse.Namespace:
    """Read the command line."""
    p = argparse.ArgumentParser()
    p.add_argument(
        "--upstream-src", default=None, help="source tree of scipy (route X)"
    )
    return p.parse_args()


OPTIONS = args_of()
if OPTIONS.upstream_src:
    sys.path.insert(0, OPTIONS.upstream_src)

scipy = importlib.import_module("scipy")
signal = importlib.import_module("scipy.signal")
windows = importlib.import_module("scipy.signal.windows")

gen = load("gen_fixtures")
cross = load("gen_cross")
drwgen = load("gen_drw")
mp.mp.dps = 40
ROWS: list[tuple[str, list[str], str, str]] = []


def num(v: float) -> str:
    """Give a float with 17 significant digits."""
    return f"{v:.17g}"


def text(v: object) -> str:
    """Give the text of an input: a list has commas."""
    if isinstance(v, (list, tuple, np.ndarray)):
        return ",".join(text(i) for i in v)
    if isinstance(v, (float, np.floating)):
        return repr(float(v))
    return str(v)


def key_of(args: list[str]) -> tuple:
    """Round each number to f32, to compare inputs with the fixtures."""
    out = []
    for a in args:
        items = []
        for item in a.split(","):
            try:
                items.append(float(np.float32(float(item))))
            except ValueError:
                items.append(item)
        out.append(tuple(items))
    return tuple(out)


def fixture_keys() -> set:
    """Give the input keys of every fixture row, by function name."""
    keys = set()
    for name in ("values.tsv", "cross.tsv", "drw.tsv"):
        for line in (FIXTURES / name).read_text().splitlines()[2:]:
            c = line.split("\t")
            keys.add((c[0], key_of(c[1].split(";"))))
    return keys


KNOWN = fixture_keys()


def add(
    name: str, args: list[Any], oracle: ArrayLike, upstream: ArrayLike | None = None
) -> None:
    """Add a row unless its inputs are in the fixtures."""
    texts = [text(a) for a in args]
    if (name, key_of(texts)) in KNOWN:
        return
    up = "-" if upstream is None else text([num(v) for v in np.ravel(upstream)])
    ours = text([num(v) for v in np.ravel(oracle)])
    ROWS.append((name, texts, ours, up))


def rows_cosine_window() -> None:
    """Add the rows of cosine_window."""
    # cosine_window: oracle and upstream are scipy.signal.windows (the fixture route).
    for name, theirs in gen.NAMES.items():
        for sym, n in (
            ("symmetric", 3),
            ("periodic", 4),
            ("symmetric", 17),
            ("periodic", 129),
        ):
            w = getattr(windows, theirs)(n, sym=sym == "symmetric")
            add("cosine_window", [name, sym, n], w, w)


def rows_kaiser() -> None:
    """Add the rows of kaiser."""
    # kaiser: mpmath I0.
    for beta, n in ((0.5, 3), (2.5, 10), (8.6, 31), (20.0, 64)):
        m = n - 1
        o = [
            mp.besseli(0, beta * mp.sqrt(1 - (2 * mp.mpf(i) / m - 1) ** 2))
            / mp.besseli(0, beta)
            for i in range(n)
        ]
        add("kaiser", [beta, n], [float(v) for v in o], windows.kaiser(n, beta))


def rows_dpss() -> None:
    """Add the rows of dpss."""
    # dpss: scipy (the fixture route); property checks are in tests/sverif.rs.
    for n, nw, k in ((20, 2.0, 3), (50, 3.5, 4), (37, 1.5, 2), (100, 4.0, 5)):
        w, r = windows.dpss(n, nw, k, return_ratios=True)
        add("dpss", [n, nw, k], w.ravel(), w.ravel())
        add("dpss_ratios", [n, nw, k], r, r)


def rows_polar() -> None:
    """Add the rows of polar."""
    # polar: first-derivative formulas in mpmath.
    for re, im in ((1.25, -0.75), (-6.5, 2.25), (0.0, 3.5), (2.0, 0.015625)):
        for a, b, c in ((0.0625, 0.125, 0.015625), (0.5, 0.5, 0.0)):
            fs = (
                lambda x, y: mp.sqrt(x * x + y * y),
                lambda x, y: mp.arg(mp.mpc(x, y)),
            )
            spreads = []
            for f in fs:
                dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
                spreads.append(mp.sqrt(a * dx**2 + b * dy**2 + 2 * c * dx * dy))
            value = [
                mp.sqrt(re**2 + im**2),
                spreads[0],
                mp.arg(mp.mpc(re, im)),
                spreads[1],
            ]
            add("polar", [re, im, a, b, c], [float(v) for v in value])


def rows_welch() -> None:
    """Add the rows of welch."""
    # welch: oracle is a direct mpmath sum; upstream is scipy.signal.welch.
    for n, seg, over, win, det, scaling in (
        (23, 8, 3, "hann", "constant", "density"),
        (40, 12, 11, "hamming", "none", "spectrum"),
        (31, 31, 0, "rectangular", "constant", "spectrum"),
        (50, 10, 5, "blackman", "constant", "density"),
    ):
        x = gen.signal_of(n, 5 * n + 1)
        rate = 3.0
        w = [mp.mpf(float(v)) for v in getattr(windows, gen.NAMES[win])(seg, sym=False)]
        total = [mp.mpf(0)] * (seg // 2 + 1)
        count = 0
        for s in range(0, n - seg + 1, seg - over):
            part = [mp.mpf(v) for v in x[s : s + seg]]
            if det == "constant":
                mean = sum(part) / seg
                part = [v - mean for v in part]
            for k in range(seg // 2 + 1):
                z = sum(
                    w[i] * part[i] * mp.expjpi(-2 * mp.mpf(k * i) / seg)
                    for i in range(seg)
                )
                total[k] += abs(z) ** 2
            count += 1
        norm = (
            1 / (rate * sum(v * v for v in w))
            if scaling == "density"
            else 1 / sum(w) ** 2
        )
        p = [t * norm / count for t in total]
        for k in range(1, (seg + 1) // 2):
            p[k] *= 2
        _, theirs = signal.welch(
            np.array(x),
            fs=rate,
            window=gen.NAMES[win],
            nperseg=seg,
            noverlap=over,
            detrend=False if det == "none" else det,
            scaling=scaling,
        )
        add(
            "welch",
            [rate, seg, over, win, det, scaling, x],
            [float(v) for v in p],
            theirs,
        )


def rows_stft() -> None:
    """Add the rows of stft."""
    # stft: raw one-sided DFT of periodic Hann frames, as numpy.
    for n, size, hop in ((37, 9, 5), (64, 16, 16), (255, 127, 64), (256, 128, 64), (257, 129, 64)):
        x = gen.signal_of(n, 3 * n + 2)
        w = windows.hann(size, sym=False)
        out = [np.fft.rfft(w * x[s : s + size]) for s in range(0, n - size + 1, hop)]
        flat = [p for f in out for v in f for p in (v.real, v.imag)]
        if size in (127, 128, 129):
            # Route O: direct high precision DFT, independent of numpy FFT.
            weights = [(1 - mp.cos(2 * mp.pi * j / size)) / 2 for j in range(size)]
            oracle = []
            for start in range(0, n - size + 1, hop):
                for k in range(size // 2 + 1):
                    z = sum(
                        weights[j] * x[start + j] * mp.expjpi(-2 * mp.mpf(k * j) / size)
                        for j in range(size)
                    )
                    oracle.extend((float(z.real), float(z.imag)))
            add("stft", [size, hop, x], oracle, flat)
        else:
            add("stft", [size, hop, x], flat)


def rows_analytic_signal() -> None:
    """Add the rows of analytic_signal."""
    # analytic_signal: scipy.signal.hilbert at even, odd, power of two and other lengths.
    for n in (3, 10, 31, 64, 127, 128, 129):
        x = gen.signal_of(n, 9 * n + 1)
        h = signal.hilbert(np.array(x))
        flat = [p for v in h for p in (v.real, v.imag)]
        if n in (127, 128, 129):
            # Route O: the finite sine sum for the periodic Hilbert kernel.
            kernel = [
                2 * sum(mp.sin(2 * mp.pi * k * j / n) for k in range(1, (n + 1) // 2)) / n
                for j in range(n)
            ]
            oracle = []
            for i in range(n):
                imaginary = sum(mp.mpf(x[j]) * kernel[(i - j) % n] for j in range(n))
                oracle.extend((x[i], float(imaginary)))
            add("analytic_signal", [x], oracle, flat)
        else:
            add("analytic_signal", [x], flat, flat)


def rows_lomb_scargle() -> None:
    """Add the rows of lomb_scargle."""
    # lomb_scargle: weighted least squares, as the fixture oracle.
    t = sorted((i * 37 % 97) / 4 for i in range(25))
    y = [round(64 * (2 + math.sin(0.9 * v) + 0.4 * math.cos(5.3 * v))) / 64 for v in t]
    for terms, mean, errors in (
        (3, 1, [0.25] * 25),
        (4, 0, [(16 + i * 11 % 49) / 64 for i in range(25)]),
    ):
        w = 1 / np.array(errors)
        freqs = [0.046875, 0.140625, 0.296875, 0.453125]
        power = []
        for f in freqs:
            waves = [
                g(2 * np.pi * (j + 1) * f * np.array(t))
                for j in range(terms)
                for g in (np.cos, np.sin)
            ]
            base = [np.ones(len(t))] if mean else []
            chi = [gen.misfit(m, w, np.array(y)) for m in (base, base + waves)]
            power.append(float(1 - chi[1] / chi[0]))
        add("lomb_scargle", [terms, mean, t, y, errors, freqs], power)


def rows_false_alarm_probability() -> None:
    """Add the rows of false_alarm_probability."""
    # false_alarm_probability: upper tail of the beta distribution (mpmath betainc).
    for p, samples, terms, mean in (
        (0.15, 12, 1, 1),
        (0.5, 30, 2, 0),
        (0.9, 9, 3, 1),
        (0.02, 200, 4, 1),
    ):
        a, b = mp.mpf(terms), mp.mpf(samples - mean - 2 * terms) / 2
        add(
            "false_alarm_probability",
            [p, samples, terms, mean],
            float(mp.betainc(a, b, p, 1, regularized=True)),
        )


def rows_tone() -> None:
    """Add the rows of tone."""
    # tone: the frequency of the constructed tone.
    for n, f in ((100, 0.0421), (500, -0.4999), (2048, 0.5 - 2**-12), (333, 0.0)):
        add("tone", [n, 0.75, 0.37], f)


def cov(x: float, s: float, tau: float) -> mp.mpf:  # pyright: ignore[reportInvalidTypeForm]
    """Give the DRW covariance in mpmath."""
    return mp.mpf(s) ** 2 * mp.exp(-abs(mp.mpf(x)) / tau)


def rows_drw() -> None:
    """Add the rows of drw."""
    # drw: formulas of the spec in mpmath.
    for lag, s, tau in (
        (0.125, 1.5, 2.0),
        (7.5, 0.5, 0.25),
        (0.0, 2.0, 1.0),
        (40.0, 1.0, 3.0),
    ):
        add("drw_covariance", [lag, s, tau], float(cov(lag, s, tau)))
        sf = mp.sqrt(2 * (cov(0, s, tau) - cov(lag, s, tau)))
        add("drw_structure_function", [lag, s, tau], float(sf))
        f = lag / 16
        add(
            "drw_power",
            [f, s, tau],
            float(4 * mp.mpf(s) ** 2 * tau / (1 + (2 * mp.pi * tau * f) ** 2)),
        )


def chance_list(seed: int, n: int, low: float, high: float) -> list[float]:
    """Give n repeatable values, multiples of 1/64, so that they are exact in f32."""
    r = np.random.default_rng(seed)
    return [float(round(64 * v) / 64) for v in r.uniform(low, high, n)]


def rows_cross() -> None:
    """Add the rows of periodogram, cross_spectrum, coherence, transfer_h1 and transfer_h2."""
    # Route O: the direct sums of tools/oracle/gen_cross.py (mpmath, 40 digits).
    setups = (
        (8, 40, 4, "hann", "constant", "density"),
        (10, 45, 0, "rectangular", "none", "spectrum"),
        (7, 33, 3, "hann", "none", "density"),
    )
    for i, (n, length, overlap, kind, detrend, scaling) in enumerate(setups):
        x = chance_list(100 + i, length, -2, 2)
        y = [
            round(64 * (0.5 * a + b)) / 64
            for a, b in zip(x, chance_list(200 + i, length, -1, 1), strict=True)
        ]
        rate = 4.0
        c = cross.Setup(mp.mpf(rate), n, overlap, kind, detrend, scaling)
        r = cross.spectra(x, y, c)
        args = [rate, n, overlap, kind, detrend, scaling, x, y]
        add(
            "cross_spectrum",
            args,
            [float(v[2].real) for v in r] + [float(v[2].imag) for v in r],
        )
        tiny = mp.mpf(10) ** -25 * max(*(v[3] for v in r), *(v[4] for v in r))
        ok = [v[3] > tiny and v[4] > tiny for v in r]
        add(
            "coherence",
            args,
            [
                float(abs(v[5]) ** 2 / (v[3] * v[4])) if o else 0.0
                for v, o in zip(r, ok, strict=True)
            ],
        )
        h1 = [v[5] / v[3] if o else mp.mpc(0) for v, o in zip(r, ok, strict=True)]
        h2 = [
            v[4] / mp.conj(v[5]) if o else mp.mpc(0) for v, o in zip(r, ok, strict=True)
        ]
        add(
            "transfer_h1",
            args,
            [float(v.real) for v in h1] + [float(v.imag) for v in h1],
        )
        add(
            "transfer_h2",
            args,
            [float(v.real) for v in h2] + [float(v.imag) for v in h2],
        )
        # periodogram: one segment of the whole input.
        one = cross.spectra(
            x[:n], y[:n], cross.Setup(mp.mpf(rate), n, 0, kind, detrend, scaling)
        )
        add(
            "periodogram",
            [rate, n, kind, detrend, scaling, x[:n]],
            [float(v[0]) for v in one],
        )


def rows_multitaper() -> None:
    """Add the rows of multitaper, multitaper_adaptive and multitaper_f_test."""
    # Route O: Thomson 1982 formulas in numpy, as gen_fixtures.py; upstream is the same.
    rate = 4.0
    for n, half, count in ((24, 2.5, 4), (41, 3.0, 5), (50, 4.0, 6)):
        x = np.array(chance_list(300 + n, n, -3, 3))
        tapers_, ratios = windows.dpss(n, half, count, return_ratios=True)
        inner = np.fft.rfft(tapers_ * x, axis=1)
        single = np.abs(inner) ** 2 / rate
        args = [rate, half, count, list(x)]
        add("multitaper", args, single.mean(axis=0), single.mean(axis=0))
        noise = float(np.mean(x**2)) / rate
        sm = single[:2].mean(axis=0)
        lam = ratios[:, None]
        for _ in range(2000):
            wt = lam * sm**2 / (lam * sm + (1 - lam) * noise) ** 2
            sm = (wt * single).sum(axis=0) / wt.sum(axis=0)
        add("multitaper_adaptive", args, sm, sm)
        flat = tapers_.sum(axis=1)[:, None]
        line = (flat * inner).sum(axis=0) / (flat**2).sum()
        rest = (np.abs(inner - line * flat) ** 2).sum(axis=0)
        test = (count - 1) * np.abs(line) ** 2 * (flat**2).sum() / rest
        add("multitaper_f_test", args, test, test)


def rows_lomb_scargle_fast() -> None:
    """Add the rows of lomb_scargle_fast."""
    # Route O: the weighted least-squares fit of lomb_scargle (the fast form is an approximation).
    t = sorted(
        float(v)
        for v in np.round(np.random.default_rng(7).uniform(0, 30, 60) * 64) / 64
    )
    y = [round(64 * (1.5 + math.sin(1.1 * v))) / 64 for v in t]
    for terms, mean, step in ((1, 1, 0.01), (2, 0, 0.0125), (3, 1, 0.015625)):
        errors = [0.25] * len(t)
        w = 1 / np.array(errors)
        freqs = [0.03125 + step * k for k in range(24)]
        power = []
        for f in freqs:
            waves = [
                g(2 * np.pi * (j + 1) * f * np.array(t))
                for j in range(terms)
                for g in (np.cos, np.sin)
            ]
            base = [np.ones(len(t))] if mean else []
            chi = [gen.misfit(m, w, np.array(y)) for m in (base, base + waves)]
            power.append(float(1 - chi[1] / chi[0]))
        add("lomb_scargle_fast", [terms, mean, t, y, errors, freqs], power)


def rows_structure_function() -> None:
    """Add the rows of structure_function."""
    # Route O: the definition (Kozlowski 2016, Eq. 7 and 9) in mpmath.
    for seed, n, est in ((11, 18, "rms"), (12, 25, "abs"), (13, 14, "rms")):
        t = sorted(
            {
                float(v)
                for v in np.round(np.random.default_rng(seed).uniform(0, 20, n) * 4) / 4
            }
        )
        y = chance_list(seed + 50, len(t), -2, 2)
        s = [0.125 + (i % 3) / 8 for i in range(len(t))]
        edges = [0.1, 1.1, 3.1, 7.1, 25.1]
        out = []
        for k in range(len(edges) - 1):
            ds, ns = [], []
            for i in range(len(t)):
                for j in range(i + 1, len(t)):
                    if edges[k] <= abs(t[j] - t[i]) < edges[k + 1]:
                        ds.append(mp.mpf(y[j]) - mp.mpf(y[i]))
                        ns.append(mp.mpf(s[i]) ** 2 + mp.mpf(s[j]) ** 2)
            if not ds:
                out.append(0.0)
            elif est == "rms":
                out.append(float(sum(d * d for d in ds) / len(ds) - sum(ns) / len(ns)))
            else:
                a = sum(abs(d) for d in ds) / len(ds)
                out.append(float(mp.pi / 2 * a * a - sum(ns) / len(ns)))
        add("structure_function", [est, t, y, s, edges], out)


def rows_drw_log_likelihood() -> None:
    """Add the rows of drw_log_likelihood."""
    # Route O: the dense covariance matrix of tools/oracle/gen_drw.py in mpmath.
    for seed, n, sigma, tau, mean in (
        (21, 6, 0.75, 2.5, 0.5),
        (22, 9, 1.25, 0.5, -0.25),
        (23, 12, 0.5, 8.0, 1.0),
    ):
        t = sorted(
            {
                float(v)
                for v in np.round(np.random.default_rng(seed).uniform(0, 15, n) * 8) / 8
            }
        )
        y = chance_list(seed + 50, len(t), -2, 2)
        s = [0.125 + (i % 4) / 16 for i in range(len(t))]
        case = drwgen.Case(t, y, s, mp.mpf(mean), sigma, tau)
        add(
            "drw_log_likelihood",
            [t, y, s, mean, sigma, tau],
            float(drwgen.dense_ll(case)),
        )


def grid_times(seed: int, n: int, high: float, step: int) -> list[float]:
    """Give sorted distinct times, multiples of 1/step, exact in f32."""
    r = np.random.default_rng(seed)
    return sorted({float(v) for v in np.round(r.uniform(0, high, n) * step) / step})


def rows_drw_fit_mean() -> None:
    """Add the rows of drw_fit_mean."""
    # Route O: the dense generalized least-squares mean of tools/oracle/gen_drw.py in mpmath.
    for seed, n, sigma, tau in (
        (31, 7, 0.75, 2.5),
        (32, 10, 1.25, 0.5),
        (33, 13, 0.5, 8.0),
    ):
        t = grid_times(seed, n, 15, 8)
        y = chance_list(seed + 50, len(t), -2, 2)
        s = [0.125 + (i % 4) / 16 for i in range(len(t))]
        case = drwgen.Case(t, y, s, mp.mpf(0), sigma, tau)
        mean, err = drwgen.dense_mean(case)
        case.mean = mean
        add(
            "drw_fit_mean",
            [t, y, s, sigma, tau],
            [float(mean), float(err), float(drwgen.dense_ll(case))],
        )


def rows_drw_simulate() -> None:
    """Add the rows of drw_simulate."""
    # Route O: SplitMix64 and Box-Muller written again in tools/oracle/gen_drw.py.
    for seed, n, mean, sigma, tau, rng_seed in (
        (41, 5, 1.5, 0.75, 2.5, 7),
        (42, 8, -0.5, 1.25, 0.5, 99),
        (43, 6, 0.25, 0.5, 8.0, 2026),
    ):
        t = grid_times(seed, n, 12, 8)
        s = [0.125 * (i % 3) for i in range(len(t))]
        case = drwgen.Case(t, [], s, mean, sigma, tau)
        add(
            "drw_simulate",
            [t, s, mean, sigma, tau, rng_seed],
            [float(v) for v in drwgen.simulate(case, rng_seed)],
        )


def rows_power_laws() -> None:
    """Add the rows of bending_power_law and broken_power_law."""
    # Route O: the closed forms of the spec in mpmath.
    for f, a, fb, lo, hi in (
        (0.25, 2.0, 0.5, 0.5, 2.5),
        (3.0, 0.75, 1.0, 1.0, 3.0),
        (0.0625, 1.5, 0.25, 0.0, 2.0),
    ):
        x = mp.mpf(f) / fb
        add(
            "bending_power_law",
            [f, a, fb, lo, hi],
            float(a * x ** (-lo) / (1 + x ** (hi - lo))),
        )
    for f, a, fb, lo, hi in (
        (0.25, 2.0, 0.5, 0.5, 2.5),
        (3.0, 0.75, 1.0, 1.0, 3.0),
        (0.5, 1.5, 0.5, 0.0, 2.0),
    ):
        x = mp.mpf(f) / fb
        add(
            "broken_power_law",
            [f, a, fb, lo, hi],
            float(a * x ** (-(lo if x <= 1 else hi))),
        )


def interp(t: list[float], y: list[float], x: mp.mpf) -> mp.mpf | None:  # pyright: ignore[reportInvalidTypeForm]
    """Give the linear interpolation of a series at x, or None outside its range."""
    if x < t[0] or x > t[-1]:
        return None
    if x == t[-1]:
        return mp.mpf(y[-1])
    k = max(i for i in range(len(t)) if t[i] <= x)
    w = (x - t[k]) / (mp.mpf(t[k + 1]) - t[k])
    return mp.mpf(y[k]) + (mp.mpf(y[k + 1]) - y[k]) * w


def pearson_pass(
    source: tuple[list[float], list[float]],
    query: tuple[list[float], list[float]],
    shift: float,
    min_pairs: int,
) -> tuple[mp.mpf, int] | None:  # pyright: ignore[reportInvalidTypeForm]
    """Give the Pearson coefficient and the pair count of one pass."""
    ts, ys = source
    pairs = []
    for tk, vk in zip(*query, strict=True):
        u = interp(ts, ys, mp.mpf(tk) + shift)
        if u is not None:
            pairs.append((u, mp.mpf(vk)))
    n = len(pairs)
    if n < min_pairs:
        return None
    mu = sum(u for u, _ in pairs) / n
    mv = sum(v for _, v in pairs) / n
    suu = sum((u - mu) ** 2 for u, _ in pairs)
    svv = sum((v - mv) ** 2 for _, v in pairs)
    suv = sum((u - mu) * (v - mv) for u, v in pairs)
    if suu <= 0 or svv <= 0:
        return None
    return suv / mp.sqrt(suu * svv), n


def rows_interpolated_cross_correlation() -> None:
    """Add the rows of interpolated_cross_correlation."""
    # Route O: the definition of docs/methods/lightcurve.md in mpmath.
    for seed, mode in ((51, "first"), (52, "second"), (53, "both")):
        ta = grid_times(seed, 14, 20, 4)
        tb = grid_times(seed + 10, 12, 20, 4)
        a = chance_list(seed + 20, len(ta), -2, 2)
        b = chance_list(seed + 30, len(tb), -2, 2)
        lags = [-2.0, 0.0, 1.25, 3.5, 40.0]
        rs, ns = [], []
        for lag in lags:
            p1 = pearson_pass((ta, a), (tb, b), -lag, 3)
            p2 = pearson_pass((tb, b), (ta, a), lag, 3)
            res = p1 if mode == "first" else p2
            if mode == "both":
                res = ((p1[0] + p2[0]) / 2, min(p1[1], p2[1])) if p1 and p2 else None
            rs.append(float(res[0]) if res else 0.0)
            ns.append(float(res[1]) if res else 0.0)
        add("interpolated_cross_correlation", [mode, ta, a, tb, b, lags, 3], rs + ns)


def rows_discrete_correlation() -> None:
    """Add the rows of discrete_correlation."""
    # Route O: the definition of docs/methods/lightcurve.md in mpmath.
    for seed in (61, 62, 63):
        ta = grid_times(seed, 12, 20, 4)
        tb = grid_times(seed + 10, 11, 20, 4)
        a = chance_list(seed + 20, len(ta), -2, 2)
        b = chance_list(seed + 30, len(tb), -2, 2)
        sa = [0.125 + (i % 3) / 16 for i in range(len(ta))]
        sb = [0.125 + (i % 2) / 8 for i in range(len(tb))]
        edges = [-25.0, -5.0, -1.0, 0.0, 2.0, 6.0, 25.0]

        def net(y: list[float], s: list[float]) -> tuple[mp.mpf, mp.mpf]:  # pyright: ignore[reportInvalidTypeForm]
            n = len(y)
            m = sum(mp.mpf(v) for v in y) / n
            var = sum((mp.mpf(v) - m) ** 2 for v in y) / n
            return m, mp.sqrt(var - sum(mp.mpf(v) ** 2 for v in s) / n)

        (abar, da), (bbar, db) = net(a, sa), net(b, sb)
        bins: list[list[mp.mpf]] = [[] for _ in range(len(edges) - 1)]  # pyright: ignore[reportInvalidTypeForm]
        for ti, ai in zip(ta, a, strict=True):
            for tj, bj in zip(tb, b, strict=True):
                lag = tj - ti
                for k in range(len(edges) - 1):
                    if edges[k] <= lag < edges[k + 1]:
                        bins[k].append(
                            (mp.mpf(ai) - abar) * (mp.mpf(bj) - bbar) / (da * db)
                        )
        cs, es, ns = [], [], []
        for u in bins:
            m = len(u)
            if m < 2:
                cs.append(0.0)
                es.append(0.0)
            else:
                mean = sum(u) / m
                cs.append(float(mean))
                es.append(
                    float(mp.sqrt(sum((v - mean) ** 2 for v in u) / (m * (m - 1))))
                )
            ns.append(float(m))
        add("discrete_correlation", [ta, a, sa, tb, b, sb, edges], cs + es + ns)


def rows_window_figures() -> None:
    """Add fresh windows and their exact-sum figures (spec/window_figures.yaml)."""
    for n, seed in ((7, 901), (19, 902), (41, 903)):
        w = chance_list(seed, n, 0.25, 1.75)
        values = [mp.mpf(v) for v in w]
        total = sum(values)
        gain = total / n
        bandwidth = n * sum(v * v for v in values) / total**2
        add("window_figures", [w], [float(gain), float(bandwidth)])


def main() -> None:
    """Make every group of rows and write the file."""
    rows_cosine_window()
    rows_kaiser()
    rows_dpss()
    rows_polar()
    rows_welch()
    rows_stft()
    rows_analytic_signal()
    rows_lomb_scargle()
    rows_false_alarm_probability()
    rows_tone()
    rows_drw()
    rows_cross()
    rows_multitaper()
    rows_lomb_scargle_fast()
    rows_structure_function()
    rows_drw_log_likelihood()
    rows_drw_fit_mean()
    rows_drw_simulate()
    rows_power_laws()
    rows_interpolated_cross_correlation()
    rows_discrete_correlation()
    rows_window_figures()
    version = f"{mp.__version__} upstream scipy {scipy.__version__}"
    today = dt.datetime.now(tz=dt.UTC).date()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {version}"
    lines = [head, "# function, inputs..., oracle, upstream"]
    lines += ["\t".join([n, *a, o, u]) for n, a, o, u in ROWS]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

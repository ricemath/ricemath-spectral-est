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

import mpmath as mp
import numpy as np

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
load("gen_cross")
load("gen_drw")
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


def add(name: str, args: list[float], oracle: object, upstream: object = None) -> None:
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
    for n, size, hop in ((37, 9, 5), (64, 16, 16)):
        x = gen.signal_of(n, 3 * n + 2)
        w = windows.hann(size, sym=False)
        out = [np.fft.rfft(w * x[s : s + size]) for s in range(0, n - size + 1, hop)]
        flat = [p for f in out for v in f for p in (v.real, v.imag)]
        add("stft", [size, hop, x], flat)


def rows_analytic_signal() -> None:
    """Add the rows of analytic_signal."""
    # analytic_signal: scipy.signal.hilbert at even, odd, power of two and other lengths.
    for n in (3, 10, 31, 64):
        x = gen.signal_of(n, 9 * n + 1)
        h = signal.hilbert(np.array(x))
        flat = [p for v in h for p in (v.real, v.imag)]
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


def cov(x: float, s: float, tau: float) -> mp.mpf:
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
    version = f"{mp.__version__} upstream scipy {scipy.__version__}"
    today = dt.datetime.now(tz=dt.UTC).date()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {version}"
    lines = [head, "# function, inputs..., oracle, upstream"]
    lines += ["\t".join([n, *a, o, u]) for n, a, o, u in ROWS]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

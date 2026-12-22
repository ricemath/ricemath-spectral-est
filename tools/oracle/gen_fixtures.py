"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator calls scipy.signal for windows, Welch and the analytic signal, and uses numpy
least squares for Lomb-Scargle. The multitaper rows follow the formulas of Thomson with the
scipy tapers.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import math
import platform
import random
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy import signal
from scipy.signal import windows

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 40
NAMES = {
    "rectangular": "boxcar",
    "hann": "hann",
    "hamming": "hamming",
    "blackman": "blackman",
    "blackman_harris": "blackmanharris",
    "flat_top": "flattop",
}


def signal_of(n: int, seed: int) -> list[float]:
    """Give a sum of two tones and noise, exact in f32."""
    chance = random.Random(seed)
    return [
        round(64 * (math.cos(0.7 * i) + 0.5 * math.sin(2.1 * i) + chance.uniform(-1, 1))) / 64
        for i in range(n)
    ]


def tapers() -> None:
    """Rows of the windows: name or parameters, form, length. Values of scipy.signal.windows."""
    for n in (1, 2, 5, 8, 33):
        for name, theirs in NAMES.items():
            for form, sym in (("symmetric", True), ("periodic", False)):
                w = getattr(windows, theirs)(n, sym=sym)
                row("cosine_window", [name, form, n], [float(v) for v in w], scale="1.0")
        for beta in (0.0, 5.0, 14.0):
            w = windows.kaiser(n, beta)
            row("kaiser", [beta, n], [float(v) for v in w], scale="1.0")
    for n, half, count in ((16, 2.5, 4), (33, 4.0, 7), (64, 3.0, 5)):
        w, ratios = windows.dpss(n, half, count, return_ratios=True)
        row("dpss", [n, half, count], [float(v) for t in w for v in t], scale="1.0")
        row("dpss_ratios", [n, half, count], [float(v) for v in ratios], scale="1.0")


def spectra() -> None:
    """Rows of welch: rate, length, overlap, window, detrend, scaling, data; frequencies, power."""
    for n, segment, overlap in ((16, 16, 0), (17, 17, 0), (64, 16, 8), (70, 20, 5)):
        x = np.array(signal_of(n, n))
        for name in ("hann", "rectangular"):
            for detrend in ("none", "constant"):
                for scaling in ("density", "spectrum"):
                    f, p = signal.welch(
                        x,
                        fs=8.0,
                        window=NAMES[name],
                        nperseg=segment,
                        noverlap=overlap,
                        detrend=False if detrend == "none" else detrend,
                        scaling=scaling,
                    )
                    value = [float(v) for v in [*f, *p]]
                    args = [8.0, segment, overlap, name, detrend, scaling, [float(v) for v in x]]
                    row("welch", args, value, scale=repr(max(value)))


def frames() -> None:
    """Rows of stft (window periodic Hann, no padding, no factor) and of analytic_signal."""
    for n, size, hop in ((32, 8, 4), (40, 10, 3)):
        x = signal_of(n, 7 * n)
        w = windows.hann(size, sym=False)
        out = [np.fft.rfft(w * x[s : s + size]) for s in range(0, n - size + 1, hop)]
        value = [float(p) for f in out for v in f for p in (v.real, v.imag)]
        row("stft", [size, hop, x], value, scale=repr(float(size)))
    for n in (1, 2, 9, 16):
        x = signal_of(n, 3 * n)
        value = [float(p) for v in signal.hilbert(np.array(x)) for p in (v.real, v.imag)]
        row("analytic_signal", [x], value, scale=repr(float(n)))


def multitaper() -> None:
    """Rows: rate, half bandwidth, tapers, samples. Thomson 1982: two-sided density for f >= 0."""
    rate = 4.0
    for n, half, count in ((32, 2.5, 4), (65, 4.0, 7)):
        x = np.array(signal_of(n, 11 * n))
        tapers_, ratios = windows.dpss(n, half, count, return_ratios=True)
        inner = np.fft.rfft(tapers_ * x, axis=1)
        single = np.abs(inner) ** 2 / rate
        args = [rate, half, count, [float(v) for v in x]]
        mean = single.mean(axis=0)
        row("multitaper", args, [float(v) for v in mean], scale=repr(float(mean.max())))
        noise = float(np.mean(x**2)) / rate
        s = single[:2].mean(axis=0)
        lam = ratios[:, None]
        for _ in range(2000):
            weight = lam * s**2 / (lam * s + (1 - lam) * noise) ** 2
            s = (weight * single).sum(axis=0) / weight.sum(axis=0)
        row("multitaper_adaptive", args, [float(v) for v in s], scale=repr(float(s.max())))
        flat = tapers_.sum(axis=1)[:, None]
        line = (flat * inner).sum(axis=0) / (flat**2).sum()
        rest = (np.abs(inner - line * flat) ** 2).sum(axis=0)
        test = (count - 1) * np.abs(line) ** 2 * (flat**2).sum() / rest
        row("multitaper_f_test", args, [float(v) for v in test], scale=repr(float(test.max())))


def uneven() -> None:
    """Rows of lomb_scargle: terms, mean fitted (1 or 0), times, values, std_dev, frequencies.

    The power is 1 - chi^2(model) / chi^2(no wave), from a weighted least-squares fit.
    """
    chance = random.Random(5)
    t = sorted(chance.randint(0, 40 * 64) / 64 for _ in range(30))
    y = [round(64 * (3 + math.sin(1.3 * v) + chance.gauss(0, 0.3))) / 64 for v in t]
    for errors in ([0.5] * 30, [chance.randint(16, 64) / 64 for _ in t]):
        w = 1 / np.array(errors)
        for terms in (1, 2):
            for mean in (0, 1):
                freqs = [0.0625, 0.125, 0.203125, 0.21875, 0.40625, 0.75]
                power = []
                for f in freqs:
                    waves = [
                        g(2 * np.pi * (j + 1) * f * np.array(t))
                        for j in range(terms)
                        for g in (np.cos, np.sin)
                    ]
                    base = [np.ones(len(t))] if mean else []
                    chi = [misfit(m, w, np.array(y)) for m in (base, base + waves)]
                    power.append(float(1 - chi[1] / chi[0]))
                row("lomb_scargle", [terms, mean, t, y, errors, freqs], power, scale="1.0")


def misfit(model: list[np.ndarray], w: np.ndarray, y: np.ndarray) -> float:
    """Give the weighted sum of squares after the best fit of the columns."""
    rest = w * y
    if model:
        a = np.array(model).T * w[:, None]
        rest = rest - a @ np.linalg.lstsq(a, rest, rcond=None)[0]
    return float(rest @ rest)


def tones() -> None:
    """Rows of tone: length, amplitude, phase in turns; the frequency in cycles per sample.

    The signal is amplitude e^(2 pi i (frequency n + phase)); the test makes it.
    """
    for n in (64, 257, 1024):
        for f in (0.0, 0.1234567, 0.31, 0.4999, -0.2718281828):
            row("tone", [n, 1.5, 0.15], f, scale="1.0")


def polar() -> None:
    """Rows of polar: re, im, var re, var im, covariance; amplitude, u, phase, u."""
    for re, im in ((3.0, 4.0), (-2.0, 0.5), (0.0, -7.0), (-1.5, -1.5)):
        for a, b, c in ((0.25, 0.25, 0.0), (0.5, 0.125, 0.125), (0.0, 0.0625, 0.0)):
            size = mp.sqrt(mp.mpf(re) ** 2 + mp.mpf(im) ** 2)
            spreads = []
            for f in (lambda x, y: mp.sqrt(x * x + y * y), lambda x, y: mp.arg(mp.mpc(x, y))):
                dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
                spreads.append(float(mp.sqrt(a * dx**2 + b * dy**2 + 2 * c * dx * dy)))
            value = [float(size), spreads[0], float(mp.arg(mp.mpc(re, im))), spreads[1]]
            row("polar", [re, im, a, b, c], value)


GROUPS = (tapers, spectra, frames, multitaper, uneven, tones, polar)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    made_with += f", numpy {np.__version__}, scipy {scipy.__version__}"
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

"""Write tests/fixtures/cross.tsv and update its MANIFEST line: python3 -I tools/oracle/gen_cross.py.

Rows for the cross spectrum, the coherence and the two transfer estimates of two real signals.
Every value is a direct sum in mpmath (40 digits) from the definitions: the segment transform is
X_k = sum_j w_j (x_j - mean) exp(-2 pi i j k / n), Pxy = mean(conj(X) Y) * side / denominator.
The generator shares no code with the crate and calls neither numpy nor scipy.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon, list items
by a comma, and the real and imaginary lists of a value by a vertical bar.
Run gen_fixtures.py first: it rewrites the MANIFEST, and this script adds its own lines to it.
"""

import hashlib
import random
from pathlib import Path

import mpmath as mp

mp.mp.dps = 40
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "cross.tsv"
ROWS: list[str] = []


def window(kind: str, n: int) -> list:
    """Periodic Hann or rectangular window from its definition."""
    if kind == "rectangular":
        return [mp.mpf(1)] * n
    return [mp.mpf(1) / 2 - mp.cos(2 * mp.pi * j / n) / 2 for j in range(n)]


def spectra(x, y, rate, n, overlap, kind, detrend, scaling):
    """The sums over segments: lists of (Pxx, Pyy, Pxy) per bin, as mpmath values."""
    w = window(kind, n)
    hop = n - overlap
    count = (len(x) - n) // hop + 1
    den = rate * sum(v * v for v in w) if scaling == "density" else sum(w) ** 2
    out = []
    for k in range(n // 2 + 1):
        side = 1 if k == 0 or (n % 2 == 0 and k == n // 2) else 2
        sxx = syy = mp.mpf(0)
        sxy = mp.mpc(0)
        for s in range(count):
            a = [mp.mpf(v) for v in x[s * hop : s * hop + n]]
            b = [mp.mpf(v) for v in y[s * hop : s * hop + n]]
            if detrend == "constant":
                ma, mb = sum(a) / n, sum(b) / n
                a = [v - ma for v in a]
                b = [v - mb for v in b]
            tx = sum(w[j] * a[j] * mp.expjpi(-mp.mpf(2) * j * k / n) for j in range(n))
            ty = sum(w[j] * b[j] * mp.expjpi(-mp.mpf(2) * j * k / n) for j in range(n))
            sxx += abs(tx) ** 2
            syy += abs(ty) ** 2
            sxy += mp.conj(tx) * ty
        f = side / (count * den)
        out.append((sxx * f, syy * f, sxy * f, sxx, syy, sxy))
    return out


def text(values) -> str:
    """A list of numbers as items with commas, with 17 significant digits."""
    return ",".join(mp.nstr(v, 17) for v in values)


def row(name, args, value, scale) -> None:
    """Append one row."""
    ROWS.append("\t".join([name, ";".join(args), "", value, scale]))


def main() -> None:
    """Make the rows and write the file and the MANIFEST line."""
    rng = random.Random(20261224)
    for n, length, overlap in ((16, 64, 8), (12, 50, 0), (9, 40, 3)):
        x = [round(rng.uniform(-2, 2), 6) for _ in range(length)]
        y = [round(0.7 * x[i] + rng.uniform(-1, 1) + (0.3 * x[i - 1] if i else 0), 6) for i in range(length)]
        for kind in ("hann", "rectangular"):
            for detrend in ("none", "constant"):
                for scaling in ("density", "spectrum"):
                    rate = mp.mpf(8)
                    r = spectra(x, y, rate, n, overlap, kind, detrend, scaling)
                    args = ["8.0", str(n), str(overlap), kind, detrend, scaling,
                            ",".join(repr(v) for v in x), ",".join(repr(v) for v in y)]
                    peak = max(abs(v[2]) for v in r)
                    scale = mp.nstr(max(peak, mp.mpf(10) ** -30), 17)
                    row("cross", args, text([v[2].real for v in r]) + "|" + text([v[2].imag for v in r]), scale)
                    tiny = mp.mpf(10) ** -25 * max(max(v[3] for v in r), max(v[4] for v in r))
                    # A bin with no power has no defined ratio: the value is 0, as in the crate.
                    zero = [v[3] <= tiny or v[4] <= tiny for v in r]
                    row("coherence", args, text([0 if z else abs(v[5]) ** 2 / (v[3] * v[4])
                                                 for v, z in zip(r, zero)]), "1.0")
                    h1 = [0 * mp.mpc(1) if z else v[5] / v[3] for v, z in zip(r, zero)]
                    h2 = [0 * mp.mpc(1) if z else v[4] / mp.conj(v[5]) for v, z in zip(r, zero)]
                    row("h1", args, text([v.real for v in h1]) + "|" + text([v.imag for v in h1]),
                        mp.nstr(max(abs(v) for v in h1), 17))
                    row("h2", args, text([v.real for v in h2]) + "|" + text([v.imag for v in h2]),
                        mp.nstr(max(abs(v) for v in h2), 17))
    head = ["# generator: tools/oracle/gen_cross.py (mpmath " + mp.__version__ + ")",
            "function\targs\terror\tvalue\tscale"]
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    manifest = OUT.parent / "MANIFEST"
    kept = [ln for ln in manifest.read_text(encoding="utf-8").splitlines()
            if "cross.tsv" not in ln and "gen_cross.py" not in ln]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        kept.append(f"{digest} {count} {path.relative_to(ROOT)}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

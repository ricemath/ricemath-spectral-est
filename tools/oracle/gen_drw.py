"""Write tests/fixtures/drw.tsv and its MANIFEST line: python3 -I tools/oracle/gen_drw.py.

Rows for the damped random walk. The likelihood is the dense form
-(n ln(2 pi) + ln det C + z^T C^-1 z) / 2 with C_ij = sigma^2 exp(-|t_i - t_j| / tau) + s_i^2 (i = j),
and the mean is the generalized least-squares mean 1^T C^-1 y / 1^T C^-1 1, both in mpmath (40
digits). The simulation rows follow the generator of the definition (SplitMix64 and Box-Muller)
written here again in integer and mpmath arithmetic. The generator shares no code with the crate.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon, list items
by a comma. Run gen_fixtures.py first: it rewrites the MANIFEST, and this script adds its lines.
"""

import hashlib
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "drw.tsv"
ROWS: list[str] = []
MASK = (1 << 64) - 1


def text(values: list) -> str:
    """List items as shortest round-trip decimal text of the double."""
    return ",".join(repr(float(v)) for v in values)


def num(v) -> str:
    """One mpmath value as text with 25 significant digits."""
    return mp.nstr(v, 25)


def row(function: str, args: list[str], value: str, scale) -> None:
    """Add one row."""
    ROWS.append("\t".join([function, ";".join(args), "", value, num(scale)]))


def covariance_matrix(t, s, sigma, tau):
    """The dense covariance matrix of the samples."""
    n = len(t)
    c = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            c[i, j] = mp.mpf(sigma) ** 2 * mp.exp(-abs(mp.mpf(t[i]) - mp.mpf(t[j])) / mp.mpf(tau))
        c[i, i] += mp.mpf(s[i]) ** 2
    return c


def dense_ll(t, y, s, mean, sigma, tau):
    """The dense log-likelihood."""
    c = covariance_matrix(t, s, sigma, tau)
    z = mp.matrix([mp.mpf(v) - mp.mpf(mean) for v in y])
    quad = (z.T * mp.lu_solve(c, z))[0]
    n = len(t)
    return -(n * mp.log(2 * mp.pi) + mp.log(mp.det(c)) + quad) / 2


def dense_mean(t, y, s, sigma, tau):
    """The dense generalized least-squares mean and its standard error."""
    c = covariance_matrix(t, s, sigma, tau)
    ones = mp.matrix([1] * len(t))
    yv = mp.matrix([mp.mpf(v) for v in y])
    a = (ones.T * mp.lu_solve(c, ones))[0]
    b = (ones.T * mp.lu_solve(c, yv))[0]
    return b / a, 1 / mp.sqrt(a)


def splitmix(seed: int, count: int) -> list[int]:
    """The first `count` values of the generator of the definition."""
    state, out = seed, []
    for _ in range(count):
        state = (state + 0x9E3779B97F4A7C15) & MASK
        z = state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        out.append(z ^ (z >> 31))
    return out


def normals(seed: int, count: int) -> list:
    """The first `count` normal numbers (Box-Muller, cosine value only)."""
    w = splitmix(seed, 2 * count)
    res = []
    for k in range(count):
        u1 = (mp.mpf((w[2 * k] >> 11) + 1)) / mp.mpf(2) ** 53
        u2 = mp.mpf(w[2 * k + 1] >> 11) / mp.mpf(2) ** 53
        res.append(mp.sqrt(-2 * mp.log(u1)) * mp.cos(2 * mp.pi * u2))
    return res


def simulate(t, s, mean, sigma, tau, seed):
    """The exact simulation step of the definition."""
    g = normals(seed, 2 * len(t))
    out, q = [], mp.mpf(0)
    for i in range(len(t)):
        gi, ei = g[2 * i], g[2 * i + 1]
        if i == 0:
            q = mp.mpf(sigma) * gi
        else:
            r = mp.exp(-(mp.mpf(t[i]) - mp.mpf(t[i - 1])) / mp.mpf(tau))
            q = r * q + mp.mpf(sigma) * mp.sqrt(1 - r * r) * gi
        out.append(mp.mpf(mean) + q + mp.mpf(s[i]) * ei)
    return out


def times(n: int, step: float, shift: float) -> list[float]:
    """Uneven times from a fixed formula."""
    return [float(i * step + shift * mp.sin(1.7 * i + 0.3)) for i in range(n)]


def main() -> None:
    """Write all rows."""
    cases = [
        (1, 0.5, 1.0, 3.0),
        (2, 0.8, 1.5, 2.0),
        (5, 1.0, 0.4, 5.0),
        (8, 0.7, 0.3, 1.2),
        (12, 1.3, 0.6, 20.0),
        (12, 0.2, 0.05, 0.5),
    ]
    for n, step, shift, tau in cases:
        t = times(n, step, shift)
        y = [float(mp.sin(2.3 * i) + 0.1 * i) for i in range(n)]
        for noisy in (True, False):
            s = [float(0.1 + 0.05 * (i % 3)) for i in range(n)] if noisy else [0.0]
            sfull = s if len(s) == n else s * n
            sigma = 0.9
            args = [text(t), text(y), text(s), "0.25", repr(sigma), repr(tau)]
            ll = dense_ll(t, y, sfull, 0.25, sigma, tau)
            row("log_likelihood", args, num(ll), abs(ll))
            mean, err = dense_mean(t, y, sfull, sigma, tau)
            ll2 = dense_ll(t, y, sfull, mean, sigma, tau)
            row("fit_mean", [text(t), text(y), text(s), repr(sigma), repr(tau)],
                ",".join([num(mean), num(err), num(ll2)]), max(abs(mean), err, abs(ll2)))
    for lag in (0.0, 1e-9, 0.3, 2.0, 50.0):
        for sigma, tau in ((1.0, 4.0), (0.3, 0.7)):
            a = [repr(lag), repr(sigma), repr(tau)]
            cov = mp.mpf(sigma) ** 2 * mp.exp(-mp.mpf(lag) / tau)
            sf = mp.sqrt(2) * sigma * mp.sqrt(-mp.expm1(-mp.mpf(lag) / tau))
            pw = 4 * mp.mpf(sigma) ** 2 * tau / (1 + (2 * mp.pi * tau * lag) ** 2)
            row("covariance", a, num(cov), cov)
            row("structure_function", a, num(sf), sf if sf else 1)
            row("power", a, num(pw), pw)
    t = times(6, 0.9, 0.3)
    for seed in (0, 1, 12345):
        s = [0.1, 0.0, 0.2, 0.1, 0.0, 0.3]
        out = simulate(t, s, 2.0, 0.8, 3.0, seed)
        row("simulate", [text(t), text(s), "2.0", "0.8", "3.0", str(seed)], text(out),
            max(abs(v) for v in out))
    w = splitmix(0, 4)
    row("splitmix", ["0"], ",".join(str(v) for v in w), 1)
    head = [
        "# generator: tools/oracle/gen_drw.py (mpmath " + mp.__version__ + ")",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    manifest = OUT.parent / "MANIFEST"
    kept = [
        ln
        for ln in manifest.read_text(encoding="utf-8").splitlines()
        if "drw.tsv" not in ln and "gen_drw.py" not in ln
    ]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        kept.append(f"{digest} {count} {path.relative_to(ROOT)}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(40):
        main()

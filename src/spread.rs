//! Private non-uniform transform for the fast Lomb-Scargle method.
//!
//! It spreads weighted samples on a periodic grid with 12-point Lagrange weights and then
//! applies a radix-2 FFT. It does not use any other library.

use crate::{Error, Float};
use core::f64::consts::TAU;

/// Nodes of the Lagrange spreading kernel.
const NODES: usize = 12;
/// Nodes to the left of the sample position (the nodes are `floor(x) - 5 ..= floor(x) + 6`).
const LEFT: usize = 5;
/// The grid has at least this many points for each output frequency.
pub(crate) const OVERSAMPLE: usize = 32;

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

fn add(v: &mut [f64], i: usize, x: f64) {
    if let Some(p) = v.get_mut(i) {
        *p += x;
    }
}

fn put(v: &mut [f64], i: usize, x: f64) {
    if let Some(p) = v.get_mut(i) {
        *p = x;
    }
}

/// The grid length for `count` output frequencies: a power of two, at least `OVERSAMPLE * count`.
pub(crate) fn grid_len(count: usize) -> Result<usize, Error> {
    count
        .checked_mul(OVERSAMPLE)
        .and_then(usize::checked_next_power_of_two)
        .map(|m| m.max(64))
        .ok_or(Error::Overflow {
            function: "lomb_scargle_fast",
        })
}

/// The integer part, with the same saturation as a float-to-integer conversion.
fn index(x: f64) -> usize {
    let bits = x.to_bits();
    let exponent = u32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    if x.is_nan() || x.is_sign_negative() || exponent < 1023 {
        return 0;
    }
    let power = exponent - 1023;
    if power >= usize::BITS {
        return usize::MAX;
    }
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    let integer = if power < 52 {
        significand >> (52 - power)
    } else {
        significand << (power - 52)
    };
    usize::try_from(integer).unwrap_or(usize::MAX)
}

fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

/// In-place FFT with the positive exponent. Both slices have the same power-of-two length.
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len().min(im.len());
    if !n.is_power_of_two() {
        return;
    }
    let mut j = 0_usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        for k in 0..half {
            let (s, c) = libm::sincos(TAU * real(k) / real(len));
            let mut start = k;
            while start < n {
                let b = start + half;
                let (xr, xi) = (at(re, b), at(im, b));
                let tr = xr * c - xi * s;
                let ti = xr * s + xi * c;
                let (ar, ai) = (at(re, start), at(im, start));
                put(re, b, ar - tr);
                put(im, b, ai - ti);
                put(re, start, ar + tr);
                put(im, start, ai + ti);
                start += len;
            }
        }
        len *= 2;
    }
}

/// The 12 Lagrange weights for the fraction `f` (0 <= f < 1) after the node `floor(x)`.
fn kernel(f: f64) -> [f64; NODES] {
    let mut w = [0.0; NODES];
    for (i, wi) in w.iter_mut().enumerate() {
        let mut v = 1.0;
        for q in 0..NODES {
            if q != i {
                v *= (f + real(LEFT) - real(q)) / (real(i) - real(q));
            }
        }
        *wi = v;
    }
    w
}

/// Sums `Z_k = sum_j c_j exp(2 pi i (g0 + k dg) t_j)` for `k` below the length of `out`.
///
/// `coeff(j)` is the real coefficient `c_j`. `t0` is the smallest time. The grid slices are
/// workspace of equal power-of-two length `m` with `m >= OVERSAMPLE * k`.
pub(crate) fn transform<T: Float>(
    t: &[T],
    t0: f64,
    coeff: impl Fn(usize) -> f64,
    (g0, dg): (f64, f64),
    grid: (&mut [f64], &mut [f64]),
    out: (&mut [f64], &mut [f64]),
) {
    let (gre, gim) = grid;
    let len = gre.len();
    let m = real(len);
    gre.fill(0.0);
    gim.fill(0.0);
    for (j, tj) in t.iter().enumerate() {
        let tau = tj.to_f64() - t0;
        let (s, c) = libm::sincos(TAU * g0 * tau);
        let cj = coeff(j);
        let v = dg * tau;
        let x = (v - libm::floor(v)) * m;
        let base = libm::floor(x);
        let w = kernel(x - base);
        let n0 = index(base) + len - LEFT;
        for (i, wi) in w.iter().enumerate() {
            let at_node = (n0 + i) % len;
            add(gre, at_node, wi * cj * c);
            add(gim, at_node, wi * cj * s);
        }
    }
    fft(gre, gim);
    let (ore, oim) = out;
    for (k, (a, b)) in ore.iter_mut().zip(oim.iter_mut()).enumerate() {
        let (s, c) = libm::sincos(TAU * (g0 + real(k) * dg) * t0);
        let (zr, zi) = (at(gre, k), at(gim, k));
        *a = zr * c - zi * s;
        *b = zr * s + zi * c;
    }
}

#[cfg(test)]
mod tests {
    use super::index;

    #[test]
    fn grid_indices_keep_the_integer_part() {
        for n in 0_u32..65_536 {
            let expected = usize::try_from(n).unwrap();
            assert_eq!(index(f64::from(n)), expected);
            assert_eq!(index(f64::from(n) + 0.5), expected);
        }
        for n in [u32::MAX / 2, u32::MAX - 1, u32::MAX] {
            let expected = usize::try_from(n).unwrap();
            assert_eq!(index(f64::from(n)), expected);
            assert_eq!(index(f64::from(n) + 0.5), expected);
        }
        assert_eq!(index(f64::MIN_POSITIVE), 0);
        assert_eq!(index(-1.0), 0);
        assert_eq!(index(-0.0), 0);
        assert_eq!(index(f64::NAN), 0);
        assert_eq!(index(f64::NEG_INFINITY), 0);
        assert_eq!(index(f64::INFINITY), usize::MAX);
        assert_eq!(index(f64::MAX), usize::MAX);
        assert_eq!(
            index(2.0_f64.powi(63)),
            usize::try_from(1_u64 << 63).unwrap_or(usize::MAX)
        );
    }
}

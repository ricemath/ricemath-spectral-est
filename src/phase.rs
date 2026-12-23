//! A table of `sin` and `cos` of `2 pi r / n` for `r = 0 .. n`, kept in the scratch of the caller.
//!
//! A value of the table has the same bits as a direct call: only the position `r = k j mod n`
//! matters. Each `f64` value is stored as `parts::<T>()` values of type `T`, so a `f32`
//! scratch keeps all 53 bits.

use crate::Float;

/// The number of `T` values that hold one `f64` without a change of bits.
pub(crate) fn parts<T>() -> usize {
    if size_of::<T>() >= size_of::<f64>() {
        1
    } else {
        3
    }
}

/// The position `k j mod n` as an integer. A size that does not fit in 32 bits counts as 1.
pub(crate) fn reduce(k: usize, j: usize, n: usize) -> usize {
    let product =
        u64::from(u32::try_from(k).unwrap_or(0)) * u64::from(u32::try_from(j).unwrap_or(0));
    let size = u64::from(u32::try_from(n).unwrap_or(1));
    usize::try_from(product % size).unwrap_or(0)
}

/// `(sin, cos)` of `2 pi r / n`, with exact values at the quadrants.
pub(crate) fn exact(r: usize, n: usize) -> (f64, f64) {
    let r = u64::from(u32::try_from(r).unwrap_or(0));
    let size = u64::from(u32::try_from(n).unwrap_or(1));
    if r == 0 {
        return (0.0, 1.0);
    }
    if 2 * r == size {
        return (0.0, -1.0);
    }
    if 4 * r == size {
        return (1.0, 0.0);
    }
    if 4 * r == 3 * size {
        return (-1.0, 0.0);
    }
    let position = f64::from(u32::try_from(r).unwrap_or(0));
    let total = f64::from(u32::try_from(n).unwrap_or(1));
    libm::sincos(core::f64::consts::TAU * position / total)
}

/// Splits `x` into three `T` values whose sum in `f64` is `x`. For `f64` only the first is used.
pub(crate) fn split<T: Float>(x: f64) -> [T; 3] {
    let a = T::from_f64(x);
    let rest = x - a.to_f64();
    let b = T::from_f64(rest);
    let c = T::from_f64(rest - b.to_f64());
    [a, b, c]
}

/// The inverse of [`split`]; `count` is `parts::<T>()`.
pub(crate) fn join<T: Float>(p: &[T; 3], count: usize) -> f64 {
    if count == 1 {
        p[0].to_f64()
    } else {
        p[0].to_f64() + p[1].to_f64() + p[2].to_f64()
    }
}

/// Fills a table of `2 * parts * n` values.
pub(crate) fn fill<T: Float>(table: &mut [T], n: usize) {
    let count = parts::<T>();
    for (r, entry) in table.chunks_exact_mut(2 * count).enumerate().take(n) {
        let (sin, cos) = exact(r, n);
        let (head, tail) = entry.split_at_mut(count);
        for (slot, v) in head.iter_mut().zip(split::<T>(sin)) {
            *slot = v;
        }
        for (slot, v) in tail.iter_mut().zip(split::<T>(cos)) {
            *slot = v;
        }
    }
}

/// Reads `(sin, cos)` for the position `r` from a table made by [`fill`].
pub(crate) fn lookup<T: Float>(table: &[T], r: usize) -> (f64, f64) {
    let count = parts::<T>();
    let zero = [T::ZERO; 3];
    let mut sin = zero;
    let mut cos = zero;
    if let Some(entry) = table.get(2 * count * r..2 * count * (r + 1)) {
        let (head, tail) = entry.split_at(count);
        for (slot, v) in sin.iter_mut().zip(head) {
            *slot = *v;
        }
        for (slot, v) in cos.iter_mut().zip(tail) {
            *slot = *v;
        }
    }
    (join(&sin, count), join(&cos, count))
}

/// The length of the table for a size `n`, or `None` when it does not fit.
pub(crate) fn table_len<T>(n: usize) -> Option<usize> {
    n.checked_mul(2)?.checked_mul(parts::<T>())
}

#[cfg(test)]
mod tests {
    use super::{exact, fill, lookup, parts, reduce, table_len};

    /// A copy of the earlier direct computation of the sine and cosine.
    fn old(k: usize, j: usize, n: usize) -> (f64, f64) {
        let product = (k as u64) * (j as u64);
        let size = n as u64;
        let r = product % size;
        if r == 0 {
            return (0.0, 1.0);
        }
        if 2 * r == size {
            return (0.0, -1.0);
        }
        if 4 * r == size {
            return (1.0, 0.0);
        }
        if 4 * r == 3 * size {
            return (-1.0, 0.0);
        }
        libm::sincos(core::f64::consts::TAU * (r as f64) / (n as f64))
    }

    fn same<T: crate::Float>(n: usize) {
        let mut storage = [T::ZERO; 6144];
        let table = storage.get_mut(..table_len::<T>(n).unwrap()).unwrap();
        fill(table, n);
        for k in [0, 1, 2, n / 3, n / 2, n - 1] {
            for j in 0..n {
                let (s, c) = lookup(table, reduce(k, j, n));
                let (so, co) = old(k, j, n);
                assert_eq!((s.to_bits(), c.to_bits()), (so.to_bits(), co.to_bits()));
            }
        }
        assert_eq!(exact(0, n), (0.0, 1.0));
    }

    #[test]
    fn table_has_the_bits_of_the_direct_calls() {
        for n in [255, 256, 1024] {
            same::<f64>(n);
            same::<f32>(n);
        }
        assert_eq!((parts::<f32>(), parts::<f64>()), (3, 1));
    }
}

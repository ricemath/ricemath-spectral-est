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

/// `v` as `f64`; exact up to 2^53, and a size beyond 32 bits keeps its high part.
fn to_f64(v: u64) -> f64 {
    let high = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// The position `k j mod n` as an integer. The product is exact for any `usize` size.
/// A size of 0 gives position 0.
pub(crate) fn reduce(k: usize, j: usize, n: usize) -> usize {
    let size = u128::try_from(n).unwrap_or(1);
    if size == 0 {
        return 0;
    }
    let product = u128::try_from(k).unwrap_or(0) * u128::try_from(j).unwrap_or(0);
    usize::try_from(product % size).unwrap_or(0)
}

/// The next position: `(r + step) mod n` for `r` and `step` below `n`, without a division.
pub(crate) fn advance(r: usize, step: usize, n: usize) -> usize {
    match r.checked_add(step) {
        Some(v) if v < n => v,
        Some(v) => v - n,
        None => r.wrapping_add(step).wrapping_sub(n),
    }
}

/// `(sin, cos)` of `2 pi r / n`, with exact values at the quadrants.
pub(crate) fn exact(r: usize, n: usize) -> (f64, f64) {
    let r = u64::try_from(r).unwrap_or(0);
    let size = u64::try_from(n).unwrap_or(1).max(1);
    if r == 0 {
        return (0.0, 1.0);
    }
    let r2 = u128::from(r) * 2;
    let r4 = u128::from(r) * 4;
    let size = u128::from(size);
    if r2 == size {
        return (0.0, -1.0);
    }
    if r4 == size {
        return (1.0, 0.0);
    }
    if r4 == 3 * size {
        return (-1.0, 0.0);
    }
    let total = u64::try_from(size).unwrap_or(1);
    libm::sincos(core::f64::consts::TAU * to_f64(r) / to_f64(total))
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
        libm::sincos(core::f64::consts::TAU * super::to_f64(r) / super::to_f64(size))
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
    #[cfg(target_pointer_width = "64")]
    fn a_size_beyond_32_bits_is_not_counted_as_1() {
        let n = (1_usize << 40) + 3;
        assert_eq!(reduce(1 << 20, 1 << 21, n), (1_usize << 41) % n);
        assert_eq!(reduce(n - 1, n - 1, n), 1);
        assert_eq!(reduce(5, 7, 0), 0);
        let (s, c) = exact(n / 4, n);
        assert!(s > 0.99 && c.abs() < 1e-9);
    }

    #[test]
    fn a_size_near_the_largest_32_bit_value_is_reduced() {
        // Given a size of 2^32 - 5, which fits in every usize, when the product is reduced,
        // then the square of n - 1 is reduced mod n, and small products are unchanged.
        let n = u32::MAX as usize - 4;
        assert_eq!(reduce(n - 1, n - 1, n), 1);
        assert_eq!(reduce(5, 7, n), 35 % n);
        assert_eq!(reduce(0, n - 1, n), 0);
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

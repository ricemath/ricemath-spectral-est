//! Private Fourier kernels. Radix two uses butterflies; other lengths use a direct sum.
use crate::{Complex, Error, Float};

pub(crate) fn overflow() -> Error {
    Error::Overflow { function: "frames" }
}

pub(crate) fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

pub(crate) fn finite<T: Float>(v: f64) -> Result<T, Error> {
    let v = T::from_f64(v);
    if v.is_finite() {
        Ok(v)
    } else {
        Err(overflow())
    }
}

pub(crate) fn complex<T: Float>(re: f64, im: f64) -> Result<Complex<T>, Error> {
    Ok(Complex::new(finite(re)?, finite(im)?))
}

pub(crate) fn phase(k: usize, j: usize, n: usize) -> (f64, f64) {
    let product =
        u64::from(u32::try_from(k).unwrap_or(0)) * u64::from(u32::try_from(j).unwrap_or(0));
    let n = u64::from(u32::try_from(n).unwrap_or(1));
    let r = product % n;
    if r == 0 {
        return (0.0, 1.0);
    }
    if 2 * r == n {
        return (0.0, -1.0);
    }
    if 4 * r == n {
        return (1.0, 0.0);
    }
    if 4 * r == 3 * n {
        return (-1.0, 0.0);
    }
    libm::sincos(
        core::f64::consts::TAU * real(usize::try_from(r).unwrap_or(0))
            / real(usize::try_from(n).unwrap_or(1)),
    )
}

fn direct<T: Float>(
    data: &mut [Complex<T>],
    work: &mut [Complex<T>],
    inverse: bool,
) -> Result<(), Error> {
    let n = data.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    let scale = if inverse { 1.0 / real(n) } else { 1.0 };
    for (k, out) in work.iter_mut().take(n).enumerate() {
        let mut re = 0.0;
        let mut im = 0.0;
        for (j, v) in data.iter().enumerate() {
            let (s, c) = phase(k, j, n);
            re += (v.re.to_f64() * c - sign * v.im.to_f64() * s) * scale;
            im += (v.im.to_f64() * c + sign * v.re.to_f64() * s) * scale;
        }
        *out = complex(re, im)?;
    }
    for (out, v) in data.iter_mut().zip(work.iter()) {
        *out = *v;
    }
    Ok(())
}

fn butterfly<T: Float>(data: &mut [Complex<T>], width: usize, inverse: bool) -> Result<(), Error> {
    let half = width / 2;
    for block in data.chunks_exact_mut(width) {
        let (left, right) = block.split_at_mut(half);
        for (j, (a, b)) in left.iter_mut().zip(right).enumerate() {
            let (s, c) = phase(1, j, width);
            let s = if inverse { s } else { -s };
            let re = b.re.to_f64() * c - b.im.to_f64() * s;
            let im = b.re.to_f64() * s + b.im.to_f64() * c;
            let ar = a.re.to_f64();
            let ai = a.im.to_f64();
            // Scale each inverse stage to avoid an unnecessary large intermediate.
            let scale = if inverse { 0.5 } else { 1.0 };
            *a = complex((ar + re) * scale, (ai + im) * scale)?;
            *b = complex((ar - re) * scale, (ai - im) * scale)?;
        }
    }
    Ok(())
}

pub(crate) fn transform<T: Float>(
    data: &mut [Complex<T>],
    work: &mut [Complex<T>],
    inverse: bool,
) -> Result<(), Error> {
    let n = data.len();
    if !n.is_power_of_two() {
        return direct(data, work, inverse);
    }
    let mut j = 0;
    for i in 1..n {
        let mut bit = n / 2;
        while j & bit != 0 {
            j ^= bit;
            bit /= 2;
        }
        j ^= bit;
        if i < j {
            data.swap(i, j);
        }
    }
    let mut width = 2;
    while width <= n {
        butterfly(data, width, inverse)?;
        if width == n {
            break;
        }
        width *= 2;
    }
    Ok(())
}

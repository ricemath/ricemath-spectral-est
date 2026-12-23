//! Whole-frame Fourier transforms and periodic analytic signals.
use crate::{Complex, Error, Float};

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn buffer(name: &'static str, needed: usize, found: usize) -> Result<(), Error> {
    if found < needed {
        Err(Error::Length {
            name,
            expected: needed,
            found,
        })
    } else {
        Ok(())
    }
}

fn prefix<T>(data: &mut [T], n: usize) -> Result<&mut [T], Error> {
    data.get_mut(..n).ok_or_else(overflow)
}

fn size(name: &'static str, n: usize) -> Result<(), Error> {
    if n == 0 || u32::try_from(n).is_err() {
        Err(invalid(name, "length must be in 1..=u32::MAX"))
    } else {
        Ok(())
    }
}

fn samples<T: Float>(name: &'static str, x: &[T]) -> Result<(), Error> {
    if x.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each value must be finite"))
    }
}

fn window_hop<T: Float>(window: &[T], hop: usize) -> Result<(), Error> {
    size("window", window.len())?;
    samples("window", window)?;
    if hop == 0 {
        return Err(invalid("hop", "must be positive"));
    }
    Ok(())
}

fn work_size(n: usize, factor: usize) -> Result<usize, Error> {
    n.checked_mul(factor).ok_or_else(overflow)
}

fn layout<T: Float>(
    x: &[T],
    window: &[T],
    hop: usize,
    out: usize,
    scratch: usize,
) -> Result<usize, Error> {
    window_hop(window, hop)?;
    buffer("x", window.len(), x.len())?;
    samples("x", x)?;
    let count = 1 + (x.len() - window.len()) / hop;
    buffer("out", work_size(count, window.len() / 2 + 1)?, out)?;
    buffer("scratch", work_size(window.len(), 2)?, scratch)?;
    Ok(count)
}

fn load_frame<T: Float>(x: &[T], window: &[T], data: &mut [Complex<T>]) -> Result<(), Error> {
    for ((out, x), w) in data.iter_mut().zip(x).zip(window) {
        *out = complex(x.to_f64() * w.to_f64(), 0.0)?;
    }
    Ok(())
}

/// Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.
///
/// Computes raw one-sided DFTs of real, windowed, whole frames.
///
/// Frames start at `0, hop, ...`. There is no padding or scale factor.
/// Returns the frame count. `out` holds frames in time order, each with
/// `window.len()/2 + 1` bins in frequency order. Unused output stays unchanged.
/// `scratch` needs `2 * window.len()` complex entries. Powers of two use an FFT;
/// other lengths use a direct Fourier sum.
///
/// # How it fits
/// Make the window with [`cosine_window`](fn@crate::cosine_window) or [`kaiser`](fn@crate::kaiser). Turn the frames back to samples with [`istft`](fn@crate::istft). For the variance of each bin, use [`stft_u`](fn@crate::stft_u). To read a bin as amplitude and phase, use [`polar`](fn@crate::polar). The method is the [short-time Fourier transform](https://en.wikipedia.org/wiki/Short-time_Fourier_transform).
///
/// # Errors
/// Names `window` for an empty, too large, or non-finite window, `hop` for zero,
/// and `x` for non-finite samples or fewer samples than one frame.
/// Short buffers name `out` or `scratch`. Input errors leave `out` unchanged.
/// An unrepresentable intermediate or result gives [`Error::Overflow`] and can leave partial output.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{stft, Complex};
/// let mut out = [Complex::ZERO; 2];
/// assert_eq!(stft(&[1.0, 3.0], &[1.0; 2], 2, &mut out, &mut [Complex::ZERO; 4])?, 1);
/// assert_eq!(out, [Complex::new(4.0, 0.0), Complex::new(-2.0, 0.0)]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
pub(crate) fn stft<T: Float>(
    x: &[T],
    window: &[T],
    hop: usize,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<usize, Error> {
    let count = layout(x, window, hop, out.len(), scratch.len())?;
    let n = window.len();
    let (data, work) = prefix(scratch, work_size(n, 2)?)?.split_at_mut(n);
    for (frame, target) in out.chunks_exact_mut(n / 2 + 1).take(count).enumerate() {
        let start = frame * hop;
        let input = x.get(start..start + n).ok_or_else(overflow)?;
        load_frame(input, window, data)?;
        transform(data, work, false)?;
        for (out, v) in target.iter_mut().zip(data.iter()) {
            *out = *v;
        }
    }
    Ok(count)
}

// Private Fourier kernels. Radix two uses butterflies; other lengths use a direct sum.

fn overflow() -> Error {
    Error::Overflow { function: "frames" }
}

fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

fn finite<T: Float>(v: f64) -> Result<T, Error> {
    let v = T::from_f64(v);
    if v.is_finite() {
        Ok(v)
    } else {
        Err(overflow())
    }
}

fn complex<T: Float>(re: f64, im: f64) -> Result<Complex<T>, Error> {
    Ok(Complex::new(finite(re)?, finite(im)?))
}

fn phase(k: usize, j: usize, n: usize) -> (f64, f64) {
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

fn transform<T: Float>(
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

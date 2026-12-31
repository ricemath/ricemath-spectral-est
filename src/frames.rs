//! Whole-frame Fourier transforms and periodic analytic signals.
use crate::{Complex, ComplexVariance, Error, Float};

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
/// Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{stft, Complex};
/// let mut out = [Complex::ZERO; 2];
/// assert_eq!(stft(&[1.0, 3.0], &[1.0; 2], 2, &mut out, &mut [Complex::ZERO; 4])?, 1);
/// assert_eq!(out, [Complex::new(4.0, 0.0), Complex::new(-2.0, 0.0)]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - The definition is written in the method section.
/// - Method: `docs/methods/frames.md#stft`
pub fn stft<T: Float>(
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

fn inverse_layout<T: Float>(
    x: &[Complex<T>],
    window: &[T],
    hop: usize,
    out: usize,
    scratch: usize,
) -> Result<(usize, usize), Error> {
    window_hop(window, hop)?;
    let n = window.len();
    let bins = n / 2 + 1;
    if x.is_empty() || x.len() % bins != 0 {
        return Err(invalid("x", "must contain whole one-sided frames"));
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(invalid("x", "each part must be finite"));
    }
    if hop > n && x.len() > bins {
        return Err(invalid("hop", "leaves samples without a frame"));
    }
    let count = x.len() / bins;
    let covered = (count - 1)
        .checked_mul(hop)
        .and_then(|v| v.checked_add(n))
        .ok_or_else(overflow)?;
    buffer("out", covered, out)?;
    buffer("scratch", work_size(n, 2)?, scratch)?;
    for i in 0..covered {
        let weight = weight(window, hop, count, i);
        if weight == 0.0 {
            return Err(invalid(
                "window",
                "window and hop leave a sample with zero weight",
            ));
        }
        if !weight.is_finite() {
            return Err(overflow());
        }
    }
    Ok((count, covered))
}

fn weight<T: Float>(window: &[T], hop: usize, count: usize, i: usize) -> f64 {
    let first = (i + 1).saturating_sub(window.len()).div_ceil(hop);
    let last = (i / hop).min(count - 1);
    (first..=last)
        .filter_map(|frame| window.get(i - frame * hop))
        .fold(0.0, |sum, w| sum + w.to_f64() * w.to_f64())
}

fn inverse_frame<T: Float>(frame: &[Complex<T>], data: &mut [Complex<T>]) -> Result<(), Error> {
    let n = data.len();
    for (k, v) in data.iter_mut().enumerate() {
        let bin = if k <= n / 2 { k } else { n - k };
        let z = frame.get(bin).ok_or_else(overflow)?;
        let im = if k == 0 || (n % 2 == 0 && k == n / 2) {
            0.0
        } else if k > n / 2 {
            -z.im.to_f64()
        } else {
            z.im.to_f64()
        };
        *v = complex(z.re.to_f64(), im)?;
    }
    Ok(())
}

/// Turns the frames of an [`stft`](fn@crate::stft) back into a signal. Use it after you change the frames, for example to remove a band.
///
/// Inverts one-sided frames with normalized overlap-add.
///
/// `x` holds whole frames in the layout of [`stft`]. The result has
/// `(frames - 1) * hop + window.len()` real samples. Returns that length.
/// Each inverse frame is divided by the frame length, multiplied by the window,
/// then added and divided by the sum of squared windows at each sample.
/// DC and Nyquist imaginary parts are ignored. Unused output stays unchanged.
/// `scratch` needs `2 * window.len()` complex entries.
///
/// # How it fits
/// It reverses [`stft`](fn@crate::stft) when both use the same `window` and `hop`. The method is [overlap-add](https://en.wikipedia.org/wiki/Short-time_Fourier_transform).
///
/// # Errors
/// Names `x` for empty, incomplete, or non-finite frames, `hop` for zero or gaps,
/// and `window` for an invalid window or any sample with zero total weight.
/// Short buffers name `out` or `scratch`. Input errors leave `out` unchanged.
/// An unrepresentable intermediate or result gives [`Error::Overflow`] and can leave partial output.
///
/// Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{istft, Complex};
/// let mut out = [0.0; 2];
/// let frames = [Complex::new(4.0, 0.0), Complex::new(-2.0, 0.0)];
/// assert_eq!(istft(&frames, &[1.0; 2], 2, &mut out, &mut [Complex::ZERO; 4])?, 2);
/// assert_eq!(out, [1.0, 3.0]);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Method: `docs/methods/frames.md#istft`
/// - Gap: no source was read; the weighted overlap-add is written in the section only
pub fn istft<T: Float>(
    x: &[Complex<T>],
    window: &[T],
    hop: usize,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<usize, Error> {
    let (count, covered) = inverse_layout(x, window, hop, out.len(), scratch.len())?;
    let n = window.len();
    let out = prefix(out, covered)?;
    out.fill(T::ZERO);
    let (data, work) = prefix(scratch, work_size(n, 2)?)?.split_at_mut(n);
    for (index, frame) in x.chunks_exact(n / 2 + 1).enumerate() {
        inverse_frame(frame, data)?;
        transform(data, work, true)?;
        let start = index * hop;
        let target = out.get_mut(start..start + n).ok_or_else(overflow)?;
        for (j, ((v, z), w)) in target.iter_mut().zip(data.iter()).zip(window).enumerate() {
            *v = finite(
                v.to_f64() + z.re.to_f64() * w.to_f64() / weight(window, hop, count, start + j),
            )?;
        }
    }
    Ok(covered)
}

fn analytic_layout<T: Float>(
    x: &[T],
    out: usize,
    scratch: usize,
    factor: usize,
) -> Result<(), Error> {
    size("x", x.len())?;
    samples("x", x)?;
    buffer("out", x.len(), out)?;
    buffer("scratch", work_size(x.len(), factor)?, scratch)
}

/// Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.
///
/// Computes the periodic analytic signal of real samples.
///
/// Keeps DC and even-length Nyquist, doubles positive frequencies, and removes
/// negative frequencies. The real part equals `x`; the imaginary part is its
/// periodic Hilbert transform. `out` needs `x.len()` entries and `scratch` needs
/// `2 * x.len()` complex entries. Unused output stays unchanged.
/// Powers of two use an FFT; other lengths use direct Fourier sums.
///
/// # How it fits
/// Read amplitude and phase with [`polar`](fn@crate::polar). For the variance of each output, use [`analytic_signal_u`](fn@crate::analytic_signal_u). See the [analytic signal](https://en.wikipedia.org/wiki/Analytic_signal) article.
///
/// # Errors
/// Names `x` for an empty, too large, or non-finite input. Short buffers name
/// `out` or `scratch`. Input errors leave `out` unchanged.
/// An unrepresentable intermediate or result gives [`Error::Overflow`] and can leave partial output.
///
/// Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{analytic_signal, Complex};
/// let mut out = [Complex::ZERO; 4];
/// analytic_signal(&[1.0, 0.0, -1.0, 0.0], &mut out, &mut [Complex::ZERO; 8])?;
/// assert_eq!(out[1], Complex::new(0.0, 1.0));
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// - Method: `docs/methods/frames.md#analytic_signal`
/// - Gap: no source was read; the construction is written in the section only
pub fn analytic_signal<T: Float>(
    x: &[T],
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    analytic_layout(x, out.len(), scratch.len(), 2)?;
    let n = x.len();
    let (data, work) = prefix(scratch, work_size(n, 2)?)?.split_at_mut(n);
    for (v, x) in data.iter_mut().zip(x) {
        *v = Complex::new(*x, T::ZERO);
    }
    transform(data, work, false)?;
    for (k, v) in data.iter_mut().enumerate() {
        let factor = if k == 0 || (n % 2 == 0 && k == n / 2) {
            1.0
        } else if k <= (n - 1) / 2 {
            2.0
        } else {
            0.0
        };
        *v = complex(v.re.to_f64() * factor, v.im.to_f64() * factor)?;
    }
    transform(data, work, true)?;
    for ((v, x), z) in out.iter_mut().zip(x).zip(data.iter()) {
        *v = Complex::new(*x, z.im);
    }
    Ok(())
}

fn noise<T: Float>(std_dev: &[T], n: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    if !std_dev.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
        return Err(invalid(
            "std_dev",
            "each value must be finite and nonnegative",
        ));
    }
    Ok(())
}

fn sigma<T: Float>(std_dev: &[T], j: usize) -> f64 {
    std_dev
        .get(if std_dev.len() == 1 { 0 } else { j })
        .map_or(0.0, |v| v.to_f64())
}

fn stft_variance<T: Float>(
    data: &[Complex<T>],
    out: &mut [ComplexVariance<T>],
    total: f64,
) -> Result<(), Error> {
    let n = data.len();
    for (k, out) in out.iter_mut().enumerate() {
        let index = if k * 2 == n { 0 } else { k * 2 };
        let v = data.get(index).ok_or_else(overflow)?;
        let endpoint = k == 0 || (n % 2 == 0 && k == n / 2);
        let (re, im, covariance) = if endpoint {
            (total, 0.0, 0.0)
        } else {
            (
                total.midpoint(v.re.to_f64()).max(0.0),
                total.midpoint(-v.re.to_f64()).max(0.0),
                0.5 * v.im.to_f64(),
            )
        };
        *out = ComplexVariance {
            re: finite(re)?,
            im: finite(im)?,
            covariance: finite(covariance)?,
        };
    }
    Ok(())
}

/// Gives the same frames as [`stft`](fn@crate::stft), and also the variance of each bin when the samples have independent errors.
///
/// Computes [`stft`] with exact variances for independent real input errors.
///
/// `std_dev` holds one finite nonnegative value, or one for each input sample.
/// `variance` has the same layout and minimum length as `out`. Each entry gives
/// the real variance, imaginary variance, and their covariance. Frames that
/// overlap can be correlated; this function reports each bin's marginal moments.
/// A DFT of `window^2 * std_dev^2` at twice each frequency gives the moments.
/// The values have the same bits as [`stft`]. Zero noise gives zero moments.
/// `scratch` needs `2 * window.len()` complex entries.
///
/// # How it fits
/// Pass a bin and its variance to [`polar`](fn@crate::polar) to get an amplitude and a phase with their uncertainty. See also [`analytic_signal_u`](fn@crate::analytic_signal_u) and [`welch_u`](fn@crate::welch_u). The variance is exact for a linear transform: see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`stft`] apply. Bad noise names `std_dev`; a short moment buffer
/// names `variance`. Input errors leave outputs unchanged. Overflow can leave
/// partial output.
///
/// Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{stft_u, Complex, ComplexVariance};
/// let mut out = [Complex::ZERO; 2];
/// let mut variance = [ComplexVariance::ZERO; 2];
/// stft_u(&[1.0, 3.0], &[0.5], &[1.0; 2], 2, &mut out,
///        &mut variance, &mut [Complex::ZERO; 4])?;
/// assert_eq!(variance[0].re, 0.5);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `stft`; see its references.
pub fn stft_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    window: &[T],
    hop: usize,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<usize, Error> {
    noise(std_dev, x.len())?;
    let count = layout(x, window, hop, out.len(), scratch.len())?;
    let n = window.len();
    let bins = n / 2 + 1;
    buffer("variance", work_size(count, bins)?, variance.len())?;
    stft(x, window, hop, out, scratch)?;
    let (data, work) = prefix(scratch, work_size(n, 2)?)?.split_at_mut(n);
    for (frame, target) in variance.chunks_exact_mut(bins).take(count).enumerate() {
        let mut total = 0.0;
        for (j, (v, w)) in data.iter_mut().zip(window).enumerate() {
            let s = sigma(std_dev, frame * hop + j) * w.to_f64();
            let square = s * s;
            total += square;
            *v = complex(square, 0.0)?;
        }
        transform(data, work, false)?;
        stft_variance(data, target, total)?;
    }
    Ok(count)
}

fn hilbert(j: usize, n: usize) -> f64 {
    if j == 0 || (n % 2 == 0 && j % 2 == 0) {
        return 0.0;
    }
    // The finite sine sum of the positive-frequency mask.
    // Reflect to keep the angle away from pi and preserve odd symmetry.
    if j > n / 2 {
        return -hilbert(n - j, n);
    }
    let angle = core::f64::consts::PI * real(j) / real(n);
    let (s, c) = libm::sincos(angle);
    if n % 2 == 0 {
        2.0 * c / (real(n) * s)
    } else if j % 2 == 0 {
        -libm::tan(angle / 2.0) / real(n)
    } else {
        1.0 / (real(n) * libm::tan(angle / 2.0))
    }
}

fn analytic_variance<T: Float>(
    std_dev: &[T],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
    n: usize,
) -> Result<(), Error> {
    let (used, saved) = prefix(scratch, work_size(n, 3)?)?.split_at_mut(work_size(n, 2)?);
    let (data, work) = used.split_at_mut(n);
    for (j, v) in data.iter_mut().enumerate() {
        let s = sigma(std_dev, j);
        *v = complex(s * s, 0.0)?;
    }
    transform(data, work, false)?;
    saved.copy_from_slice(data);
    for (j, v) in data.iter_mut().enumerate() {
        let h = hilbert(j, n);
        *v = complex(h * h, 0.0)?;
    }
    transform(data, work, false)?;
    for (a, b) in data.iter_mut().zip(saved.iter()) {
        *a = complex(
            a.re.to_f64() * b.re.to_f64() - a.im.to_f64() * b.im.to_f64(),
            a.re.to_f64() * b.im.to_f64() + a.im.to_f64() * b.re.to_f64(),
        )?;
    }
    transform(data, work, true)?;
    for (j, (v, z)) in variance.iter_mut().zip(data.iter()).enumerate() {
        let s = sigma(std_dev, j);
        *v = ComplexVariance {
            re: finite(s * s)?,
            im: finite(z.re.to_f64().max(0.0))?,
            covariance: T::ZERO,
        };
    }
    Ok(())
}

/// Gives the same output as [`analytic_signal`](fn@crate::analytic_signal), and also the variance of each value when the samples have independent errors.
///
/// Computes [`analytic_signal`] and exact moments for independent real errors.
///
/// `std_dev` holds one finite nonnegative value, or one for each input sample.
/// `variance` needs `x.len()` entries. Real variance is `std_dev[j]^2`;
/// imaginary variance is the circular convolution of input variances with the
/// squared periodic Hilbert kernel. Covariance is zero because that kernel is
/// zero at lag zero. Convolution uses Fourier transforms. The values have the
/// same bits as [`analytic_signal`]. Zero noise gives zero moments.
/// `scratch` needs `3 * x.len()` complex entries. Unused outputs stay unchanged.
///
/// # How it fits
/// Pass an output and its variance to [`polar`](fn@crate::polar) to get an envelope and a phase with their uncertainty. See also [`stft_u`](fn@crate::stft_u). The variance is exact for a linear transform: see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`analytic_signal`] apply. Bad noise names `std_dev`; a short
/// moment buffer names `variance`. Input errors leave outputs unchanged.
/// Overflow can leave partial output.
///
/// Window weights have no unit. Transform values have the sample unit. Variances and covariances have its square.
///
/// For f32, input rounding is retained and outputs are rounded to f32.
/// The f64 form retains f64 precision. Buffer sizes follow the rules above.
///
/// # Examples
/// ```
/// use ricemath_spectral_est::{analytic_signal_u, Complex, ComplexVariance};
/// let mut out = [Complex::ZERO; 4];
/// let mut variance = [ComplexVariance::ZERO; 4];
/// analytic_signal_u(&[1.0; 4], &[0.5], &mut out, &mut variance,
///                   &mut [Complex::ZERO; 12])?;
/// assert_eq!(variance[0].re, 0.25);
/// assert!((variance[0].im - 0.125_f64).abs() < 1e-15);
/// assert_eq!(variance[0].covariance, 0.0);
/// # Ok::<(), ricemath_spectral_est::Error>(())
/// ```
///
/// # References
/// Same method as `analytic_signal`; see its references.
/// - Gap: same as `analytic_signal`, which has a gap
pub fn analytic_signal_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    noise(std_dev, x.len())?;
    analytic_layout(x, out.len(), scratch.len(), 3)?;
    buffer("variance", x.len(), variance.len())?;
    analytic_signal(x, out, scratch)?;
    analytic_variance(std_dev, prefix(variance, x.len())?, scratch, x.len())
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

#[rustfmt::skip]
#[path = "generated/frames.rs"]
mod forms;
pub use forms::*;

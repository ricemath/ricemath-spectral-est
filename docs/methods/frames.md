# Methods: frames

## stft

**Calculates:** the raw one-sided DFT of each whole, windowed frame of a real record.

**Equation:** frame `m` starts at sample `m * hop`; `S_m[k] = sum_j w[j] x[m hop + j] exp(-2 pi i j k / n)`, `n = window.len()`, `k = 0 ..= n/2`. No padding, no scale factor.

**Steps:** count the whole frames; for each, multiply by the window and transform. Powers of two use an FFT; other lengths use direct Fourier sums. Unused output stays unchanged. Returns the frame count.

**Range and errors:** `scratch` needs `2 * window.len()` complex entries and `out` needs the frames in `window.len()/2 + 1` bins each; the errors name the argument.

**Source:** the definition of the short-time Fourier transform with a rectangular frame step.

## istft

**Calculates:** the signal from the frames of `stft`, by normalized overlap-add.

**Equation:** `x[t] = sum_m w[t - m hop] y_m[t - m hop] / sum_m w[t - m hop]^2`, where `y_m` is the inverse DFT of frame `m` divided by the frame length. The result has `(frames - 1) hop + n` samples.

**Steps:** invert each frame (the imaginary parts of the DC and Nyquist bins are ignored), divide by `n`, multiply by the window, add into the output, and divide each sample by the sum of the squared windows there.

**Range and errors:** as `stft`; unused output stays unchanged.

**Source:** none read; the method is written here only. The function is in the gap list.

## analytic_signal

**Calculates:** the periodic analytic signal of a real record.

**Equation:** `z = IDFT(h . DFT(x))` with `h = 1` at DC and (even length) at Nyquist, `h = 2` at positive frequencies, `h = 0` at negative ones. The real part is `x`; the imaginary part is the periodic Hilbert transform.

**Steps:** transform `x`, apply the factor `h` per bin, transform back. Powers of two use an FFT; other lengths use direct Fourier sums.

**Range and errors:** `out` needs `x.len()` entries, `scratch` needs `2 * x.len()` complex entries. Unused output stays unchanged.

**Source:** none read; the function is in the gap list.

# Methods: cross

All functions use the segments, the window, the detrending and the scaling of `welch` (see docs/methods/welch.md). For one segment `k`, `X` and `Y` are the DFTs of the windowed, detrended `x` and `y` with the kernel `exp(-2 pi i j k / n)`.

## cross_spectrum_scratch_len

**Calculates:** the number of `T` values of the `scratch` argument that the cross-spectrum functions need for segments of length `n`, the size of the table of sine and cosine values.

**Equation:** `2 n` for `f64` and `6 n` for `f32` (the values in the example of the function).

**Steps:** the function returns that table size, or `None` when the product does not fit in `usize`.

**Range and errors:** any `n`; `None` on overflow.

**Source:** a definition of a size; the code of `table_len` decides it.

## periodogram

**Calculates:** the power spectrum of one segment (no averaging).

**Equation:** `P_k = s |X_k|^2` with the scale `s` of `welch`: `1 / (rate sum(w^2))` for density, `1 / (sum w)^2` for spectrum; bins `1 ..` below Nyquist are doubled (one-sided).

**Steps:** the function checks that `x.len() == window.len()`, then runs `welch` on that one segment with no overlap.

**Range and errors:** every error of `welch`; it names `x` when the length differs from the window.

**Source:** the definition of the periodogram; the scale is written in the section of `welch`.

## cross_spectrum

**Calculates:** the cross power spectral density of `x` and `y`.

**Equation:** `Pxy_k = s * mean over segments of conj(X_k) Y_k`, with the scale `s` and the one-sided doubling of `welch`. Units: unit of `x` times unit of `y`, per hertz for density. A `y` that is `x` delayed by `d` samples has the phase `-2 pi k d / n`.

**Steps:** (1) check `x`, `y`, `rate`, `window`, `overlap`; (2) for each segment, detrend, window and transform both signals; (3) add `conj(X) Y` to the sum of each bin; (4) divide by the segment count, scale, double the interior bins; (5) return the segment count.

**Range and errors:** the input errors of `welch`; a `y` of another length or not finite names `y`; a short `out` or `scratch` names it.

**Source:** the definition of the cross spectrum. Welch 1967 was not read.

## coherence

**Calculates:** the magnitude-squared coherence.

**Equation:** `C_k = |Pxy_k|^2 / (Pxx_k Pyy_k)`, no unit, from the same segment sums.

**Steps:** as in `cross_spectrum`, with the sums of `|X|^2` and `|Y|^2` as well; then the quotient per bin. A bin with `Pxx = 0` or `Pyy = 0` gives 0.

**Range and errors:** two or more segments are needed (one segment always gives 1), else `x` is named; the errors of `cross_spectrum`.

**Source:** the definition of the coherence.

## transfer_h1

**Calculates:** the transfer function estimate `H1` of input `x` and output `y`.

**Equation:** `H1_k = Pxy_k / Pxx_k`; unit: unit of `y` over unit of `x`. A bin with `Pxx = 0` gives 0.

**Steps:** the sums of `cross_spectrum`, then the complex quotient per bin.

**Range and errors:** the errors of `cross_spectrum`.

**Source:** the definition of `H1`.

## transfer_h2

**Calculates:** the transfer function estimate `H2`.

**Equation:** `H2_k = Pyy_k / Pyx_k` with `Pyx = conj(Pxy)`. A bin with `Pxy = 0` gives 0.

**Steps:** the sums of `cross_spectrum`, then the complex quotient per bin.

**Range and errors:** the errors of `cross_spectrum`.

**Source:** the definition of `H2`.

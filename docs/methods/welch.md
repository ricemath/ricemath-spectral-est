# Methods: welch

`n = window.len()` is the segment length; the hop is `n - overlap`. Sources were not read; every function here is in the gap list.

## welch

**Calculates:** the mean of the one-sided periodograms of the complete segments.

**Equation:** `P_k = s * mean over segments of |DFT(w (x - m))_k|^2`, `m` the unweighted segment mean (detrend constant) or 0. Scale `s`: density `1 / (rate sum(w^2))`; spectrum `1 / (sum w)^2`. Interior bins are doubled; DC and the even-length Nyquist bin are not. Frequencies are `k rate / n`.

**Steps:** count the complete segments (trailing samples are ignored); for each, detrend, window, transform, add the squared moduli; divide by the count; scale.

**Range and errors:** `power` needs `n/2 + 1` entries and `scratch` `n` entries plus the sine and cosine table (`2 n` more for `f64`, `6 n` for `f32`). A non-finite sample names `x`.

## Welch::new

**Calculates:** the start of a Welch mean that takes its samples in blocks; it makes no power value.

**Steps:** store the caller's buffers, clear the used part of `power`, set the segment count to 0.

**Range and errors:** the buffer sizes of `welch`; the errors name the argument.

## Welch::push

**Calculates:** the addition of a block of samples to the running mean.

**Steps:** whole segments that the block completes are processed as in `welch`; the block boundaries do not change the result bits. An empty block has no effect.

**Range and errors:** a non-finite sample names `x` and leaves the state unchanged; more than `u32::MAX` segments, or a power sum that does not fit, gives an error.

## Welch::finish

**Calculates:** the end of the running mean.

**Steps:** divide the sums by the segment count, scale and write into the original `power` buffer; return the count.

**Range and errors:** names `x` when no complete segment was supplied; a result that does not fit is an error.

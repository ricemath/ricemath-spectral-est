# Methods: window

## cosine_window

**Calculates:** a window that is a sum of at most five cosines.

**Equation:** `w[i] = sum_j a_j cos(2 pi j t_i)` with `t_i = |2 i - period| / (2 period)`, the coefficients `a` of the chosen window (Rectangular `1`; Hann `0.5, 0.5`; Hamming `0.54, 0.46`; Blackman `0.42, 0.5, 0.08`; and the four- and five-term windows of the enum). A one-point window is 1.

**Steps:** the distance from the middle keeps both halves equal and the angle small; the sum is in `f64` with `libm::cos`.

**Range and errors:** `Error::Length` when `out` is empty or has more than `2^32 - 1` items. Source: Harris 1978 was not read; the coefficients have no source that was read. The function is in the gap list.

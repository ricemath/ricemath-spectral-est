# Methods: multitaper

The tapers are the DPSS tapers of `dpss` (see docs/methods/taper.md); `X_k(f)` is the DFT of taper `k` times the record. The sources of this module were not read; every function is in the gap list.

## multitaper

**Calculates:** the power spectrum with equal weights.

**Equation:** `S(f) = mean over k of |X_k(f)|^2 / rate`.

**Steps:** build the tapers, transform each tapered record, average the squared moduli, scale one-sided.

**Range and errors:** the time-bandwidth product must be in `(0, n/2)`; the number of tapers is at least 1 and at most `n`; the errors name the argument.

## multitaper_adaptive

**Calculates:** the power with a weight for each taper at each frequency.

**Equation:** `S = sum(d_k^2 S_k) / sum(d_k^2)`, `d_k = sqrt(r_k) S / (r_k S + (1 - r_k) V)`, `r_k` the taper concentration, `V = mean(x^2) / rate`, `S_k = |X_k|^2 / rate`.

**Steps:** start from the mean of the first two single-taper spectra; repeat the formula until the change is below `1e-13` of `S`, at most 2000 steps.

**Range and errors:** as `multitaper`.

## multitaper_f_test

**Calculates:** the F value of a line at each frequency, with 2 and `2K - 2` degrees of freedom.

**Equation:** `mu = sum(s_k X_k) / sum(s_k^2)`, `s_k` the sum of taper `k`; `F = (K - 1) |mu|^2 sum(s_k^2) / sum_k |X_k - mu s_k|^2`.

**Steps:** a bin with no line gives 0; a bin with a line and no residual gives `Error::Overflow`.

**Range and errors:** at least 2 tapers; `f` has `n/2 + 1` entries.

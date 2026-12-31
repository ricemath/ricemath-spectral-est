# Methods: lightcurve

All sums use `f64`. Times and samples must be finite.

## structure_function

**Calculates:** the first-order structure function of an uneven light curve, with the noise taken out, in lag bins.

**Equation:** for each pair `i < j`: lag `|t_j - t_i|`, `d = y_j - y_i`, `n = s_i^2 + s_j^2`. RootMeanSquare: `SF^2 = mean(d^2) - mean(n)` (Kozlowski 2016, Eq. 7 and Eq. 9). MeanAbsolute: `SF^2 = (pi/2) mean(|d|)^2 - mean(n)`. Unit: the square of the unit of `y`.

**Derivation of the mean-absolute form:** for a zero-mean Gaussian difference `d` with variance `v`, `E|d| = sqrt(2 v / pi)`, so `v = (pi/2) E|d|^2`.

**Steps:** a pair is added to bin `k` when `lag_edges[k] <= lag < lag_edges[k+1]`; other pairs are not used. `pairs[k]` counts the pairs; a bin with no pair gets 0 in both outputs. The result is a square because noise can make it negative.

**Range and errors:** `t`, `y` of different length, fewer than 2 samples or a value not finite; a `std_dev` of wrong length or negative; bad `lag_edges`; wrong output lengths. On an error the outputs do not change.

## interpolated_cross_correlation

**Calculates:** the correlation of two uneven series at each lag, by linear interpolation.

**Equation:** the Pearson coefficient of the pairs of a pass. Pass 1 pairs `b[j]` with the value of `a` at `t_b[j] - lag`; pass 2 pairs `a[i]` with the value of `b` at `t_a[i] + lag`. A positive lag means that `b` follows `a`.

**Steps:** pairs outside the time range of the other series are dropped (no extrapolation). `mode` chooses pass 1, pass 2 or the mean of both; `pairs[k]` is the number of pairs (the smaller one for `Both`).

**Range and errors:** see the rustdoc of the function.

**Source:** none read. Derived from the definition of the Pearson coefficient and of linear interpolation; Gaskell and Peterson 1987 was not read. The function is in the gap list.

## discrete_correlation

**Calculates:** the discrete correlation function of two uneven series, without interpolation.

**Equation:** for each pair `(i, j)`: lag `t_b[j] - t_a[i]`, `u = (a_i - abar)(b_j - bbar) / sqrt((va - ea)(vb - eb))`, with `abar`, `va` the mean and variance (divisor `N`) of series `a` and `ea` the mean of `std_dev_a^2`; the same for `b`. In a bin with `M` pairs, `correlation = mean(u)` and `std_err = sqrt(sum (u - mean)^2 / (M (M - 1)))`.

**Steps:** pairs go to the bin with `lag_edges[k] <= lag < lag_edges[k+1]`. A bin with fewer than 2 pairs gets 0 in both outputs. A value can be outside -1 to 1, and `std_err` treats the pairs as independent, which they are not.

**Range and errors:** `va - ea` or `vb - eb` not above 0 is an error naming the series; see the rustdoc for the rest.

**Source:** none read; Edelson and Krolik 1988 was not read. The function is in the gap list.

## excess_variance

**Calculates:** the excess variance, the normalised excess variance and the fractional variability amplitude, with their errors from the measurement errors.

**Equation:** `S^2` (divisor `N - 1`), `noise = mean(s^2)`, `excess = S^2 - noise`, `normalized = excess / mean^2`, `F_var = sqrt(normalized)` when `excess > 0`; errors by Eq. 11 and B2 of Vaughan et al. 2003.

**Steps:** where the paper divides by the mean, the code uses `|mean|`. In Eq. 11 it uses `F_var^2 = max(normalized, 0)`, so the error exists for a negative result with its second term 0. Both are choices of this library.

**Range and errors:** fewer than 2 samples, a value not finite or a mean of 0; a `std_dev` of wrong length, negative or not finite.

**Source:** Vaughan et al. 2003, Eq. 6, 8, 9, 10, 11 and B2.

## correlation_interval

**Calculates:** the lower and upper error of a correlation coefficient `r` from `n` independent pairs, by the Fisher z transform.

**Equation:** `z = atanh(r)`; `zbar = z + r/(2(n-1)) [1 + (5+r^2)/(4(n-1)) + (11+2r^2+3r^4)/(8(n-1)^2)]`; `s_z^2 = 1/(n-1) [1 + (4-r^2)/(2(n-1)) + (22-6r^2-3r^4)/(6(n-1)^2)]`; `lower = |tanh(zbar - s_z) - r|`, `upper = |tanh(zbar + s_z) - r|`.

**Steps:** the code takes `rho = r` and cuts the series after the printed terms.

**Range and errors:** `r` not finite or `|r| >= 1`; `pairs` below 4.

**Source:** Alexander 2013, Eq. 5 to 8.

## correlation_interval_u

Call `correlation_interval` for the value. Keep its result bits.
Use the first-order rule `s^2 = sum((df/dx_i * s_i)^2)` for independent inputs.
Use the checked central differences in `src/numeric_slope.rs` for each field.
Do not vary an input with zero standard deviation.
Reject a slope when the two sides or the two step widths disagree.
Return a warning if an input at two standard deviations leaves the domain.
The inputs and errors of the plain function still apply.

Precision: the slopes use `f64`. The rule is a local approximation.
A measured input must have a finite, non-negative standard deviation.
See the tested example in the function documentation.

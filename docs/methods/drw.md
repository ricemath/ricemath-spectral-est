# Methods: drw

All sums use `f64`. `sigma` is `std_dev`, `tau` is the damping time; both finite and above 0. Frequencies are in cycles per time unit.

## DampedRandomWalk::from_driving_amplitude

**Calculates:** the walk with `std_dev` from the driving amplitude `sigma_hat`.

**Equation:** `sigma = sigma_hat sqrt(tau / 2)`; unit of `sigma`: unit of `y`.

**Derivation:** Eq. 2 of Kelly et al. 2009 gives the power `2 sigma_hat^2 tau^2 / (1 + (2 pi tau f)^2)` and Eq. 1 the covariance `sigma^2 exp(-|lag| / tau)`, whose one-sided density is `4 sigma^2 tau / (1 + (2 pi tau f)^2)`. Setting the two numerators equal gives `4 sigma^2 tau = 2 sigma_hat^2 tau^2`, so `sigma^2 = tau sigma_hat^2 / 2`.

**Steps:** check that both arguments are finite and above 0, then compute the formula.

**Range and errors:** `Error::InvalidInput` when `sigma_hat` or `tau` is not finite and above 0.

## DampedRandomWalk::from_sf_infinity

**Calculates:** the walk with `std_dev` from the structure function at infinity.

**Equation:** `sigma = SF_inf / sqrt(2)`.

**Steps:** check the arguments, then divide.

**Range and errors:** `Error::InvalidInput` when `sf_infinity` or `tau` is not finite and above 0.

**Source:** Kozlowski 2016, Section 2.6.

## drw_covariance

**Calculates:** the covariance of the walk at a lag.

**Equation:** `C(lag) = sigma^2 exp(-|lag| / tau)`; unit: the square of the unit of `y`.

**Steps:** check `lag` and the walk, then compute the formula.

**Range and errors:** `Error::InvalidInput` when `lag` is not finite or the walk is not valid.

**Source:** Eq. 1 of Kelly et al. 2009.

## drw_structure_function

**Calculates:** the structure function of the walk at a lag.

**Equation:** `SF(lag) = sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`; unit: the unit of `y`.

**Derivation:** the structure function is defined by `SF^2(lag) = E[(y(t + lag) - y(t))^2]`. For a stationary process with mean 0 and variance `C(0)` this is `2 C(0) - 2 C(lag)`. With Eq. 1, `C(0) = sigma^2` and `C(lag) = sigma^2 exp(-|lag| / tau)`, so `SF^2 = 2 sigma^2 (1 - exp(-|lag| / tau))`. For a large lag `SF` tends to `sqrt(2) sigma = SF_inf`.

**Steps:** the factor `1 - exp(-x)` is computed as `-expm1(-x)`, so a short lag keeps its accuracy; then the root.

**Range and errors:** `Error::InvalidInput` when `lag` is not finite or the walk is not valid. At lag 0 the result is 0.

## drw_power

**Calculates:** the one-sided power density of the walk.

**Equation:** `P(f) = 4 sigma^2 tau / (1 + (2 pi tau f)^2)`; unit: `y^2` times the time unit. Its integral over all positive frequencies is `sigma^2`.

**Steps:** check `frequency` and the walk, then compute the formula.

**Range and errors:** `Error::InvalidInput` when `frequency` is negative or not finite, or the walk is not valid.

**Source:** Eq. 2 of Kelly et al. 2009 with `sigma^2 = tau sigma_hat^2 / 2`.

## bending_power_law

**Calculates:** a bending power law.

**Equation:** `P = A x^(-a) / (1 + x^(b - a))` with `x = f / f_bend`, `a = slope_low`, `b = slope_high`. At the bend `P = A / 2`.

**Steps:** check the arguments, then compute the formula.

**Range and errors:** `Error::InvalidInput` when `frequency`, `amplitude` or `bend_frequency` is not finite and above 0, a slope is not finite, or `slope_high` is not above `slope_low`.

**Source:** the model form is the definition of this library.

## broken_power_law

**Calculates:** a broken power law.

**Equation:** `P = A x^(-a)` for `x <= 1`, `P = A x^(-b)` above, `x = f / f_break`.

**Steps:** check the arguments, choose the branch by `x <= 1`, compute the power.

**Range and errors:** `Error::InvalidInput` when `frequency`, `amplitude` or `break_frequency` is not finite and above 0, or a slope is not finite.

**Source:** the model form is the definition of this library.

## drw_log_likelihood

**Calculates:** the exact natural logarithm of the Gaussian likelihood of an uneven light curve.

**Equation:** `ln L = -(n ln(2 pi) + ln det C + z^T C^-1 z) / 2`, `z = y - mean`, `C_ij = sigma^2 exp(-|t_i - t_j| / tau) + s_i^2 delta_ij`.

**Steps:** O(n) time, constant memory. First sample: `h = 0`, `P = sigma^2`. For each sample: `F = P + s^2`; add `-(ln(2 pi F) + (z - h)^2 / F) / 2`; then, with `r = exp(-dt / tau)`, `h = r (h + P (z - h) / F)` and `P = sigma^2 (1 - r^2) + r^2 P s^2 / F`, with `1 - r^2` from `expm1`.

**Range and errors:** `Error::Length` for a wrong length of `y` or `std_dev`; `Error::InvalidInput` for an empty, not finite or not strictly increasing `t`, a `y` or `mean` not finite, a `std_dev` negative or not finite, or an invalid walk; `Error::Overflow` when `F` is 0 or not finite.

**Source:** Eq. 6 to 12 of Kelly et al. 2009.

## drw_fit_mean

**Calculates:** the generalized least-squares constant mean, its standard error and the log-likelihood there.

**Equation:** `mean = 1^T C^-1 y / 1^T C^-1 1`, `std_err = 1 / sqrt(1^T C^-1 1)`.

**Steps:** the recursion of `drw_log_likelihood` runs on `y` and on a series of ones with the same `P` and `F`. With the innovations `v` (of `y`) and `w` (of the ones): `A = sum w^2 / F`, `mean = (sum w v / F) / A`, `std_err = 1 / sqrt(A)`.

**Range and errors:** as `drw_log_likelihood`, without the `mean` argument.

**Source:** none read. A full derivation is not written; the function is in the gap list.

## drw_simulate

**Calculates:** one light curve of the walk at given times.

**Equation:** `q_1 = sigma g_1`, `q_i = r_i q_(i-1) + sigma sqrt(1 - r_i^2) g_i` with `r_i = exp(-(t_i - t_(i-1)) / tau)`, `out_i = mean + q_i + s_i e_i`, `g` and `e` standard normal.

**Steps:** the generator `SplitMix64` starts at `seed`; each sample draws `g_i` and then `e_i` (also when `s_i` is 0) through the Box-Muller transform. The same seed gives the same bits on every platform.

**Range and errors:** `Error::Length` for a wrong `out` or `std_dev` length; `Error::InvalidInput` for an empty, not finite or not strictly increasing `t`, a `mean` not finite, a `std_dev` negative or not finite, or an invalid walk.

**Source:** Section 2.6 of Kozlowski 2016 for the step. The generator has no source that was read; the function is in the gap list.

## bending_power_law_u

Call `bending_power_law` for the value. Keep its result bits.
Use the first-order rule `s^2 = sum((df/dx_i * s_i)^2)` for independent inputs.
Use the checked central differences in `src/numeric_slope.rs` for each field.
Do not vary an input with zero standard deviation.
Reject a slope when the two sides or the two step widths disagree.
Return a warning if an input at two standard deviations leaves the domain.
The inputs and errors of the plain function still apply.

Precision: the slopes use `f64`. The rule is a local approximation.
A measured input must have a finite, non-negative standard deviation.
See the tested example in the function documentation.

## broken_power_law_u

Call `broken_power_law` for the value. Keep its result bits.
Use the first-order rule `s^2 = sum((df/dx_i * s_i)^2)` for independent inputs.
Use the checked central differences in `src/numeric_slope.rs` for each field.
Do not vary an input with zero standard deviation.
Reject a slope when the two sides or the two step widths disagree.
Return a warning if an input at two standard deviations leaves the domain.
The inputs and errors of the plain function still apply.

Precision: the slopes use `f64`. The rule is a local approximation.
A measured input must have a finite, non-negative standard deviation.
See the tested example in the function documentation.

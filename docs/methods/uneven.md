# Methods: uneven

At frequency `f` the model is an optional constant plus `terms` (1 to 4) harmonics `cos(2 pi j f t)`, `sin(2 pi j f t)`. The fit is weighted least squares with weights `1 / std_dev^2`.

## lomb_scargle

**Calculates:** the Lomb-Scargle power at each given frequency.

**Equation:** `P(f) = 1 - chi2_waves(f) / chi2_nowaves`, where "no waves" is the weighted mean (when `fit_mean`) or zero.

**Steps:** the sums that do not depend on `f` are made once; for each frequency the weighted sums of `cos` and `sin` of the multiples `j f t` build the normal equations, which are solved for the wave columns.

**Range and errors:** see the rustdoc. Source: Lomb 1976, Scargle 1982 and Zechmeister and Kuerster 2009 were not read; the function is in the gap list.

## fast_scratch_len

**Calculates:** the length of `scratch`, in `f64`, that `lomb_scargle_fast` needs.

**Equation:** `6 terms count + 2 grid`, with `grid = max(64, next_power_of_two(32 count))`.

**Steps:** check the options and that `count >= 2`, then the checked arithmetic.

**Range and errors:** `Error::InvalidInput` naming `frequencies` when `count < 2`; `Error::Overflow` when the length does not fit.

## lomb_scargle_fast

**Calculates:** the same power for evenly spaced frequencies, quickly.

**Steps:** spread the weighted samples on a periodic grid, apply an FFT, and build the sums of every harmonic from them; `frequencies` must rise by an equal step (to 16 times the machine epsilon).

**Range and errors:** agrees with `lomb_scargle` to about `1e-10` for well-posed input. Source: Zechmeister and Kuerster 2009 was not read; the function is in the gap list.

## false_alarm_probability

**Calculates:** the probability that Gaussian noise gives a power of `power` or more at one frequency chosen before the data are seen.

**Equation:** the upper tail of the beta distribution with shapes `terms` and `(samples - fit_mean - 2 terms) / 2`, from the regularised incomplete beta function (continued fraction, modified Lentz method).

**Range and errors:** see the rustdoc. No source was read and no full derivation is written; the function is in the gap list.

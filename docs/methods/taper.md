# Methods: taper

## kaiser

**Calculates:** the symmetric Kaiser window.

**Equation:** `w[i] = I0(beta sqrt(1 - r^2)) / I0(beta)`, `r = 2 i / (n - 1) - 1`. A one-point window is 1.

**Steps:** compute `r`, the Bessel function `I0` for the numerator and for `I0(beta)`, and the quotient. For beta up to 600 the code divides two series sums, so the error stays within 8 eps, also for beta above 14. Above 600 it uses logarithms to avoid overflow.

**Range and errors:** see the rustdoc. Source: Harris 1978 was not read; the function is in the gap list.

## coherent_gain

**Calculates:** the mean value of a window.

**Equation:** `CG = sum(w) / n`, no unit.

**Steps:** each sample is scaled before the sum to avoid overflow; the sum is in `f64`.

**Range and errors:** an error naming `window` when it is empty, longer than `u32::MAX` or has a value that is not finite.

**Source:** a definition.

## noise_bandwidth

**Calculates:** the equivalent noise bandwidth of a window, in bins.

**Equation:** `ENBW = n sum(w^2) / (sum w)^2`.

**Steps:** sums of `w` and `w^2` in `f64`; the result is `(squares / sum) * (n / sum)`.

**Range and errors:** an error naming `window` for an empty or too long window, a value not finite, or a zero sum; `Error::Overflow` when the result is not finite.

**Source:** a definition.

## dpss

**Calculates:** `count` unit-norm discrete prolate spheroidal sequences and their band concentration.

**Equation:** the eigenvectors of the symmetric tridiagonal matrix that commutes with the band-limiting operator, for the half bandwidth `W` (`half_bandwidth = n W`); the concentration is the eigenvalue of the band-limiting operator.

**Steps:** tridiagonal bisection for the eigenvalues, inverse iteration for the vectors; even tapers get a positive sum, odd tapers a positive first lobe. Work is `3 n` `f64` values and O(count n^2) time.

**Range and errors:** see the rustdoc. Source: Percival and Walden 1993 and Thomson 1982 were not read; the function is in the gap list.

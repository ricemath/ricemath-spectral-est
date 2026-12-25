# Methods: uncertainty

## polar

**Calculates:** the amplitude and the phase of `x + i y`, each with a standard uncertainty.

**Equation:** `A = sqrt(x^2 + y^2)`, `phi = atan2(y, x)`.

**Derivation:** the first-order propagation is `var f = g^T S g` with `g` the gradient of `f` and `S` the covariance matrix `[[vx, c], [c, vy]]`. With `cos = x / A` and `sin = y / A`, the gradient of `A` is `(cos, sin)` and the gradient of `phi` is `(-sin, cos) / A`. So `var A = cos^2 vx + sin^2 vy + 2 cos sin c` and `var phi = (sin^2 vx + cos^2 vy - 2 cos sin c) / A^2`.

**Steps:** the code computes these two sums, takes the roots (0 for a negative rounding result) and returns `phase_std_dev = sqrt(var phi * A^2) / A`.

**Range and errors:** `Error::InvalidInput` when the value or the covariance is not finite, a variance is negative, or `A^2` is not above the largest eigenvalue of `S` (the value is zero within its uncertainty). The result is first-order: exact only for small errors.

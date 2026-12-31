# Search uneven samples

Use `lomb_scargle` to test frequencies when sample times have gaps.
It fits waves to the times you supply; do not fill gaps with zeros.
The result is normalized power, with no unit.

Rust: times are in seconds, samples in volts, and frequencies in hertz.

```rust
use ricemath_spectral_est::{lomb_scargle, LombScargle, Error};
fn main() -> Result<(), Error> {
    let t = [0.0f64, 0.25, 0.6, 1.1, 1.7, 2.4]; // s
    let y = t.map(|time| (core::f64::consts::TAU * time).cos()); // V
    let mut power = [0.0];
    let options = LombScargle { terms: 1, fit_mean: true };
    lomb_scargle(&t, &y, &[1.0], &[1.0], options, &mut power)?;
    println!("1 Hz: {:.6}", power[0]);
    Ok(())
}
```

Python uses equal weights when `std_dev` is absent.

```python
import math
import pyrmathspectralest as se
t = [0.0, 0.25, 0.6, 1.1, 1.7, 2.4]  # s
y = [math.cos(math.tau * time) for time in t]  # V
power = se.lomb_scargle(t, y, [1.0], terms=1, fit_mean=True)
print(f"1 Hz: {power[0]:.6f}")
```

Both examples print:

```output
1 Hz: 1.000000
```

## Inputs

| Name | Unit | Range | Outside it |
| --- | --- | --- | --- |
| t / y | s / V | Same length; finite; at least `2*terms+fit_mean+1` samples | Input or length error |
| std_dev (Rust) | V | One or one per sample; finite, positive | Input or length error |
| frequencies | Hz | Finite, not negative; any order | Input error |
| terms / fit_mean | none | 1 through 4 / Boolean | Invalid terms give input error |
| power | none | One entry per frequency; result from 0 to 1 | Short buffer gives length error |

## Errors

A constant record with a fitted mean has no variance to explain and gives an input error.
Fix the argument named by the error; power is unchanged on an error.
Python raises `ValueError` for an invalid input, and `OverflowError` for overflow.

## Pitfalls

Use cycles per second, not radians per second.
Zero frequency is allowed; dependent fit columns add no power.
Rust `f32` rounds the input times before the fit; use `f64` for large time offsets.
Python uses `f64`.
Python `std_dev` also requests uncertainty; read its result's `power` field.
The Rust example uses a common standard deviation of 1 V for equal weights.

## Related

See [Lomb-Scargle rules](../../spec/lomb_scargle.yaml),
[functions](../pages/functions.md#lomb_scargle) and [uncertainty](numbers-with-an-uncertainty.md).

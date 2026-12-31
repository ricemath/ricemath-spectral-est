# Estimate a power spectrum

Use `welch` for evenly spaced samples.
It averages spectra of complete segments to estimate power at each frequency.
This example keeps the constant level of a voltage record.

```rust
use ricemath_spectral_est::{welch, WelchOptions, Detrend, Scaling, Error};
fn main() -> Result<(), Error> {
    let x = [1.0f64; 8]; // V, sampled at 2 samples/s
    let window = [1.0; 4];
    let options = WelchOptions {
        overlap: 0, detrend: Detrend::None, scaling: Scaling::Density,
    };
    let mut power = [0.0; 3];
    welch(&x, 2.0, &window, options, &mut power, &mut [0.0; 12])?;
    for value in power { println!("{value:.6} V^2/Hz"); }
    Ok(())
}
```

Python makes the output and scratch buffers.

```python
import pyrmathspectralest as se
power = se.welch([1.0] * 8, 2.0, [1.0] * 4,
                 overlap=0, detrend="none", scaling="density")
for value in power:
    print(f"{value:.6f} V^2/Hz")
```

Both examples print:

```output
2.000000 V^2/Hz
0.000000 V^2/Hz
0.000000 V^2/Hz
```

## Inputs

| Name | Unit | Range | Outside it |
| --- | --- | --- | --- |
| x | V | At least `n` finite samples | Input or length error |
| rate | samples/s | Finite, positive | Input error |
| window | none | `n` in 1 through `u32::MAX`; finite weights, positive finite normalization | Input error |
| overlap | samples | Less than `n` | Input error |
| detrend / scaling | none | `None` or `Constant`; `Density` or `Spectrum` | Python rejects unknown names |
| power / scratch | V²/Hz / none | At least `n/2+1` / `3*n` entries for `f64` | Length error |

## Errors

Read the argument named by `Error::InvalidInput` or `Error::Length` and fix it.
Input errors leave outputs unchanged.
`Error::Overflow` can leave partial output; reduce the input scale and retry.
Python raises `ValueError` for an input error, and `OverflowError` for overflow.

## Pitfalls

Bin `k` is at `k*rate/n` Hz; trailing incomplete segments are ignored.
Constant detrending removes the level in this example; the default uses it.
`Spectrum` gives V²; `Density` gives V²/Hz.
Rust `f32` needs `7*n` scratch entries and retains input rounding; Python uses `f64`.

## Related

See [window samples](window-samples.md), [uncertainty](numbers-with-an-uncertainty.md),
[Welch rules](../../spec/welch.yaml) and [functions](../pages/functions.md#welch).

# Window samples

Multiply samples by a window before a spectrum estimate to reduce leakage from record ends.
Use `cosine_window` to make the weights.
Use the periodic form for a spectrum.

Rust: samples are in volts (V); weights have no unit.

```rust
use ricemath_spectral_est::{cosine_window, CosineWindow, Symmetry, Error};
fn main() -> Result<(), Error> {
    let x = [1.0f64, 2.0, 3.0, 4.0]; // V
    let mut window = [0.0; 4];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut window)?;
    for (sample, weight) in x.iter().zip(window) {
        println!("{:.6} V", sample * weight);
    }
    Ok(())
}
```

Python uses the same samples and window.

```python
import pyrmathspectralest as se
x = [1.0, 2.0, 3.0, 4.0]  # V
window = se.cosine_window("hann", "periodic", len(x))
for sample, weight in zip(x, window):
    print(f"{sample * weight:.6f} V")
```

Both examples print:

```output
0.000000 V
1.000000 V
3.000000 V
2.000000 V
```

## Inputs

| Name | Unit | Range | Outside it |
| --- | --- | --- | --- |
| window | none | `CosineWindow` in Rust; named kind in Python | Python rejects an unknown name |
| symmetry | none | `Periodic` or `Symmetric`; lowercase in Python | Python rejects an unknown name |
| out / length | samples | 1 through `u32::MAX` | Length error |

## Errors

Rust returns `Error::Length` for an empty or too long output.
Choose a supported length before you allocate the output.
Python raises `ValueError` for an invalid argument.

## Pitfalls

A window with one point is 1.
The symmetric form uses the two ends of a finite record; it differs from the periodic form.
Rust supports `f32`, but its weights have less precision than `f64` weights.
Python uses `f64`.
Welch applies the window itself; pass raw samples to it.

## Related

See the [window specification](../../spec/cosine_window.yaml),
[function reference](../pages/functions.md#cosine_window),
and [Welch guide](estimate-a-power-spectrum.md).

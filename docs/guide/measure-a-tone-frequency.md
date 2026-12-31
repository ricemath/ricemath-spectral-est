# Measure a tone frequency

Use `tone_frequency` to find the strongest tone in complex samples.
The result is in cycles per sample.
Multiply it by the sample rate to get hertz.

Rust: the repeating complex samples describe a rotating signal in volts.

```rust
use ricemath_spectral_est::{tone_frequency, Complex, Error};
fn main() -> Result<(), Error> {
    let cycle = [Complex::new(1.0f64, 0.0), Complex::new(0.0, 1.0),
                 Complex::new(-1.0, 0.0), Complex::new(0.0, -1.0)];
    let x: [_; 16] = core::array::from_fn(|j| cycle[j % 4]); // V
    let mut work = [Complex::new(0.0, 0.0); 16];
    let frequency = tone_frequency(&x, &mut work)?;
    println!("{frequency:.6} cycles/sample");
    println!("{:.6} Hz", frequency * 100.0); // 100 samples/s
    Ok(())
}
```

Python uses complex numbers for the same signal.

```python
import pyrmathspectralest as se
x = [1+0j, 1j, -1+0j, -1j] * 4  # V
frequency = se.tone_frequency(x)
print(f"{frequency:.6f} cycles/sample")
print(f"{frequency * 100.0:.6f} Hz")  # 100 samples/s
```

Both examples print:

```output
0.250000 cycles/sample
25.000000 Hz
```

## Inputs

| Name | Unit | Range | Outside it |
| --- | --- | --- | --- |
| x | V | At least 4 finite complex samples; not all zero | Length or input error |
| work (Rust) | V | At least `x.len()` complex entries | Length error |

## Errors

`Error::Length` names a short `x` or `work`; give it more entries.
`Error::InvalidInput` names invalid samples; check the data and its scale.
`Error::Overflow` means a size or value cannot fit; reduce the size or scale.
Python raises `ValueError` for an input error, and `OverflowError` for overflow.

## Pitfalls

The result lies from -0.5 to 0.5 cycles per sample.
A negative frequency describes the other direction of rotation.
The result does not supply the sample rate.
Rust `f32` rounds the windowed samples; use `f64` when frequency precision matters.
Python uses `f64`.
Use `naff` to search for more than one tone.

## Related

See [tone rules](../../spec/tone_frequency.yaml), [functions](../pages/functions.md#tone_frequency),
[power spectra](estimate-a-power-spectrum.md) and [uncertainty](numbers-with-an-uncertainty.md).

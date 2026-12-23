# ricemath-spectral-est

Spectrum estimation for f32 and f64 with stated statistics: windows, Welch, short-time Fourier transform, multitaper with F-test, Lomb-Scargle for uneven samples and precise frequency finding, each with uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_spectral_est::{CosineWindow, Symmetry, cosine_window};
let mut w = [0.0; 4];
cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut w).unwrap();
assert_eq!(w, [0.0, 0.5, 1.0, 0.5]);
```

## Functions

- `stft`, `istft`, `stft_u`, `analytic_signal`, `analytic_signal_u`

- `welch`, `welch_u`, `Welch`, `WelchOptions`, `WelchUncertainty`, `Scaling`, `Detrend`
- `multitaper`, `multitaper_adaptive`, `multitaper_f_test`, `multitaper_u`, `Tapers`, `Weighting`, `MultitaperUncertainty`
- `lomb_scargle`, `lomb_scargle_fast`, `fast_scratch_len`, `lomb_scargle_u`, `false_alarm_probability`, `LombScargle`, `LombScargleUncertainty`
- `tone_frequency`, `tone_frequency_u`, `naff`

- `kaiser`, `dpss`, `noise_bandwidth`, `coherent_gain`
- `cosine_window`, `polar`, types `Complex`, `ComplexVariance`, `CosineWindow` and `Symmetry`

## Limits

No ARMA or other time-series models. The fast Lomb-Scargle method has its own private non-uniform transform, and does not use `ricemath-nufft`. Each library has its own private FFT: no library of this family depends on another.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## C library

The `capi/` workspace crate provides static and shared C libraries.
See [the C API](docs/c-api.md) for build steps, buffer rules, and an example.

## Python package

The `python/` directory holds the package `pyrmathspectralest`. It calls the C library with `ctypes`, has no dependency, and is not published. See `python/README.md`.

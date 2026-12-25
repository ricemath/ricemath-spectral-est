# ricemath-spectral-est

This library tells you which frequencies are in a signal, and how much power each one carries. It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.

**What you can do with it:**

- Cut a window shape for your data: `cosine_window`, `kaiser` or `dpss`.
- Estimate the power at each frequency of a long recording, with averaging: `welch`, or `Welch` for data in blocks.
- See how the frequencies change over time: `stft`, and go back to the signal with `istft`.
- Get the envelope and the phase of a real signal: `analytic_signal`.
- Estimate a spectrum from a short record and test for a pure tone: `multitaper`, `multitaper_adaptive` and `multitaper_f_test`.
- Find periods in samples taken at uneven times: `lomb_scargle` and `lomb_scargle_fast`.
- Find the exact frequency of one or more tones: `tone_frequency` and `naff`.
- Carry measurement errors through to the result: `welch_u`, `stft_u`, `multitaper_u`, `lomb_scargle_u` and `tone_frequency_u`, then `polar` for amplitude and phase.

The library is `no_std`, does not allocate, and gives the same bits on every platform through libm. It works with `f32` and `f64`. See [docs/pages/functions.md](docs/pages/functions.md) for a plain-words guide with drawings, and a section for each function.

## Sources

<!-- bibliography:start -->
Sources: 27 of 53 public functions have a complete source and method; 26 are in the gap list. See [docs/pages/bibliography.md](docs/pages/bibliography.md).
<!-- bibliography:end -->

## Status

Started. The crate has the version 0.1.0. `PLAN.md` lists the functions that follow.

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

Each public function has a spec file in `spec/` (formula, range, sources and checks). The measured error of every fixture function is in `docs/validation-report.json`; the gate makes it again with `cargo run --example validation_report`.

A pure Go port of every function is in `go/` (package `spectralest`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_spectral_est`, generic over `Float` and `Long_Float`); see [docs/ada.md](docs/ada.md).

## Python package

The `python/` directory holds the package `pyrmathspectralest`. It calls the C library with `ctypes`, has no dependency, and goes to PyPI on a `py-v` tag. See `python/README.md`.

## Fortran package

The `fortran/` directory has an `iso_c_binding` module and an fpm package.
It calls every C function in both precisions. See [the Fortran page](fortran/README.md).

- [Excel add-in](docs/excel.md)
- MATLAB and Octave functions: [docs/matlab.md](docs/matlab.md)
- Perl module `Math::RiceMath::SpectralEst`: [docs/perl.md](docs/perl.md)

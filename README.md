# ricemath-spectral-est

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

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

The library is `no_std`, does not allocate, and gives the same bits on every platform through libm. It works with `f32` and `f64`. See [docs/pages/functions.md](docs/pages/functions.md) for a plain-words guide with drawings, and a section for each function. For results with an uncertainty, read [docs/guide/numbers-with-an-uncertainty.md](docs/guide/numbers-with-an-uncertainty.md).

## Sources

The [bibliography](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/bibliography.md) names the source of each function.

## Install

```text
cargo add ricemath-spectral-est
```

The crate has the version 0.1.0. To build without default features, add this line to `Cargo.toml`:

```toml
ricemath-spectral-est = { version = "0.1.0", default-features = false }
```

The `std` feature is an empty compatibility feature; this crate remains `no_std` with or without it. The `python-replay` feature enables the Python replay test.

## Quick start

This program makes a Hann window of 4 points and prints it.

```rust
use ricemath_spectral_est::{CosineWindow, Symmetry, cosine_window};

fn main() {
    let mut w = [0.0; 4];
    cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut w).unwrap();
    println!("{:?}", w);
}
```

It prints:

```text
[0.0, 0.5, 1.0, 0.5]
```

## Functions

Public data types: `Complex`, `ComplexVariance`, `CorrelationInterval`, `CosineWindow`, `DampedRandomWalk`, `Detrend`, `DrwMean`, `Error`, `ExcessVariance`, `Float`, `Interpolate`, `LombScargle`, `LombScargleUncertainty`, `MultitaperUncertainty`, `Polar`, `Scaling`, `StructureEstimator`, `Symmetry`, `Tapers`, `Weighting`, `Welch`, `WelchOptions`, `WelchUncertainty`.

The sealed primitive trait also provides `Float::from_f64`, `Float::to_f64`, `Float::is_finite`, `Float::round`, `Float::sqrt`, `Float::cos`, `Float::ln`, `Float::exp`, `Float::sin_cos`, `Float::atan2`, `Float::hypot`.

**Number types.** Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers that carry an uncertainty. The form `name_ratio` takes integers and exact ratios. A ratio gives an exact result when the formula has only addition, subtraction, multiplication, division and whole powers. An integer of 64 bits that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of the forms of each function. For example, `kaiser(0.0, &mut w)` fills a window `w` of four points with `[1.0, 1.0, 1.0, 1.0]`, and `kaiser_ratio(0, &mut w)` gives the same values from the integer 0.


The guide [docs/pages/functions.md](docs/pages/functions.md) has a section for each function. The public functions and types are:

- `Complex::new`, `DampedRandomWalk::from_driving_amplitude`, `DampedRandomWalk::from_sf_infinity`
- `Welch::new`, `Welch::push`, `Welch::finish`
- `periodogram`, `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2`, `cross_spectrum_scratch_len`
- `stft`, `istft`, `stft_u`, `analytic_signal`, `analytic_signal_u`

- `welch`, `welch_u`, `Welch`, `WelchOptions`, `WelchUncertainty`, `Scaling`, `Detrend`
- `multitaper`, `multitaper_adaptive`, `multitaper_f_test`, `multitaper_u`, `Tapers`, `Weighting`, `MultitaperUncertainty`
- `lomb_scargle`, `lomb_scargle_fast`, `fast_scratch_len`, `lomb_scargle_u`, `false_alarm_probability`, `LombScargle`, `LombScargleUncertainty`
- `tone_frequency`, `tone_frequency_u`, `naff`

- `kaiser`, `dpss`, `noise_bandwidth`, `coherent_gain`
- `drw_covariance`, `drw_covariance_u`, `drw_structure_function`, `drw_structure_function_u`, `drw_power`, `drw_power_u`, `bending_power_law`, `bending_power_law_u`, `broken_power_law`, `broken_power_law_u`, `drw_log_likelihood`, `drw_fit_mean`, `drw_simulate`, `DampedRandomWalk`
- `structure_function`, `interpolated_cross_correlation`, `discrete_correlation`, `excess_variance`, `correlation_interval`, `correlation_interval_u`
- `cosine_window`, `polar`, types `Complex`, `ComplexVariance`, `CosineWindow` and `Symmetry`

## Release notes

Version 0.1.0 is the first version. The list of changes is in [CHANGELOG.md](CHANGELOG.md).

## Limits

No ARMA or other time-series models. The fast Lomb-Scargle method has its own private non-uniform transform, and does not use `ricemath-nufft`. Each library has its own private FFT: no library of this family depends on another.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## C library

The `capi/` workspace crate provides static and shared C libraries.
See [the C API](docs/c-api.md) for build steps, buffer rules, and an example.

Each public function has a spec file in `spec/` (formula, range, sources and checks). The measured error of every fixture function is in `docs/validation-report.json`; make it again with `cargo run --example validation_report`.

A pure Go port of every function is in `go/` (package `spectralest`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_spectral_est`, generic over `Float` and `Long_Float`); see [docs/ada.md](docs/ada.md).

## Python package

The `python/` directory holds the package `pyrmathspectralest`. It calls the C library with `ctypes`, has no dependency, and goes to PyPI on a `py-v` tag. See `python/README.md`.

## Fortran package

The `fortran/` directory has an `iso_c_binding` module and an fpm package.
It calls every C function in both precisions. See [the Fortran page](fortran/README.md).

- [Task guides](docs/guide/index.md)
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave functions: [docs/matlab.md](docs/matlab.md)
- Perl module `Math::RiceMath::SpectralEst`: [docs/perl.md](docs/perl.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# Cross spectrum, coherence and transfer function (Rust)

Later tasks for other languages read the signatures below. `T` is `f32` or `f64`.

```rust
pub fn periodogram<T: Float>(x: &[T], rate: T, window: &[T], scaling: Scaling, detrend: Detrend, power: &mut [T], scratch: &mut [T]) -> Result<(), Error>;
pub fn cross_spectrum<T: Float>(x: &[T], y: &[T], rate: T, window: &[T], options: WelchOptions, out: &mut [Complex<T>], scratch: &mut [T]) -> Result<usize, Error>;
pub fn coherence<T: Float>(x: &[T], y: &[T], rate: T, window: &[T], options: WelchOptions, out: &mut [T], scratch: &mut [T]) -> Result<usize, Error>;
pub fn transfer_h1<T: Float>(x: &[T], y: &[T], rate: T, window: &[T], options: WelchOptions, out: &mut [Complex<T>], scratch: &mut [T]) -> Result<usize, Error>;
pub fn transfer_h2<T: Float>(x: &[T], y: &[T], rate: T, window: &[T], options: WelchOptions, out: &mut [Complex<T>], scratch: &mut [T]) -> Result<usize, Error>;
pub fn cross_spectrum_scratch_len<T: Float>(n: usize) -> Option<usize>;
```

`out` has `n/2 + 1` entries. `scratch` has `cross_spectrum_scratch_len(n)` entries (`2n` for `f64`, `6n` for `f32`); `periodogram` needs `n` more because it calls `welch`.
The return value is the number of segments.

## Conventions

- Kernel `exp(-2 pi i j k / n)`. `x` is conjugated: `Pxy = mean(conj(X) * Y)`. A delay of `d` samples gives the phase `-2 pi k d / n`.
- Same segments, windows, detrending and scaling as `welch`. `x` and `y` have the same length.
- A bin with zero power gives 0 for coherence, `H1` (`Pxx = 0`) and `H2` (`Pxy = 0`).
- `coherence` with one segment is an error (names `x`).
- Method: Welch averaging, derived from the definition (read: none, locator: missing). No constant is typed from memory.

## Accuracy

Reference values: `tools/oracle/gen_cross.py` (mpmath, 40 digits, direct sums, no shared code with the crate), in `tests/fixtures/cross.tsv`. The tests in `tests/cross.rs` accept a difference of `1e-10` times the largest value for `f64`. The test checks 3 segment layouts, 2 windows, 2 detrend modes and 2 scalings.

## Left out

- `cross_spectrum_u`, `coherence_u`, `transfer_h1_u` and `transfer_h2_u`: not written in this task. A first-order rule exists for noise in the samples, but the rule for the ratios needs the covariance between `Pxy`, `Pxx` and `Pyy` across overlapping segments. This is for a later task.
- `periodogram_u`: it equals `welch_u` with one segment; use that function.
- `capi/` and other languages: the next tasks.

## Languages that have the functions now

- Rust: all five functions and `cross_spectrum_scratch_len`.
- Go (`go/cross.go`): `Periodogram`, `CrossSpectrum`, `Coherence`, `TransferH1`, `TransferH2`, `CrossSpectrumScratchLen`. Tests in `go/cross_test.go`.
- Ada (`ada/src/ricemath_spectral_est-cross.ads`): `Periodogram`, `Cross_Spectrum`, `Coherence`, `Transfer_H1`, `Transfer_H2`, `Scratch_Len`. Tests in `ada/tests/test_cross.adb`. The test program was built here but not run.
- WebAssembly, JavaScript and the Excel add-in: not yet. Both call the C functions of `capi/`, and `capi/` has no cross-spectrum function. `capi/` is outside the files that this task may change. A task for `capi/` must come first.
- C library (`capi/`): `rm_spectralest_periodogram`, `rm_spectralest_cross_spectrum`, `rm_spectralest_coherence`, `rm_spectralest_transfer_h1`, `rm_spectralest_transfer_h2`, `rm_spectralest_cross_spectrum_scratch_len`, each with an `_f32` twin. Tests in `capi/tests/cross.rs`.
- Python (ctypes module): all six functions. Tests in `python/tests/test_package.py`.
- C#, Java, Perl, MATLAB, R, Fortran, COBOL: not yet. They call the C functions above.

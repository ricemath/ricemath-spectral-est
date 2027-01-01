# Benchmarks

## Welch with a stored sine and cosine table

`welch` keeps one table of the sine and cosine values of a segment, and finds each value by position. Before, each bin of each segment called `sin` and `cos` again. The result bits do not change.

Method: `cargo test --release --test bench_welch -- --ignored --nocapture`. The input is 64 segments of `f64` (no overlap, constant detrend, a window of ones). The time is the mean of 5 calls on one core.

| Window size `n` | Before | After | Faster by |
| --- | --- | --- | --- |
| 256 | 90.4 ms | 10.0 ms | 9.0 times |
| 1024 | 1385 ms | 159.8 ms | 8.7 times |

## Batch calls and SIMD candidates

A loop over a table in a slow language costs more than the formula. Three plain `f64` functions are called for each row of a table. Each has one `_batch` call in the module `batch` (`src/batch.rs`). The batch call writes into a slice of the caller and gives the same bits as the plain function.

The other public functions take whole arrays (windows, Welch, short-time Fourier transform, multitaper, Lomb-Scargle) or work on one walk setup. They have no batch call: the array is already the table.

This run measured no speed. No speed is stated here. No SIMD kernel exists.

| Function | Batch call | SIMD candidate | Reason |
| --- | --- | --- | --- |
| `drw_covariance` | `drw_covariance_batch` | No | Its main work is `exp`. |
| `drw_structure_function` | `drw_structure_function_batch` | No | Its main work is `exp`. |
| `drw_power` | `drw_power_batch` | Yes | Its main work is a fixed sequence of multiply, add and divide for each frequency. |

For the whole-array algorithms: `welch`, `stft` and `multitaper` are sums of products over an array, so a SIMD sum is a candidate, but a fixed sum order is needed to keep the bits. They stay as they are in this task.

Include `ricemath_spectral_est_batch.h` for the C table calls.
The C calls have the prefix `rm_spectralest_` and take `rm_drwbatchargs`.
`x` and `out` have the same length. `std_dev` and `tau` describe one walk for the table.
`first` and `error` each have one element, with separate staging storage.
A successful call returns zero and writes all results, including NaN for failed elements.
`first` is `SIZE_MAX` when no element failed. Otherwise it is the first failed index,
and `error` holds that scalar error. A buffer error returns a status and leaves outputs unchanged.

Python exports the same three `_batch` names. Pass `(inputs, Walk(std_dev, tau), output)`.
Inputs and output are one-dimensional buffers of native doubles, such as `array('d')`.
Strided buffers are supported. Output must be writable and have the same length as input.
The return is `None` on success, or `(first_index, SpectralEstError)` for an element error.
Buffer errors raise an exception. The caller can reuse the output buffer.

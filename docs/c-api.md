# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

Build offline with `cargo build --offline --release -p ricemath-spectral-est-capi`.
The outputs are `target/release/libricemath_spectral_est_capi.a` and the shared
library for the target platform. Include `capi/include/ricemath_spectral_est.h`.
Link with `-L target/release -lricemath_spectral_est_capi -ldl -lpthread -lm`.
For a shared build, put that directory on the platform library search path.
The crate also emits an rlib for Rust ABI tests. It is not published.

Each Rust free function has `rm_spectralest_<name>` for double and
`rm_spectralest_<name>_f32` for float. Each call takes a request struct by value
and an optional `rm_detail *`. The generated header defines each field.
Generic float functions use `double` or `float`. Counts and lengths use `size_t`.
`fast_scratch_len` uses `size_t` for its result in both exports.
There are no 128-bit integer arguments or text-returning functions in this crate.

## Buffers and ownership

A view has `data` and `len`. A buffer has `data`, `len`, and `staging`.
Lengths count elements. Each buffer needs two initialized arrays of `len` elements.
The staging array has the same element type as the data array.
Null is valid for an empty array. Scalar results use a buffer of length one.
Every nonempty pointer must be aligned and valid for its full length.
The caller must keep storage alive for the call. The library cannot check allocation
bounds or whether a nonnull address is mapped. These are caller preconditions.

Writable arrays, staging arrays, and error detail must be separate from all other
arrays. Read-only arrays may overlap each other. No concurrent call may access a
writable array. Calls with separate storage can run in parallel.

The library copies each data buffer into staging. It calls Rust on staging, then
copies all staging buffers back only on success. This includes scratch and work.
On error all data buffers stay unchanged. Staging contents are unspecified.
The C boundary has no heap allocation or thread-local state. An unexpected Rust
unwind is caught and returns internal error. A process abort cannot be caught.
The Rust algorithms do not panic for valid caller storage.

## Status and detail

| Status | Meaning |
| --- | --- |
| 0 | Success. Detail is cleared. |
| 1 | Invalid input, enumeration, alignment, or overlap. |
| 2 | Invalid length. |
| 3 | Numeric or pointer range overflow. |
| 4 | Null pointer for a nonempty array. |
| 5 | Internal error. |

Detail contains the status, argument name, and reason. Its text is zero-terminated
UTF-8 in fixed arrays. Length errors name the slice. Overflow names the function.
An invalid detail pointer or overlap with detail returns a status without writing
detail. The length check does not read the pointed-to memory.

Window values are rectangular=0, Hann=1, Hamming=2, Blackman=3,
Blackman-Harris=4, and flat top=5. Symmetry is symmetric=0 or periodic=1.
Detrend is none=0 or constant=1. Scaling is density=0 or spectrum=1.
Weighting is equal=0 or adaptive=1. `fit_mean` is 0 or 1.
Other values give an input error.

## Functions and units

All input lengths and buffer requirements are those of the Rust function with the
same name. `scratch` and `work` hold intermediate values and have no output units.
The header states whether these use float, double, or complex elements. In particular,
DPSS, multitaper, and fast Lomb-Scargle scratch use double in both precisions.

| Function | Inputs | Result and units |
| --- | --- | --- |
| cosine_window | window, symmetry; output length sets size | Dimensionless window. |
| kaiser | beta; output length sets size | Dimensionless window. |
| dpss | half_bandwidth (`n*W`), count | Unit-energy tapers in `out`; concentration in `ratios`; work needs `3*n` doubles. |
| coherent_gain | window | Mean window value in scalar result. |
| noise_bandwidth | window | Equivalent noise bandwidth in bins in scalar result. |
| polar | complex value and variance | Amplitude in sample units and phase in radians, with standard uncertainties. Zero within uncertainty is an input error. |
| welch | samples, rate, window, overlap, detrend, scaling | One-sided power in `power`. Density is sample units squared per rate unit; spectrum is sample units squared. |
| welch_u | welch inputs and std_dev | Same power, standard uncertainty, noise bias, and degrees of freedom. |
| periodogram | samples, rate, window, detrend, scaling | One-sided power of one segment in `out`. `scratch` needs `3*n` values for `f64` and `7*n` for `f32`. |
| cross_spectrum | x, y, rate, window, overlap, detrend, scaling | Complex cross power `mean(conj(X)*Y)` in `out` (`n/2+1` entries); scalar result is the segment count. `scratch` has `rm_spectralest_cross_spectrum_scratch_len` values. |
| transfer_h1, transfer_h2 | cross_spectrum inputs | Complex transfer function `Pxy/Pxx` (H1) or `Pyy/Pyx` (H2) in `out`. A bin with zero power gives 0. |
| coherence | cross_spectrum inputs | Real value from 0 to 1 in `out`. One segment is an input error. |
| cross_spectrum_scratch_len | n | Scratch length in elements in scalar result. |
| excess_variance | y, std_dev | `out` has 8 values: mean, variance, noise variance, excess variance, normalized excess variance, its standard error, fractional variability and its standard error. The last two are NaN when the excess variance is not above 0. |
| structure_function | t, y, std_dev, lag_edges, estimator (0 root mean square, 1 mean absolute) | `squared` (one value for each bin), `pairs` (`uint64_t`, one for each bin) and `work` (`double`, `3 m` values for `m` bins). |
| interpolated_cross_correlation | t_a, a, t_b, b, lags, mode (0 first, 1 second, 2 both), min_pairs | `correlation` and `pairs` (`size_t`) have one value for each lag. `min_pairs` is 3 or more. |
| discrete_correlation | t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges | `correlation`, `std_err`, `pairs` (`uint64_t`) have one value for each bin. `work` has `2 m` `double` values. |
| correlation_interval | r, pairs | `out` has 2 values: lower and upper error of the correlation `r`. |
| drw_covariance, drw_structure_function, drw_power | x (lag or frequency), std_dev, tau | `out` has 1 value. |
| drw_covariance_u, drw_structure_function_u, drw_power_u | the same, with std_dev_u, tau_u | `out` has 2 values: the value and its standard uncertainty. |
| bending_power_law, broken_power_law | frequency, amplitude, knee_frequency, slope_low, slope_high | `out` has 1 value. |
| drw_from_driving_amplitude, drw_from_sf_infinity | amplitude, tau | `out` has 2 values: the long-term standard deviation and tau. |
| drw_log_likelihood | t, y, std_dev, mean, walk_std_dev, tau | `out` has 1 value. |
| drw_fit_mean | t, y, std_dev, walk_std_dev, tau | `out` has 3 values: best mean, its standard error and the log-likelihood. |
| drw_simulate | t, std_dev, mean, walk_std_dev, tau, seed (`uint64_t`) | `out` has one simulated value for each sample time. |
| stft | samples, window, hop in samples | Complex windowed DFT in `out`; scalar result is frame count. |
| stft_u | stft inputs and std_dev | Same values and complex variance for each bin. |
| istft | complex frames, window, hop | Real samples in `out`; scalar result is covered sample count. |
| analytic_signal | real samples | Complex analytic samples in sample units. |
| analytic_signal_u | samples and std_dev | Same values and complex variance for each sample. |
| multitaper | samples, rate, half_bandwidth, taper_count | Equal-weight one-sided density in `power`. |
| multitaper_adaptive | same inputs | Adaptive one-sided density in `power`. |
| multitaper_f_test | same inputs, at least two tapers | Dimensionless line F statistic in `f`. |
| multitaper_u | same inputs, std_dev, weighting | Power, standard uncertainty, noise bias, and degrees of freedom. |
| lomb_scargle | times, samples, std_dev, frequencies, terms, fit_mean | Dimensionless normalized power per frequency. Frequencies are cycles per time unit. |
| lomb_scargle_fast | same inputs, uniformly spaced frequencies, scratch | Same normalization, fast approximation. |
| lomb_scargle_u | same inputs | Same power, standard uncertainty, and bias. |
| fast_scratch_len | frequency count, terms, fit_mean | Required number of doubles in scalar result. |
| false_alarm_probability | power, samples, terms, fit_mean | Dimensionless probability in scalar result. |
| tone_frequency | complex samples and complex work | Cycles per sample in scalar result. |
| tone_frequency_u | complex samples, complex std_dev, work | Frequency and standard uncertainty in scalar result. |
| naff | complex samples, count, complex work | Frequencies in cycles per sample in `out`, strongest first. |

Complex values have real and imaginary fields. Complex variance has real variance,
imaginary variance, and covariance, in sample units squared. Samples have independent
errors. Standard uncertainties are finite and nonnegative. Use one value for all
samples or one per sample. Complex samples need a value for each real and imaginary
part. Invalid uncertainties name `std_dev`. Linear transform variances are exact.
Power and tone uncertainties use the first derivative. Their noise bias is reported
separately. The value part has the same bits as the plain function. Zero sample
uncertainty gives zero output uncertainty. `polar` gives amplitude and phase uncertainty
from complex variance, and rejects a value that is zero within uncertainty.

## Streaming Welch

`rm_spectralest_welch_new`, `rm_spectralest_welch_push`, and
`rm_spectralest_welch_finish` expose the Rust `Welch` methods in both precisions.
They use `rm_welchstreamargs` or `rm_welchstreamargsf32` by value.
Supply the same settings and buffers for all calls in one stream.
`archive` holds all samples so far. Its length is the stream capacity.
`used` and `result` are buffers of one `size_t`. New clears `used` and starts
an empty spectrum. Push appends `x` and updates the unnormalized sums in `power`.
Finish normalizes `power` and returns the complete segment count in `result`.
For new and finish, `x` must be empty. New and push set `result` to zero.
Each push replays the retained history through Rust's streaming methods.
Its cost grows with the sample history. No opaque Rust references persist across
calls. An archive that is too short returns a length error and changes no data.
All three operations use the same staging and error rules as the other exports.

## Complete example

Compile the following with
`cc -std=c99 -I capi/include example.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm`.
The program prints the text block below.

```c
#include "ricemath_spectral_est.h"
#include <stdio.h>

int main(void)
{
    double out[4] = {0};
    double staging[4] = {0};
    const rm_cosinewindowargs args = {1, 1, {out, 4, staging}};
    if (rm_spectralest_cosine_window(args, NULL) != RM_OK) {
        return 1;
    }
    (void)printf("%.1f %.1f %.1f %.1f\n", out[0], out[1], out[2], out[3]);
    return 0;
}
```

```text
0.0 0.5 1.0 0.5
```

## Prebuilt archives

You do not need a Rust toolchain to use the C library. Each `v*` or `c-v*` tag
makes a release with one archive per platform and a `SHA256SUMS` file.
Each archive has `include/`, `lib/` (shared and static library), and the licences.

1. Download the archive for your platform and `SHA256SUMS` from the release.
2. Run `sha256sum -c SHA256SUMS --ignore-missing`.
3. Unpack the archive.
4. Compile with `-I <dir>/include`. Link with `-L <dir>/lib -lricemath_spectral_est_capi`.
5. At run time, put `<dir>/lib` on the library search path.
   On Windows, link `ricemath_spectral_est_capi.dll.lib` and put the DLL next to the program.

Platforms: Linux x86_64 and aarch64, macOS x86_64 and aarch64, Windows x86_64 and aarch64.

| Archive | Processor | Use |
| --- | --- | --- |
| `<name>-<version>-<target>` | Baseline for the target | Normal. Recommended. |
| `<name>-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 (AVX2) | Only if your processor has v3. |
| `<name>-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 (AVX-512) | Only if your processor has v4. |
| `<name>-<version>-x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 (AVX2) | Only if your processor has v3. |
| `<name>-<version>-x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 (AVX-512) | Only if your processor has v4. |

The level archives use no fused multiply-add, so their results have the same bits as the normal archive.
Before packing, the workflow replays the fixtures on each level. A machine without v4 builds the v4 archive and does not run it; the release text says so.
To see the level of your processor: on Linux, run `grep -o -w -E 'avx2|avx512f' /proc/cpuinfo | sort -u` (`avx2` means v3, `avx512f` plus `avx2` means v4 is likely; the full v4 set is avx512f, bw, cd, dq and vl). On Windows, run `python tools/c_level_check.py x86-64-v4`.
A manual start of the workflow builds and tests the archives. It does not publish.

## Release notes

Version 0.1.0.

## Technical notes

- The gate compiles the complete example and compares its output with the text block of that section.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

Use the plain name for `double` and the `_f32` ending for `float`.
Use `_ratio` for `rm_ratio { int64_t num; int64_t den; }` inputs.
Use `_i64` for `int64_t` inputs. An `int32_t` fits with no loss.
C converts an `int64_t` to `double` without a message, even above 2^53.
The integer form checks this conversion. An integer that double cannot hold
exactly gives status 1. A ratio with denominator zero also gives status 1.
A ratio is reduced before the integer check. Negative denominators are valid.
Noninteger ratios are rounded once to double. These functions have rounded
results in the shared index, so their result buffers still hold double.
There is no exact-result formula in the current C index. An exact result would
need an `rm_ratio` result and status 3 when its integers do not fit in 64 bits.
A float result can overflow; check the status and the result for finiteness.
The existing native float behavior is preserved.

For example, call `broken_power_law` with frequency 2, amplitude 3,
knee frequency 1, low slope 0, and high slope 1. The result is 1.5.
The plain request uses `double` and `rm_buffer_f64`; the `_f32` request uses
`float` and `rm_buffer_f32`, and also gives 1.5.
The `_ratio` request uses `{2,1}`, `{3,1}`, `{1,1}`, `{0,1}`, `{1,1}`
and gives double 1.5. The `_i64` request uses 2, 3, 1, 0, 1 and gives double 1.5.
All four calls use the same units and output transaction rules.

The following forms cannot use the current binding without extra storage.
The library does not allocate conversion arrays.

- `periodogram_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `periodogram_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `cross_spectrum_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `cross_spectrum_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherence_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherence_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h1_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h1_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h2_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `transfer_h2_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_log_likelihood_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_log_likelihood_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_fit_mean_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_fit_mean_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_simulate_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `drw_simulate_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `stft_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `stft_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `istft_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `istft_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `analytic_signal_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `analytic_signal_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `structure_function_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `structure_function_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `interpolated_cross_correlation_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `interpolated_cross_correlation_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `discrete_correlation_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `discrete_correlation_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `excess_variance_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `excess_variance_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_adaptive_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_adaptive_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_f_test_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `multitaper_f_test_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherent_gain_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `coherent_gain_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `noise_bandwidth_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `noise_bandwidth_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_fast_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `lomb_scargle_fast_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `welch_ratio`: Sample arrays need caller-owned conversion storage, which this binding does not have.
- `welch_i64`: Sample arrays need caller-owned conversion storage, which this binding does not have.

The C table calls take `double` arrays. Their other Rust number forms need
caller-owned conversion storage, which the C batch request does not have.

- `drw_covariance_batch_f32`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_covariance_batch_ratio`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_covariance_batch_i64`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_structure_function_batch_f32`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_structure_function_batch_ratio`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_structure_function_batch_i64`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_power_batch_f32`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_power_batch_ratio`: The C batch request has no conversion storage. Use the Rust form with its work buffer.
- `drw_power_batch_i64`: The C batch request has no conversion storage. Use the Rust form with its work buffer.

The index has no ratio or integer form for `tone_frequency`, `naff`,
`polar`, or `cosine_window`. Complex inputs have no ratio representation here.
Work-length helpers take counts and have no real input.

## Measured forms in Rust

- `bending_power_law_u`: not exported, the C form comes with its own task.
- `broken_power_law_u`: not exported, the C form comes with its own task.
- `correlation_interval_u`: not exported, the C form comes with its own task.

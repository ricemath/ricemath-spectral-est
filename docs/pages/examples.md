# Examples from daily work

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

Each example below is a complete program in `examples/daily_examples.rs`. The gate runs it and compares its output with the block at the end of this page.

## 1. Find the speed of a motor

A sensor on a motor takes 1024 samples each second (1024 Hz). The motor shakes at 64 Hz. [welch](functions.md#welch) cuts the record into segments of 256 samples with a [Hann](functions.md#cosine_window) window and 128 samples of overlap, and averages their spectra. The bin with the most power gives the frequency. One bin is 1024 / 256 = 4 Hz wide, so 64 Hz falls on bin 16.

## 2. Find the cycle of a star

A star is seen on 60 uneven nights over about 80 days. Its brightness repeats every 2.5 days. The nights are not evenly spaced, so use [lomb_scargle](functions.md#lomb_scargle) on frequencies from 0.005 to 0.5 cycles per day. The unit of the time is the day. The best frequency, turned into a period, is 2.5 days.

## 3. Measure a tune

A beam monitor gives one complex value on each turn of a particle ring. [tone_frequency](functions.md#tone_frequency) finds the frequency of the tone, finer than the frequency grid. The unit is cycles per turn. The tone has 0.31 cycles per turn.

## Output

```output
motor peak: 64.00 Hz
star period: 2.50 days
tune: 0.3100 cycles per turn
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- user-page -->

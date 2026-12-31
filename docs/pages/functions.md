# ricemath-spectral-est

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

## In plain words

This library tells you which frequencies are in a signal, and how much power each one carries. It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.

**What you can do with it:**

- Get a result with its standard uncertainty: read the [guide for numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

- Cut a window shape for your data: [cosine_window](#cosine_window), [kaiser](#kaiser) or [dpss](#dpss).
- Estimate the power at each frequency of a long recording, with averaging to calm the noise: [welch](#welch), or [Welch](#welch-type) when the data come in blocks.
- See how the frequencies change over time: [stft](#stft), and go back to the signal with [istft](#istft).
- Get the envelope and the phase of a real signal: [analytic_signal](#analytic_signal).
- Estimate a spectrum from a short record with little leakage, and test for a pure tone: [multitaper](#multitaper), [multitaper_adaptive](#multitaper_adaptive) and [multitaper_f_test](#multitaper_f_test).
- Find periods in samples taken at uneven times, such as a night of star observations: [lomb_scargle](#lomb_scargle) and [lomb_scargle_fast](#lomb_scargle_fast).
- Find the exact frequency of one or more tones, finer than the frequency grid: [tone_frequency](#tone_frequency) and [naff](#naff).
- Carry measurement errors through to the result: [welch_u](#welch_u), [stft_u](#stft_u), [multitaper_u](#multitaper_u), [lomb_scargle_u](#lomb_scargle_u) and [tone_frequency_u](#tone_frequency_u). Then turn a complex value with its variance into amplitude and phase with [polar](#polar).

**Which language has which function:** the table in [docs/language-coverage.md](../language-coverage.md) lists each function that a language folder has under another name or does not have, with the reason. `tools/check_language_functions.py` checks it against the C header on each gate run.

**Who uses it:**

- Vibration engineers, to find the rotation speed or a resonance in a sensor record.
- Astronomers, to look for a period in brightness measurements that were taken on irregular nights.
- Geophysicists and climate scientists, to find weak cycles in short, noisy records.
- Audio and radio engineers, to see the spectrum of a sound or a signal and how it changes with time.
- Accelerator physicists, to measure a tune (an oscillation frequency) to a fine fraction of a frequency bin.

**Main topics:**

- [Spectral density estimation](https://en.wikipedia.org/wiki/Spectral_density_estimation): find how the power of a signal spreads over frequency.
- [Window functions](https://en.wikipedia.org/wiki/Window_function): a smooth shape that reduces [spectral leakage](https://en.wikipedia.org/wiki/Spectral_leakage) when you cut a signal.
- [Welch's method](https://en.wikipedia.org/wiki/Welch%27s_method): average the spectra of overlapping segments to reduce noise.
- [Short-time Fourier transform](https://en.wikipedia.org/wiki/Short-time_Fourier_transform): the spectrum of each short frame, so you can see changes over time.
- [Multitaper method](https://en.wikipedia.org/wiki/Multitaper): use several special windows at once, to get a low-leakage spectrum and a test for a pure tone.
- [Least-squares spectral analysis](https://en.wikipedia.org/wiki/Least-squares_spectral_analysis) (Lomb-Scargle): fit waves to samples that are not evenly spaced.
- [Analytic signal](https://en.wikipedia.org/wiki/Analytic_signal): a complex version of a real signal, which gives its envelope and phase.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): carry the error of each sample into the error of the result.

**A small worked example.** A window of 4 points in the <abbr title="The form of a window made for spectra: the symmetric window of one more point, without its last value.">periodic</abbr> form of the [Hann window](https://en.wikipedia.org/wiki/Hann_function) has the values 0, 0.5, 1 and 0.5. This is the result of the example in the test suite:

```rust
use ricemath_spectral_est::{CosineWindow, Symmetry, cosine_window};
let mut w = [0.0; 4];
cosine_window(CosineWindow::Hann, Symmetry::Periodic, &mut w).unwrap();
assert_eq!(w, [0.0, 0.5, 1.0, 0.5]);
```

A second example gives a result for [welch](#welch). Four samples that all equal 1, a [sampling rate](https://en.wikipedia.org/wiki/Sampling_%28signal_processing%29#Sampling_rate) of 2, a window of four ones and no <abbr title="Detrending takes a mean or a slope out of each segment before the transform.">detrending</abbr> give the power `[2.0, 0.0, 0.0]` at the three frequencies 0, 0.5 and 1.

The library works with `f32` and `f64`. It is <abbr title="The crate does not need the Rust standard library, so it can run on a small chip.">`no_std`</abbr> and it does not allocate memory: you give it each buffer. Results are <abbr title="The same bits on every computer, because the library uses libm for each sine, cosine and square root.">bit-identical</abbr> on every platform.

**Number types.** Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers that carry an uncertainty. The form `name_ratio` takes integers and exact ratios. A ratio gives an exact result when the formula has only addition, subtraction, multiplication, division and whole powers. An integer of 64 bits that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of the forms of each function. For example, `kaiser(0.0, &mut w)` fills a window `w` of four points with `[1.0, 1.0, 1.0, 1.0]`, and `kaiser_ratio(0, &mut w)` gives the same values from the integer 0.

## Words to know

- [Sample](https://en.wikipedia.org/wiki/Sampling_%28signal_processing%29): one measured value of a signal at one time.
- [Sampling rate](https://en.wikipedia.org/wiki/Sampling_%28signal_processing%29#Sampling_rate): the number of samples for each unit of time. This library calls it `rate`.
- [Frequency](https://en.wikipedia.org/wiki/Frequency): how many cycles of a wave happen in one unit of time.
- [Power spectral density](https://en.wikipedia.org/wiki/Spectral_density#Power_spectral_density): power for each unit of frequency.
- [Periodogram](https://en.wikipedia.org/wiki/Periodogram): the squared size of the Fourier transform of one segment, scaled to power.
- [Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) (DFT) and [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) (FFT): the DFT splits samples into waves; the FFT is the fast way to compute it.
- Bin: one frequency slot of a transform. A segment of `n` samples gives bins at `k * rate / n`, for `k = 0, 1, ...`.
- [Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency): half of the sampling rate, the highest frequency that you can see.
- [Complex number](https://en.wikipedia.org/wiki/Complex_number): a number with a real part and an imaginary part. Here it holds the size and the phase of a wave.
- [Amplitude](https://en.wikipedia.org/wiki/Amplitude) and [phase](https://en.wikipedia.org/wiki/Phase_%28waves%29): how big a wave is and where it is in its cycle.
- [Window function](https://en.wikipedia.org/wiki/Window_function) and [spectral leakage](https://en.wikipedia.org/wiki/Spectral_leakage): the window reduces the leakage of a strong wave into other bins.
- [Detrending](https://en.wikipedia.org/wiki/Detrending): remove a mean or a slope from a segment before the transform. This library removes a constant.
- [Slepian sequence](https://en.wikipedia.org/wiki/Window_function#DPSS_or_Slepian_window) (DPSS): a window that keeps as much energy as possible in a chosen frequency band. The multitaper method uses several of them.
- [Hann window](https://en.wikipedia.org/wiki/Hann_function), [Hamming window](https://en.wikipedia.org/wiki/Window_function#Hamming_window), [Blackman window](https://en.wikipedia.org/wiki/Window_function#Blackman_window) and [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window): common window shapes.
- [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation), [variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance): how large the random error of a value is, and how two errors move together.
- [Degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_%28statistics%29): how many independent pieces of information stand behind a value. More is better.
- [F-test](https://en.wikipedia.org/wiki/F-test): a test that compares two variances. Here it asks if a line is bigger than the noise.
- [Hilbert transform](https://en.wikipedia.org/wiki/Hilbert_transform): shifts each frequency by a quarter cycle. It gives the imaginary part of the analytic signal.
- [Weighted least squares](https://en.wikipedia.org/wiki/Weighted_least_squares): fit a model so that precise samples count more than imprecise ones.
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): find the top of a curve by repeated steps along its slope.
- [Cramér–Rao bound](https://en.wikipedia.org/wiki/Cram%C3%A9r%E2%80%93Rao_bound): the smallest error that any method can reach for the frequency of a tone in noise.
- [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method): test a result by many random runs. The tests of this library use it for first-order uncertainties.

## How the parts fit together

![Map of the function groups: windows feed welch and the short-time Fourier transform, multitaper calls dpss, polar uses the value and variance from the u functions, and the uneven-time and tone groups stand alone.](../images/call-map.svg)

- **Windows and tapers** come first. [cosine_window](#cosine_window) and [kaiser](#kaiser) make a window. [coherent_gain](#coherent_gain) and [noise_bandwidth](#noise_bandwidth) measure it. [dpss](#dpss) makes the special windows that [multitaper](#multitaper) uses.
- **Averaged spectrum:** give a periodic window to [welch](#welch). Use [Welch](#welch-type) instead when you get the data in blocks. Add errors with [welch_u](#welch_u).
- **Frames:** [stft](#stft) gives one transform for each frame. [istft](#istft) turns the frames back to samples. [analytic_signal](#analytic_signal) works on the whole record.
- **Multitaper:** [multitaper](#multitaper) is the plain average. [multitaper_adaptive](#multitaper_adaptive) weights the tapers by their quality. [multitaper_f_test](#multitaper_f_test) finds pure tones. [multitaper_u](#multitaper_u) adds errors.
- **Uneven times:** call [fast_scratch_len](#fast_scratch_len) for the buffer size, then [lomb_scargle_fast](#lomb_scargle_fast) when the frequencies are evenly spaced. Use [lomb_scargle](#lomb_scargle) for any list of frequencies. Judge a peak with [false_alarm_probability](#false_alarm_probability).
- **Tones:** [tone_frequency](#tone_frequency) for one tone, [naff](#naff) for several. The input is complex.
- **Uncertainty:** each function with the ending `_u` returns the same value as its plain twin, and adds a standard uncertainty. [polar](#polar) then gives the amplitude and phase of a complex result with their uncertainty.
- A usual order for an evenly timed record: choose a window, call [welch](#welch) or [multitaper](#multitaper), then read the peaks. For an uneven record: [lomb_scargle_fast](#lomb_scargle_fast), then [false_alarm_probability](#false_alarm_probability).

![Curves of four windows: Rectangular is flat. Hann, Hamming and Blackman rise from the edges to 1 in the middle.](../images/windows.svg)

## Windows and window figures

A [window function](https://en.wikipedia.org/wiki/Window_function) is a list of weights. You multiply a segment of samples by it before the transform. These functions make a window and measure it.

### cosine_window

**In plain words:** Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for [welch](#welch) or [stft](#stft).

**Inputs:**
- `window`: the kind, one of `Rectangular`, `Hann`, `Hamming`, `Blackman`, `BlackmanHarris` or `FlatTop`.
- `symmetry`: `Periodic` for spectra, `Symmetric` for filter design.
- `out`: the buffer to fill. Its length is the window length, from 1 to `2^32 - 1`.

**Result:** The window values in `out`. A window of one point is 1. The two halves have the same bits. The periodic Hann window of 4 points is `[0.0, 0.5, 1.0, 0.5]`.

**It fails when:** `out` is empty or has more than `2^32 - 1` items (`Error::Length`).

**Method:** Sum of `(-1)^j a_j cos(2 pi j i / m)` over the terms `j`, where `m` is `out.len() - 1` (symmetric) or `out.len()` (periodic).

**More detail:** Each named window is a few cosine waves added together. Hann uses the weights 0.5 and 0.5. Hamming uses 0.54 and 0.46. Blackman uses 0.42, 0.5 and 0.08. The periodic form is the symmetric window of one more point without its last value, so its copies join without a jump in a spectrum estimate. The symmetric form has equal first and last values, which suits [filter design](https://en.wikipedia.org/wiki/Filter_design). Blackman-Harris has side lobes below -92 dB, and the flat-top window is made to read amplitudes.

![Curves of four windows: Rectangular is flat. Hann, Hamming and Blackman rise from the edges to 1 in the middle.](../images/windows.svg)

**How it fits:** Give the window to [welch](#welch), [stft](#stft) or [welch_u](#welch_u) as the `window` argument. Measure it with [coherent_gain](#coherent_gain) and [noise_bandwidth](#noise_bandwidth). For a window with a tunable side-lobe level, use [kaiser](#kaiser).

**Sources:** Harris 1978 (constants; not read). Method: docs/methods/window.md#cosine_window.

### kaiser

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Inputs:**
- `beta`: the shape number. It must be finite and not negative. `0` gives a flat window.
- `out`: the buffer to fill. Its length is from 1 to `u32::MAX`.

**Result:** The symmetric window values in `out`. A one-point window is 1. With `beta` 0, a window of 3 points is `[1.0, 1.0, 1.0]`.

**It fails when:** `beta` is not finite or is negative (an input error naming `beta`), or `out` is empty or too long (a length error naming `out`). On an error `out` is unchanged.

**Method:** The [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window) `I0(beta sqrt(1 - r*r)) / I0(beta)` with `r = 2i/(n-1) - 1`, where `I0` is a [modified Bessel function](https://en.wikipedia.org/wiki/Bessel_function#Modified_Bessel_functions).

**More detail:** A larger `beta` makes the window tighter in the middle and lower at the edges. The spectrum then leaks less, but the main peak gets wider. The code works with the logarithm of the scaled Bessel value, so a large `beta` does not overflow. The window is symmetric, so it suits filter design more than a spectrum estimate that needs a periodic window.

**How it fits:** Like [cosine_window](#cosine_window), it gives the `window` argument of [welch](#welch) and [stft](#stft). Check its figures with [noise_bandwidth](#noise_bandwidth) and [coherent_gain](#coherent_gain).

**Sources:** Harris 1978 (formula; not read). Method: docs/methods/taper.md#kaiser.

### dpss

**In plain words:** Makes the special windows (tapers) that the [multitaper](#multitaper) functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

**Inputs:**
- `half_bandwidth`: the time-bandwidth product `n*W`. It is finite and from above 0 to below `n/2`.
- `count`: the number of tapers, from 1 to `n`.
- `out`: space for `count` tapers of `n` samples each. Its length is `n * count`. The tapers lie one after the other.
- `ratios`: gets the band concentration of each taper, a number from 0 to 1. It needs at least `count` entries.
- `work`: scratch space of `3*n` `f64` values.

**Result:** `count` tapers with unit norm (the sum of squares is 1) in `out`, in order, and their concentrations in `ratios`. Even tapers have a positive sum. Odd tapers have a positive first lobe.

**It fails when:** `1 <= count <= n <= u32::MAX` is false, `out.len()` is not divisible by `count`, or `half_bandwidth` is not finite and in `(0, n/2)`. A length error names `ratios` or `work` if either is short. `Error::Overflow` when the iteration cannot give a finite norm. Input errors leave all buffers unchanged.

**Method:** Tridiagonal bisection and inverse iteration for the [discrete prolate spheroidal sequences](https://en.wikipedia.org/wiki/Window_function#DPSS_or_Slepian_window).

**More detail:** The tapers are the sequences of Slepian. The code finds them as eigenvectors of a tridiagonal matrix. The concentration of a taper (its `ratio`) is how much of its energy stays in the band of half-width `W`. The first taper has the highest concentration, and each later one has less. The work for the concentrations grows like `count * n * n`.

**How it fits:** [multitaper](#multitaper) and its relatives call this function inside, so you rarely call it yourself. Call it to see the tapers or to check their `ratios`.

**Sources:** Percival and Walden 1993 (algorithm; not read); Thomson 1982 (see-also; not read). Method: docs/methods/taper.md#dpss.

### coherent_gain

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values and each one is finite.

**Result:** The mean of the samples, `sum(window)/n`. For `[0.0, 1.0, 1.0, 0.0]` the result is `0.5`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, or has a value that is not finite.

**Method:** The sum of the values divided by their number. The code scales each sample before the sum to avoid overflow.

**More detail:** The [coherent gain](https://en.wikipedia.org/wiki/Window_function) of a window is its mean. A steady sine wave through a window shows up with its amplitude multiplied by this number. A rectangular window has a gain of 1. A tapered window has a gain below 1, because it lowers the samples near the edges.

**How it fits:** It pairs with [noise_bandwidth](#noise_bandwidth): the gain scales the height of a tone, and the bandwidth scales the noise. Make a window with [cosine_window](#cosine_window) or [kaiser](#kaiser) first.

**Sources:** written in the method section. Method: docs/methods/taper.md#coherent_gain.

### noise_bandwidth

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values, each one is finite, and the sum is not zero.

**Result:** The equivalent noise bandwidth in bins, `n*sum(w*w)/sum(w)^2`. A rectangular window gives `1.0`. The window `[0.0, 1.0, 0.0]` gives `3.0`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, has a value that is not finite, or has a zero sum. `Error::Overflow` when the result does not fit in the type.

**Method:** The ratio `n * sum(w^2) / sum(w)^2`, from the [equivalent noise bandwidth](https://en.wikipedia.org/wiki/Equivalent_noise_bandwidth) of a window.

**More detail:** Think of a filter that passes white noise like the window does, with a flat top of the height of the peak. Its width is the noise bandwidth. A wider value means that the window lets more noise into each bin. The rectangular window has the smallest value, 1 bin. Every other window is wider.

**How it fits:** Use it with [coherent_gain](#coherent_gain) when you read a peak from [welch](#welch) or [multitaper](#multitaper). The windows come from [cosine_window](#cosine_window) or [kaiser](#kaiser).

## Averaged power spectrum (Welch)

The [Welch method](https://en.wikipedia.org/wiki/Welch%27s_method) cuts a record into overlapping segments, takes the [periodogram](https://en.wikipedia.org/wiki/Periodogram) of each and averages them. The average is less noisy than one periodogram.

![How Welch averages overlapping segments: a signal is cut into three overlapping segments, each gives a periodogram, and the mean is the result.](../images/welch-segments.svg)

**Sources:** written in the method section. Method: docs/methods/taper.md#noise_bandwidth.

### welch

**In plain words:** Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

**Inputs:**
- `x`: the samples. Each is finite. There are at least `n` of them, where `n` is the window length.
- `rate`: the sampling rate in samples per unit of time. It is finite and above 0.
- `window`: the weights. Its length `n` is the segment length, from 1 to `u32::MAX`. Use a periodic window. Each value is finite, and the normalization must be finite and above 0.
- `options`: `overlap` (samples shared by two segments, less than `n`), `detrend` (`Constant`, the default, or `None`) and `scaling` (`Density`, the default, or `Spectrum`).
- `power`: the output, `n/2 + 1` entries.
- `scratch`: `3*n` entries of work space for `f64` and `7*n` for `f32`. The extra `2*n` (`f64`) or `6*n` (`f32`) entries hold a table of sine and cosine values.

**Result:** In `power`, the one-sided power at the frequencies `k*rate/n`. With `Density` the unit is the unit of `x` squared for each unit of frequency. With `Spectrum` it is power in each bin. Interior bins are doubled. DC and an even-length Nyquist bin are not. Extra entries of `power` and `scratch` stay unchanged. Four samples of 1 with `rate` 2, a window of four ones and no detrending give `[2.0, 0.0, 0.0]`.

**It fails when:** An input error names `x` (a value that is not finite, or fewer than `n` samples), `rate`, `window` or `overlap`. A length error names `power` or `scratch`. `Error::Overflow` when a power sum or the result does not fit; the output can be partial. Input errors leave the outputs unchanged. At most `u32::MAX` segments are supported.

**Method:** The mean of the periodograms of complete segments, with the hop `n - overlap` (the [Welch method](https://en.wikipedia.org/wiki/Welch%27s_method)). The segments have no padding, and trailing incomplete samples are ignored.

**More detail:** With `Detrend::Constant`, the code subtracts the mean of each segment before it applies the window. With `Density`, it divides by `rate` times the window energy, so the result is a [power spectral density](https://en.wikipedia.org/wiki/Spectral_density#Power_spectral_density). With `Spectrum`, it divides by the square of the window sum, so a sine wave of amplitude `A` that sits on the centre of a bin shows `A^2/2` in that bin. More segments give less noise. Overlapping segments give more segments from the same record, but they are not independent of each other. A window of the same length as `x` gives one periodogram.

**How it fits:** Make the window with [cosine_window](#cosine_window) or [kaiser](#kaiser). If the data arrive in blocks, use [Welch](#welch-type). To get the error of each bin, use [welch_u](#welch_u). For a short record with less leakage, try [multitaper](#multitaper).

**Sources:** Welch 1967 (algorithm; not read); Harris 1978 (see-also; not read). Method: docs/methods/welch.md#welch.

### Welch (type)

**In plain words:** A state that adds up a Welch average from blocks of samples. Use it when the whole record does not fit in memory, or when data arrive over time.

**Inputs:**
- `Welch::new(rate, window, options, power, scratch)` starts it with the same settings as [welch](#welch). `power` needs `n/2 + 1` entries and `scratch` needs `3*n` entries for `f64` and `7*n` for `f32`.
- `push(x)` adds a block of samples in time order. A block can have any length, even zero.
- `finish()` ends the run.

**Result:** `finish` writes the mean power into the `power` buffer and returns the number of complete segments. The block borders do not change the bits of the result. Only complete segments count.

**It fails when:** `new` fails for a bad `rate`, `window` or `overlap`, or a short `power` or `scratch`. `push` fails for a value that is not finite (the state stays unchanged), and with `Error::Overflow` for more than `u32::MAX` segments or a power sum that does not fit; discard the state then. `finish` fails when no complete segment came in, and with `Error::Overflow` when a result does not fit.

**Method:** The same mean of periodograms as [welch](#welch), built one segment at a time.

**More detail:** The state keeps the last `overlap` samples between calls, so that the next segment can start in the right place. `welch` itself uses this type: it pushes all of `x` at once and finishes. Use `finish` only once, since it takes the state by value.

**In other languages:** In C the state is `welch_new`, `welch_push` and `welch_finish`. JavaScript has the class `WelchStream` with `push` and `finish`. Perl has `welch_push`. Excel and MATLAB do not offer the stream: it keeps a state between calls, and a cell function or a MATLAB gateway call has none. Call [welch](#welch) on the whole record there.

**How it fits:** It gives the result of [welch](#welch) for data in pieces. The window comes from [cosine_window](#cosine_window) or [kaiser](#kaiser).

**Sources:** `Welch::new`: Welch 1967 (algorithm; not read) | `Welch::push`: Welch 1967 (algorithm; not read) | `Welch::finish`: Welch 1967 (algorithm; not read). Method: docs/methods/welch.md#welchnew.

### welch_u

**In plain words:** Does what [welch](#welch) does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Inputs:**
- `x`, `rate`, `window`, `options`, `power`: as for [welch](#welch).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each value is finite and not negative. The errors of two samples are independent.
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.
- `scratch`: `x.len() + 4*n` entries for `f64` and `x.len() + 8*n` for `f32`.

**Result:** `power` has the same bits as [welch](#welch). `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the expected power of the noise alone, and it is not subtracted. `uncertainty.degrees_of_freedom` is the equivalent degrees of freedom for white Gaussian input. A zero `std_dev` gives zero uncertainty and zero bias. In the doc example, `std_dev` 0.1 gives a bias of 0.01 and `[1.0; 2]` degrees of freedom.

**It fails when:** The input errors of [welch](#welch) apply. A `std_dev` of the wrong length, with a negative value or with a value that is not finite names `std_dev`. A short uncertainty buffer names its field. A short workspace names `scratch`. Size arithmetic or a result that is not finite gives `Error::Overflow`, and the outputs can be partial. Input errors leave the outputs unchanged.

**Method:** The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) by the first derivative of the power, which is a quadratic form of the samples. The degrees of freedom are `tr(A)^2 / tr(A*A)` for the quadratic power matrix `A`.

**More detail:** Power is the square of a transform, so it is not linear in the samples. The standard uncertainty is therefore a first-order value, good for small errors. The derivatives of a shared sample are added across the segments before their squares are summed. The bias is the exact mean power of the noise alone, with the constant detrending taken into account. The degrees of freedom describe white Gaussian input. They do not describe the uncertainty of a spectrum for any other kind of input.

**How it fits:** Use it in place of [welch](#welch). For the same idea with tapers, see [multitaper_u](#multitaper_u). For the same idea on frames, see [stft_u](#stft_u).

## Two signals: cross spectrum, coherence, transfer function

All five functions use the segments, window, detrending and scaling of [welch](#welch). The kernel is `exp(-2 pi i j k / n)`. In a cross spectrum **`x` is conjugated**: `Pxy = mean(conj(X) * Y)`. The phase of a result is the phase of `y` minus the phase of `x`. A `y` that is `x` delayed by `d` samples has the phase `-2 pi k d / n` (negative). `x` and `y` must have the same length. A bin with zero power gives 0 for a ratio.

**Languages:** Rust, Go (`CrossSpectrum`, `Coherence`, `TransferH1`, `TransferH2`, `Periodogram`) and Ada (`Cross_Spectrum`, `Coherence`, `Transfer_H1`, `Transfer_H2`, `Periodogram`) have these functions. WebAssembly, JavaScript (`periodogram`, `crossSpectrum`, `coherence`, `transferH1`, `transferH2`, `crossSpectrumScratchLen`) and the Excel add-in (`SPECTRALEST.PERIODOGRAM`, `CROSS_SPECTRUM`, `COHERENCE`, `TRANSFER_H1`, `TRANSFER_H2`, `CROSS_SPECTRUM_SCRATCH_LEN`) have them too. In JavaScript the complex results are interleaved re and im numbers in `values`, and `segments` is the number of segments. The other bindings are not checked here.

**Sources:** same as `welch`. Method: .

### periodogram

**In plain words:** The power spectrum of one short record, with no averaging.

**Inputs:** `x` (length equal to the window), `rate` in hertz, `window`, `scaling`, `detrend`, `power` (`n/2 + 1` entries), `scratch` (`n` entries plus `cross_spectrum_scratch_len`).

**Result:** The same values as [welch](#welch) with one segment. Units: unit of `x` squared per hertz (density) or unit of `x` squared (spectrum).

**It fails when:** `x.len()` differs from `window.len()` (names `x`), and the errors of [welch](#welch).

**Example:**
```rust
use ricemath_spectral_est::{cross::periodogram, Detrend, Scaling};
let mut power = [0.0; 3];
periodogram(&[1.0; 4], 2.0, &[1.0; 4], Scaling::Density, Detrend::None, &mut power, &mut [0.0; 12])?;
assert_eq!(power, [2.0, 0.0, 0.0]);
```

**Sources:** written in the method section. Method: docs/methods/cross.md#periodogram.

### cross_spectrum

**In plain words:** The power that two signals share at each frequency, with their phase.

**Inputs:** `x`, `y`, `rate`, `window`, `options`, `out` (`n/2 + 1` complex values), `scratch` (`cross_spectrum_scratch_len::<T>(n)` entries: `2n` for `f64`, `6n` for `f32`).

**Result:** The number of segments. `out[k]` is the one-sided mean of `conj(X_k) * Y_k`. With `y == x` it is the [welch](#welch) power with zero imaginary part.

**It fails when:** The errors of [welch](#welch) for `x`, `rate`, `window`, `overlap`; `y` with another length or a non-finite sample names `y`; a short `out` or `scratch` names it.

**Example:**
```rust
use ricemath_spectral_est::{cross::cross_spectrum, Complex, Detrend, WelchOptions};
let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
let mut out = [Complex::ZERO; 3];
let n = cross_spectrum(&[1.0; 4], &[2.0; 4], 2.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
assert_eq!((n, out[0].re), (1, 4.0));
```

**Method:** Welch averaging of the product of two transforms (read: none, locator: missing), derived from the definition.

**Sources:** Welch 1967 (see-also; not read). Method: docs/methods/cross.md#cross_spectrum.

### coherence

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Inputs and result:** As [cross_spectrum](#cross_spectrum), but `out` has real values. `|Pxy|^2 / (Pxx * Pyy)`. It is 1 for `y = a * x`.

**It fails when:** Fewer than two segments fit (names `x`): one segment always gives 1. Also the errors of [cross_spectrum](#cross_spectrum).

**Example:**
```rust
use ricemath_spectral_est::{cross::coherence, Detrend, WelchOptions};
let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
let x = [1.0, 2.0, -1.0, 0.5, 0.25, -2.0, 1.5, 1.0];
let y: Vec<f64> = x.iter().map(|v| 3.0 * v).collect();
let mut out = [0.0; 3];
coherence(&x, &y, 1.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
assert!((out[1] - 1.0).abs() < 1e-12);
```

**Sources:** written in the method section. Method: docs/methods/cross.md#coherence.

### transfer_h1

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Inputs and result:** As [cross_spectrum](#cross_spectrum). `H1 = Pxy / Pxx`, unit of `y` over unit of `x`.

**It fails when:** The errors of [cross_spectrum](#cross_spectrum).

**Example:**
```rust
use ricemath_spectral_est::{cross::transfer_h1, Complex, Detrend, WelchOptions};
let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
let x = [1.0, 2.0, -1.0, 0.5];
let y: Vec<f64> = x.iter().map(|v| 2.0 * v).collect();
let mut out = [Complex::ZERO; 3];
transfer_h1(&x, &y, 1.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
assert!((out[1].re - 2.0).abs() < 1e-12);
```

**Sources:** written in the method section. Method: docs/methods/cross.md#transfer_h1.

### transfer_h2

**In plain words:** The same system estimate, best when noise is in the input.

**Inputs and result:** As [cross_spectrum](#cross_spectrum). `H2 = Pyy / Pyx` with `Pyx = conj(Pxy)`. It equals H1 when the coherence is 1. A bin with `Pxy = 0` gives 0.

**It fails when:** The errors of [cross_spectrum](#cross_spectrum).

**Example:**
```rust
use ricemath_spectral_est::{cross::transfer_h2, Complex, Detrend, WelchOptions};
let options = WelchOptions { detrend: Detrend::None, ..WelchOptions::default() };
let x = [1.0, 2.0, -1.0, 0.5];
let y: Vec<f64> = x.iter().map(|v| 2.0 * v).collect();
let mut out = [Complex::ZERO; 3];
transfer_h2(&x, &y, 1.0, &[1.0; 4], options, &mut out, &mut [0.0; 8])?;
assert!((out[1].re - 2.0).abs() < 1e-12);
```

**Sources:** written in the method section. Method: docs/methods/cross.md#transfer_h2.

### cross_spectrum_scratch_len

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

## Frames and the analytic signal

These functions use whole [Fourier transforms](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) of frames or of the whole record. Powers of two use an [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform). Other lengths use a direct Fourier sum.

**Sources:** written in the method section. Method: docs/methods/cross.md#cross_spectrum_scratch_len.

### stft

**In plain words:** Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

**Inputs:**
- `x`: the samples. Each is finite. There is at least one frame of them.
- `window`: the weights. Its length `n` is the frame length, from 1 to `u32::MAX`, and each value is finite.
- `hop`: the number of samples between the starts of two frames. It is positive.
- `out`: space for `frames * (n/2 + 1)` complex values.
- `scratch`: `2*n` complex values of work space.

**Result:** The frame count, `1 + (x.len() - n) / hop`. `out` holds the frames in time order. Each has `n/2 + 1` bins in frequency order. The values are raw: there is no padding and no scale factor. Unused output stays unchanged. For `x = [1, 3]`, a window of two ones and `hop` 2, the one frame is `[4, -2]`.

**It fails when:** An input error names `window` (empty, too large or not finite), `hop` (zero), or `x` (not finite, or fewer samples than one frame). A short buffer names `out` or `scratch`. `Error::Overflow` for an intermediate value or a result that does not fit; the output can be partial. Input errors leave `out` unchanged.

**Method:** The [short-time Fourier transform](https://en.wikipedia.org/wiki/Short-time_Fourier_transform): each frame is multiplied by the window and transformed with a one-sided discrete Fourier transform.

**More detail:** Frame `m` starts at sample `m * hop`. Bin `k` of a frame is at the frequency `k * rate / n`, where `rate` is the sampling rate that you know. When `hop` is smaller than `n`, the frames overlap. A longer window gives finer frequencies but blurs the time. A shorter window does the reverse. Each bin is a complex number, so it holds both the size and the phase.

**How it fits:** Make the window with [cosine_window](#cosine_window) or [kaiser](#kaiser). Turn the frames back to samples with [istft](#istft). For the errors of each bin, use [stft_u](#stft_u). To get a size and phase from a bin, use [polar](#polar).

**Sources:** written in the method section. Method: docs/methods/frames.md#stft.

### istft

**In plain words:** Turns the frames of an [stft](#stft) back into a signal. Use it after you change the frames, for example to remove a band.

**Inputs:**
- `x`: whole one-sided frames in the layout of [stft](#stft). They are not empty, and each part is finite.
- `window`: the same window and `hop` as for [stft](#stft). Each sample of the result must have some total weight above zero.
- `hop`: the number of samples between frames. It is positive and leaves no gap.
- `out`: space for `(frames - 1) * hop + n` real samples.
- `scratch`: `2*n` complex values.

**Result:** The length of the signal, `(frames - 1) * hop + n`. The imaginary parts of the DC and Nyquist bins are ignored. Unused output stays unchanged. The frames `[4, -2]` with a window of two ones and `hop` 2 give `[1.0, 3.0]`.

**It fails when:** An input error names `x` (empty, incomplete or not finite), `hop` (zero or a gap), or `window` (not valid, or a sample with zero total weight). A short buffer names `out` or `scratch`. `Error::Overflow` for a value that does not fit; the output can be partial. Input errors leave `out` unchanged.

**Method:** An inverse transform of each frame, then [overlap-add](https://en.wikipedia.org/wiki/Short-time_Fourier_transform) with a division by the sum of the squared windows at each sample.

**More detail:** Each inverse frame is divided by the frame length and multiplied by the window. The frames are then added where they overlap. Last, each sample is divided by the sum of the squared windows at that sample, so the window shape cancels out. If you do not change the frames, you get the original samples back.

**How it fits:** It reverses [stft](#stft) when both use the same `window` and `hop`. The window comes from [cosine_window](#cosine_window) or [kaiser](#kaiser).

**Sources:** written in the method section. Method: docs/methods/frames.md#istft.

### analytic_signal

**In plain words:** Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

**Inputs:**
- `x`: the real samples. They are not empty, there are at most `u32::MAX` of them, and each is finite.
- `out`: `x.len()` complex values.
- `scratch`: `2 * x.len()` complex values.

**Result:** In `out`, the periodic analytic signal. The real part equals `x`. The imaginary part is the periodic Hilbert transform of `x`. For `[1, 0, -1, 0]`, element 1 of the result is `0 + 1i`. Unused output stays unchanged.

**It fails when:** An input error names `x` (empty, too large or not finite). A short buffer names `out` or `scratch`. `Error::Overflow` for a value that does not fit; the output can be partial. Input errors leave `out` unchanged.

**Method:** The [analytic signal](https://en.wikipedia.org/wiki/Analytic_signal) by a [Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform): keep DC and the even-length Nyquist bin, double the positive frequencies, and remove the negative frequencies.

**More detail:** The size of each output value is the [envelope](https://en.wikipedia.org/wiki/Envelope_%28waves%29) of the signal. Its angle is the instantaneous phase. The result is the *periodic* form: it treats the record as one cycle of an endless repeating signal, so the ends can show edge effects if the record does not repeat. The imaginary part is the [Hilbert transform](https://en.wikipedia.org/wiki/Hilbert_transform).

**How it fits:** Use [polar](#polar) to turn a value into an amplitude and a phase. The errors come from [analytic_signal_u](#analytic_signal_u). For tone frequency of a complex record, see [tone_frequency](#tone_frequency).

**Sources:** written in the method section. Method: docs/methods/frames.md#analytic_signal.

### stft_u

**In plain words:** Does what [stft](#stft) does, and also gives the variance of each bin when the samples have independent errors.

**Inputs:**
- `x`, `window`, `hop`, `out`, `scratch`: as for [stft](#stft).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative.
- `variance`: space for as many [ComplexVariance](#polar) values as `out` has. Each holds the variance of the real part, the variance of the imaginary part and their covariance.

**Result:** `out` has the same bits as [stft](#stft). `variance` gives the moments of each bin. Frames that overlap can be correlated, and this function gives the moments of each bin alone. A zero `std_dev` gives zero moments. For `x = [1, 3]`, `std_dev` 0.5 and a window of two ones, the real variance of bin 0 is 0.5.

**It fails when:** The errors of [stft](#stft) apply. A bad `std_dev` names `std_dev`. A short `variance` buffer names `variance`. Input errors leave the outputs unchanged. `Error::Overflow` can leave a partial output.

**Method:** Exact [variance](https://en.wikipedia.org/wiki/Variance) of a linear transform. A transform of `window^2 * std_dev^2` at twice each frequency gives the moments.

**More detail:** A Fourier transform is linear in the samples. So the variance of each output is exact, not an approximation. The real and imaginary parts of one bin have different variances and a covariance, because the transform mixes them. The DC bin and an even-length Nyquist bin have no imaginary part, so their imaginary variance and covariance are 0.

**How it fits:** Feed the value and the variance of a bin to [polar](#polar) to get an amplitude and phase with their uncertainty. For a time series instead of frames, see [analytic_signal_u](#analytic_signal_u).

**Sources:** same as `stft`. Method: .

### analytic_signal_u

**In plain words:** Does what [analytic_signal](#analytic_signal) does, and also gives the variance of each output when the samples have independent errors.

**Inputs:**
- `x`, `out`: as for [analytic_signal](#analytic_signal).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative.
- `variance`: `x.len()` [ComplexVariance](#polar) values.
- `scratch`: `3 * x.len()` complex values.

**Result:** `out` has the same bits as [analytic_signal](#analytic_signal). The real variance is `std_dev[j]^2`. The imaginary variance is the circular convolution of the input variances with the squared periodic Hilbert kernel. The covariance is zero. A zero `std_dev` gives zero moments. For four ones with `std_dev` 0.5, the first output has a real variance of 0.25 and an imaginary variance near 0.125.

**It fails when:** The errors of [analytic_signal](#analytic_signal) apply. A bad `std_dev` names `std_dev`. A short `variance` buffer names `variance`. Input errors leave the outputs unchanged. `Error::Overflow` can leave a partial output.

**Method:** Exact variance of a linear transform, by [convolution](https://en.wikipedia.org/wiki/Convolution) with Fourier transforms.

**More detail:** The covariance is zero because the periodic Hilbert kernel is zero at lag zero. The imaginary variance at one point is a mix of the input variances at all points. This is exact for independent sample errors.

**How it fits:** It is the error-carrying form of [analytic_signal](#analytic_signal). Use [polar](#polar) on its outputs to get an envelope and a phase with their uncertainty.

## Multitaper spectrum

The [multitaper method](https://en.wikipedia.org/wiki/Multitaper) of Thomson uses several [Slepian tapers](https://en.wikipedia.org/wiki/Window_function#DPSS_or_Slepian_window) on one short record, and averages the spectra. Each taper gives a nearly independent estimate.

Every function here takes `tapers`, a `Tapers` value with two fields: `half_bandwidth` (the time-bandwidth product `n*W`, in `(0, n/2)`) and `count` (the number of tapers, from 1 to `n`). The `scratch` buffer holds `f64` values, `count*(n + 4) + 5*n` of them.

**Sources:** same as `analytic_signal`. Method: .

### multitaper

**In plain words:** Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

**Inputs:**
- `x`: the samples. There are from 1 to `u32::MAX`, and each is finite.
- `rate`: the sampling rate in samples per unit of time. It is finite and above 0.
- `tapers`: `half_bandwidth` and `count`, as above.
- `power`: `n/2 + 1` entries of output.
- `scratch`: `count*(n + 4) + 5*n` `f64` values.

**Result:** In `power`, the two-sided density at the `n/2 + 1` frequencies from 0 to `rate/2`. No mean is taken off. Eight ones with `rate` 2, `half_bandwidth` 2 and 2 tapers give a power at frequency 0 that is higher than at the Nyquist frequency.

**It fails when:** An input error names `rate`, `x`, `tapers`, `power` or `scratch`. Input errors leave `power` unchanged. A result that is not finite gives `Error::Overflow`.

**Method:** The mean of `|FFT(taper*x)|^2 / rate` over the tapers of [dpss](#dpss).

**More detail:** Each taper makes its own spectrum of the same record. They have different shapes, so their errors are mostly independent. Their average has less variance than one spectrum, and the tapers hold the leakage low. `half_bandwidth` is `n*W`, where `W` is the half-width of the band of each taper in cycles per sample. A larger `half_bandwidth` or more tapers means a smoother estimate and a coarser frequency resolution.

**How it fits:** [multitaper_adaptive](#multitaper_adaptive) weights the tapers by their quality. [multitaper_f_test](#multitaper_f_test) tests for a pure tone. [multitaper_u](#multitaper_u) adds errors. For a long record, [welch](#welch) is the usual choice.

**Sources:** Thomson 1982 (formula; not read); Percival and Walden 1993 (algorithm; not read). Method: docs/methods/multitaper.md#multitaper.

### multitaper_adaptive

**In plain words:** The same as [multitaper](#multitaper), but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Inputs:** The same as [multitaper](#multitaper).

**Result:** The power at `n/2 + 1` frequencies, in the units of [multitaper](#multitaper). The weights depend on each taper's concentration and the noise level `V = mean(x^2)/rate`. Every value is zero or more.

**It fails when:** The errors of [multitaper](#multitaper) apply.

**Method:** Thomson's adaptive weights: start from the mean of the first two single-taper spectra, then repeat `S = sum(d_k^2 S_k) / sum(d_k^2)`, with `d_k = sqrt(r_k) S / (r_k S + (1 - r_k) V)`, until the change is below `1e-13` of `S` (at most 2000 steps).

**More detail:** Here `r_k` is the concentration of taper `k`. A taper with a low concentration leaks a lot, so the weight puts less trust in it at frequencies where the true power is small. The weights are found in a loop at each frequency. The result is never negative.

**How it fits:** It has the same inputs as [multitaper](#multitaper). With [multitaper_u](#multitaper_u), pass `Weighting::Adaptive` to get these weights with an uncertainty.

**Sources:** Thomson 1982 (formula; not read). Method: docs/methods/multitaper.md#multitaper_adaptive.

### multitaper_f_test

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Inputs:**
- `x`, `rate`, `tapers`, `scratch`: as for [multitaper](#multitaper). `tapers.count` is at least 2.
- `f`: `n/2 + 1` entries of output.

**Result:** In `f`, the F value at each frequency, with 2 and `2K - 2` degrees of freedom (`K` is the number of tapers). A bin with no line gives 0.

**It fails when:** The errors of [multitaper](#multitaper) apply, with `f` as the name of the output, and `tapers` when `count < 2`. A bin with a line and no residual gives `Error::Overflow`.

**Method:** The Thomson [F-test](https://en.wikipedia.org/wiki/F-test) for a line: `(K - 1) |mu|^2 sum(s_k^2) / sum |X_k - mu s_k|^2`, where `mu = sum(s_k X_k) / sum(s_k^2)` and `s_k` is the sum of taper `k`.

**More detail:** The test fits one complex amplitude `mu` of a sine wave at the frequency of the bin. It then compares the power of that fit with the power that is left over. A big ratio means the line is not noise. Read the value against an F distribution with 2 and `2K - 2` degrees of freedom to get a probability.

**How it fits:** It uses the same tapers as [multitaper](#multitaper). When it finds a line, you can measure the frequency more finely with [tone_frequency](#tone_frequency), if the record is complex.

**Sources:** Thomson 1982 (formula; not read). Method: docs/methods/multitaper.md#multitaper_f_test.

### multitaper_u

**In plain words:** Gives the multitaper power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

**Inputs:**
- `x`, `rate`, `tapers`, `power`, `scratch`: as for [multitaper](#multitaper).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative. The errors of two samples are independent.
- `weighting`: `Weighting::Equal` (the weights of [multitaper](#multitaper)) or `Weighting::Adaptive` (those of [multitaper_adaptive](#multitaper_adaptive)).
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.

**Result:** `power` has the same bits as the plain function. `std_dev` is the first-order standard uncertainty, with the weights held. `bias` is the expected power of the noise alone, and it is not subtracted. `degrees_of_freedom` is `2 (sum w)^2 / sum w^2` for white Gaussian input, and half of that at frequency 0 and at the Nyquist frequency of an even `n`. A zero `std_dev` gives zero uncertainty and bias. For eight ones with `std_dev` 0.1 and equal weights, the bias at frequency 0 is 0.01.

**It fails when:** The errors of [multitaper](#multitaper) apply. A `std_dev` of the wrong length, or with a negative or not finite value, names `std_dev`. A short output names its field.

**Method:** The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) by the first derivative of `sum(w_k |X_k|^2) / sum(w_k) / rate`.

**More detail:** Power is quadratic in the samples, so the uncertainty is a first-order value. With adaptive weights, the code does not differentiate the weights. The bias is `sum(w_k sum_j (h_kj s_j)^2) / sum(w_k) / rate`, where `h_kj` is taper `k` at sample `j` and `s_j` is the standard uncertainty of sample `j`.

**How it fits:** It is the error-carrying form of [multitaper](#multitaper) and [multitaper_adaptive](#multitaper_adaptive). For the Welch equivalent, see [welch_u](#welch_u).

## Uneven times (Lomb-Scargle)

Sometimes samples are not evenly spaced in time, for example a star that you see only on clear nights. The [Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) needs even spacing. The [Lomb-Scargle method](https://en.wikipedia.org/wiki/Least-squares_spectral_analysis) fits waves to the samples instead. At each frequency `f`, the model is an optional constant plus `terms` harmonics, `cos(2 pi j f t)` and `sin(2 pi j f t)` for `j = 1 ..= terms`. The fit is [weighted least squares](https://en.wikipedia.org/wiki/Weighted_least_squares) with the weights `1 / std_dev^2`. The power is `1 - chi2(waves) / chi2(no waves)`: the part of the variance that the waves explain, from 0 to 1.

The `options` argument is `LombScargle { terms, fit_mean }`. `terms` is the number of [harmonics](https://en.wikipedia.org/wiki/Harmonic), from 1 to 4. One term is the classical method. `fit_mean` is true to fit a constant (the weighted mean) in both models.

**Sources:** same as `multitaper`. Method: .

### lomb_scargle

**In plain words:** Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

**Inputs:**
- `t`: the sample times. Each is finite.
- `y`: the sample values, one for each time. Each is finite. They need some variance: with a fitted mean they are not all equal, and without one they are not all zero.
- `std_dev`: the standard uncertainty of each value, in the unit of `y`. It holds one value for all samples or one for each sample. Each is finite and above 0. The weights are `1 / std_dev^2`.
- `frequencies`: the frequencies to test, in cycles per unit of `t`. Each is finite and not negative. They can be in any order.
- `options`: `terms` (1 to 4) and `fit_mean`. You need at least `2 * terms + fit_mean + 1` samples.
- `power`: at least one entry for each frequency.

**Result:** In `power`, a number from 0 to 1 for each frequency. A value near 1 means that a wave at that frequency explains nearly all the variance. A column of the model that the data cannot tell from the others (for example `cos` at frequency 0 with a fitted mean) adds nothing. In the doc example, 20 samples of `1 + sin(2 pi 0.5 t)` give a power above 0.99 at frequency 0.5.

**It fails when:** An error names the argument: `options` (terms not from 1 to 4), `t`, `y` or `std_dev` (wrong length, or fewer than `2 * terms + fit_mean + 1` samples), `std_dev` (a value that is not finite or not above 0), `t`, `y` or `frequencies` (a value that is not finite, or a negative frequency), `y` (no variance to explain) and `power` (too short). On an error `power` is unchanged. No input makes the function panic.

**Method:** [Weighted least-squares](https://en.wikipedia.org/wiki/Least-squares_spectral_analysis) fit of harmonics at each frequency, with a direct sum over the samples.

**More detail:** At each frequency the code fits the waves and compares the leftover error (`chi2`) with the error of a model with no waves. The sums use `f64` inside, so `f32` input costs no accuracy in the method. The cost grows like the number of samples times the number of frequencies. The power has a known distribution for noise, so you can convert a peak into a probability.

**How it fits:** For many evenly spaced frequencies, [lomb_scargle_fast](#lomb_scargle_fast) is much faster. Judge a peak with [false_alarm_probability](#false_alarm_probability). For errors, use [lomb_scargle_u](#lomb_scargle_u).

**Sources:** Lomb 1976 (formula; not read); Scargle 1982 (see-also; not read); Zechmeister and Kuerster 2009 (algorithm; not read). Method: docs/methods/uneven.md#lomb_scargle.

### lomb_scargle_fast

**In plain words:** The same result as [lomb_scargle](#lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

**Inputs:**
- `t`, `y`, `std_dev`, `options`, `power`: as for [lomb_scargle](#lomb_scargle).
- `frequencies`: at least 2, rising by an equal step. The tolerance is 16 times the machine epsilon of the type, relative to the larger of the step and the last frequency.
- `scratch`: [fast_scratch_len](#fast_scratch_len) `f64` entries. Its content on return is not defined.

**Result:** In `power`, the same numbers as [lomb_scargle](#lomb_scargle), to about `1e-10` for well-posed input.

**It fails when:** The errors of [lomb_scargle](#lomb_scargle) apply. It also fails for `frequencies` that are not evenly spaced, and for a `scratch` that is too short. On an error `power` is unchanged.

**Method:** The samples spread on a periodic grid with the library's own private code, an [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform), and then the least-squares sums of every harmonic built from the grid. This is a form of the [non-uniform fast Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform).

**More detail:** The cost is `O(samples + frequencies * log frequencies)` for each harmonic. The direct method costs `O(samples * frequencies)`. The grid has at least 32 points for each output frequency. The library does not use another library for this step.

**How it fits:** Get the buffer size from [fast_scratch_len](#fast_scratch_len). The direct method [lomb_scargle](#lomb_scargle) accepts any list of frequencies and is the reference for the result.

**Sources:** Zechmeister and Kuerster 2009 (algorithm; not read). Method: docs/methods/uneven.md#lomb_scargle_fast.

### fast_scratch_len

**In plain words:** Tells you how big the `scratch` buffer for [lomb_scargle_fast](#lomb_scargle_fast) must be.

**Inputs:**
- `count`: the number of frequencies. It is at least 2.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** The number of `f64` values. For 10 frequencies with 1 term and `fit_mean`, the result is `2 * 512 + 6 * 10`.

**It fails when:** `count` is below 2 (an error naming `frequencies`), `terms` is not from 1 to 4, or the length does not fit (`Error::Overflow`).

**Method:** The length is `2 * grid + 6 * terms * count`, where `grid` is the length of the spreading grid for `count` frequencies.

**More detail:** The grid is a power of two with at least 32 points for each frequency and at least 64 points. The scratch space holds the grid and the blocks for each harmonic. You can reuse one buffer for many calls with the same size.

**How it fits:** Call it before [lomb_scargle_fast](#lomb_scargle_fast), and give a buffer of that length.

**Sources:** written in the method section. Method: docs/methods/uneven.md#fast_scratch_len.

### lomb_scargle_u

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Inputs:**
- `t`, `y`, `std_dev`, `frequencies`, `options`, `power`: as for [lomb_scargle](#lomb_scargle). `std_dev` is both the weight and the independent standard uncertainty of each sample, so each value is above 0.
- `uncertainty`: two output slices, `std_dev` and `bias`, each with one entry for each frequency.

**Result:** `power` has the same bits as [lomb_scargle](#lomb_scargle). `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the mean power of pure noise, `rank / (samples - fit_mean)`, where `rank` is the number of wave columns that the fit keeps. It is not subtracted. In the doc example, with 20 samples, one term and a fitted mean, the bias is `2/19`.

**It fails when:** The errors of [lomb_scargle](#lomb_scargle) apply. `uncertainty.std_dev` or `uncertainty.bias` that is too short also fails. After an `Overflow` error the outputs are not defined.

**Method:** The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) by the derivative of `1 - chi2(waves) / chi2(no waves)` with respect to each `y`, with the weights and the model columns held.

**More detail:** The derivative is exact for the least-squares minimum, but the power is not linear in `y`, so the uncertainty is a first-order result. A power near 0 has no symmetric uncertainty. The power is never below 0, so the interval `power +- std_dev` is not valid there.

**How it fits:** It is the error-carrying form of [lomb_scargle](#lomb_scargle). A peak that is only a few times the bias is not strong: test it with [false_alarm_probability](#false_alarm_probability).

**Sources:** same as `lomb_scargle`. Method: .

### false_alarm_probability

**In plain words:** Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

**Inputs:**
- `power`: the observed power, finite, from 0 to 1.
- `samples`: the number of samples. It must be more than `2 * terms + fit_mean`.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** A probability from 0 to 1. For one term, a fitted mean, 11 samples and a power of 0.5, the result is `0.5^4`.

**It fails when:** `power` is not finite or not in 0 to 1, `terms` is not from 1 to 4, or `samples` is not above `2 * terms + fit_mean` (a length error naming `samples`).

**Method:** The upper tail of a [beta distribution](https://en.wikipedia.org/wiki/Beta_distribution) with the shape numbers `terms` and `(samples - fit_mean - 2 * terms) / 2`, which is the law of the power at one frequency for Gaussian noise.

**More detail:** This is a [p-value](https://en.wikipedia.org/wiki/P-value) for one frequency that you chose before you saw the data. To search a band, count the independent frequencies `M`, about the band width times the time span `max(t) - min(t)` (at least 1), and use `1 - (1 - p)^M`, which is about `M p` when `p` is small. With one term, the tail is `(1 - power)^((samples - 3) / 2)` when `fit_mean` is true.

**How it fits:** Use it on a peak from [lomb_scargle](#lomb_scargle) or [lomb_scargle_fast](#lomb_scargle_fast). The count of samples is the same as the length of `t`.

## Tone frequency

A tone is a steady sine wave. A transform gives its frequency only to the nearest bin. These functions find the frequency more finely. The input is a complex record, and the result is in cycles per sample, from `-0.5` to `0.5`.

![A tone that falls between two frequency bins: the largest bin gives a first guess and Newton steps move to the top of the curve.](../images/tone-between-bins.svg)

**Sources:** written in the method section. Method: docs/methods/uneven.md#false_alarm_probability.

### tone_frequency

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Inputs:**
- `x`: the complex samples. There are at least 4. Each part is finite, and not all samples are zero.
- `work`: at least `x.len()` complex places. The function reads `x` and changes only `work`.

**Result:** The frequency in cycles per sample, from `-0.5` to `0.5`. The doc example with a tone at 0.1234567 gives a result within `1e-10` of it. For `f32` input the tests hold a limit of 64 epsilon, about `7.6e-6` cycles per sample.

**It fails when:** `x` has fewer than 4 samples, or `work` is too short (`Error::Length` naming `x` or `work`). `x` has a sample that is not finite, or all samples are zero (`Error::InvalidInput` naming `x`).

**Method:** A periodic [Hann window](https://en.wikipedia.org/wiki/Hann_function), the largest bin of the transform, then [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) on the squared size of the windowed transform.

**More detail:** The largest bin gives a first guess. The peak lies within one bin of it. The Newton steps stay inside that bracket. A step that leaves the bracket, or a point that is not concave, gives a bisection step. All sums use `f64`. The result is the top of the peak of the windowed transform at the exact frequency.

**How it fits:** For the uncertainty of the frequency, use [tone_frequency_u](#tone_frequency_u). For more than one tone, use [naff](#naff).

**Sources:** Laskar 1990 (algorithm; not read). Method: docs/methods/tone.md#tone_frequency.

### tone_frequency_u

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Inputs:**
- `x`, `work`: as for [tone_frequency](#tone_frequency).
- `std_dev`: complex values that hold the standard uncertainty of the real part in `re` and of the imaginary part in `im`. It has one value for all samples or one for each sample. Each part is finite and not negative. The errors of two samples are independent.

**Result:** A pair, the frequency and its standard uncertainty, both in cycles per sample. The frequency has the same bits as [tone_frequency](#tone_frequency). A `std_dev` of zeros gives an uncertainty of zero. In the doc example, a tone at 0.2 with errors of 0.01 gives an uncertainty above 0 and below `1e-3`.

**It fails when:** The errors of [tone_frequency](#tone_frequency) apply. `std_dev` that has a length other than 1 or `x.len()`, or a value that is negative or not finite, also fails and names `std_dev`. `Error::Overflow` when the uncertainty is not finite.

**Method:** The first derivative of the estimate with respect to each sample ([propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty)).

**More detail:** The estimate is not linear in the samples, so the result is a first-order value. It is exact only for small errors. The tests compare it with a [Monte Carlo](https://en.wikipedia.org/wiki/Monte_Carlo_method) run. It cannot be below the [Cramér–Rao bound](https://en.wikipedia.org/wiki/Cram%C3%A9r%E2%80%93Rao_bound) `sqrt(6) s / (2 pi A sqrt(n (n^2 - 1)))` for one tone of amplitude `A` in white noise of standard deviation `s` in each part.

**How it fits:** It is the error-carrying form of [tone_frequency](#tone_frequency).

**Sources:** same as `tone_frequency`. Method: .

### naff

**In plain words:** Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

**Inputs:**
- `x`, `work`: as for [tone_frequency](#tone_frequency).
- `count`: the number of tones, at least 1.
- `out`: at least `count` places.

**Result:** The frequencies in `out`, strongest first, in cycles per sample. The first tone has the bits of [tone_frequency](#tone_frequency). Tones closer than about 4 bins are not separated well. In the doc example, two tones at 0.1 and 0.15 with 256 samples are found within `1e-3`. After an error, the first places of `out` can hold the tones that were found so far.

**It fails when:** The errors of [tone_frequency](#tone_frequency) apply. `out` with fewer than `count` places gives `Error::Length` naming `out`. A `count` of zero gives `Error::InvalidInput` naming `count`.

**Method:** The numerical analysis of fundamental frequencies: find the strongest tone, remove it by its windowed projection, and search again.

**More detail:** Each step finds the strongest tone as [tone_frequency](#tone_frequency) does. It then subtracts that tone from the windowed samples and looks for the next one. The Hann leakage of a tone 10 bins away is small, so the frequency error of the second tone is below `1e-3` cycles per sample for tones of equal size at `n = 256`.

**How it fits:** It repeats the step of [tone_frequency](#tone_frequency). For one tone, call [tone_frequency](#tone_frequency) directly.

## Amplitude and phase

**Sources:** Laskar 1990 (algorithm; not read). Method: docs/methods/tone.md#naff.

### polar

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Inputs:**
- `value`: a complex number (`Complex` with `re` and `im`). Both parts are finite.
- `variance`: a `ComplexVariance` with `re` (the variance of the real part), `im` (the variance of the imaginary part) and `covariance`. Both variances are finite and not negative. The covariance is finite.

**Result:** A `Polar` value: `amplitude` (the absolute value), `amplitude_std_dev`, `phase` (an angle in radians, from `-pi` to `pi`) and `phase_std_dev` (in radians). For `3 + 4i` with variances of 0.01 and no covariance, the amplitude is 5 and its standard uncertainty is 0.1.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty. That means its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. All of these give `Error::InvalidInput`.

**Method:** The first-derivative [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) from the real and imaginary parts to the [amplitude](https://en.wikipedia.org/wiki/Amplitude) and the [phase](https://en.wikipedia.org/wiki/Phase_%28waves%29).

**More detail:** The code turns the variances into the variance along the direction of the value and across it. The along part gives the uncertainty of the amplitude. The across part, divided by the amplitude, gives the uncertainty of the phase. The result is a first-order value, so it is good when the amplitude is well above the uncertainty. That is why the function refuses a value that is zero within its uncertainty.

**How it fits:** Take the value and the variance from [stft_u](#stft_u) or [analytic_signal_u](#analytic_signal_u). The types `Complex` and `ComplexVariance` are the same ones that those functions use.

## Light curves (module `lightcurve`)

These functions are in the module `ricemath_spectral_est::lightcurve`. They are not re-exported at the crate root.

**Languages:** Rust, Go (`StructureFunction`, `InterpolatedCrossCorrelation`, `DiscreteCorrelation`, `ExcessVarianceOf`, `CorrelationIntervalOf`) JavaScript (`structureFunction`, `interpolatedCrossCorrelation`, `discreteCorrelation`, `excessVariance`, `correlationInterval`), Ada (`Structure_Function`, `Interpolated_Cross_Correlation`, `Discrete_Correlation`, `Excess_Variance`, `Correlation_Interval` in `Ricemath_Spectral_Est.Lightcurve`) and the Excel add-in (`STRUCTURE_FUNCTION`, `INTERPOLATED_CROSS_CORRELATION`, `DISCRETE_CORRELATION`, `EXCESS_VARIANCE`, `CORRELATION_INTERVAL`) have these functions. Each has an example that a test checks: `TestLightCurveIdentitiesAndInvalidInput` in `go/drw_test.go` and the test `light-curve identities and invalid input` in `wasm/tests/lightcurve.mjs`, `light curve statistics` and `light curve errors` in `ada/tests/test_lightcurve.adb`, and `the statistics give the rows of the wrapper` in `excel/tests/lightcurve.test.ts`. WebAssembly has no separate export for them. The JavaScript functions are written in JavaScript and need no `init` call, because the C library has no export for them.

**Sources:** written in the method section. Method: docs/methods/uncertainty.md#polar.

### structure_function

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Inputs:**
- `t`, `y`: times and samples, finite, at least 2.
- `std_dev`: one value or one for each sample, 0 or more. Use `[0.0]` for the observed function.
- `lag_edges`: finite, 0 or more, strictly increasing. `m + 1` edges give `m` bins.
- `estimator`: `StructureEstimator::RootMeanSquare` or `MeanAbsolute`.
- `squared`, `pairs`: `m` values each. `work`: `3 m` values of `f64`.

**Result:** For each bin, `pairs` (the number of pairs) and `squared` (the square of the function, noise subtracted; it can be negative). A bin with no pair gets 0. The pairs of a bin are not independent, so no error is given.

**It fails when:** a length is wrong, a value is not finite, `std_dev` is negative, or the edges do not increase strictly. The outputs do not change.

**Method:** Kozlowski 2016, Eq. 7 and 9, for `mean(d^2) - mean(n)`. The mean-absolute form is `(pi/2) mean(|d|)^2 - mean(n)`.

**Example:**
```rust
use ricemath_spectral_est::lightcurve::{StructureEstimator, structure_function};
let t = [0.0, 1.0, 2.0, 3.0];
let (mut sq, mut pairs, mut work) = ([0.0f64; 1], [0u64; 1], [0.0; 3]);
structure_function(&t, &t, &[0.0], &[0.5, 1.5], StructureEstimator::RootMeanSquare, &mut sq, &mut pairs, &mut work).unwrap();
assert_eq!(pairs[0], 3);
```

**Sources:** Kozlowski 2016, Eq. 7 and Eq. 9 (formula; read directly). Method: docs/methods/lightcurve.md#structure_function.

### interpolated_cross_correlation

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Inputs:** `t_a`, `a`, `t_b`, `b` (each series: at least 2 finite samples, times strictly increasing), `lags` (finite), `mode` (`Interpolate::First`, `Second` or `Both`), `min_pairs` (3 or more), and the outputs `correlation` and `pairs`, one value for each lag.

**Result:** The Pearson coefficient of the pairs made by linear interpolation, with no extrapolation. A lag with too few pairs or a zero sum of squares gets 0 and 0 pairs. You find the peak and the centroid.

**It fails when:** a series is too short, not finite or not increasing, `min_pairs` is below 3, or an output length is wrong.

**Example:**
```rust
use ricemath_spectral_est::lightcurve::{Interpolate, interpolated_cross_correlation};
let t = [0.0, 1.0, 2.5, 3.0, 4.0];
let a = [1.0, 3.0, 2.0, 5.0, 4.0];
let (mut r, mut n) = ([0.0f64], [0usize]);
interpolated_cross_correlation(&t, &a, &t, &a, &[0.0], Interpolate::Both, 3, &mut r, &mut n).unwrap();
assert!((r[0] - 1.0).abs() < 1e-12);
```

**Sources:** Gaskell and Peterson 1987 (see-also; not read). Method: docs/methods/lightcurve.md#interpolated_cross_correlation.

### discrete_correlation

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Inputs:** the two series with their `std_dev` (one value or one for each sample), `lag_edges` (finite, strictly increasing, can be negative), the outputs `correlation`, `std_err` and `pairs` (`m` values each) and `work` (`2 m` values of `f64`).

**Result:** `correlation = mean(u)` and `std_err` of the bin. A bin with fewer than 2 pairs gets 0 in both, and `pairs` holds 0 or 1. A value can be outside -1 to 1. `std_err` treats the pairs as independent; the pairs of a bin share samples, so it is a lower limit.

**It fails when:** a length is wrong, a value is not finite, or the variance minus the noise variance of a series is not above 0 (the error names the series).

**Example:**
```rust
use ricemath_spectral_est::lightcurve::discrete_correlation;
let t = [0.0, 1.0, 2.0, 3.0];
let a = [1.0, 3.0, 2.0, 5.0];
let (mut r, mut e, mut n, mut w) = ([0.0f64], [0.0], [0u64], [0.0; 2]);
discrete_correlation(&t, &a, &[0.0], &t, &a, &[0.0], &[-0.5, 0.5], &mut r, &mut e, &mut n, &mut w).unwrap();
assert_eq!(n[0], 4);
```

**Sources:** Edelson and Krolik 1988 (see-also; not read). Method: docs/methods/lightcurve.md#discrete_correlation.

### excess_variance

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).
**Call:** `excess_variance(y, std_dev) -> Result<ExcessVariance<T>, Error>`. `std_dev` has one value or one for each sample.
**Result:** fields `mean`, `variance` (divisor N-1), `noise_variance`, `excess_variance`, `normalized` (can be negative), `normalized_std_err`, `fractional_variability` and `fractional_variability_std_err` (both `None` when the excess is not above 0). For the error of a negative result, `F_var^2 = max(normalized, 0)` is used: this is a choice of the library. The errors do not include the random scatter of a red-noise process.

**It fails when:** there are fewer than 2 samples, a value is not finite, the mean is 0, or `std_dev` has a wrong length or a negative value.

**Example:**
```rust
use ricemath_spectral_est::lightcurve::excess_variance;
let r = excess_variance(&[1.0f64, 3.0, 2.0, 4.0], &[0.1]).unwrap();
assert!((r.mean - 2.5).abs() < 1e-12);
```

<!-- user-page -->

**Sources:** Vaughan et al. 2003, Eq. 6, 8, 9, 10, 11 and B2 (formula; read directly). Method: docs/methods/lightcurve.md#excess_variance.

### correlation_interval

**Measured inputs:** `correlation_interval_u(Measured<T>, pairs)` returns two
`Uncertain<T>` fields: lower error, then upper error. It preserves the plain
value bits. See its tested Rust documentation example.

Precision: checked central differences in `f64` give a first-order local
uncertainty. The inputs must be independent. Invalid slopes return an error.

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** `correlation_interval(r, pairs) -> Result<CorrelationInterval<T>, Error>`. `|r| < 1`, `pairs >= 4`.
**Result:** `lower_error` and `upper_error` of `r` from `pairs` independent pairs by the Fisher z transform (Alexander 2013, Eq. 5 to 8, series cut after the printed terms). The bins of `discrete_correlation` in general share samples, so their pairs are not independent.

```rust
use ricemath_spectral_est::lightcurve::correlation_interval;
let e = correlation_interval(0.5f64, 11).unwrap();
assert!(e.lower_error > 0.0 && e.upper_error > 0.0);
```

## Damped random walk (module `drw`)

These functions are in the module `ricemath_spectral_est::drw`. They are not re-exported at the crate root. All of them compute in `f64`. Times and lags have one unit; frequencies are in cycles for each time unit. The type `DampedRandomWalk { std_dev, tau }` holds the long-term standard deviation `sigma` and the damping time. Build it from the driving amplitude with `DampedRandomWalk::from_driving_amplitude(sigma_hat, tau)` (`std_dev = sigma_hat sqrt(tau / 2)`) or from the structure function at infinity with `DampedRandomWalk::from_sf_infinity(sf_infinity, tau)` (`std_dev = sf_infinity / sqrt(2)`).

**Languages:** Rust, Go (`DrwCovariance`, `DrwStructureFunction`, `DrwPower`, the `U` forms, `BendingPowerLaw`, `BrokenPowerLaw`, `DrwLogLikelihood`, `DrwFitMean`, `DrwSimulate`, `DrwFromDrivingAmplitude`, `DrwFromSfInfinity`) JavaScript (the same names in camel case, for example `drwCovariance`), Ada (the same names with underscores, for example `Drw_Covariance`, in `Ricemath_Spectral_Est.Lightcurve`) and the Excel add-in (`DRW_COVARIANCE`, `DRW_FIT_MEAN`, `DRW_SIMULATE` and the other `DRW_*`, `BENDING_POWER_LAW` and `BROKEN_POWER_LAW`) have these functions. In Ada and Excel the walk is passed as two numbers or a record `(Std_Dev, Tau)`. In JavaScript a `U` form gives `{ value, stdDev }` and the seed of `drwSimulate` is a `bigint` or a number. Tests replay `tests/fixtures/drw.tsv`: `TestDrwLogLikelihoodAndFitMeanMatchTheReference`, `TestDrwCovarianceStructureFunctionAndPowerMatchTheReference` and `TestDrwSimulateMatchesTheReference` in `go/drw_test.go`, `wasm/tests/lightcurve.mjs`, and the tests `drw likelihood fixtures` and `drw model and simulation fixtures` in `ada/tests/test_lightcurve.adb` and `excel/tests/lightcurve.test.ts`.

**Sources:** Alexander 2013, Eq. 5 to 8 (formula; read directly). Method: docs/methods/lightcurve.md#correlation_interval.

### drw_covariance

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Errors:** `InvalidInput` for a lag that is not finite or a walk that is not valid.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_covariance};
let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
assert_eq!(drw_covariance(0.0, walk).unwrap(), 4.0);
```

**Sources:** Kelly et al. 2009, Eq. 1 (formula; read directly). Method: docs/methods/drw.md#drw_covariance.

### drw_structure_function

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Errors:** as `drw_covariance`.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_structure_function};
let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 5.0 };
assert_eq!(drw_structure_function(0.0, walk).unwrap(), 0.0);
```

**Sources:** Kelly et al. 2009, Eq. 1 (formula; read directly); Kozlowski 2016, Section 2.6 (see-also; read directly). Method: docs/methods/drw.md#drw_structure_function.

### drw_power

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Errors:** `InvalidInput` for a frequency that is negative or not finite, or a walk that is not valid.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_power};
let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 2.0 };
assert_eq!(drw_power(0.0, walk).unwrap(), 8.0);
```

**Sources:** Kelly et al. 2009, Eq. 2 (formula; read directly). Method: docs/methods/drw.md#drw_power.

### bending_power_law and broken_power_law

**Measured inputs:** `bending_power_law_u` and `broken_power_law_u` take five
`Measured<T>` inputs. Each returns `Uncertain<T>` and preserves the plain
value bits. Each function has a tested example in its Rust documentation.

Precision: checked central differences in `f64` give a first-order local
uncertainty. The inputs must be independent. An uncertain input at a sharp
break has no single slope and returns an error.

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Errors:** `InvalidInput` when frequency, amplitude or the bend is not finite and above 0, or a slope is not finite; for the bending law also when `slope_high` is not above `slope_low`.

```rust
use ricemath_spectral_est::drw::{bending_power_law, broken_power_law};
assert_eq!(bending_power_law(1.0f64, 3.0, 1.0, 0.0, 2.0).unwrap(), 1.5);
assert_eq!(broken_power_law(2.0f64, 3.0, 1.0, 0.0, 1.0).unwrap(), 1.5);
```

**Sources:** written in the method section. Method: docs/methods/drw.md#bending_power_law.

### drw_log_likelihood

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Errors:** `Length` for a wrong `y` or `std_dev` length; `InvalidInput` for empty or not strictly increasing `t`, a value that is not finite, a negative `std_dev` or an invalid walk; `Overflow` when a prediction variance is 0 or not finite.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_log_likelihood};
let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 4.0 };
let ll = drw_log_likelihood(&[0.0, 1.0], &[0.1, -0.2], &[0.1], 0.0, walk).unwrap();
assert!(ll.is_finite());
```

**Sources:** Kelly et al. 2009, Eq. 6 to 12 (algorithm; read directly). Method: docs/methods/drw.md#drw_log_likelihood.

### drw_fit_mean

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Errors:** as `drw_log_likelihood`.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_fit_mean};
let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 4.0 };
let fit = drw_fit_mean(&[0.0, 1.0, 2.0], &[3.0, 3.0, 3.0], &[0.1], walk).unwrap();
assert!((fit.mean - 3.0).abs() < 1e-12);
```

**Sources:** Kelly et al. 2009, Eq. 6 to 12 (see-also; read directly). Method: docs/methods/drw.md#drw_fit_mean.

### drw_simulate

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Errors:** `Length` for a wrong `out` or `std_dev` length; `InvalidInput` for `t`, `mean`, `std_dev` or the walk that is not valid.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_simulate};
let walk = DampedRandomWalk { std_dev: 1.0f64, tau: 4.0 };
let mut out = [0.0; 3];
drw_simulate(&[0.0, 1.0, 2.5], &[0.0], 10.0, walk, 7, &mut out).unwrap();
```

## Exact numbers

An exact number of a formula is a fraction of two integers, such as 1/3 or 4/405. The code of the new functions writes it as one division, for example `1.0 / 3.0`. It never writes the number as rounded decimal text. So the result has the fewest roundings. A number that a paper measured or fitted is not exact. The code marks it with the source. The gate runs `tools/check_exact_numbers.py` to keep this rule.

**Sources:** Kozlowski 2016, Section 2.6 (see-also; read directly). Method: docs/methods/drw.md#drw_simulate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

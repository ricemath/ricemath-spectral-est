<!-- user-page -->
# ricemath-spectral-est for COBOL

This library tells you which frequencies are in a signal, and how much power each one carries.
It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.
It has windows, Welch spectra, Fourier frames, multitaper spectra, Lomb-Scargle power, and tone frequencies.
Use it from GnuCOBOL 3 or later. The licence is MIT or Apache-2.0. The package is not published yet.

## Install

You need Rust, a C compiler, and GnuCOBOL (`cobc`) 3 or later. Build the C library from a source checkout:

```text
cargo build --release -p ricemath-spectral-est-capi
```

The `cobol/` folder holds three things:

- `cobol/copy/`: copybooks. `RMSTATUS.cpy` has the status codes. `RMTYPES.cpy` has the C structs. `RMARGS.cpy` has one argument record for each function.
- `cobol/c/rm_cobol.c`: a small C file. Compile it with your program.
- `cobol/test/replay.cob`: the test program.

Compile your program with the copybooks, the shim, and the C library:

```text
cobc -x -free -I cobol/copy -I capi/include -o prog prog.cob cobol/c/rm_cobol.c \
    target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm
```

You can link the shared library `libricemath_spectral_est_capi.so` instead of the `.a` file.

## Example

This program gives the coherent gain of the window `0, 1, 1, 0`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMTYPES.
COPY RMARGS.
01 WINDOW-TABLE.
    05 WINDOW-VALUE USAGE COMP-2 OCCURS 4.
01 RESULT-TABLE.
    05 RESULT-VALUE USAGE COMP-2 OCCURS 1.
01 STAGING-TABLE.
    05 STAGING-VALUE USAGE COMP-2 OCCURS 1.
01 RM-STATUS BINARY-LONG.
01 SHOWN PIC 9.9999.
PROCEDURE DIVISION.
    INITIALIZE RM-COHERENTGAINARGS
    INITIALIZE RM-DETAIL
    MOVE 0 TO WINDOW-VALUE(1)
    MOVE 1 TO WINDOW-VALUE(2)
    MOVE 1 TO WINDOW-VALUE(3)
    MOVE 0 TO WINDOW-VALUE(4)
    SET RM-COHERENTGAINARGS-WINDOW-DATA TO ADDRESS OF WINDOW-TABLE
    MOVE 4 TO RM-COHERENTGAINARGS-WINDOW-LEN
    SET RM-COHERENTGAINARGS-RESULT-DATA TO ADDRESS OF RESULT-TABLE
    MOVE 1 TO RM-COHERENTGAINARGS-RESULT-LEN
    SET RM-COHERENTGAINARGS-RESULT-STAGING TO ADDRESS OF STAGING-TABLE
    CALL "rmc_coherent_gain" USING RM-COHERENTGAINARGS RM-DETAIL
        RETURNING RM-STATUS
    IF RM-STATUS NOT = RM-OK
        DISPLAY "error " RM-STATUS " " FUNCTION TRIM(RM-DETAIL-REASON)
        STOP RUN RETURNING 1
    END-IF
    MOVE RESULT-VALUE(1) TO SHOWN
    DISPLAY "coherent gain " SHOWN
    STOP RUN RETURNING 0.
```

The output is:

```text
coherent gain 0.5000
```

## How to call a function

The C functions take one argument record BY VALUE. A COBOL `CALL` cannot pass a record by value.
So each function has a twin in `cobol/c/rm_cobol.c` named `rmc_` and the C name without `rm_spectralest_`.
The twin takes the record and the detail record BY REFERENCE and makes the C call. It returns the status.
This is the only way to reach the functions, so no function is called with BY VALUE scalars.

- `double` is `COMP-2`. `float` is `COMP-1`. `size_t` is `BINARY-DOUBLE UNSIGNED`. `uint32_t` is `BINARY-LONG UNSIGNED`.
- A C pointer is `POINTER`. Fill it with `SET field TO ADDRESS OF table`.
- An array is a view (`DATA` and `LEN`) or a buffer (`DATA`, `LEN` and `STAGING`). `LEN` counts items, not bytes. A complex item is two numbers, `re` then `im`.
- The `_f32` functions use `COMP-1` records, from the same copybooks (the names end in `F32`).
- The optional `std_dev` array of the plain name is not optional in COBOL: use the function with `_u` at the end, such as `rmc_welch_u`.
- A C callback does not exist in this library, so no function needs a `PROCEDURE-POINTER`.
- Every function of the C header can be called through its twin. No function is left out.

## How to read an error

Each call returns a status. `RM-OK` is 0. The other values are `RM-INVALID-INPUT`, `RM-LENGTH`, `RM-OVERFLOW`, `RM-NULL-POINTER` and `RM-INTERNAL`.
When the status is not 0, `RM-DETAIL-ARGUMENT` names the argument and `RM-DETAIL-REASON` says why.
The program does not stop. A rejected call leaves the outputs unchanged.

## Units

Samples have the unit of your data. `rate` is in samples per unit of time. Frequencies are in cycles per unit of time. Phases are in radians.

## Functions


### cosine_window

Call it as `rmc_cosine_window` (and `rmc_cosine_window_f32`).

**In plain words:** Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for [welch](#welch) or [stft](#stft).

**Inputs:**
- `window`: the kind, one of `Rectangular`, `Hann`, `Hamming`, `Blackman`, `BlackmanHarris` or `FlatTop`.
- `symmetry`: `Periodic` for spectra, `Symmetric` for filter design.
- `out`: the buffer to fill. Its length is the window length, from 1 to `2^32 - 1`.

**Result:** The window values in `out`. A window of one point is 1. The two halves have the same bits. The periodic Hann window of 4 points is `[0.0, 0.5, 1.0, 0.5]`.

**It fails when:** `out` is empty or has more than `2^32 - 1` items (`Error::Length`).

### kaiser

Call it as `rmc_kaiser` (and `rmc_kaiser_f32`) with the record `RM-KAISERARGS` (`RM-KAISERARGSF32` for the `_f32` form):

```cobol
CALL "rmc_kaiser" USING RM-KAISERARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Inputs:**
- `beta`: the shape number. It must be finite and not negative. `0` gives a flat window.
- `out`: the buffer to fill. Its length is from 1 to `u32::MAX`.

**Result:** The symmetric window values in `out`. A one-point window is 1. With `beta` 0, a window of 3 points is `[1.0, 1.0, 1.0]`.

**It fails when:** `beta` is not finite or is negative (an input error naming `beta`), or `out` is empty or too long (a length error naming `out`). On an error `out` is unchanged.

### dpss

Call it as `rmc_dpss` (and `rmc_dpss_f32`) with the record `RM-DPSSARGS` (`RM-DPSSARGSF32` for the `_f32` form):

```cobol
CALL "rmc_dpss" USING RM-DPSSARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Makes the special windows (tapers) that the [multitaper](#multitaper) functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

**Inputs:**
- `half_bandwidth`: the time-bandwidth product `n*W`. It is finite and from above 0 to below `n/2`.
- `count`: the number of tapers, from 1 to `n`.
- `out`: space for `count` tapers of `n` samples each. Its length is `n * count`. The tapers lie one after the other.
- `ratios`: gets the band concentration of each taper, a number from 0 to 1. It needs at least `count` entries.
- `work`: scratch space of `3*n` `f64` values.

**Result:** `count` tapers with unit norm (the sum of squares is 1) in `out`, in order, and their concentrations in `ratios`. Even tapers have a positive sum. Odd tapers have a positive first lobe.

**It fails when:** `1 <= count <= n <= u32::MAX` is false, `out.len()` is not divisible by `count`, or `half_bandwidth` is not finite and in `(0, n/2)`. A length error names `ratios` or `work` if either is short. `Error::Overflow` when the iteration cannot give a finite norm. Input errors leave all buffers unchanged.

### coherent_gain

Call it as `rmc_coherent_gain` (and `rmc_coherent_gain_f32`) with the record `RM-COHERENTGAINARGS` (`RM-COHERENTGAINARGSF32` for the `_f32` form):

```cobol
CALL "rmc_coherent_gain" USING RM-COHERENTGAINARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values and each one is finite.

**Result:** The mean of the samples, `sum(window)/n`. For `[0.0, 1.0, 1.0, 0.0]` the result is `0.5`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, or has a value that is not finite.

### noise_bandwidth

Call it as `rmc_noise_bandwidth` (and `rmc_noise_bandwidth_f32`) with the record `RM-NOISEBANDWIDTHARGS` (`RM-NOISEBANDWIDTHARGSF32` for the `_f32` form):

```cobol
CALL "rmc_noise_bandwidth" USING RM-NOISEBANDWIDTHARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values, each one is finite, and the sum is not zero.

**Result:** The equivalent noise bandwidth in bins, `n*sum(w*w)/sum(w)^2`. A rectangular window gives `1.0`. The window `[0.0, 1.0, 0.0]` gives `3.0`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, has a value that is not finite, or has a zero sum. `Error::Overflow` when the result does not fit in the type.

### polar

Call it as `rmc_polar` (and `rmc_polar_f32`).

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Inputs:**
- `value`: a complex number (`Complex` with `re` and `im`). Both parts are finite.
- `variance`: a `ComplexVariance` with `re` (the variance of the real part), `im` (the variance of the imaginary part) and `covariance`. Both variances are finite and not negative. The covariance is finite.

**Result:** A `Polar` value: `amplitude` (the absolute value), `amplitude_std_dev`, `phase` (an angle in radians, from `-pi` to `pi`) and `phase_std_dev` (in radians). For `3 + 4i` with variances of 0.01 and no covariance, the amplitude is 5 and its standard uncertainty is 0.1.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty. That means its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. All of these give `Error::InvalidInput`.

### welch

Call it as `rmc_welch` (and `rmc_welch_f32`).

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

**In plain words:** A state that adds up a Welch average from blocks of samples. Use it when the whole record does not fit in memory, or when data arrive over time.

**Inputs:**
- `Welch::new(rate, window, options, power, scratch)` starts it with the same settings as [welch](#welch). `power` needs `n/2 + 1` entries and `scratch` needs `3*n` entries for `f64` and `7*n` for `f32`.
- `push(x)` adds a block of samples in time order. A block can have any length, even zero.
- `finish()` ends the run.

**Result:** `finish` writes the mean power into the `power` buffer and returns the number of complete segments. The block borders do not change the bits of the result. Only complete segments count.

**It fails when:** `new` fails for a bad `rate`, `window` or `overlap`, or a short `power` or `scratch`. `push` fails for a value that is not finite (the state stays unchanged), and with `Error::Overflow` for more than `u32::MAX` segments or a power sum that does not fit; discard the state then. `finish` fails when no complete segment came in, and with `Error::Overflow` when a result does not fit.

**In plain words:** Does what [welch](#welch) does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Inputs:**
- `x`, `rate`, `window`, `options`, `power`: as for [welch](#welch).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each value is finite and not negative. The errors of two samples are independent.
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.
- `scratch`: `x.len() + 4*n` entries for `f64` and `x.len() + 8*n` for `f32`.

**Result:** `power` has the same bits as [welch](#welch). `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the expected power of the noise alone, and it is not subtracted. `uncertainty.degrees_of_freedom` is the equivalent degrees of freedom for white Gaussian input. A zero `std_dev` gives zero uncertainty and zero bias. In the doc example, `std_dev` 0.1 gives a bias of 0.01 and `[1.0; 2]` degrees of freedom.

**It fails when:** The input errors of [welch](#welch) apply. A `std_dev` of the wrong length, with a negative value or with a value that is not finite names `std_dev`. A short uncertainty buffer names its field. A short workspace names `scratch`. Size arithmetic or a result that is not finite gives `Error::Overflow`, and the outputs can be partial. Input errors leave the outputs unchanged.

### stft

Call it as `rmc_stft` (and `rmc_stft_f32`).

**In plain words:** Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

**Inputs:**
- `x`: the samples. Each is finite. There is at least one frame of them.
- `window`: the weights. Its length `n` is the frame length, from 1 to `u32::MAX`, and each value is finite.
- `hop`: the number of samples between the starts of two frames. It is positive.
- `out`: space for `frames * (n/2 + 1)` complex values.
- `scratch`: `2*n` complex values of work space.

**Result:** The frame count, `1 + (x.len() - n) / hop`. `out` holds the frames in time order. Each has `n/2 + 1` bins in frequency order. The values are raw: there is no padding and no scale factor. Unused output stays unchanged. For `x = [1, 3]`, a window of two ones and `hop` 2, the one frame is `[4, -2]`.

**It fails when:** An input error names `window` (empty, too large or not finite), `hop` (zero), or `x` (not finite, or fewer samples than one frame). A short buffer names `out` or `scratch`. `Error::Overflow` for an intermediate value or a result that does not fit; the output can be partial. Input errors leave `out` unchanged.

### istft

Call it as `rmc_istft` (and `rmc_istft_f32`) with the record `RM-ISTFTARGS` (`RM-ISTFTARGSF32` for the `_f32` form):

```cobol
CALL "rmc_istft" USING RM-ISTFTARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Turns the frames of an [stft](#stft) back into a signal. Use it after you change the frames, for example to remove a band.

**Inputs:**
- `x`: whole one-sided frames in the layout of [stft](#stft). They are not empty, and each part is finite.
- `window`: the same window and `hop` as for [stft](#stft). Each sample of the result must have some total weight above zero.
- `hop`: the number of samples between frames. It is positive and leaves no gap.
- `out`: space for `(frames - 1) * hop + n` real samples.
- `scratch`: `2*n` complex values.

**Result:** The length of the signal, `(frames - 1) * hop + n`. The imaginary parts of the DC and Nyquist bins are ignored. Unused output stays unchanged. The frames `[4, -2]` with a window of two ones and `hop` 2 give `[1.0, 3.0]`.

**It fails when:** An input error names `x` (empty, incomplete or not finite), `hop` (zero or a gap), or `window` (not valid, or a sample with zero total weight). A short buffer names `out` or `scratch`. `Error::Overflow` for a value that does not fit; the output can be partial. Input errors leave `out` unchanged.

### analytic_signal

Call it as `rmc_analytic_signal` (and `rmc_analytic_signal_f32`) with the record `RM-ANALYTICSIGNALARGS` (`RM-ANALYTICSIGNALARGSF32` for the `_f32` form):

```cobol
CALL "rmc_analytic_signal" USING RM-ANALYTICSIGNALARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

**Inputs:**
- `x`: the real samples. They are not empty, there are at most `u32::MAX` of them, and each is finite.
- `out`: `x.len()` complex values.
- `scratch`: `2 * x.len()` complex values.

**Result:** In `out`, the periodic analytic signal. The real part equals `x`. The imaginary part is the periodic Hilbert transform of `x`. For `[1, 0, -1, 0]`, element 1 of the result is `0 + 1i`. Unused output stays unchanged.

**It fails when:** An input error names `x` (empty, too large or not finite). A short buffer names `out` or `scratch`. `Error::Overflow` for a value that does not fit; the output can be partial. Input errors leave `out` unchanged.

**In plain words:** Does what [stft](#stft) does, and also gives the variance of each bin when the samples have independent errors.

**Inputs:**
- `x`, `window`, `hop`, `out`, `scratch`: as for [stft](#stft).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative.
- `variance`: space for as many [ComplexVariance](#polar) values as `out` has. Each holds the variance of the real part, the variance of the imaginary part and their covariance.

**Result:** `out` has the same bits as [stft](#stft). `variance` gives the moments of each bin. Frames that overlap can be correlated, and this function gives the moments of each bin alone. A zero `std_dev` gives zero moments. For `x = [1, 3]`, `std_dev` 0.5 and a window of two ones, the real variance of bin 0 is 0.5.

**It fails when:** The errors of [stft](#stft) apply. A bad `std_dev` names `std_dev`. A short `variance` buffer names `variance`. Input errors leave the outputs unchanged. `Error::Overflow` can leave a partial output.

**In plain words:** Does what [analytic_signal](#analytic_signal) does, and also gives the variance of each output when the samples have independent errors.

**Inputs:**
- `x`, `out`: as for [analytic_signal](#analytic_signal).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative.
- `variance`: `x.len()` [ComplexVariance](#polar) values.
- `scratch`: `3 * x.len()` complex values.

**Result:** `out` has the same bits as [analytic_signal](#analytic_signal). The real variance is `std_dev[j]^2`. The imaginary variance is the circular convolution of the input variances with the squared periodic Hilbert kernel. The covariance is zero. A zero `std_dev` gives zero moments. For four ones with `std_dev` 0.5, the first output has a real variance of 0.25 and an imaginary variance near 0.125.

**It fails when:** The errors of [analytic_signal](#analytic_signal) apply. A bad `std_dev` names `std_dev`. A short `variance` buffer names `variance`. Input errors leave the outputs unchanged. `Error::Overflow` can leave a partial output.

### multitaper

Call it as `rmc_multitaper` (and `rmc_multitaper_f32`).

**In plain words:** Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

**Inputs:**
- `x`: the samples. There are from 1 to `u32::MAX`, and each is finite.
- `rate`: the sampling rate in samples per unit of time. It is finite and above 0.
- `tapers`: `half_bandwidth` and `count`, as above.
- `power`: `n/2 + 1` entries of output.
- `scratch`: `count*(n + 4) + 5*n` `f64` values.

**Result:** In `power`, the two-sided density at the `n/2 + 1` frequencies from 0 to `rate/2`. No mean is taken off. Eight ones with `rate` 2, `half_bandwidth` 2 and 2 tapers give a power at frequency 0 that is higher than at the Nyquist frequency.

**It fails when:** An input error names `rate`, `x`, `tapers`, `power` or `scratch`. Input errors leave `power` unchanged. A result that is not finite gives `Error::Overflow`.

### multitaper_adaptive

Call it as `rmc_multitaper_adaptive` (and `rmc_multitaper_adaptive_f32`) with the record `RM-MULTITAPERADAPTIVEARGS` (`RM-MULTITAPERADAPTIVEARGSF32` for the `_f32` form):

```cobol
CALL "rmc_multitaper_adaptive" USING RM-MULTITAPERADAPTIVEARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The same as [multitaper](#multitaper), but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Inputs:** The same as [multitaper](#multitaper).

**Result:** The power at `n/2 + 1` frequencies, in the units of [multitaper](#multitaper). The weights depend on each taper's concentration and the noise level `V = mean(x^2)/rate`. Every value is zero or more.

**It fails when:** The errors of [multitaper](#multitaper) apply.

### multitaper_f_test

Call it as `rmc_multitaper_f_test` (and `rmc_multitaper_f_test_f32`) with the record `RM-MULTITAPERFTESTARGS` (`RM-MULTITAPERFTESTARGSF32` for the `_f32` form):

```cobol
CALL "rmc_multitaper_f_test" USING RM-MULTITAPERFTESTARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Inputs:**
- `x`, `rate`, `tapers`, `scratch`: as for [multitaper](#multitaper). `tapers.count` is at least 2.
- `f`: `n/2 + 1` entries of output.

**Result:** In `f`, the F value at each frequency, with 2 and `2K - 2` degrees of freedom (`K` is the number of tapers). A bin with no line gives 0.

**It fails when:** The errors of [multitaper](#multitaper) apply, with `f` as the name of the output, and `tapers` when `count < 2`. A bin with a line and no residual gives `Error::Overflow`.

**In plain words:** Gives the multitaper power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

**Inputs:**
- `x`, `rate`, `tapers`, `power`, `scratch`: as for [multitaper](#multitaper).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative. The errors of two samples are independent.
- `weighting`: `Weighting::Equal` (the weights of [multitaper](#multitaper)) or `Weighting::Adaptive` (those of [multitaper_adaptive](#multitaper_adaptive)).
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.

**Result:** `power` has the same bits as the plain function. `std_dev` is the first-order standard uncertainty, with the weights held. `bias` is the expected power of the noise alone, and it is not subtracted. `degrees_of_freedom` is `2 (sum w)^2 / sum w^2` for white Gaussian input, and half of that at frequency 0 and at the Nyquist frequency of an even `n`. A zero `std_dev` gives zero uncertainty and bias. For eight ones with `std_dev` 0.1 and equal weights, the bias at frequency 0 is 0.01.

**It fails when:** The errors of [multitaper](#multitaper) apply. A `std_dev` of the wrong length, or with a negative or not finite value, names `std_dev`. A short output names its field.

### lomb_scargle

Call it as `rmc_lomb_scargle` (and `rmc_lomb_scargle_f32`).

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

### lomb_scargle_fast

Call it as `rmc_lomb_scargle_fast` (and `rmc_lomb_scargle_fast_f32`) with the record `RM-LOMBSCARGLEFASTARGS` (`RM-LOMBSCARGLEFASTARGSF32` for the `_f32` form):

```cobol
CALL "rmc_lomb_scargle_fast" USING RM-LOMBSCARGLEFASTARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The same result as [lomb_scargle](#lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

**Inputs:**
- `t`, `y`, `std_dev`, `options`, `power`: as for [lomb_scargle](#lomb_scargle).
- `frequencies`: at least 2, rising by an equal step. The tolerance is 16 times the machine epsilon of the type, relative to the larger of the step and the last frequency.
- `scratch`: [fast_scratch_len](#fast_scratch_len) `f64` entries. Its content on return is not defined.

**Result:** In `power`, the same numbers as [lomb_scargle](#lomb_scargle), to about `1e-10` for well-posed input.

**It fails when:** The errors of [lomb_scargle](#lomb_scargle) apply. It also fails for `frequencies` that are not evenly spaced, and for a `scratch` that is too short. On an error `power` is unchanged.

### fast_scratch_len

Call it as `rmc_fast_scratch_len` (and `rmc_fast_scratch_len_f32`) with the record `RM-FASTSCRATCHLENARGS` (`RM-FASTSCRATCHLENARGSF32` for the `_f32` form):

```cobol
CALL "rmc_fast_scratch_len" USING RM-FASTSCRATCHLENARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Tells you how big the `scratch` buffer for [lomb_scargle_fast](#lomb_scargle_fast) must be.

**Inputs:**
- `count`: the number of frequencies. It is at least 2.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** The number of `f64` values. For 10 frequencies with 1 term and `fit_mean`, the result is `2 * 512 + 6 * 10`.

**It fails when:** `count` is below 2 (an error naming `frequencies`), `terms` is not from 1 to 4, or the length does not fit (`Error::Overflow`).

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Inputs:**
- `t`, `y`, `std_dev`, `frequencies`, `options`, `power`: as for [lomb_scargle](#lomb_scargle). `std_dev` is both the weight and the independent standard uncertainty of each sample, so each value is above 0.
- `uncertainty`: two output slices, `std_dev` and `bias`, each with one entry for each frequency.

**Result:** `power` has the same bits as [lomb_scargle](#lomb_scargle). `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the mean power of pure noise, `rank / (samples - fit_mean)`, where `rank` is the number of wave columns that the fit keeps. It is not subtracted. In the doc example, with 20 samples, one term and a fitted mean, the bias is `2/19`.

**It fails when:** The errors of [lomb_scargle](#lomb_scargle) apply. `uncertainty.std_dev` or `uncertainty.bias` that is too short also fails. After an `Overflow` error the outputs are not defined.

### false_alarm_probability

Call it as `rmc_false_alarm_probability` (and `rmc_false_alarm_probability_f32`) with the record `RM-FALSEALARMPROBABILITYARGS` (`RM-FALSEALARMPROBABILITYARGSF32` for the `_f32` form):

```cobol
CALL "rmc_false_alarm_probability" USING RM-FALSEALARMPROBABILITYARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

**Inputs:**
- `power`: the observed power, finite, from 0 to 1.
- `samples`: the number of samples. It must be more than `2 * terms + fit_mean`.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** A probability from 0 to 1. For one term, a fitted mean, 11 samples and a power of 0.5, the result is `0.5^4`.

**It fails when:** `power` is not finite or not in 0 to 1, `terms` is not from 1 to 4, or `samples` is not above `2 * terms + fit_mean` (a length error naming `samples`).

### tone_frequency

Call it as `rmc_tone_frequency` (and `rmc_tone_frequency_f32`).

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Inputs:**
- `x`: the complex samples. There are at least 4. Each part is finite, and not all samples are zero.
- `work`: at least `x.len()` complex places. The function reads `x` and changes only `work`.

**Result:** The frequency in cycles per sample, from `-0.5` to `0.5`. The doc example with a tone at 0.1234567 gives a result within `1e-10` of it. For `f32` input the tests hold a limit of 64 epsilon, about `7.6e-6` cycles per sample.

**It fails when:** `x` has fewer than 4 samples, or `work` is too short (`Error::Length` naming `x` or `work`). `x` has a sample that is not finite, or all samples are zero (`Error::InvalidInput` naming `x`).

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Inputs:**
- `x`, `work`: as for [tone_frequency](#tone_frequency).
- `std_dev`: complex values that hold the standard uncertainty of the real part in `re` and of the imaginary part in `im`. It has one value for all samples or one for each sample. Each part is finite and not negative. The errors of two samples are independent.

**Result:** A pair, the frequency and its standard uncertainty, both in cycles per sample. The frequency has the same bits as [tone_frequency](#tone_frequency). A `std_dev` of zeros gives an uncertainty of zero. In the doc example, a tone at 0.2 with errors of 0.01 gives an uncertainty above 0 and below `1e-3`.

**It fails when:** The errors of [tone_frequency](#tone_frequency) apply. `std_dev` that has a length other than 1 or `x.len()`, or a value that is negative or not finite, also fails and names `std_dev`. `Error::Overflow` when the uncertainty is not finite.

### naff

Call it as `rmc_naff` (and `rmc_naff_f32`) with the record `RM-NAFFARGS` (`RM-NAFFARGSF32` for the `_f32` form):

```cobol
CALL "rmc_naff" USING RM-NAFFARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

**Inputs:**
- `x`, `work`: as for [tone_frequency](#tone_frequency).
- `count`: the number of tones, at least 1.
- `out`: at least `count` places.

**Result:** The frequencies in `out`, strongest first, in cycles per sample. The first tone has the bits of [tone_frequency](#tone_frequency). Tones closer than about 4 bins are not separated well. In the doc example, two tones at 0.1 and 0.15 with 256 samples are found within `1e-3`. After an error, the first places of `out` can hold the tones that were found so far.

**It fails when:** The errors of [tone_frequency](#tone_frequency) apply. `out` with fewer than `count` places gives `Error::Length` naming `out`. A `count` of zero gives `Error::InvalidInput` naming `count`.

### periodogram

Call it as `rmc_periodogram` (and `rmc_periodogram_f32`).

**In plain words:** The power spectrum of one short record, with no averaging.

**Inputs:** `x` (length equal to the window), `rate` in hertz, `window`, `scaling`, `detrend`, `power` (`n/2 + 1` entries), `scratch` (`n` entries plus `cross_spectrum_scratch_len`).

**Result:** The same values as [welch](#welch) with one segment. Units: unit of `x` squared per hertz (density) or unit of `x` squared (spectrum).

**It fails when:** `x.len()` differs from `window.len()` (names `x`), and the errors of [welch](#welch).

### cross_spectrum

Call it as `rmc_cross_spectrum` (and `rmc_cross_spectrum_f32`) with the record `RM-CROSSARGS` (`RM-CROSSARGSF32` for the `_f32` form):

```cobol
CALL "rmc_cross_spectrum" USING RM-CROSSARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The power that two signals share at each frequency, with their phase.

**Inputs:** `x`, `y`, `rate`, `window`, `options`, `out` (`n/2 + 1` complex values), `scratch` (`cross_spectrum_scratch_len::<T>(n)` entries: `2n` for `f64`, `6n` for `f32`).

**Result:** The number of segments. `out[k]` is the one-sided mean of `conj(X_k) * Y_k`. With `y == x` it is the [welch](#welch) power with zero imaginary part.

**It fails when:** The errors of [welch](#welch) for `x`, `rate`, `window`, `overlap`; `y` with another length or a non-finite sample names `y`; a short `out` or `scratch` names it.

### coherence

Call it as `rmc_coherence` (and `rmc_coherence_f32`) with the record `RM-COHERENCEARGS` (`RM-COHERENCEARGSF32` for the `_f32` form):

```cobol
CALL "rmc_coherence" USING RM-COHERENCEARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**It fails when:** Fewer than two segments fit (names `x`): one segment always gives 1. Also the errors of [cross_spectrum](#cross_spectrum).

### transfer_h1

Call it as `rmc_transfer_h1` (and `rmc_transfer_h1_f32`) with the record `RM-CROSSARGS` (`RM-CROSSARGSF32` for the `_f32` form):

```cobol
CALL "rmc_transfer_h1" USING RM-CROSSARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**It fails when:** The errors of [cross_spectrum](#cross_spectrum).

### transfer_h2

Call it as `rmc_transfer_h2` (and `rmc_transfer_h2_f32`) with the record `RM-CROSSARGS` (`RM-CROSSARGSF32` for the `_f32` form):

```cobol
CALL "rmc_transfer_h2" USING RM-CROSSARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The same system estimate, best when noise is in the input.

**It fails when:** The errors of [cross_spectrum](#cross_spectrum).

### cross_spectrum_scratch_len

Call it as `rmc_cross_scratch_len` (and `rmc_cross_scratch_len_f32`) with the record `RM-CROSSSCRATCHLENARGS` (`RM-CROSSSCRATCHLENARGSF32` for the `_f32` form):

```cobol
CALL "rmc_cross_scratch_len" USING RM-CROSSSCRATCHLENARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

### structure_function

Call it as `rmc_structure_function` (and `rmc_structure_function_f32`).

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Inputs:**
- `t`, `y`: times and samples, finite, at least 2.
- `std_dev`: one value or one for each sample, 0 or more. Use `[0.0]` for the observed function.
- `lag_edges`: finite, 0 or more, strictly increasing. `m + 1` edges give `m` bins.
- `estimator`: `StructureEstimator::RootMeanSquare` or `MeanAbsolute`.
- `squared`, `pairs`: `m` values each. `work`: `3 m` values of `f64`.

**Result:** For each bin, `pairs` (the number of pairs) and `squared` (the square of the function, noise subtracted; it can be negative). A bin with no pair gets 0. The pairs of a bin are not independent, so no error is given.

**It fails when:** a length is wrong, a value is not finite, `std_dev` is negative, or the edges do not increase strictly. The outputs do not change.

### interpolated_cross_correlation

Call it as `rmc_interp_cross_corr` (and `rmc_interp_cross_corr_f32`) with the record `RM-INTERPOLATEDCORRELATIONARGS` (`RM-INTERPOLATEDCORRELATIONARGSF32` for the `_f32` form):

```cobol
CALL "rmc_interp_cross_corr" USING RM-INTERPOLATEDCORRELATIONARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Inputs:** `t_a`, `a`, `t_b`, `b` (each series: at least 2 finite samples, times strictly increasing), `lags` (finite), `mode` (`Interpolate::First`, `Second` or `Both`), `min_pairs` (3 or more), and the outputs `correlation` and `pairs`, one value for each lag.

**Result:** The Pearson coefficient of the pairs made by linear interpolation, with no extrapolation. A lag with too few pairs or a zero sum of squares gets 0 and 0 pairs. You find the peak and the centroid.

**It fails when:** a series is too short, not finite or not increasing, `min_pairs` is below 3, or an output length is wrong.

### discrete_correlation

Call it as `rmc_discrete_correlation` (and `rmc_discrete_correlation_f32`) with the record `RM-DISCRETECORRELATIONARGS` (`RM-DISCRETECORRELATIONARGSF32` for the `_f32` form):

```cobol
CALL "rmc_discrete_correlation" USING RM-DISCRETECORRELATIONARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Inputs:** the two series with their `std_dev` (one value or one for each sample), `lag_edges` (finite, strictly increasing, can be negative), the outputs `correlation`, `std_err` and `pairs` (`m` values each) and `work` (`2 m` values of `f64`).

**Result:** `correlation = mean(u)` and `std_err` of the bin. A bin with fewer than 2 pairs gets 0 in both, and `pairs` holds 0 or 1. A value can be outside -1 to 1. `std_err` treats the pairs as independent; the pairs of a bin share samples, so it is a lower limit.

**It fails when:** a length is wrong, a value is not finite, or the variance minus the noise variance of a series is not above 0 (the error names the series).

### excess_variance

Call it as `rmc_excess_variance` (and `rmc_excess_variance_f32`) with the record `RM-EXCESSVARIANCEARGS` (`RM-EXCESSVARIANCEARGSF32` for the `_f32` form):

```cobol
CALL "rmc_excess_variance" USING RM-EXCESSVARIANCEARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).
**Result:** fields `mean`, `variance` (divisor N-1), `noise_variance`, `excess_variance`, `normalized` (can be negative), `normalized_std_err`, `fractional_variability` and `fractional_variability_std_err` (both `None` when the excess is not above 0). For the error of a negative result, `F_var^2 = max(normalized, 0)` is used: this is a choice of the library. The errors do not include the random scatter of a red-noise process.

**It fails when:** there are fewer than 2 samples, a value is not finite, the mean is 0, or `std_dev` has a wrong length or a negative value.

**Result:** `lower_error` and `upper_error` of `r` from `pairs` independent pairs by the Fisher z transform (Alexander 2013, Eq. 5 to 8, series cut after the printed terms). The bins of `discrete_correlation` in general share samples, so their pairs are not independent.

```rust
use ricemath_spectral_est::lightcurve::correlation_interval;
let e = correlation_interval(0.5f64, 11).unwrap();
assert!(e.lower_error > 0.0 && e.upper_error > 0.0);
```

### drw_covariance

Call it as `rmc_drw_covariance` (and `rmc_drw_covariance_f32`).

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

### drw_structure_function

Call it as `rmc_drw_structure_function` (and `rmc_drw_structure_function_f32`) with the record `RM-DRWMODELARGS` (`RM-DRWMODELARGSF32` for the `_f32` form):

```cobol
CALL "rmc_drw_structure_function" USING RM-DRWMODELARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

### drw_power

Call it as `rmc_drw_power` (and `rmc_drw_power_f32`) with the record `RM-DRWMODELARGS` (`RM-DRWMODELARGSF32` for the `_f32` form):

```cobol
CALL "rmc_drw_power" USING RM-DRWMODELARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

### bending_power_law

Call it as `rmc_bending_power_law` (and `rmc_bending_power_law_f32`) with the record `RM-POWERLAWARGS` (`RM-POWERLAWARGSF32` for the `_f32` form):

```cobol
CALL "rmc_bending_power_law" USING RM-POWERLAWARGS RM-DETAIL RETURNING RM-STATUS
```

### broken_power_law

Call it as `rmc_broken_power_law` (and `rmc_broken_power_law_f32`) with the record `RM-POWERLAWARGS` (`RM-POWERLAWARGSF32` for the `_f32` form):

```cobol
CALL "rmc_broken_power_law" USING RM-POWERLAWARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

### drw_log_likelihood

Call it as `rmc_drw_log_likelihood` (and `rmc_drw_log_likelihood_f32`) with the record `RM-DRWLIKELIHOODARGS` (`RM-DRWLIKELIHOODARGSF32` for the `_f32` form):

```cobol
CALL "rmc_drw_log_likelihood" USING RM-DRWLIKELIHOODARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

### drw_fit_mean

Call it as `rmc_drw_fit_mean` (and `rmc_drw_fit_mean_f32`) with the record `RM-DRWFITMEANARGS` (`RM-DRWFITMEANARGSF32` for the `_f32` form):

```cobol
CALL "rmc_drw_fit_mean" USING RM-DRWFITMEANARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

### drw_simulate

Call it as `rmc_drw_simulate` (and `rmc_drw_simulate_f32`) with the record `RM-DRWSIMULATEARGS` (`RM-DRWSIMULATEARGSF32` for the `_f32` form):

```cobol
CALL "rmc_drw_simulate" USING RM-DRWSIMULATEARGS RM-DETAIL RETURNING RM-STATUS
```

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

### welch_new, welch_push, welch_finish

Call them as `rmc_welch_new`, `rmc_welch_push` and `rmc_welch_finish`, and the `_f32` forms.



### correlation_interval

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** Call it as `rmc_correlation_interval` (and `rmc_correlation_interval_f32`) with the record `RM-CORRELATIONINTERVALARGS` (`RM-CORRELATIONINTERVALARGSF32` for the `_f32` form):

```cobol
CALL "rmc_correlation_interval" USING RM-CORRELATIONINTERVALARGS RM-DETAIL RETURNING RM-STATUS
```

**Inputs and units:** Fields of the record: `r`, `pairs`, `out`. `r`: correlation coefficient, finite, with |r| below 1; `pairs`: number of pairs, 4 or more. `LEN` counts items. For a buffer, `STAGING` is a work pointer that you set to the address of a second table of the same size.

**Result:** The lower error and the upper error of `r`, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `RM-STATUS` is not 0, `RM-DETAIL-ARGUMENT` names the argument and `RM-DETAIL-REASON` says why.

## Release notes

Version 0.1.0 adds all 60 C functions in both precisions, the copybooks, the C twins, and the replay test.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/cobol)

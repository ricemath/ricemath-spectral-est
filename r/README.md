<!-- user-page -->
# rmathspectralest

This library tells you which frequencies are in a signal, and how much power each one carries.
It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.
It has windows, Welch spectra, Fourier frames, multitaper spectra, Lomb-Scargle power, and tone frequencies.
The licence is MIT. The package calls the C library of ricemath-spectral-est.

## Install

You need R, a C compiler, and the built C library. For a source checkout, run these commands from its top folder:

```sh
cargo build --offline --locked --release -p ricemath-spectral-est-capi
R CMD INSTALL r
```

To install a source package from another folder, set `RICEMATH_SPECTRAL_EST_ROOT` to the absolute
path of a checkout with its C header and built static library. The installed R package includes
the C library. It does not need the checkout at run time.
The package is not published yet.

## Example

```r
library(rmathspectralest)
window <- cosine_window("hann", "periodic", 4)
print(window)
print(welch(rep(1, 4), 2, rep(1, 4), detrend = "none"))
```

Output:

```text
[1] 0.0 0.5 1.0 0.5
[1] 2 0 0
```

## Arrays, units, and uncertainty

Real inputs are numeric vectors. Complex inputs are R complex vectors.
Frames are matrices with one frame per row and one frequency bin per column.
Tapers are matrices with one taper per row. A variance matrix has columns `re`, `im`, and `covariance`.
Its rows follow the output values, frame by frame.

`rate` is in samples per unit of time. If time is in seconds, frequency is in hertz.
Samples can have any unit U. Welch density and multitaper power are in U squared per unit of frequency.
Welch spectrum scaling gives U squared. Fourier values and analytic signals are in U.
Lomb-Scargle power, F statistics, window weights, gain, and concentration ratios have no unit.
Noise bandwidth is in bins. Tone frequencies are in cycles per sample. Phase is in radians.
`half_bandwidth` is the time-half-bandwidth product, with no unit. Counts, lengths, overlap, and hop count samples.

Give `std_dev` to a measured-sample function to get uncertainty too.
It is one value for all samples, or one per sample, in U. Values must be finite and nonnegative.
Lomb-Scargle uses strictly positive standard uncertainties as weights.
The fast Lomb-Scargle function uses the weights but returns power alone.
For complex tone input, a complex `std_dev` gives the uncertainty of each real and imaginary part.
A real `std_dev` uses the same uncertainty for both parts.
Errors of different samples are independent.

With uncertainty, Welch and multitaper return a list with `power`, `std_dev`, `bias`, and `degrees_of_freedom`.
Lomb-Scargle returns `power`, `std_dev`, and `bias`.
Fourier frames and analytic signals return `values` and `variance`.
Tone frequency returns `frequency` and `std_dev`.
The value part has the same bits with and without uncertainty.
The C functions ending in `_u` use the plain R name with `std_dev`.

All functions take `precision = "double"` by default. Use `precision = "single"` to call the
C functions ending in `_f32`. R stores the returned numbers as doubles in both cases.

## Errors

An error is a catchable `spectralest_error`. Its `status` is the C status code.
Its `argument` names the input and its `reason` states the broken rule.
A failure does not stop the R process when you catch it.

```r
tryCatch(kaiser(NaN, 4), spectralest_error = function(e) {
  cat(e$argument, e$reason, "\n")
})
```

Status codes are 1 for invalid input, 2 for length, 3 for overflow, 4 for a null pointer,
and 5 for an internal error. R input checks also use status 1.

## Functions

Each signature below also takes `precision = "double"`.
See `help("spectralest")` for all defaults and runnable examples.

### cosine_window

`cosine_window(window, symmetry, length)`

Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for welch or stft.

The result is a numeric vector of window weights. Choose rectangular, hann, hamming, blackman, blackman_harris, or flat_top. Symmetry is symmetric or periodic.

### kaiser

`kaiser(beta, length)`

Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

Give the shape beta and the number of points length. The result is a numeric vector.

### dpss

`dpss(half_bandwidth, count, length)`

Makes the special windows (tapers) that the multitaper functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

Give half_bandwidth, taper count, and sample length. The result has tapers and ratios.

### coherent_gain

`coherent_gain(window)`

Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

Give a window vector. The result is its mean weight.

### noise_bandwidth

`noise_bandwidth(window)`

Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

Give a window vector. The result is its noise width in bins.

### polar

`polar(value, variance)`

Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

Give one complex value and variance = c(var_re, var_im, covariance), in U squared. The result has amplitude, amplitude_std_dev, phase, and phase_std_dev.

### welch

`welch(x, rate, window, overlap = 0, detrend = "constant", scaling = "density", std_dev = NULL)`

Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

Give real samples, rate, and window weights. Detrend is none or constant. Scaling is density or spectrum. The result has length floor(length(window)/2) + 1. With std_dev it is an uncertainty list.

### stft

`stft(x, window, hop, std_dev = NULL)`

Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

Give real samples, window weights, and hop. The result is a matrix of frames by bins. With std_dev it is a list of values and variance.

### istft

`istft(x, window, hop)`

Turns the frames of an stft back into a signal. Use it after you change the frames, for example to remove a band.

Give a complex frame matrix, the window weights, and hop. The result is a real vector of samples.

### analytic_signal

`analytic_signal(x, std_dev = NULL)`

Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

Give a real sample vector. The result is a complex vector. With std_dev it is a list of values and variance.

### multitaper

`multitaper(x, rate, half_bandwidth, taper_count, weighting = "equal", std_dev = NULL)`

Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

Give real samples, rate, half_bandwidth, and taper_count. Weighting is equal or adaptive. The result is a power vector of length floor(length(x)/2) + 1, or an uncertainty list.

### multitaper_adaptive

`multitaper_adaptive(x, rate, half_bandwidth, taper_count, std_dev = NULL)`

The same as multitaper, but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

Inputs and results have the same units as multitaper, with adaptive weights.

### multitaper_f_test

`multitaper_f_test(x, rate, half_bandwidth, taper_count)`

Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

Inputs have the same units as multitaper. Give at least two tapers. The result is a vector of F statistics.

### lomb_scargle

`lomb_scargle(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL)`

Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

Give times t, real samples y, and frequencies. Terms is the number of harmonics, from 1 to 4. Fit_mean selects a fitted mean. The result is a normalized power vector, or an uncertainty list.

### lomb_scargle_fast

`lomb_scargle_fast(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL)`

The same result as lomb_scargle, computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

Inputs have the same units as lomb_scargle. Frequencies must be evenly spaced. The result is a power vector, including when std_dev is given.

### fast_scratch_len

`fast_scratch_len(count, terms = 1, fit_mean = TRUE)`

Tells you how big the `scratch` buffer for lomb_scargle_fast must be.

Give the frequency count, terms, and fit_mean. The result is a work size for the C fast method, in double values, for either precision.

### false_alarm_probability

`false_alarm_probability(power, samples, terms = 1, fit_mean = TRUE)`

Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

Give normalized power, sample count, terms, and fit_mean. The result is a probability from zero to one.

### tone_frequency

`tone_frequency(x, std_dev = NULL)`

Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

Give complex samples. The result is a frequency from -0.5 to 0.5 cycles per sample, or a frequency and its standard uncertainty.

### naff

`naff(x, count)`

Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

Give complex samples and a tone count. The result is a frequency vector, strongest first.

### welch_stream

`welch_stream(rate, window, overlap = 0, detrend = "constant", scaling = "density")`

A state that adds up a Welch average from blocks of samples. Use it when the whole record does not fit in memory, or when data arrive over time.

Inputs and units are those of welch. The result has push(block) and finish() functions. Push adds a numeric sample block. Finish returns the power vector. The state retains samples, so its memory use grows with the record.

## Release notes

Version 0.0.0 adds the R package. It supports both C precisions, sample uncertainty, and streaming Welch.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/r)

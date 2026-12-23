<!-- user-page -->
# ricemath-spectral-est for Fortran

This library tells you which frequencies are in a signal, and how much power each one carries.
It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.
It has windows, Welch spectra, Fourier frames, multitaper spectra, Lomb-Scargle power, and tone frequencies.
The licence is MIT or Apache-2.0. The package is not published yet.

## Install

You need Rust, a C compiler, gfortran, and fpm. Build the C library from a source checkout:

```sh
cargo build --offline --locked --release -p ricemath-spectral-est-capi
cd fortran
export LIBRARY_PATH="$PWD/../target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$PWD/../target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fpm build
fpm install --prefix "$HOME/.local"
```

For another fpm package, add a local dependency. Replace the path with your checkout path:

```toml
[dependencies]
ricemath-spectral-est = { path = "/path/to/ricemath-spectral-est/fortran" }
```

Keep the library paths set when you build and run. The fpm package links the C library.
On macOS, use `DYLD_LIBRARY_PATH` for the shared library at run time.
You can also link the static C archive with your Fortran compiler.

## Example

Save this as `app/main.f90` in your fpm application. Run it with `fpm run`.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_spectral_est
  implicit none
  real(c_double), target :: window(4)
  type(rm_detail) :: detail
  integer(c_int32_t) :: status
  window = 0
  status = cosine_window(1_c_int32_t, 1_c_int32_t, window, detail)
  if (status /= RM_OK) then
    print *, detail%argument, detail%reason
  else
    print '(F3.1,3(1X,F3.1))', window
  end if
end program example
```

Output:

```text
0.0 0.5 1.0 0.5
```

## Arrays, units, and errors

Each call returns an `integer(c_int32_t)` status. Zero (`RM_OK`) means success.
Other codes are `RM_INVALID_INPUT` (1), `RM_LENGTH` (2), `RM_OVERFLOW` (3),
`RM_NULL_POINTER` (4), and `RM_INTERNAL` (5).
The call writes `detail%kind`, `detail%argument`, and `detail%reason`.
The last two are arrays of C characters with a zero terminator.
For example, `kaiser(-1.0_c_double, window, detail)` returns 1 and names `beta`.
Check the status before you use a result. The library does not stop your program.
Errors leave output and work buffers unchanged. The wrappers keep separate staging storage for C.
Each call has its own storage. You can call the module from separate threads with separate arrays.

Use one-dimensional arrays of `real(c_double)`. The names ending in `_f32` use
`real(c_float)` and the record types ending in `_f32`. A work array marked `f64` below
always uses `real(c_double)`, even in an `_f32` call.
Sizes use `integer(c_size_t)`. Options use `integer(c_int32_t)`.
Complex values use `type(rm_complex_f64)` with fields `re` and `im`.
Variance values use `type(rm_complexvariance_f64)` with `re`, `im`, and `covariance`.
These are C records, not Fortran intrinsic complex numbers.
Scalar results use an output array of length one.
`stft`, `istft`, and `fast_scratch_len` use `integer(c_size_t)` for `result`.
`polar` uses `type(rm_polar_f64)`, with amplitude and phase fields.
`tone_frequency_u` uses `type(rm_toneresult_f64)`, with frequency and std_dev fields.
The corresponding single precision records end in `_f32`. The function value is always the status.
Initialize output and work arrays before each first use.
Array arguments must refer to separate storage. Do not overlap inputs, outputs, or work arrays.

`rate` is in samples per unit of time. If time is in seconds, frequency is in hertz.
Samples can have any unit U. Welch density and multitaper power are in U squared per unit of frequency.
Welch spectrum scaling gives U squared. Fourier values and analytic signals are in U.
Lomb-Scargle power, F statistics, window weights, gain, and concentration ratios have no unit.
Noise bandwidth is in bins. Tone frequencies are in cycles per sample. Phase is in radians.
`half_bandwidth` is the time-half-bandwidth product, with no unit.
Counts, lengths, overlap, and hop count samples.

Window kinds are 0 rectangular, 1 Hann, 2 Hamming, 3 Blackman, 4 Blackman-Harris, and 5 flat top.
Symmetry is 0 symmetric or 1 periodic. Detrend is 0 none or 1 constant.
Scaling is 0 density or 1 spectrum. Weighting is 0 equal or 1 adaptive.
`fit_mean` is 0 false or 1 true.

## Uncertainty

`welch`, `stft`, `analytic_signal`, `multitaper`, and `tone_frequency` take optional `std_dev`.
Put optional arguments after `detail`, or use keywords.
Supply the uncertainty output arrays too. Missing output arrays return `RM_LENGTH`.
`std_dev` has one entry for all samples or one per sample. Values are finite and nonnegative, in U.
For tone input, use complex records: `re` and `im` hold the standard uncertainties of the two parts.
Errors of different samples are independent.
A complex output has its real variance, imaginary variance, and covariance in `variance`.
Welch and multitaper add `uncertainty_std_dev`, `bias`, and `degrees_of_freedom`.
Tone frequency adds `frequency_std_dev`. Both tone output arrays must have length one.
`multitaper` also takes optional `weighting`, which defaults to 0 with uncertainty.
Explicit `_u` functions are available too. Their argument order follows the C header.

`lomb_scargle` takes optional positive `std_dev` for weights.
Omit it for equal weights. Supply `uncertainty_std_dev` and `bias` to get uncertainty too.
`lomb_scargle_fast` accepts optional positive `std_dev` for weights and returns power alone.
With this function, omit weights by keyword calls, since `std_dev` is in the C argument position.
A zero uncertainty gives zero output uncertainty for the other functions.
The value part has the same bits with and without uncertainty.

## Functions

Each signature below returns status and writes `detail`.
Every name also has an `_f32` form. Inputs, results, and errors follow the rules below.
The plain words are from the library function guide.
`options` in that guide means the separate `overlap`, `detrend`, and `scaling` arguments,
or the separate `terms` and `fit_mean` arguments.
`tapers` means `half_bandwidth` and `taper_count`. `uncertainty` means its separate output arrays.
Lengths in the guide use Rust notation: `x.len()` means `size(x)`.
The C and Fortran calls leave every buffer unchanged on error.

### cosine_window

`status = cosine_window(window, symmetry, out, detail)`

**In plain words:** Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for `welch` or `stft`.

**Inputs:**
- `window`: the kind, one of `Rectangular`, `Hann`, `Hamming`, `Blackman`, `BlackmanHarris` or `FlatTop`.
- `symmetry`: `Periodic` for spectra, `Symmetric` for filter design.
- `out`: the buffer to fill. Its length is the window length, from 1 to `2^32 - 1`.

**Result:** The window values in `out`. A window of one point is 1. The two halves have the same bits. The periodic Hann window of 4 points is `[0.0, 0.5, 1.0, 0.5]`.

**It fails when:** `out` is empty or has more than `2^32 - 1` items (`Error::Length`).

### polar

`status = polar(value, variance, result, detail)`

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Inputs:**
- `value`: a complex number (`Complex` with `re` and `im`). Both parts are finite.
- `variance`: a `ComplexVariance` with `re` (the variance of the real part), `im` (the variance of the imaginary part) and `covariance`. Both variances are finite and not negative. The covariance is finite.

**Result:** A `Polar` value: `amplitude` (the absolute value), `amplitude_std_dev`, `phase` (an angle in radians, from `-pi` to `pi`) and `phase_std_dev` (in radians). For `3 + 4i` with variances of 0.01 and no covariance, the amplitude is 5 and its standard uncertainty is 0.1.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty. That means its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. All of these give `Error::InvalidInput`.

### kaiser

`status = kaiser(beta, out, detail)`

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Inputs:**
- `beta`: the shape number. It must be finite and not negative. `0` gives a flat window.
- `out`: the buffer to fill. Its length is from 1 to `u32::MAX`.

**Result:** The symmetric window values in `out`. A one-point window is 1. With `beta` 0, a window of 3 points is `[1.0, 1.0, 1.0]`.

**It fails when:** `beta` is not finite or is negative (an input error naming `beta`), or `out` is empty or too long (a length error naming `out`). On an error `out` is unchanged.

### coherent_gain

`status = coherent_gain(window, result, detail)`

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values and each one is finite.

**Result:** The mean of the samples, `sum(window)/n`. For `[0.0, 1.0, 1.0, 0.0]` the result is `0.5`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, or has a value that is not finite.

### noise_bandwidth

`status = noise_bandwidth(window, result, detail)`

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values, each one is finite, and the sum is not zero.

**Result:** The equivalent noise bandwidth in bins, `n*sum(w*w)/sum(w)^2`. A rectangular window gives `1.0`. The window `[0.0, 1.0, 0.0]` gives `3.0`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, has a value that is not finite, or has a zero sum. `Error::Overflow` when the result does not fit in the type.

### dpss

`status = dpss(half_bandwidth, count, out, ratios, work, detail)`

**In plain words:** Makes the special windows (tapers) that the `multitaper` functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

**Inputs:**
- `half_bandwidth`: the time-bandwidth product `n*W`. It is finite and from above 0 to below `n/2`.
- `count`: the number of tapers, from 1 to `n`.
- `out`: space for `count` tapers of `n` samples each. Its length is `n * count`. The tapers lie one after the other.
- `ratios`: gets the band concentration of each taper, a number from 0 to 1. It needs at least `count` entries.
- `work`: scratch space of `3*n` `f64` values.

**Result:** `count` tapers with unit norm (the sum of squares is 1) in `out`, in order, and their concentrations in `ratios`. Even tapers have a positive sum. Odd tapers have a positive first lobe.

**It fails when:** `1 <= count <= n <= u32::MAX` is false, `out.len()` is not divisible by `count`, or `half_bandwidth` is not finite and in `(0, n/2)`. A length error names `ratios` or `work` if either is short. `Error::Overflow` when the iteration cannot give a finite norm. Errors leave all buffers unchanged.

### welch

`status = welch(x, rate, window, overlap, detrend, scaling, power, scratch, detail, [std_dev, uncertainty_std_dev, bias, degrees_of_freedom])`

**In plain words:** Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

**Inputs:**
- `x`: the samples. Each is finite. There are at least `n` of them, where `n` is the window length.
- `rate`: the sampling rate in samples per unit of time. It is finite and above 0.
- `window`: the weights. Its length `n` is the segment length, from 1 to `u32::MAX`. Use a periodic window. Each value is finite, and the normalization must be finite and above 0.
- `options`: `overlap` (samples shared by two segments, less than `n`), `detrend` (`Constant`, the default, or `None`) and `scaling` (`Density`, the default, or `Spectrum`).
- `power`: the output, `n/2 + 1` entries.
- `scratch`: `n` entries of work space.

**Result:** In `power`, the one-sided power at the frequencies `k*rate/n`. With `Density` the unit is the unit of `x` squared for each unit of frequency. With `Spectrum` it is power in each bin. Interior bins are doubled. DC and an even-length Nyquist bin are not. Extra entries of `power` and `scratch` stay unchanged. Four samples of 1 with `rate` 2, a window of four ones and no detrending give `[2.0, 0.0, 0.0]`.

**It fails when:** An input error names `x` (a value that is not finite, or fewer than `n` samples), `rate`, `window` or `overlap`. A length error names `power` or `scratch`. `Error::Overflow` when a power sum or the result does not fit; the output is unchanged. Errors leave the outputs unchanged. At most `u32::MAX` segments are supported.

### welch_u

`status = welch_u(x, std_dev, rate, window, overlap, detrend, scaling, power, uncertainty_std_dev, bias, degrees_of_freedom, scratch, detail)`

**In plain words:** Does what `welch` does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Inputs:**
- `x`, `rate`, `window`, `options`, `power`: as for `welch`.
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each value is finite and not negative. The errors of two samples are independent.
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.
- `scratch`: `x.len() + 2*n` entries.

**Result:** `power` has the same bits as `welch`. `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the expected power of the noise alone, and it is not subtracted. `uncertainty.degrees_of_freedom` is the equivalent degrees of freedom for white Gaussian input. A zero `std_dev` gives zero uncertainty and zero bias. In the doc example, `std_dev` 0.1 gives a bias of 0.01 and `[1.0; 2]` degrees of freedom.

**It fails when:** The input errors of `welch` apply. A `std_dev` of the wrong length, with a negative value or with a value that is not finite names `std_dev`. A short uncertainty buffer names its field. A short workspace names `scratch`. Size arithmetic or a result that is not finite gives `Error::Overflow`, and the outputs can be partial. Errors leave the outputs unchanged.

### stft

`status = stft(x, window, hop, out, scratch, result, detail, [std_dev, variance])`

**In plain words:** Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

**Inputs:**
- `x`: the samples. Each is finite. There is at least one frame of them.
- `window`: the weights. Its length `n` is the frame length, from 1 to `u32::MAX`, and each value is finite.
- `hop`: the number of samples between the starts of two frames. It is positive.
- `out`: space for `frames * (n/2 + 1)` complex values.
- `scratch`: `2*n` complex values of work space.

**Result:** The frame count, `1 + (x.len() - n) / hop`. `out` holds the frames in time order. Each has `n/2 + 1` bins in frequency order. The values are raw: there is no padding and no scale factor. Unused output stays unchanged. For `x = [1, 3]`, a window of two ones and `hop` 2, the one frame is `[4, -2]`.

**It fails when:** An input error names `window` (empty, too large or not finite), `hop` (zero), or `x` (not finite, or fewer samples than one frame). A short buffer names `out` or `scratch`. `Error::Overflow` for an intermediate value or a result that does not fit; the output is unchanged. Errors leave `out` unchanged.

### istft

`status = istft(x, window, hop, out, scratch, result, detail)`

**In plain words:** Turns the frames of an `stft` back into a signal. Use it after you change the frames, for example to remove a band.

**Inputs:**
- `x`: whole one-sided frames in the layout of `stft`. They are not empty, and each part is finite.
- `window`: the same window and `hop` as for `stft`. Each sample of the result must have some total weight above zero.
- `hop`: the number of samples between frames. It is positive and leaves no gap.
- `out`: space for `(frames - 1) * hop + n` real samples.
- `scratch`: `2*n` complex values.

**Result:** The length of the signal, `(frames - 1) * hop + n`. The imaginary parts of the DC and Nyquist bins are ignored. Unused output stays unchanged. The frames `[4, -2]` with a window of two ones and `hop` 2 give `[1.0, 3.0]`.

**It fails when:** An input error names `x` (empty, incomplete or not finite), `hop` (zero or a gap), or `window` (not valid, or a sample with zero total weight). A short buffer names `out` or `scratch`. `Error::Overflow` for a value that does not fit; the output is unchanged. Errors leave `out` unchanged.

### analytic_signal

`status = analytic_signal(x, out, scratch, detail, [std_dev, variance])`

**In plain words:** Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

**Inputs:**
- `x`: the real samples. They are not empty, there are at most `u32::MAX` of them, and each is finite.
- `out`: `x.len()` complex values.
- `scratch`: `2 * x.len()` complex values.

**Result:** In `out`, the periodic analytic signal. The real part equals `x`. The imaginary part is the periodic Hilbert transform of `x`. For `[1, 0, -1, 0]`, element 1 of the result is `0 + 1i`. Unused output stays unchanged.

**It fails when:** An input error names `x` (empty, too large or not finite). A short buffer names `out` or `scratch`. `Error::Overflow` for a value that does not fit; the output is unchanged. Errors leave `out` unchanged.

### stft_u

`status = stft_u(x, std_dev, window, hop, out, variance, scratch, result, detail)`

**In plain words:** Does what `stft` does, and also gives the variance of each bin when the samples have independent errors.

**Inputs:**
- `x`, `window`, `hop`, `out`, `scratch`: as for `stft`.
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative.
- `variance`: space for as many `ComplexVariance` values as `out` has. Each holds the variance of the real part, the variance of the imaginary part and their covariance.

**Result:** `out` has the same bits as `stft`. `variance` gives the moments of each bin. Frames that overlap can be correlated, and this function gives the moments of each bin alone. A zero `std_dev` gives zero moments. For `x = [1, 3]`, `std_dev` 0.5 and a window of two ones, the real variance of bin 0 is 0.5.

**It fails when:** The errors of `stft` apply. A bad `std_dev` names `std_dev`. A short `variance` buffer names `variance`. Errors leave the outputs unchanged. `Error::Overflow` leaves outputs unchanged.

### analytic_signal_u

`status = analytic_signal_u(x, std_dev, out, variance, scratch, detail)`

**In plain words:** Does what `analytic_signal` does, and also gives the variance of each output when the samples have independent errors.

**Inputs:**
- `x`, `out`: as for `analytic_signal`.
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative.
- `variance`: `x.len()` `ComplexVariance` values.
- `scratch`: `3 * x.len()` complex values.

**Result:** `out` has the same bits as `analytic_signal`. The real variance is `std_dev[j]^2`. The imaginary variance is the circular convolution of the input variances with the squared periodic Hilbert kernel. The covariance is zero. A zero `std_dev` gives zero moments. For four ones with `std_dev` 0.5, the first output has a real variance of 0.25 and an imaginary variance near 0.125.

**It fails when:** The errors of `analytic_signal` apply. A bad `std_dev` names `std_dev`. A short `variance` buffer names `variance`. Errors leave the outputs unchanged. `Error::Overflow` leaves outputs unchanged.

### multitaper

`status = multitaper(x, rate, half_bandwidth, taper_count, power, scratch, detail, [std_dev, weighting, uncertainty_std_dev, bias, degrees_of_freedom])`

**In plain words:** Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

**Inputs:**
- `x`: the samples. There are from 1 to `u32::MAX`, and each is finite.
- `rate`: the sampling rate in samples per unit of time. It is finite and above 0.
- `tapers`: `half_bandwidth` and `count`, as above.
- `power`: `n/2 + 1` entries of output.
- `scratch`: `count*(n + 4) + 5*n` `f64` values.

**Result:** In `power`, the two-sided density at the `n/2 + 1` frequencies from 0 to `rate/2`. No mean is taken off. Eight ones with `rate` 2, `half_bandwidth` 2 and 2 tapers give a power at frequency 0 that is higher than at the Nyquist frequency.

**It fails when:** An input error names `rate`, `x`, `tapers`, `power` or `scratch`. Errors leave `power` unchanged. A result that is not finite gives `Error::Overflow`.

### multitaper_adaptive

`status = multitaper_adaptive(x, rate, half_bandwidth, taper_count, power, scratch, detail)`

**In plain words:** The same as `multitaper`, but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Inputs:** The same as `multitaper`.

**Result:** The power at `n/2 + 1` frequencies, in the units of `multitaper`. The weights depend on each taper's concentration and the noise level `V = mean(x^2)/rate`. Every value is zero or more.

**It fails when:** The errors of `multitaper` apply.

### multitaper_f_test

`status = multitaper_f_test(x, rate, half_bandwidth, taper_count, f, scratch, detail)`

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Inputs:**
- `x`, `rate`, `tapers`, `scratch`: as for `multitaper`. `tapers.count` is at least 2.
- `f`: `n/2 + 1` entries of output.

**Result:** In `f`, the F value at each frequency, with 2 and `2K - 2` degrees of freedom (`K` is the number of tapers). A bin with no line gives 0.

**It fails when:** The errors of `multitaper` apply, with `f` as the name of the output, and `tapers` when `count < 2`. A bin with a line and no residual gives `Error::Overflow`.

### multitaper_u

`status = multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, weighting, power, uncertainty_std_dev, bias, degrees_of_freedom, scratch, detail)`

**In plain words:** Gives the multitaper power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

**Inputs:**
- `x`, `rate`, `tapers`, `power`, `scratch`: as for `multitaper`.
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each is finite and not negative. The errors of two samples are independent.
- `weighting`: `Weighting::Equal` (the weights of `multitaper`) or `Weighting::Adaptive` (those of `multitaper_adaptive`).
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.

**Result:** `power` has the same bits as the plain function. `std_dev` is the first-order standard uncertainty, with the weights held. `bias` is the expected power of the noise alone, and it is not subtracted. `degrees_of_freedom` is `2 (sum w)^2 / sum w^2` for white Gaussian input, and half of that at frequency 0 and at the Nyquist frequency of an even `n`. A zero `std_dev` gives zero uncertainty and bias. For eight ones with `std_dev` 0.1 and equal weights, the bias at frequency 0 is 0.01.

**It fails when:** The errors of `multitaper` apply. A `std_dev` of the wrong length, or with a negative or not finite value, names `std_dev`. A short output names its field.

### lomb_scargle

`status = lomb_scargle(t, y, frequencies, terms, fit_mean, power, detail, [std_dev, uncertainty_std_dev, bias])`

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

### fast_scratch_len

`status = fast_scratch_len(count, terms, fit_mean, result, detail)`

**In plain words:** Tells you how big the `scratch` buffer for `lomb_scargle_fast` must be.

**Inputs:**
- `count`: the number of frequencies. It is at least 2.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** The number of `f64` values. For 10 frequencies with 1 term and `fit_mean`, the result is `2 * 512 + 6 * 10`.

**It fails when:** `count` is below 2 (an error naming `frequencies`), `terms` is not from 1 to 4, or the length does not fit (`Error::Overflow`).

### lomb_scargle_fast

`status = lomb_scargle_fast(t, y, std_dev, frequencies, terms, fit_mean, power, scratch, detail)`

**In plain words:** The same result as `lomb_scargle`, computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

**Inputs:**
- `t`, `y`, `std_dev`, `options`, `power`: as for `lomb_scargle`.
- `frequencies`: at least 2, rising by an equal step. The tolerance is 16 times the machine epsilon of the type, relative to the larger of the step and the last frequency.
- `scratch`: `fast_scratch_len` `f64` entries. Its content on return is not defined.

**Result:** In `power`, the same numbers as `lomb_scargle`, to about `1e-10` for well-posed input.

**It fails when:** The errors of `lomb_scargle` apply. It also fails for `frequencies` that are not evenly spaced, and for a `scratch` that is too short. On an error `power` is unchanged.

### lomb_scargle_u

`status = lomb_scargle_u(t, y, std_dev, frequencies, terms, fit_mean, power, uncertainty_std_dev, bias, detail)`

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Inputs:**
- `t`, `y`, `std_dev`, `frequencies`, `options`, `power`: as for `lomb_scargle`. `std_dev` is both the weight and the independent standard uncertainty of each sample, so each value is above 0.
- `uncertainty`: two output slices, `std_dev` and `bias`, each with one entry for each frequency.

**Result:** `power` has the same bits as `lomb_scargle`. `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the mean power of pure noise, `rank / (samples - fit_mean)`, where `rank` is the number of wave columns that the fit keeps. It is not subtracted. In the doc example, with 20 samples, one term and a fitted mean, the bias is `2/19`.

**It fails when:** The errors of `lomb_scargle` apply. `uncertainty.std_dev` or `uncertainty.bias` that is too short also fails. An overflow error leaves outputs unchanged.

### false_alarm_probability

`status = false_alarm_probability(power, samples, terms, fit_mean, result, detail)`

**In plain words:** Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

**Inputs:**
- `power`: the observed power, finite, from 0 to 1.
- `samples`: the number of samples. It must be more than `2 * terms + fit_mean`.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** A probability from 0 to 1. For one term, a fitted mean, 11 samples and a power of 0.5, the result is `0.5^4`.

**It fails when:** `power` is not finite or not in 0 to 1, `terms` is not from 1 to 4, or `samples` is not above `2 * terms + fit_mean` (a length error naming `samples`).

### tone_frequency

`status = tone_frequency(x, work, result, detail, [std_dev, frequency_std_dev])`

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Inputs:**
- `x`: the complex samples. There are at least 4. Each part is finite, and not all samples are zero.
- `work`: at least `x.len()` complex places. The function reads `x` and changes only `work`.

**Result:** The frequency in cycles per sample, from `-0.5` to `0.5`. The doc example with a tone at 0.1234567 gives a result within `1e-10` of it. For `f32` input the tests hold a limit of 64 epsilon, about `7.6e-6` cycles per sample.

**It fails when:** `x` has fewer than 4 samples, or `work` is too short (`Error::Length` naming `x` or `work`). `x` has a sample that is not finite, or all samples are zero (`Error::InvalidInput` naming `x`).

### tone_frequency_u

`status = tone_frequency_u(x, std_dev, work, result, detail)`

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Inputs:**
- `x`, `work`: as for `tone_frequency`.
- `std_dev`: complex values that hold the standard uncertainty of the real part in `re` and of the imaginary part in `im`. It has one value for all samples or one for each sample. Each part is finite and not negative. The errors of two samples are independent.

**Result:** A pair, the frequency and its standard uncertainty, both in cycles per sample. The frequency has the same bits as `tone_frequency`. A `std_dev` of zeros gives an uncertainty of zero. In the doc example, a tone at 0.2 with errors of 0.01 gives an uncertainty above 0 and below `1e-3`.

**It fails when:** The errors of `tone_frequency` apply. `std_dev` that has a length other than 1 or `x.len()`, or a value that is negative or not finite, also fails and names `std_dev`. `Error::Overflow` when the uncertainty is not finite.

### naff

`status = naff(x, count, out, work, detail)`

**In plain words:** Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

**Inputs:**
- `x`, `work`: as for `tone_frequency`.
- `count`: the number of tones, at least 1.
- `out`: at least `count` places.

**Result:** The frequencies in `out`, strongest first, in cycles per sample. The first tone has the bits of `tone_frequency`. Tones closer than about 4 bins are not separated well. In the doc example, two tones at 0.1 and 0.15 with 256 samples are found within `1e-3`. After an error, the first places of `out` can hold the tones that were found so far.

**It fails when:** The errors of `tone_frequency` apply. `out` with fewer than `count` places gives `Error::Length` naming `out`. A `count` of zero gives `Error::InvalidInput` naming `count`.

### welch_new

`status = welch_new(rate, overlap, detrend, scaling, window, x, archive, used, result, power, scratch, detail)`

A state that adds up a Welch average from blocks of samples.

Give the same rate, window, overlap, detrend, and scaling on every call.
`archive` holds all samples added so far; give it enough space for the record.
`used` is a length-one size array that tracks the archive length.
`result` is a length-one size array. It gets the number of complete segments on finish, or zero on new and push.
`power` and `scratch` have the lengths and units of `welch`.
Start with zero used samples and an empty `x` array.
Invalid options, insufficient archive space, or short result buffers return an error.

### welch_push

`status = welch_push(rate, overlap, detrend, scaling, window, x, archive, used, result, power, scratch, detail)`

A state that adds up a Welch average from blocks of samples.

Give the same rate, window, overlap, detrend, and scaling on every call.
`archive` holds all samples added so far; give it enough space for the record.
`used` is a length-one size array that tracks the archive length.
`result` is a length-one size array. It gets the number of complete segments on finish, or zero on new and push.
`power` and `scratch` have the lengths and units of `welch`.
Add the block `x`. Keep `archive` and `used` for the next call.
Invalid options, insufficient archive space, or short result buffers return an error.

### welch_finish

`status = welch_finish(rate, overlap, detrend, scaling, window, x, archive, used, result, power, scratch, detail)`

A state that adds up a Welch average from blocks of samples.

Give the same rate, window, overlap, detrend, and scaling on every call.
`archive` holds all samples added so far; give it enough space for the record.
`used` is a length-one size array that tracks the archive length.
`result` is a length-one size array. It gets the number of complete segments on finish, or zero on new and push.
`power` and `scratch` have the lengths and units of `welch`.
Pass an empty `x` array. The call writes the mean power.
Invalid options, insufficient archive space, or short result buffers return an error.

## Release notes

Version 0.0.0 adds all 60 C exports in both precisions.
It has array calls, optional sample uncertainty, and status details.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/fortran)

<!-- user-page -->
# ricemath-spectral-est for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)

Spectrum estimation with stated statistics. The jar holds the C library for each platform. You do not install a C library.

Java 22 or later is needed. Start the program with `--enable-native-access=ALL-UNNAMED`.

## Install from the source

The package is not on Maven Central yet. These steps work today:

1. Build the C library:

   ```text
   cargo build --release -p ricemath-spectral-est-capi
   ```

2. Compile the Java sources:

   ```text
   javac --release 22 -d java/target/classes $(find java/src/main/java -name '*.java')
   ```

3. Make the jar:

   ```text
   jar --create --file java/target/ricemath-spectral-est.jar -C java/target/classes .
   ```

4. Start your program with the jar on the class path and the system property that names the C library:

   ```text
   java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-est.lib=target/release/libricemath_spectral_est_capi.so -cp java/target/ricemath-spectral-est.jar:. YourProgram
   ```

   On macOS the file ends in `.dylib`. On Windows the file is `ricemath_spectral_est_capi.dll` and the class path separator is `;`.

## Maven

When the package is on Maven Central, this command installs it:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-spectral-est</artifactId>
  <version>0.1.0</version>
</dependency>
```

## Gradle

```groovy
implementation 'com.ricemath:ricemath-spectral-est:0.1.0'
```

## Platforms

The jar holds `native/<os>-<arch>/<file>` for these platforms:

- linux-x86_64
- linux-aarch64
- macos-x86_64
- macos-aarch64
- windows-x86_64
- windows-aarch64

The loader copies the file to a private temporary folder, loads it, and removes it when the process ends.
On any other platform the loader gives an error that names the platform. Then set the system property
`ricemath.spectral-est.lib` (or the environment variable `RICEMATH_SPECTRAL_EST_LIB`) to the path of your own build of the C library.

## Example

```java
import com.ricemath.spectralest.SpectralEst;
import com.ricemath.spectralest.Types.*;

public class Example {
    public static void main(String[] args) {
        double[] w = SpectralEst.cosineWindow(Window.HANN, Symmetry.SYMMETRIC, 4);
        System.out.println(java.util.Arrays.toString(w));
    }
}
```

Output:

```text
[0.0, 0.75, 0.75, 0.0]
```

## Arrays, units, and uncertainty

Each function takes `double[]` or `float[]`. The float form uses the same name with `float` arguments.
A function that takes measured samples has a form with `U` at the end (for example `welchU`) that also takes the standard deviation of each sample and returns the uncertainty of each output.
A C struct result is a Java `record`. A callback of the C library is not used by this library.

## Errors

A bad input throws `SpectralEstException`. It is an unchecked exception. Read `kind()`, `argument()` and `reason()`.
The process does not stop. The kinds are `INVALID_INPUT`, `NULL_POINTER`, `INTERNAL` and `LIBRARY`.

```java
try {
    SpectralEst.welch(new double[] {1, 2, 3, 4}, 1.0, new double[0], 0, Detrend.NONE, Scaling.DENSITY);
} catch (SpectralEstException e) {
    System.out.println(e.kind() + " " + e.argument() + " " + e.reason());
}
```

Output:

```text
INVALID_INPUT window length must be in 1..=u32::MAX
```

## Load the C library

The loader uses the system property `ricemath.spectral-est.lib`, else the environment variable `RICEMATH_SPECTRAL_EST_LIB`, else the library in the jar, else the system library path.
When none works, the message names the property and the file name.
The methods are safe to call from many threads. A `WelchStream` object is for one thread at a time.

## Functions

Every function of the C library has a Java method. The C functions `welch_new`, `welch_push` and `welch_finish`
(and their float forms) have no static method. They are the class `WelchStream`, because an object holds the state between calls.

### cosineWindow

Java: `double[] cosineWindow(Window window, Symmetry symmetry, int length)`. The float form is an overload (or ends in `F`).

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

### kaiser

Java: `double[] kaiser(double beta, int length)`. The float form is an overload (or ends in `F`).

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Inputs:**
- `beta`: the shape number. It must be finite and not negative. `0` gives a flat window.
- `out`: the buffer to fill. Its length is from 1 to `u32::MAX`.

**Result:** The symmetric window values in `out`. A one-point window is 1. With `beta` 0, a window of 3 points is `[1.0, 1.0, 1.0]`.

**It fails when:** `beta` is not finite or is negative (an input error naming `beta`), or `out` is empty or too long (a length error naming `out`). On an error `out` is unchanged.

**Method:** The [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window) `I0(beta sqrt(1 - r*r)) / I0(beta)` with `r = 2i/(n-1) - 1`, where `I0` is a [modified Bessel function](https://en.wikipedia.org/wiki/Bessel_function#Modified_Bessel_functions).

**More detail:** A larger `beta` makes the window tighter in the middle and lower at the edges. The spectrum then leaks less, but the main peak gets wider. The code works with the logarithm of the scaled Bessel value, so a large `beta` does not overflow. The window is symmetric, so it suits filter design more than a spectrum estimate that needs a periodic window.

**How it fits:** Like [cosine_window](#cosine_window), it gives the `window` argument of [welch](#welch) and [stft](#stft). Check its figures with [noise_bandwidth](#noise_bandwidth) and [coherent_gain](#coherent_gain).

### dpss

Java: `Dpss dpss(double halfBandwidth, int count, int length)`. The float form is an overload (or ends in `F`).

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

### coherentGain

Java: `double coherentGain(double[] window)`. The float form is an overload (or ends in `F`).

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values and each one is finite.

**Result:** The mean of the samples, `sum(window)/n`. For `[0.0, 1.0, 1.0, 0.0]` the result is `0.5`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, or has a value that is not finite.

**Method:** The sum of the values divided by their number. The code scales each sample before the sum to avoid overflow.

**More detail:** The [coherent gain](https://en.wikipedia.org/wiki/Window_function) of a window is its mean. A steady sine wave through a window shows up with its amplitude multiplied by this number. A rectangular window has a gain of 1. A tapered window has a gain below 1, because it lowers the samples near the edges.

**How it fits:** It pairs with [noise_bandwidth](#noise_bandwidth): the gain scales the height of a tone, and the bandwidth scales the noise. Make a window with [cosine_window](#cosine_window) or [kaiser](#kaiser) first.

### noiseBandwidth

Java: `double noiseBandwidth(double[] window)`. The float form is an overload (or ends in `F`).

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Inputs:**
- `window`: the window values. It is not empty, has at most `u32::MAX` values, each one is finite, and the sum is not zero.

**Result:** The equivalent noise bandwidth in bins, `n*sum(w*w)/sum(w)^2`. A rectangular window gives `1.0`. The window `[0.0, 1.0, 0.0]` gives `3.0`.

**It fails when:** `window` is empty, is longer than `u32::MAX`, has a value that is not finite, or has a zero sum. `Error::Overflow` when the result does not fit in the type.

**Method:** The ratio `n * sum(w^2) / sum(w)^2`, from the [equivalent noise bandwidth](https://en.wikipedia.org/wiki/Equivalent_noise_bandwidth) of a window.

**More detail:** Think of a filter that passes white noise like the window does, with a flat top of the height of the peak. Its width is the noise bandwidth. A wider value means that the window lets more noise into each bin. The rectangular window has the smallest value, 1 bin. Every other window is wider.

**How it fits:** Use it with [coherent_gain](#coherent_gain) when you read a peak from [welch](#welch) or [multitaper](#multitaper). The windows come from [cosine_window](#cosine_window) or [kaiser](#kaiser).

### welch

Java: `double[] welch(double[] x, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**In plain words:** Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

**Inputs:**
- `x`: the samples. Each is finite. There are at least `n` of them, where `n` is the window length.
- `rate`: the sampling rate in samples per unit of time. It is finite and above 0.
- `window`: the weights. Its length `n` is the segment length, from 1 to `u32::MAX`. Use a periodic window. Each value is finite, and the normalization must be finite and above 0.
- `options`: `overlap` (samples shared by two segments, less than `n`), `detrend` (`Constant`, the default, or `None`) and `scaling` (`Density`, the default, or `Spectrum`).
- `power`: the output, `n/2 + 1` entries.
- `scratch`: `n` entries of work space.

**Result:** In `power`, the one-sided power at the frequencies `k*rate/n`. With `Density` the unit is the unit of `x` squared for each unit of frequency. With `Spectrum` it is power in each bin. Interior bins are doubled. DC and an even-length Nyquist bin are not. Extra entries of `power` and `scratch` stay unchanged. Four samples of 1 with `rate` 2, a window of four ones and no detrending give `[2.0, 0.0, 0.0]`.

**It fails when:** An input error names `x` (a value that is not finite, or fewer than `n` samples), `rate`, `window` or `overlap`. A length error names `power` or `scratch`. `Error::Overflow` when a power sum or the result does not fit; the output can be partial. Input errors leave the outputs unchanged. At most `u32::MAX` segments are supported.

**Method:** The mean of the periodograms of complete segments, with the hop `n - overlap` (the [Welch method](https://en.wikipedia.org/wiki/Welch%27s_method)). The segments have no padding, and trailing incomplete samples are ignored.

**More detail:** With `Detrend::Constant`, the code subtracts the mean of each segment before it applies the window. With `Density`, it divides by `rate` times the window energy, so the result is a [power spectral density](https://en.wikipedia.org/wiki/Spectral_density#Power_spectral_density). With `Spectrum`, it divides by the square of the window sum, so a sine wave of amplitude `A` that sits on the centre of a bin shows `A^2/2` in that bin. More segments give less noise. Overlapping segments give more segments from the same record, but they are not independent of each other. A window of the same length as `x` gives one periodogram.

**How it fits:** Make the window with [cosine_window](#cosine_window) or [kaiser](#kaiser). If the data arrive in blocks, use [Welch](#welch-type). To get the error of each bin, use [welch_u](#welch_u). For a short record with less leakage, try [multitaper](#multitaper).

### WelchStream

`new WelchStream(double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`, then `push(double[] block)` and `finish()`. The float form has `finishF()`.

**In plain words:** A state that adds up a Welch average from blocks of samples. Use it when the whole record does not fit in memory, or when data arrive over time.

**Inputs:**
- `Welch::new(rate, window, options, power, scratch)` starts it with the same settings as [welch](#welch). `power` needs `n/2 + 1` entries and `scratch` needs `n`.
- `push(x)` adds a block of samples in time order. A block can have any length, even zero.
- `finish()` ends the run.

**Result:** `finish` writes the mean power into the `power` buffer and returns the number of complete segments. The block borders do not change the bits of the result. Only complete segments count.

**It fails when:** `new` fails for a bad `rate`, `window` or `overlap`, or a short `power` or `scratch`. `push` fails for a value that is not finite (the state stays unchanged), and with `Error::Overflow` for more than `u32::MAX` segments or a power sum that does not fit; discard the state then. `finish` fails when no complete segment came in, and with `Error::Overflow` when a result does not fit.

**Method:** The same mean of periodograms as [welch](#welch), built one segment at a time.

**More detail:** The state keeps the last `overlap` samples between calls, so that the next segment can start in the right place. `welch` itself uses this type: it pushes all of `x` at once and finishes. Use `finish` only once, since it takes the state by value.

**How it fits:** It gives the result of [welch](#welch) for data in pieces. The window comes from [cosine_window](#cosine_window) or [kaiser](#kaiser).

### welchU

Java: `PowerUncertainty welchU(double[] x, double[] stdDev, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**In plain words:** Does what [welch](#welch) does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Inputs:**
- `x`, `rate`, `window`, `options`, `power`: as for [welch](#welch).
- `std_dev`: the standard uncertainty of each sample, in the unit of `x`. It holds one value for all samples or one for each sample. Each value is finite and not negative. The errors of two samples are independent.
- `uncertainty`: three output slices, `std_dev`, `bias` and `degrees_of_freedom`, each with `n/2 + 1` entries.
- `scratch`: `x.len() + 2*n` entries.

**Result:** `power` has the same bits as [welch](#welch). `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the expected power of the noise alone, and it is not subtracted. `uncertainty.degrees_of_freedom` is the equivalent degrees of freedom for white Gaussian input. A zero `std_dev` gives zero uncertainty and zero bias. In the doc example, `std_dev` 0.1 gives a bias of 0.01 and `[1.0; 2]` degrees of freedom.

**It fails when:** The input errors of [welch](#welch) apply. A `std_dev` of the wrong length, with a negative value or with a value that is not finite names `std_dev`. A short uncertainty buffer names its field. A short workspace names `scratch`. Size arithmetic or a result that is not finite gives `Error::Overflow`, and the outputs can be partial. Input errors leave the outputs unchanged.

**Method:** The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) by the first derivative of the power, which is a quadratic form of the samples. The degrees of freedom are `tr(A)^2 / tr(A*A)` for the quadratic power matrix `A`.

**More detail:** Power is the square of a transform, so it is not linear in the samples. The standard uncertainty is therefore a first-order value, good for small errors. The derivatives of a shared sample are added across the segments before their squares are summed. The bias is the exact mean power of the noise alone, with the constant detrending taken into account. The degrees of freedom describe white Gaussian input. They do not describe the uncertainty of a spectrum for any other kind of input.

**How it fits:** Use it in place of [welch](#welch). For the same idea with tapers, see [multitaper_u](#multitaper_u). For the same idea on frames, see [stft_u](#stft_u).

### stft

Java: `Complex[][] stft(double[] x, double[] window, int hop)`. The float form is an overload (or ends in `F`).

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

### istft

Java: `double[] istft(Complex[][] x, double[] window, int hop)`. The float form is an overload (or ends in `F`).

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

### analyticSignal

Java: `Complex[] analyticSignal(double[] x)`. The float form is an overload (or ends in `F`).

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

### stftU

Java: `StftUncertainty stftU(double[] x, double[] stdDev, double[] window, int hop)`. The float form is an overload (or ends in `F`).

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

### analyticSignalU

Java: `AnalyticUncertainty analyticSignalU(double[] x, double[] stdDev)`. The float form is an overload (or ends in `F`).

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

### multitaper

Java: `double[] multitaper(double[] x, double rate, double halfBandwidth, int taperCount)`. The float form is an overload (or ends in `F`).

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

### multitaperAdaptive

Java: `double[] multitaperAdaptive(double[] x, double rate, double halfBandwidth, int taperCount)`. The float form is an overload (or ends in `F`).

**In plain words:** The same as [multitaper](#multitaper), but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Inputs:** The same as [multitaper](#multitaper).

**Result:** The power at `n/2 + 1` frequencies, in the units of [multitaper](#multitaper). The weights depend on each taper's concentration and the noise level `V = mean(x^2)/rate`. Every value is zero or more.

**It fails when:** The errors of [multitaper](#multitaper) apply.

**Method:** Thomson's adaptive weights: start from the mean of the first two single-taper spectra, then repeat `S = sum(d_k^2 S_k) / sum(d_k^2)`, with `d_k = sqrt(r_k) S / (r_k S + (1 - r_k) V)`, until the change is below `1e-13` of `S` (at most 2000 steps).

**More detail:** Here `r_k` is the concentration of taper `k`. A taper with a low concentration leaks a lot, so the weight puts less trust in it at frequencies where the true power is small. The weights are found in a loop at each frequency. The result is never negative.

**How it fits:** It has the same inputs as [multitaper](#multitaper). With [multitaper_u](#multitaper_u), pass `Weighting::Adaptive` to get these weights with an uncertainty.

### multitaperFTest

Java: `double[] multitaperFTest(double[] x, double rate, double halfBandwidth, int taperCount)`. The float form is an overload (or ends in `F`).

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Inputs:**
- `x`, `rate`, `tapers`, `scratch`: as for [multitaper](#multitaper). `tapers.count` is at least 2.
- `f`: `n/2 + 1` entries of output.

**Result:** In `f`, the F value at each frequency, with 2 and `2K - 2` degrees of freedom (`K` is the number of tapers). A bin with no line gives 0.

**It fails when:** The errors of [multitaper](#multitaper) apply, with `f` as the name of the output, and `tapers` when `count < 2`. A bin with a line and no residual gives `Error::Overflow`.

**Method:** The Thomson [F-test](https://en.wikipedia.org/wiki/F-test) for a line: `(K - 1) |mu|^2 sum(s_k^2) / sum |X_k - mu s_k|^2`, where `mu = sum(s_k X_k) / sum(s_k^2)` and `s_k` is the sum of taper `k`.

**More detail:** The test fits one complex amplitude `mu` of a sine wave at the frequency of the bin. It then compares the power of that fit with the power that is left over. A big ratio means the line is not noise. Read the value against an F distribution with 2 and `2K - 2` degrees of freedom to get a probability.

**How it fits:** It uses the same tapers as [multitaper](#multitaper). When it finds a line, you can measure the frequency more finely with [tone_frequency](#tone_frequency), if the record is complex.

### multitaperU

Java: `PowerUncertainty multitaperU(double[] x, double[] stdDev, double rate, double halfBandwidth, int taperCount, Weighting weighting)`. The float form is an overload (or ends in `F`).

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

### lombScargle

Java: `double[] lombScargle(double[] t, double[] y, double[] frequencies, int terms, boolean fitMean)`. The float form is an overload (or ends in `F`).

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

### lombScargleFast

Java: `double[] lombScargleFast(double[] t, double[] y, double[] frequencies, int terms, boolean fitMean)`. The float form is an overload (or ends in `F`).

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

### fastScratchLen

Java: `long fastScratchLen(int count, int terms, boolean fitMean)`. The float form is an overload (or ends in `F`).

**In plain words:** Tells you how big the `scratch` buffer for [lomb_scargle_fast](#lomb_scargle_fast) must be.

**Inputs:**
- `count`: the number of frequencies. It is at least 2.
- `options`: `terms` (1 to 4) and `fit_mean`.

**Result:** The number of `f64` values. For 10 frequencies with 1 term and `fit_mean`, the result is `2 * 512 + 6 * 10`.

**It fails when:** `count` is below 2 (an error naming `frequencies`), `terms` is not from 1 to 4, or the length does not fit (`Error::Overflow`).

**Method:** The length is `2 * grid + 6 * terms * count`, where `grid` is the length of the spreading grid for `count` frequencies.

**More detail:** The grid is a power of two with at least 32 points for each frequency and at least 64 points. The scratch space holds the grid and the blocks for each harmonic. You can reuse one buffer for many calls with the same size.

**How it fits:** Call it before [lomb_scargle_fast](#lomb_scargle_fast), and give a buffer of that length.

### lombScargleU

Java: `LombScargleUncertainty lombScargleU(double[] t, double[] y, double[] stdDev, double[] frequencies, int terms, boolean fitMean)`. The float form is an overload (or ends in `F`).

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Inputs:**
- `t`, `y`, `std_dev`, `frequencies`, `options`, `power`: as for [lomb_scargle](#lomb_scargle). `std_dev` is both the weight and the independent standard uncertainty of each sample, so each value is above 0.
- `uncertainty`: two output slices, `std_dev` and `bias`, each with one entry for each frequency.

**Result:** `power` has the same bits as [lomb_scargle](#lomb_scargle). `uncertainty.std_dev` is the first-order standard uncertainty of the power. `uncertainty.bias` is the mean power of pure noise, `rank / (samples - fit_mean)`, where `rank` is the number of wave columns that the fit keeps. It is not subtracted. In the doc example, with 20 samples, one term and a fitted mean, the bias is `2/19`.

**It fails when:** The errors of [lomb_scargle](#lomb_scargle) apply. `uncertainty.std_dev` or `uncertainty.bias` that is too short also fails. After an `Overflow` error the outputs are not defined.

**Method:** The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) by the derivative of `1 - chi2(waves) / chi2(no waves)` with respect to each `y`, with the weights and the model columns held.

**More detail:** The derivative is exact for the least-squares minimum, but the power is not linear in `y`, so the uncertainty is a first-order result. A power near 0 has no symmetric uncertainty. The power is never below 0, so the interval `power +- std_dev` is not valid there.

**How it fits:** It is the error-carrying form of [lomb_scargle](#lomb_scargle). A peak that is only a few times the bias is not strong: test it with [false_alarm_probability](#false_alarm_probability).

### falseAlarmProbability

Java: `double falseAlarmProbability(double power, int samples, int terms, boolean fitMean)`. The float form is an overload (or ends in `F`).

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

### toneFrequency

Java: `double toneFrequency(Complex[] x)`. The float form is an overload (or ends in `F`).

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Inputs:**
- `x`: the complex samples. There are at least 4. Each part is finite, and not all samples are zero.
- `work`: at least `x.len()` complex places. The function reads `x` and changes only `work`.

**Result:** The frequency in cycles per sample, from `-0.5` to `0.5`. The doc example with a tone at 0.1234567 gives a result within `1e-10` of it. For `f32` input the tests hold a limit of 64 epsilon, about `7.6e-6` cycles per sample.

**It fails when:** `x` has fewer than 4 samples, or `work` is too short (`Error::Length` naming `x` or `work`). `x` has a sample that is not finite, or all samples are zero (`Error::InvalidInput` naming `x`).

**Method:** A periodic [Hann window](https://en.wikipedia.org/wiki/Hann_function), the largest bin of the transform, then [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) on the squared size of the windowed transform.

**More detail:** The largest bin gives a first guess. The peak lies within one bin of it. The Newton steps stay inside that bracket. A step that leaves the bracket, or a point that is not concave, gives a bisection step. All sums use `f64`. The result is the top of the peak of the windowed transform at the exact frequency.

**How it fits:** For the uncertainty of the frequency, use [tone_frequency_u](#tone_frequency_u). For more than one tone, use [naff](#naff).

### toneFrequencyU

Java: `ToneResult toneFrequencyU(Complex[] x, Complex[] stdDev)`. The float form is an overload (or ends in `F`).

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Inputs:**
- `x`, `work`: as for [tone_frequency](#tone_frequency).
- `std_dev`: complex values that hold the standard uncertainty of the real part in `re` and of the imaginary part in `im`. It has one value for all samples or one for each sample. Each part is finite and not negative. The errors of two samples are independent.

**Result:** A pair, the frequency and its standard uncertainty, both in cycles per sample. The frequency has the same bits as [tone_frequency](#tone_frequency). A `std_dev` of zeros gives an uncertainty of zero. In the doc example, a tone at 0.2 with errors of 0.01 gives an uncertainty above 0 and below `1e-3`.

**It fails when:** The errors of [tone_frequency](#tone_frequency) apply. `std_dev` that has a length other than 1 or `x.len()`, or a value that is negative or not finite, also fails and names `std_dev`. `Error::Overflow` when the uncertainty is not finite.

**Method:** The first derivative of the estimate with respect to each sample ([propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty)).

**More detail:** The estimate is not linear in the samples, so the result is a first-order value. It is exact only for small errors. The tests compare it with a [Monte Carlo](https://en.wikipedia.org/wiki/Monte_Carlo_method) run. It cannot be below the [Cramér–Rao bound](https://en.wikipedia.org/wiki/Cram%C3%A9r%E2%80%93Rao_bound) `sqrt(6) s / (2 pi A sqrt(n (n^2 - 1)))` for one tone of amplitude `A` in white noise of standard deviation `s` in each part.

**How it fits:** It is the error-carrying form of [tone_frequency](#tone_frequency).

### naff

Java: `double[] naff(Complex[] x, int count)`. The float form is an overload (or ends in `F`).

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

### polar

Java: `Polar polar(Complex value, ComplexVariance variance)`. The float form is an overload (or ends in `F`).

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Inputs:**
- `value`: a complex number (`Complex` with `re` and `im`). Both parts are finite.
- `variance`: a `ComplexVariance` with `re` (the variance of the real part), `im` (the variance of the imaginary part) and `covariance`. Both variances are finite and not negative. The covariance is finite.

**Result:** A `Polar` value: `amplitude` (the absolute value), `amplitude_std_dev`, `phase` (an angle in radians, from `-pi` to `pi`) and `phase_std_dev` (in radians). For `3 + 4i` with variances of 0.01 and no covariance, the amplitude is 5 and its standard uncertainty is 0.1.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty. That means its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. All of these give `Error::InvalidInput`.

**Method:** The first-derivative [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) from the real and imaginary parts to the [amplitude](https://en.wikipedia.org/wiki/Amplitude) and the [phase](https://en.wikipedia.org/wiki/Phase_%28waves%29).

**More detail:** The code turns the variances into the variance along the direction of the value and across it. The along part gives the uncertainty of the amplitude. The across part, divided by the amplitude, gives the uncertainty of the phase. The result is a first-order value, so it is good when the amplitude is well above the uncertainty. That is why the function refuses a value that is zero within its uncertainty.

**How it fits:** Take the value and the variance from [stft_u](#stft_u) or [analytic_signal_u](#analytic_signal_u). The types `Complex` and `ComplexVariance` are the same ones that those functions use.

<!-- user-page -->

### periodogram

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** `double[] periodogram(double[] x, double rate, double[] window, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `detrend`: `Detrend.NONE` or `Detrend.CONSTANT`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The power values, `floor(length(window) / 2) + 1` of them, from 0 to the Nyquist frequency.

**It fails when:** the length of `x` differs from the window, `rate` is not above 0, a value is not finite, or an option is wrong. It throws `SpectralEstException` (see Errors).

### cross_spectrum

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** `Complex[] crossSpectrum(double[] x, double[] y, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.NONE` or `Detrend.CONSTANT`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The complex cross power `mean(conj(X) * Y)`, `floor(length(window) / 2) + 1` bins. A `y` that lags `x` has a negative phase.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### coherence

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** `double[] coherence(double[] x, double[] y, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.NONE` or `Detrend.CONSTANT`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** Real values from 0 to 1, with no unit, one for each bin. A bin with zero power gives 0.

**It fails when:** fewer than two segments fit (one segment always gives 1), or for a reason of `cross_spectrum`. It throws `SpectralEstException` (see Errors).

### transfer_h1

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** `Complex[] transferH1(double[] x, double[] y, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.NONE` or `Detrend.CONSTANT`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The complex transfer function `Pxy / Pxx`, in unit of `y` per unit of `x`. A bin with `Pxx = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### transfer_h2

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** `Complex[] transferH2(double[] x, double[] y, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `overlap`: samples shared by two segments, less than the window length (default 0); `detrend`: `Detrend.NONE` or `Detrend.CONSTANT`; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared).

**Result:** The complex transfer function `Pyy / Pyx`, in unit of `y` per unit of `x`. A bin with `Pxy = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### cross_spectrum_scratch_len

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** `long crossSpectrumScratchLen(int n)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `n`: segment length, a whole number.

**Result:** The number of work values that the cross spectrum functions need for a segment of length `n`: `2 n` for double precision.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### structure_function

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Call:** `StructureFunction structureFunction(double[] t, double[] y, double[] stdDev, double[] lagEdges, StructureEstimator estimator)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `lag_edges`: lag bin edges in the time unit, finite, 0 or more, strictly increasing; m + 1 edges give m bins; `estimator`: `root_mean_square` or `mean_absolute`.

**Result:** The squared structure function of each lag bin, in the unit of `y` squared (noise taken out; it can be negative), and the number of pairs of each bin. A bin with no pair gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### interpolated_cross_correlation

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Call:** `InterpolatedCorrelation interpolatedCrossCorrelation(double[] tA, double[] a, double[] tB, double[] b, double[] lags, Interpolate mode, int minPairs)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `t_a`: times of series a; `a`: samples of series a; `t_b`: times of series b; `b`: samples of series b; `lags`: lags in the time unit; `mode`: `first`, `second` or `both`; `min_pairs`: least number of pairs for a lag, 3 or more.

**Result:** The correlation at each lag (no unit, -1 to 1) and the number of pairs. A positive lag means that `b` follows `a`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### discrete_correlation

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Call:** `DiscreteCorrelation discreteCorrelation(double[] tA, double[] a, double[] stdDevA, double[] tB, double[] b, double[] stdDevB, double[] lagEdges)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `t_a`: times of series a; `a`: samples of series a; `std_dev_a`: errors of a; `t_b`: times of series b; `b`: samples of series b; `std_dev_b`: errors of b; `lag_edges`: lag bin edges in the time unit, finite, 0 or more, strictly increasing; m + 1 edges give m bins.

**Result:** The correlation of each lag bin (no unit), its standard error and the number of pairs.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### excess_variance

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).

**Call:** `ExcessVariance excessVariance(double[] y, double[] stdDev)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more.

**Result:** The mean, the variance, the noise variance, the excess variance (unit of `y` squared), the normalized excess variance with its error, and the fractional variability with its error. The fractional variability is missing when the excess variance is not above 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### correlation_interval

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** `CorrelationInterval correlationInterval(double r, int pairs)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `r`: correlation coefficient, finite, with |r| below 1; `pairs`: number of pairs, 4 or more.

**Result:** The lower error and the upper error of `r`, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_covariance

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** `double drwCovariance(double x, double stdDev, double tau)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit.

**Result:** The covariance `std_dev^2 exp(-lag / tau)`, in the unit of `y` squared.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_structure_function

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** `double drwStructureFunction(double x, double stdDev, double tau)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit.

**Result:** The structure function of the walk at `lag`, in the unit of `y`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_power

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** `double drwPower(double x, double stdDev, double tau)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `x`: real samples, any unit U; `std_dev`: standard deviation of each sample, 0 or more; `tau`: damping time, above 0, in the time unit.

**Result:** The power spectrum of the walk at `frequency`, in the unit of `y` squared times the time unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### bending_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `double bendingPowerLaw(double frequency, double amplitude, double kneeFrequency, double slopeLow, double slopeHigh)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law; `knee_frequency`: knee or break frequency, above 0; `slope_low`: slope below the knee; `slope_high`: slope above the knee.

**Result:** The bending power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### broken_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `double brokenPowerLaw(double frequency, double amplitude, double kneeFrequency, double slopeLow, double slopeHigh)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law; `knee_frequency`: knee or break frequency, above 0; `slope_low`: slope below the knee; `slope_high`: slope above the knee.

**Result:** The broken power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_log_likelihood

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Call:** `double drwLogLikelihood(double[] t, double[] y, double[] stdDev, double mean, double walkStdDev, double tau)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `mean`: mean of the light curve, in the unit of `y`; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit.

**Result:** The log-likelihood of the light curve, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_fit_mean

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Call:** `DrwMean drwFitMean(double[] t, double[] y, double[] stdDev, double walkStdDev, double tau)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `std_dev`: standard deviation of each sample, 0 or more; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit.

**Result:** The best constant mean, its standard error and the log-likelihood.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### drw_simulate

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Call:** `double[] drwSimulate(double[] t, double[] stdDev, double mean, double walkStdDev, double tau, long seed)`. The float form is an overload (or ends in `F`).

**Inputs and units:** `t`: times, finite, in one time unit; `std_dev`: standard deviation of each sample, 0 or more; `mean`: mean of the light curve, in the unit of `y`; `walk_std_dev`: standard deviation of the walk, above 0, in the unit of `y`; `tau`: damping time, above 0, in the time unit; `seed`: whole number, 0 to 2^53; the same seed gives the same values.

**Result:** One simulated light curve at the times `t`; the same seed gives the same values.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. It throws `SpectralEstException` (see Errors).

### Example of the new functions

```java
double[] w = {1, 1, 1, 1};
System.out.println(java.util.Arrays.toString(SpectralEst.periodogram(new double[] {1, 1, 1, 1}, 2.0, w, Detrend.NONE, Scaling.DENSITY)));
System.out.println(SpectralEst.crossSpectrumScratchLen(8));
System.out.println(SpectralEst.drwCovariance(0.0, 1.0, 4.0));
```

```text
[2.0, 0.0, 0.0]
16
1.0
```

## Release notes

Version 0.1.0 has a Java method for each C function, in both precisions, with the optional uncertainty forms.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/java)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

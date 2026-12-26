# SpectralEst for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)


SpectralEst tells you which frequencies are in a signal and how much power each one has.
It works on evenly timed and on unevenly timed samples, and it can say how sure it is of each answer.
The Ada crate `ricemath_spectral_est` is a native Ada 2022 port of every function of the Rust library.
See [the plain-words guide](pages/functions.md) for the ideas behind each function.

## Install

The crate is not in the Alire index yet. When it is, add it to your crate with Alire:

```text
alr with ricemath_spectral_est
```

Until then, use it from a clone of the repository. Run this command in your crate:

```text
alr with ricemath_spectral_est --use=../ricemath-spectral-est/ada
```

You can also use the project file `ada/ricemath_spectral_est.gpr` with `gprbuild`. You need a GNAT compiler for Ada 2022.

## Quick start

Copy this program. The test `ada/tests/test_docs.adb` checks that it is the same as `ada/examples/quick_start.adb`. The program makes a Kaiser window and a Hann window. The last part shows an error.

<!-- code of ada/examples/quick_start.adb -->

```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Spectral_Est;
with Ricemath_Spectral_Est.Taper;
with Ricemath_Spectral_Est.Window;

procedure Quick_Start is
   use Ricemath_Spectral_Est;

   package Taper is new Ricemath_Spectral_Est.Taper (Long_Float, F64_Array);
   package Window is new Ricemath_Spectral_Est.Window (Long_Float, F64_Array);

   Kaiser_Window : F64_Array (0 .. 4) := [others => 0.0];
   Hann_Window   : F64_Array (0 .. 3) := [others => 0.0];
   Gain          : Long_Float;
   Bandwidth     : Long_Float;
   Result        : Outcome;

   procedure Show (Name : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Name & " = ");
      Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 6, Exp => 0);
      Ada.Text_IO.New_Line;
   end Show;
begin
   Taper.Kaiser (5.0, Kaiser_Window, Result);
   if not Result.Ok then
      Ada.Text_IO.Put_Line ("error: " & Message (Result.Failure));
      return;
   end if;
   for I in Kaiser_Window'Range loop
      Show ("kaiser(" & Natural'Image (I) (2 .. 2) & ")", Kaiser_Window (I));
   end loop;

   Taper.Coherent_Gain (Kaiser_Window, Gain, Result);
   Show ("coherent gain", Gain);
   Taper.Noise_Bandwidth (Kaiser_Window, Bandwidth, Result);
   Show ("noise bandwidth", Bandwidth);

   Window.Cosine_Window (Hann, Periodic, Hann_Window, Result);
   for I in Hann_Window'Range loop
      Show ("hann(" & Natural'Image (I) (2 .. 2) & ")", Hann_Window (I));
   end loop;

   --  An error case: beta must not be negative.
   Taper.Kaiser (-1.0, Kaiser_Window, Result);
   if not Result.Ok then
      Ada.Text_IO.Put_Line ("error: " & Message (Result.Failure));
   end if;
end Quick_Start;
```

The printed output is:

<!-- output of ada/examples/quick_start.adb -->

```text
kaiser(0) = 0.036711
kaiser(1) = 0.552852
kaiser(2) = 1.000000
kaiser(3) = 0.552852
kaiser(4) = 0.036711
coherent gain = 0.435825
noise bandwidth = 1.699438
hann(0) = 0.000000
hann(1) = 0.500000
hann(2) = 1.000000
hann(3) = 0.500000
error: beta: must be finite and nonnegative
```

The test runs the program and compares each line of its output with this block. When one line is different, the test fails and names the line.

## Functions

Each package is generic. You give it the number type `Real` and its array type. For example, `Taper` is made with `Ricemath_Spectral_Est.Taper (Long_Float, F64_Array)`.
The packages with complex numbers also take an instance of `Complex_Types`. Your arrays and buffers belong to you: a subprogram writes into them and does not allocate.
Every subprogram has an `out` parameter `Result` of type `Outcome`. The name in the table is the Ada name; the Rust name is in the third column.

| Ada subprogram | Package | Rust function | What it does |
| --- | --- | --- | --- |
| [`Cosine_Window`](#cosine_window) | `Window` | `cosine_window` | Makes a window from a short sum of cosines (Hann, Hamming, Blackman and others). |
| [`Kaiser`](#kaiser) | `Taper` | `kaiser` | Fills a buffer with a Kaiser window. |
| [`Coherent_Gain`](#coherent_gain) | `Taper` | `coherent_gain` | Gives the mean of a window. |
| [`Noise_Bandwidth`](#noise_bandwidth) | `Taper` | `noise_bandwidth` | Gives the equivalent noise bandwidth of a window, in bins. |
| [`Dpss`](#dpss) | `Taper` | `dpss` | Makes Slepian tapers and their energy ratios. |
| [`Multitaper`](#multitaper) | `Multitaper` | `multitaper` | Estimates the power density with equal taper weights. |
| [`Multitaper_Adaptive`](#multitaper_adaptive) | `Multitaper` | `multitaper_adaptive` | Estimates the power density with adaptive taper weights. |
| [`Multitaper_F_Test`](#multitaper_f_test) | `Multitaper` | `multitaper_f_test` | Tests each frequency for a pure tone. |
| [`Multitaper_U`](#multitaper_u) | `Multitaper` | `multitaper_u` | Estimates the power density and its uncertainty. |
| [`Tone_Frequency`](#tone_frequency) | `Tone` | `tone_frequency` | Finds the frequency of the strongest tone. |
| [`Tone_Frequency_U`](#tone_frequency_u) | `Tone` | `tone_frequency_u` | Finds the frequency of the strongest tone and its uncertainty. |
| [`Naff`](#naff) | `Tone` | `naff` | Finds the strongest frequencies, strongest first. |
| [`Polar`](#polar) | `Uncertainty` | `polar` | Turns a complex value and its variance into amplitude and phase with uncertainties. |
| [`Stft`](#stft) | `Frames` | `stft` | Makes the short-time Fourier transform. |
| [`Istft`](#istft) | `Frames` | `istft` | Goes back from frames to samples. |
| [`Analytic_Signal`](#analytic_signal) | `Frames` | `analytic_signal` | Makes the complex analytic signal of a real signal. |
| [`Stft_U`](#stft_u) | `Frames` | `stft_u` | Makes the STFT with the variance of each bin. |
| [`Analytic_Signal_U`](#analytic_signal_u) | `Frames` | `analytic_signal_u` | Makes the analytic signal with the variance of each sample. |
| [`Lomb_Scargle`](#lomb_scargle) | `Uneven` | `lomb_scargle` | Finds periods in samples taken at uneven times. |
| [`Fast_Scratch_Len`](#fast_scratch_len) | `Uneven` | `fast_scratch_len` | Gives the work space size that `Lomb_Scargle_Fast` needs. |
| [`Lomb_Scargle_Fast`](#lomb_scargle_fast) | `Uneven` | `lomb_scargle_fast` | Gives a fast approximation of `Lomb_Scargle`. |
| [`Lomb_Scargle_U`](#lomb_scargle_u) | `Uneven` | `lomb_scargle_u` | Gives `Lomb_Scargle` with its uncertainty. |
| [`False_Alarm_Probability`](#false_alarm_probability) | `Uneven` | `false_alarm_probability` | Gives the chance that noise makes a peak this high. |
| [`Start`](#start) | `Welch` | `Welch::new` | Starts a streamed Welch estimate. |
| [`Push`](#push) | `Welch` | `Welch::push` | Adds samples to a streamed Welch estimate. |
| [`Finish`](#finish) | `Welch` | `Welch::finish` | Ends a streamed Welch estimate. |
| [`Welch`](#welch) | `Welch` | `welch` | Estimates the one-sided power by Welch averaging. |
| [`Welch_U`](#welch_u) | `Welch` | `welch_u` | Gives `Welch` with its uncertainty. |
| [`Periodogram`](#periodogram) | `Cross` | `periodogram` | The power spectrum of one short record, with no averaging. |
| [`Cross_Spectrum`](#cross_spectrum) | `Cross` | `cross_spectrum` | The power that two signals share at each frequency, with their phase. |
| [`Coherence`](#coherence) | `Cross` | `coherence` | How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1. |
| [`Transfer_H1`](#transfer_h1) | `Cross` | `transfer_h1` | The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output. |
| [`Transfer_H2`](#transfer_h2) | `Cross` | `transfer_h2` | The same system estimate, best when noise is in the input. |
| [`Scratch_Len`](#scratch_len) | `Cross` | `cross_spectrum_scratch_len` | How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows. |
| [`Structure_Function`](#structure_function) | `Lightcurve` | `structure_function` | Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. |
| [`Interpolated_Cross_Correlation`](#interpolated_cross_correlation) | `Lightcurve` | `interpolated_cross_correlation` | For each lag, finds how well series `b` matches series `a` shifted by that lag. |
| [`Discrete_Correlation`](#discrete_correlation) | `Lightcurve` | `discrete_correlation` | Correlates two uneven series without interpolation. |
| [`Excess_Variance`](#excess_variance) | `Lightcurve` | `excess_variance` | Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. |
| [`Correlation_Interval`](#correlation_interval) | `Lightcurve` | `correlation_interval` | The lower and upper error of a correlation coefficient, found from the number of pairs behind it. |
| [`Drw_Covariance`](#drw_covariance) | `Lightcurve` | `drw_covariance` | The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. |
| [`Drw_Structure_Function`](#drw_structure_function) | `Lightcurve` | `drw_structure_function` | The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. |
| [`Drw_Power`](#drw_power) | `Lightcurve` | `drw_power` | The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. |
| [`Bending_Power_Law`](#bending_power_law) | `Lightcurve` | `bending_power_law` | `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. |
| [`Broken_Power_Law`](#broken_power_law) | `Lightcurve` | `broken_power_law` | `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. |
| [`Drw_Log_Likelihood`](#drw_log_likelihood) | `Lightcurve` | `drw_log_likelihood` | The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. |
| [`Drw_Fit_Mean`](#drw_fit_mean) | `Lightcurve` | `drw_fit_mean` | The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time. |
| [`Drw_Simulate`](#drw_simulate) | `Lightcurve` | `drw_simulate` | One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. |

These types are also public: `Outcome`, `Error`, `Weighting`, `Scaling`, `Detrend`, `Cosine_Window`, `Symmetry`, `Welch_Options`, `Lomb_Scargle_Options`, `Tapers`, `Complex` and `Complex_Variance`.
### `Cosine_Window`

**In plain words:** Fills a buffer with a window made from a short sum of cosines. Use it to get a Hann, Hamming, Blackman or similar window for [welch](#welch) or [stft](#stft).

**Call:** `Window.Cosine_Window (Kind, Form, Out_Buf, Result)`; the package is `Window`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Kind` | `Cosine_Window` | none | Which window. | Rectangular, Hann, Hamming, Blackman, Blackman_Harris or Flat_Top. |
| `Form` | `Symmetry` | none | Symmetric or Periodic. | Periodic for spectral work. |
| `Out_Buf` | `Real_Array` | none | Output; its length is the window length. | 1 or more points. |

**Result:** `Out_Buf` holds the window. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `length` when `Out_Buf` is empty. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** See the quick start. It makes a periodic Hann window of 4 points. The printed output is:

```text
hann(0) = 0.000000
hann(1) = 0.500000
hann(2) = 1.000000
hann(3) = 0.500000
```

**Method:** The window is the sum of (-1)**j * a(j) * cos(2 pi j i / m). The buffer is not changed on an error.

### `Kaiser`

**In plain words:** Fills a buffer with a Kaiser window, a window whose shape you tune with one number. Use it when you want to trade a narrow main peak for low side lobes.

**Call:** `Taper.Kaiser (Beta, Out_Buf, Result)`; the package is `Taper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Beta` | `Real` | none | Shape; 0 gives a flat window. | Finite, not negative. |
| `Out_Buf` | `Real_Array` | none | Output; its length is the window length. | 1 or more points. |

**Result:** `Out_Buf` holds the window. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `beta`; `length` for `out`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** See the quick start. It makes a Kaiser window of 5 points with `Beta` 5.0, and then the error case with `Beta` -1.0. The printed output is:

```text
kaiser(0) = 0.036711
kaiser(1) = 0.552852
kaiser(2) = 1.000000
kaiser(3) = 0.552852
kaiser(4) = 0.036711
error: beta: must be finite and nonnegative
```

**Method:** w(i) = I0 (beta * sqrt (1 - r*r)) / I0 (beta), with r = 2 i / (n - 1) - 1.

### `Coherent_Gain`

**In plain words:** Gives the average value of a window. It tells you how much a window lowers the height of a steady wave.

**Call:** `Taper.Coherent_Gain (Window, Value, Result)`; the package is `Taper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Window` | `Real_Array` | none | Window values. | Finite; 1 or more points. |

**Result:** `Value` is the mean of the window. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `window`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** See the quick start. It gives the gain of the Kaiser window above. The printed output is:

```text
coherent gain = 0.435825
```

**Method:** The sum of the window divided by its length.

### `Noise_Bandwidth`

**In plain words:** Tells you how wide a window is for noise, in bins. Use it to compare windows or to turn a power in one bin into a power density.

**Call:** `Taper.Noise_Bandwidth (Window, Value, Result)`; the package is `Taper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Window` | `Real_Array` | none | Window values. | Finite; 1 or more points; not all zero. |

**Result:** `Value` is the bandwidth in bins. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `window`; `overflow` when the result is not finite. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** See the quick start. It gives the bandwidth of the Kaiser window above. The printed output is:

```text
noise bandwidth = 1.699438
```

**Method:** n * sum (w * w) / sum (w) ** 2.

### `Dpss`

**In plain words:** Makes the special windows (tapers) that the [multitaper](#multitaper) functions use. Each one keeps as much of its energy as it can inside a chosen frequency band.

**Call:** `Taper.Dpss (Half_Bandwidth, Count, Out_Buf, Ratios, Work, Result)`; the package is `Taper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Half_Bandwidth` | `Real` | bins | Time-bandwidth product. | Finite; above 0 and below n / 2. |
| `Count` | `Natural` | none | Number of tapers. | 1 to n. |
| `Out_Buf` | `Real_Array` | none | Output: Count tapers, one after the other. | Length Count times n. |
| `Ratios` | `Real_Array` | none | Output: energy ratio of each taper. | At least Count places. |
| `Work` | `F64_Array` | none | Work space. | At least 3 * n places. |

**Result:** `Out_Buf` holds the tapers (sum of squares 1). `Ratios` holds values from 0 to 1. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `count` or `half_bandwidth`; `length` for `out`, `ratios` or `work`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Dpss` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Dpss -->

```text
ratio(0) = 0.999984
ratio(1) = 0.998862
taper(0)(0) = 0.049867
taper(0)(3) = 0.552241
```

The gate runs the program and compares each line of its output with this block.

**Method:** The tapers are the eigenvectors of the Slepian matrix with the largest eigenvalues.

### `Multitaper`

**In plain words:** Estimates the power spectrum of one short record with low leakage. Use it when you have too few samples for Welch averaging.

**Call:** `Multitaper.Multitaper (X, Rate, Set, Power, Scratch, Result)`; the package is `Multitaper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; 1 or more. |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Set` | `Tapers` | none | Half bandwidth and taper count. | Count 1 to n. |
| `Power` | `Real_Array` | signal unit squared per hertz | Output, bins 0 to n / 2. | At least n / 2 + 1 places. |
| `Scratch` | `F64_Array` | none | Work space. | Count * (n + 4) + 5 * n places. |

**Result:** `Power` holds the power density. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `rate`, `x` or `tapers`; `length` for `power` or `scratch`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Multitaper` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Multitaper -->

```text
power(0) = 0.204325
power(1) = 0.203692
power(2) = 0.113420
power(3) = 1.273581
power(4) = 1.313628
power(5) = 1.270823
power(6) = 0.198498
power(7) = 0.023738
power(8) = 0.001051
```

The gate runs the program and compares each line of its output with this block.

**Method:** The mean of the tapered periodograms.

### `Multitaper_Adaptive`

**In plain words:** The same as [multitaper](#multitaper), but each taper gets a weight at each frequency. Use it when the spectrum has a large range, so that leakage in a poor taper does not spoil the quiet bins.

**Call:** `Multitaper.Multitaper_Adaptive (X, Rate, Set, Power, Scratch, Result)`; the package is `Multitaper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; 1 or more. |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Set` | `Tapers` | none | Half bandwidth and taper count. | Count 1 to n. |
| `Power` | `Real_Array` | signal unit squared per hertz | Output. | At least n / 2 + 1 places. |
| `Scratch` | `F64_Array` | none | Work space. | As `Multitaper`. |

**Result:** `Power` holds the power density. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Multitaper`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Multitaper_Adaptive` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Multitaper_Adaptive -->

```text
power(0) = 0.206817
power(1) = 0.203725
power(2) = 0.089640
power(3) = 1.273516
power(4) = 1.313040
power(5) = 1.270624
power(6) = 0.189268
power(7) = 0.010372
power(8) = 0.000068
```

The gate runs the program and compares each line of its output with this block.

**Method:** The weights of Thomson (1982), found by iteration.

### `Multitaper_F_Test`

**In plain words:** Tests each frequency for a pure sine wave that is bigger than the noise. A high value means that a line is likely there.

**Call:** `Multitaper.Multitaper_F_Test (X, Rate, Set, F, Scratch, Result)`; the package is `Multitaper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; 1 or more. |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Set` | `Tapers` | none | Half bandwidth and taper count. | Count 2 to n. |
| `F` | `Real_Array` | none | Output F statistic, bins 0 to n / 2. | At least n / 2 + 1 places. |
| `Scratch` | `F64_Array` | none | Work space. | As `Multitaper`. |

**Result:** `F` holds the F statistic of each bin. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Multitaper`; `tapers` when `Count` is below 2. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Multitaper_F_Test` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Multitaper_F_Test -->

```text
f(0) = 1023.222162
f(1) = 0.011609
f(2) = 0.551498
f(3) = 0.005504
f(4) = 42.007435
f(5) = 0.105051
f(6) = 0.362742
f(7) = 0.303574
f(8) = 1.300408
```

The gate runs the program and compares each line of its output with this block.

**Method:** Thomson F statistic of a line: (count - 1) |mu|**2 sum (s) / sum of the residual energies.

### `Multitaper_U`

**In plain words:** Gives the multitaper power, its uncertainty, its noise bias and its degrees of freedom. Use it when the samples have a known error.

**Call:** `Multitaper.Multitaper_U (X, Std_Dev, Rate, Set, Mode, Power, Power_Std, Bias, Dof, Scratch, Result)`; the package is `Multitaper`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; 1 or more. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, not negative. |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Set` | `Tapers` | none | Half bandwidth and taper count. | Count 1 to n. |
| `Mode` | `Weighting` | none | Equal or Adaptive. | Either value. |
| `Power, Power_Std, Bias, Dof` | `Real_Array` | see Result | Outputs. | At least n / 2 + 1 places each. |
| `Scratch` | `F64_Array` | none | Work space. | As `Multitaper`. |

**Result:** `Power` is the power density. `Power_Std` is its standard uncertainty. `Bias` is the expected bias from the sample noise. `Dof` is the degrees of freedom. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Multitaper`; `invalid input` for `std_dev`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Multitaper_U` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Multitaper_U -->

```text
power(4) = 1.313628
power std(4) = 0.093561
bias(4) = 0.010000
dof(4) = 6.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The first derivative of the power gives the uncertainty. `Power` has the bits of the plain function.

### `Tone_Frequency`

**In plain words:** Finds the frequency of the strongest tone in a complex record, to better than one bin. Use it when you need a frequency, not a whole spectrum.

**Call:** `Tone.Tone_Frequency (X, Work, Value, Result)`; the package is `Tone`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Complex_Array` | signal unit | Samples. | Finite; 4 or more; not all zero. |
| `Work` | `Complex_Array` | none | Work space. | At least X'Length places. |

**Result:** `Value` is the frequency in cycles per sample, from -0.5 to 0.5. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `x`; `length` for `work`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Tone_Frequency` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Tone_Frequency -->

```text
frequency = 0.100002
```

The gate runs the program and compares each line of its output with this block.

**Method:** A Hann window, the largest bin of the transform, then Newton steps on the squared size of the windowed transform.

### `Tone_Frequency_U`

**In plain words:** Finds the frequency of the strongest tone, and gives its standard uncertainty. Use it when the samples have a known error.

**Call:** `Tone.Tone_Frequency_U (X, Std_Dev, Work, Value, Uncertainty, Result)`; the package is `Tone`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Complex_Array` | signal unit | Samples. | As `Tone_Frequency`. |
| `Std_Dev` | `Complex_Array` | signal unit | Standard uncertainty (Re and Im): one value, or one per sample. | Finite, not negative. |
| `Work` | `Complex_Array` | none | Work space. | At least X'Length places. |

**Result:** `Value` is the frequency. `Uncertainty` is its standard uncertainty, in cycles per sample. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Tone_Frequency`; `invalid input` for `std_dev`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Tone_Frequency_U` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Tone_Frequency_U -->

```text
frequency = 0.100002
uncertainty = 0.000047
```

The gate runs the program and compares each line of its output with this block.

**Method:** The first derivative of the frequency.

### `Naff`

**In plain words:** Finds the frequencies of the `count` strongest tones, strongest first. Use it when a record has several tones.

**Call:** `Tone.Naff (X, Count, Out_Buf, Work, Result)`; the package is `Tone`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Complex_Array` | signal unit | Samples. | As `Tone_Frequency`. |
| `Count` | `Natural` | none | How many tones. | 1 or more. |
| `Out_Buf` | `Real_Array` | cycles per sample | Output. | At least Count places. |
| `Work` | `Complex_Array` | none | Work space. | At least X'Length places. |

**Result:** `Out_Buf` holds the frequencies. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Tone_Frequency`; `invalid input` for `count`; `length` for `out`. After an error `Out_Buf` can hold the tones found so far. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Naff` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Naff -->

```text
tone(0) = 0.100002
tone(1) = 0.300000
```

The gate runs the program and compares each line of its output with this block.

**Method:** Each step finds the peak and removes the tone by its windowed projection.

### `Polar`

**In plain words:** Turns a complex value and its variances into an amplitude and a phase, each with a standard uncertainty. Use it to read a bin of a transform that has errors.

**Call:** `Uncertainty.Polar (Value, Variance, Item, Result)`; the package is `Uncertainty`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Value` | `Complex` | signal unit | The complex value. | Finite. |
| `Variance` | `Complex_Variance` | signal unit squared | Variance of Re and Im, and covariance. | Variances finite and not negative. |

**Result:** `Item` holds `Amplitude`, `Amplitude_Std_Dev`, `Phase` (radians) and `Phase_Std_Dev`. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `value` (not finite, or zero within its uncertainty) or `variance`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Polar` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Polar -->

```text
amplitude = 5.000000
amplitude std dev = 0.200000
phase = 0.927295
phase std dev = 0.040000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The first derivative of the amplitude and the phase.

### `Stft`

**In plain words:** Cuts a record into frames and gives the Fourier transform of each one. Use it to see how the frequencies in a signal change over time.

**Call:** `Frames.Stft (X, Window, Hop, Out_Buf, Scratch, Count, Result)`; the package is `Frames`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; at least the window length. |
| `Window` | `Real_Array` | none | Window. | Finite; 1 or more. |
| `Hop` | `Natural` | samples | Step between frames. | 1 or more. |
| `Out_Buf` | `Complex_Array` | signal unit | Output frames, n / 2 + 1 bins each. | Count * (n / 2 + 1) places. |
| `Scratch` | `Complex_Array` | none | Work space. | 2 * n places. |

**Result:** `Out_Buf` holds the frames. `Count` is the number of frames. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `window`, `hop` or `x`; `length` for `out` or `scratch`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Stft` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Stft -->

```text
frames = 3
frame(1)(1).re = -4.760000
frame(1)(1).im = 0.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** Frame f is sum x (f * hop + j) w (j) exp (-2 pi i k j / n).

### `Istft`

**In plain words:** Turns the frames of an [stft](#stft) back into a signal. Use it after you change the frames, for example to remove a band.

**Call:** `Frames.Istft (X, Window, Hop, Out_Buf, Scratch, Covered, Result)`; the package is `Frames`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Complex_Array` | signal unit | Frames. | Whole one-sided frames; finite. |
| `Window` | `Real_Array` | none | Window. | Nonzero weight at every sample. |
| `Hop` | `Natural` | samples | Step between frames. | No sample without a frame. |
| `Out_Buf` | `Real_Array` | signal unit | Output samples. | Enough places for `Covered`. |
| `Scratch` | `Complex_Array` | none | Work space. | 2 * n places. |

**Result:** `Out_Buf` holds the samples. `Covered` is their number. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `x`, `hop` or `window`; `length` for `out` or `scratch`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Istft` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Istft -->

```text
covered = 8
x(0) = 1.000000
x(1) = 2.000000
x(2) = 3.000000
x(3) = 4.000000
x(4) = 5.000000
x(5) = 4.000000
x(6) = 3.000000
x(7) = 2.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The least-squares overlap-add: sum (w * ifft (frame)) / sum (w * w).

### `Analytic_Signal`

**In plain words:** Turns a real signal into a complex one. The real part is the signal, and the imaginary part is the signal shifted by a quarter cycle. Use it to get the envelope and the phase.

**Call:** `Frames.Analytic_Signal (X, Out_Buf, Scratch, Result)`; the package is `Frames`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; 1 or more. |
| `Out_Buf` | `Complex_Array` | signal unit | Output. | At least n places. |
| `Scratch` | `Complex_Array` | none | Work space. | 2 * n places. |

**Result:** `Out_Buf` holds x + i H (x), where H is the Hilbert transform. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `x`; `length` for `out` or `scratch`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Analytic_Signal` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Analytic_Signal -->

```text
z(0).re = 1.000000
z(0).im = 0.000000
z(1).re = 0.000000
z(1).im = 1.000000
z(2).re = -1.000000
z(2).im = 0.000000
z(3).re = 0.000000
z(3).im = -1.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The spectrum is doubled for 0 < k < n / 2 and zeroed above, then inverted.

### `Stft_U`

**In plain words:** Does what [stft](#stft) does, and also gives the variance of each bin when the samples have independent errors.

**Call:** `Frames.Stft_U (X, Std_Dev, Window, Hop, Out_Buf, Variance, Scratch, Count, Result)`; the package is `Frames`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | As `Stft`. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, not negative. |
| `Window, Hop, Out_Buf, Scratch` | As `Stft` | As `Stft` | As `Stft`. | As `Stft`. |
| `Variance` | `Variance_Array` | signal unit squared | Output variance of each bin. | As `Out_Buf`. |

**Result:** `Out_Buf` holds the frames. `Variance` holds the variance of each bin. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Stft`; `invalid input` for `std_dev`; `length` for `variance`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Stft_U` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Stft_U -->

```text
frames = 3
variance(1)(1).re = 0.010064
variance(1)(1).im = 0.011858
variance(1)(1).covariance = 0.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The variance follows from the squared window sum.

### `Analytic_Signal_U`

**In plain words:** Does what [analytic_signal](#analytic_signal) does, and also gives the variance of each output when the samples have independent errors.

**Call:** `Frames.Analytic_Signal_U (X, Std_Dev, Out_Buf, Variance, Scratch, Result)`; the package is `Frames`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | As `Analytic_Signal`. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, not negative. |
| `Out_Buf` | `Complex_Array` | signal unit | Output. | At least n places. |
| `Variance` | `Variance_Array` | signal unit squared | Output variance of each sample. | At least n places. |
| `Scratch` | `Complex_Array` | none | Work space. | 3 * n places. |

**Result:** `Out_Buf` holds the analytic signal. `Variance` holds its variance. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Analytic_Signal`; `invalid input` for `std_dev`; `length` for `variance`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Analytic_Signal_U` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Analytic_Signal_U -->

```text
variance(0).re = 0.010000
variance(0).im = 0.007500
variance(0).covariance = 0.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The imaginary part has the variance of the circular convolution of s * s with the squared Hilbert kernel.

### `Lomb_Scargle`

**In plain words:** Gives the Lomb-Scargle power at each frequency that you ask for, for samples at uneven times. Use it to look for a period in irregular data.

**Call:** `Uneven.Lomb_Scargle (T, Y, Std_Dev, Frequencies, Options, Power, Result)`; the package is `Uneven`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `T` | `Real_Array` | unit of time | Sample times. | Finite. |
| `Y` | `Real_Array` | signal unit | Sample values. | Finite; not all equal. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, above 0. |
| `Frequencies` | `Real_Array` | cycles per unit of time | Where to compute the power. | Finite, not negative. |
| `Options` | `Lomb_Scargle_Options` | none | `Terms` (1 to 4) and `Fit_Mean`. | Enough samples. |
| `Power` | `Real_Array` | none | Output, from 0 to 1. | One place per frequency. |

**Result:** `Power` holds the power at each frequency. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `options`, `y`, `t`, `std_dev` or `frequencies`; `length` for `power`; `overflow`. `Power` is not changed on an error. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Lomb_Scargle` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Lomb_Scargle -->

```text
power(0) = 0.165750
power(1) = 0.998019
power(2) = 0.060201
power(3) = 0.051330
power(4) = 0.064935
```

The gate runs the program and compares each line of its output with this block.

**Method:** Weighted least squares: power = 1 - chi2 (waves) / chi2 (no waves).

### `Fast_Scratch_Len`

**In plain words:** Tells you how big the `scratch` buffer for [lomb_scargle_fast](#lomb_scargle_fast) must be.

**Call:** `Uneven.Fast_Scratch_Len (Count, Options, Len, Result)`; the package is `Uneven`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Count` | `Natural` | none | Number of frequencies. | 2 or more. |
| `Options` | `Lomb_Scargle_Options` | none | `Terms` and `Fit_Mean`. | Terms 1 to 4. |

**Result:** `Len` is the number of `Long_Float` places. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `options` or `frequencies`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Fast_Scratch_Len` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Fast_Scratch_Len -->

```text
scratch length = 542
```

The gate runs the program and compares each line of its output with this block.

**Method:** 2 * grid + 6 * terms * count.

### `Lomb_Scargle_Fast`

**In plain words:** The same result as [lomb_scargle](#lomb_scargle), computed quickly, when the frequencies are evenly spaced. Use it for a large number of frequencies.

**Call:** `Uneven.Lomb_Scargle_Fast (T, Y, Std_Dev, Frequencies, Options, Power, Scratch, Result)`; the package is `Uneven`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `T` | `Real_Array` | unit of time | Sample times. | Finite. |
| `Y` | `Real_Array` | signal unit | Sample values. | Finite; not all equal. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, above 0. |
| `Frequencies` | `Real_Array` | cycles per unit of time | Where to compute the power. | Finite, not negative. |
| `Options` | `Lomb_Scargle_Options` | none | `Terms` (1 to 4) and `Fit_Mean`. | Enough samples. |
| `Power` | `Real_Array` | none | Output. | One place per frequency. |
| `Scratch` | `F64_Array` | none | Work space. | `Fast_Scratch_Len` places. |

**Result:** `Power` holds the power at each frequency. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Lomb_Scargle`; `invalid input` for `frequencies` when they do not rise by an equal step; `length` for `scratch`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Lomb_Scargle_Fast` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Lomb_Scargle_Fast -->

```text
power(0) = 0.165750
power(1) = 0.998019
power(2) = 0.060201
power(3) = 0.051330
power(4) = 0.064935
```

The gate runs the program and compares each line of its output with this block.

**Method:** The samples are spread on a grid and transformed by an FFT.

### `Lomb_Scargle_U`

**In plain words:** Gives the Lomb-Scargle power with its uncertainty and its noise bias. Use it when the samples have a known error.

**Call:** `Uneven.Lomb_Scargle_U (T, Y, Std_Dev, Frequencies, Options, Power, U_Std_Dev, Bias, Result)`; the package is `Uneven`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `T` | `Real_Array` | unit of time | Sample times. | Finite. |
| `Y` | `Real_Array` | signal unit | Sample values. | Finite; not all equal. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, above 0. |
| `Frequencies` | `Real_Array` | cycles per unit of time | Where to compute the power. | Finite, not negative. |
| `Options` | `Lomb_Scargle_Options` | none | `Terms` (1 to 4) and `Fit_Mean`. | Enough samples. |
| `Power, U_Std_Dev, Bias` | `Real_Array` | none | Outputs. | One place per frequency. |

**Result:** `Power` is the power. `U_Std_Dev` is its standard uncertainty. `Bias` is the noise bias. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Lomb_Scargle`; `length` for `u_std_dev` or `bias`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Lomb_Scargle_U` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Lomb_Scargle_U -->

```text
power(1) = 0.998019
std dev(1) = 0.003941
bias(1) = 0.181818
```

The gate runs the program and compares each line of its output with this block.

**Method:** The first derivative of the power. Bias = rank / (samples - fit_mean).

### `False_Alarm_Probability`

**In plain words:** Tells you how likely it is that pure noise gives a Lomb-Scargle power as high as the one you see. A small number means that the peak is probably real.

**Call:** `Uneven.False_Alarm_Probability (Power, Samples, Options, Value, Result)`; the package is `Uneven`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Power` | `Real` | none | Peak power. | From 0 to 1. |
| `Samples` | `Natural` | none | Number of samples. | Above 2 * terms + fit_mean. |
| `Options` | `Lomb_Scargle_Options` | none | `Terms` and `Fit_Mean`. | Terms 1 to 4. |

**Result:** `Value` is a probability from 0 to 1. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `options`, `power` or `samples`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `False_Alarm_Probability` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: False_Alarm_Probability -->

```text
probability = 0.004437
```

The gate runs the program and compares each line of its output with this block.

**Method:** The upper tail of a Beta distribution, as an incomplete beta function.

### `Start`

**In plain words:** Starts a streamed Welch estimate. The Rust function is `Welch::new`.

**Call:** `Welch.Start (State, Rate, Window, Options, Power, Scratch, Result)`; the package is `Welch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Window` | `Real_Array` | none | Window. | As `Welch`. |
| `Options` | `Welch_Options` | none | `Overlap`, `Detrend` and `Scaling`. | Overlap below the window length. |
| `Power` | `Real_Array` | see Welch | Output; cleared. | n / 2 + 1 places. |
| `Scratch` | `Real_Array` | none | Work space. | See `Welch`. |

**Result:** `State` is ready for `Push`. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `rate`, `window` or `overlap`; `length` for `power` or `scratch`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Start` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Start -->

```text
power(0) = 0.000000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The density denominator is rate * sum (w * w). The spectrum denominator is sum (w) ** 2.

### `Push`

**In plain words:** Adds samples to a streamed Welch estimate. The Rust function is `Welch::push`.

**Call:** `Welch.Push (State, X, Window, Power, Scratch, Result)`; the package is `Welch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | New samples. | Finite. |
| `Window, Power, Scratch` | As `Start` | As `Start` | The same buffers as in `Start`. Do not change them between calls. | As `Start`. |

**Result:** `Power` holds the sums so far. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `x`; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Push` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Push -->

```text
two pushes done
```

The gate runs the program and compares each line of its output with this block.

**Method:** A segment is added each time the frame is full.

### `Finish`

**In plain words:** Ends a streamed Welch estimate. The Rust function is `Welch::finish`.

**Call:** `Welch.Finish (State, Power, Count, Result)`; the package is `Welch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Power` | `Real_Array` | see Welch | The buffer of `Start`. | n / 2 + 1 places. |

**Result:** `Power` holds the estimate. `Count` is the number of segments. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `x` when no segment is complete; `overflow`. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Finish` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Finish -->

```text
segments = 3
power(0) = 0.000000
power(1) = 14.752032
power(2) = 3.750000
power(3) = 1.081301
power(4) = 2.541667
```

The gate runs the program and compares each line of its output with this block.

**Method:** power (k) = sum / segments * side (k) / denominator.

### `Welch`

**In plain words:** Estimates how the power of a record spreads over frequency, and reduces the noise by averaging. Use it for a long, evenly timed record.

**Call:** `Welch.Welch (X, Rate, Window, Options, Power, Scratch, Result)`; the package is `Welch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; at least the window length. |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Window` | `Real_Array` | none | Window; its length is the segment length. | Finite; not zero in sum. |
| `Options` | `Welch_Options` | none | `Overlap`, `Detrend` and `Scaling`. | Overlap below the window length. |
| `Power` | `Real_Array` | signal unit squared per hertz (Density) or squared (Spectrum) | Output; bin k is at k * Rate / n. | n / 2 + 1 places. |
| `Scratch` | `Real_Array` | none | Work space. | n places for the segment, then 2 * n (`Long_Float`) or 6 * n (`Float`). |

**Result:** `Power` holds the estimate. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. `invalid input` for `rate`, `window`, `overlap` or `x`; `length` for `power` or `scratch`; `overflow`. On an error `Power` can hold part sums. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Welch` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Welch -->

```text
power(0) = 0.000000
power(1) = 14.752032
power(2) = 3.750000
power(3) = 1.081301
power(4) = 2.541667
```

The gate runs the program and compares each line of its output with this block.

**Method:** The mean of the windowed periodograms of the segments.

### `Welch_U`

**In plain words:** Does what [welch](#welch) does, and also tells you how uncertain each power value is, how much of it is noise, and how many independent pieces of information stand behind it.

**Call:** `Welch.Welch_U (X, Std_Dev, Rate, Window, Options, Power, U_Std_Dev, U_Bias, U_Dof, Scratch, Result)`; the package is `Welch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Real_Array` | signal unit | Samples. | Finite; at least the window length. |
| `Rate` | `Real` | samples per second | Sample rate. | Finite, above 0. |
| `Window` | `Real_Array` | none | Window; its length is the segment length. | Finite; not zero in sum. |
| `Options` | `Welch_Options` | none | `Overlap`, `Detrend` and `Scaling`. | Overlap below the window length. |
| `Std_Dev` | `Real_Array` | signal unit | Standard uncertainty: one value, or one per sample. | Finite, not negative. |
| `Power, U_Std_Dev, U_Bias, U_Dof` | `Real_Array` | see Result | Outputs. | n / 2 + 1 places each. |
| `Scratch` | `Real_Array` | none | Work space. | x'Length + 2 * n places and the table. |

**Result:** `Power` is the estimate. `U_Std_Dev` is its standard uncertainty. `U_Bias` is the expected bias. `U_Dof` is the degrees of freedom. `Result.Ok` is True on success.

**Errors:** A subprogram never raises an exception. `Result.Ok` is False and `Result.Failure` holds the error. The errors of `Welch`; `invalid input` for `std_dev`; `length` for the uncertainty buffers. Fix: change the argument that the error names (`Message (Result.Failure)` gives its text).

**Example:** The program `ada/examples/function_examples.adb` calls `Welch_U` in its own part, with the data that the code shows. The printed output is:

<!-- output of ada/examples/function_examples.adb: Welch_U -->

```text
power(1) = 14.752032
std dev(1) = 0.543089
bias(1) = 0.020000
dof(1) = 4.500000
```

The gate runs the program and compares each line of its output with this block.

**Method:** The first-order standard deviation. Dof = tr (A) ** 2 / tr (A ** 2).

### `Periodogram`

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** In `Ricemath_Spectral_Est.Cross`:

```ada
procedure Periodogram (X : Real_Array; Rate : Real; Window : Real_Array; Scaling : Ricemath_Spectral_Est.Scaling; Detrend : Ricemath_Spectral_Est.Detrend; Power : in out Real_Array; Scratch : in out Real_Array; Result : out Outcome);
```

**Inputs and units:** `x`: real samples, any unit U; `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length; `scaling`: `density` (U squared per hertz) or `spectrum` (U squared); `detrend`: `none` or `constant`. `Result` is an `Outcome`.

**Result:** The power values, `floor(length(window) / 2) + 1` of them, from 0 to the Nyquist frequency.

**It fails when:** the length of `x` differs from the window, `rate` is not above 0, a value is not finite, or an option is wrong. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** The program `ada/examples/function_examples.adb` calls `Periodogram` in its own part, with four equal samples (value 1), a rate of 2 and a rectangular window. The printed output is:

<!-- output of ada/examples/function_examples.adb: Periodogram -->

```text
power(0) = 2.000000
power(1) = 0.000000
power(2) = 0.000000
```

The gate runs the program and compares each line of its output with this block.

### `Cross_Spectrum`

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** In `Ricemath_Spectral_Est.Cross`:

```ada
procedure Cross_Spectrum (X : Real_Array; Y : Real_Array; Rate : Real; Window : Real_Array; Options : Welch_Options; Output : in out Complex_Array; Scratch : in out Real_Array; Count : out Natural; Result : out Outcome);
```

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length. `Result` is an `Outcome`.

**Result:** The complex cross power `mean(conj(X) * Y)`, `floor(length(window) / 2) + 1` bins. A `y` that lags `x` has a negative phase.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Periodogram`. It has the same style of call.

<!-- shared example: Cross_Spectrum -->

### `Coherence`

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** In `Ricemath_Spectral_Est.Cross`:

```ada
procedure Coherence (X : Real_Array; Y : Real_Array; Rate : Real; Window : Real_Array; Options : Welch_Options; Output : in out Real_Array; Scratch : in out Real_Array; Count : out Natural; Result : out Outcome);
```

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length. `Result` is an `Outcome`.

**Result:** Real values from 0 to 1, with no unit, one for each bin. A bin with zero power gives 0.

**It fails when:** fewer than two segments fit (one segment always gives 1), or for a reason of `cross_spectrum`. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Periodogram`. It has the same style of call.

<!-- shared example: Coherence -->

### `Transfer_H1`

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** In `Ricemath_Spectral_Est.Cross`:

```ada
procedure Transfer_H1 (X : Real_Array; Y : Real_Array; Rate : Real; Window : Real_Array; Options : Welch_Options; Output : in out Complex_Array; Scratch : in out Real_Array; Count : out Natural; Result : out Outcome);
```

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length. `Result` is an `Outcome`.

**Result:** The complex transfer function `Pxy / Pxx`, in unit of `y` per unit of `x`. A bin with `Pxx = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Periodogram`. It has the same style of call.

<!-- shared example: Transfer_H1 -->

### `Transfer_H2`

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** In `Ricemath_Spectral_Est.Cross`:

```ada
procedure Transfer_H2 (X : Real_Array; Y : Real_Array; Rate : Real; Window : Real_Array; Options : Welch_Options; Output : in out Complex_Array; Scratch : in out Real_Array; Count : out Natural; Result : out Outcome);
```

**Inputs and units:** `x`: real samples, any unit U; `y`: real samples (in a two-signal function: the same length as `x`); `rate`: samples per second, finite and above 0; `window`: window weights; one segment has this length. `Result` is an `Outcome`.

**Result:** The complex transfer function `Pyy / Pyx`, in unit of `y` per unit of `x`. A bin with `Pxy = 0` gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Periodogram`. It has the same style of call.

<!-- shared example: Transfer_H2 -->

### `Scratch_Len` (Rust name `cross_spectrum_scratch_len`)

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** In `Ricemath_Spectral_Est.Cross`:

```ada
function Scratch_Len (N : Natural) return Natural;
```

**Inputs and units:** `n`: segment length, a whole number. `Result` is an `Outcome`.

**Result:** The number of work values that the cross spectrum functions need for a segment of length `n`: `2 n` for double precision.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Periodogram`. It has the same style of call.

<!-- shared example: Scratch_Len` (Rust name `cross_spectrum_scratch_len` -->

### `Structure_Function`

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Structure_Function (T, Y, Std_Dev, Lag_Edges : Real_Array; Estimator : Structure_Estimator; Squared : in out Real_Array; Pairs : in out Count_Array; Work : in out F64_Array; Result : out Outcome);
```

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `estimator`: `root_mean_square` or `mean_absolute`; `pairs`: number of pairs, 4 or more. `Result` is an `Outcome`.

**Result:** The squared structure function of each lag bin, in the unit of `y` squared (noise taken out; it can be negative), and the number of pairs of each bin. A bin with no pair gives 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Structure_Function -->

### `Interpolated_Cross_Correlation`

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Interpolated_Cross_Correlation (T_A, A, T_B, B, Lags : Real_Array; Mode : Interpolate; Min_Pairs : Natural; Correlation : in out Real_Array; Pairs : in out Count_Array; Result : out Outcome);
```

**Inputs and units:** `a`: samples of series a; `b`: samples of series b; `lags`: lags in the time unit; `mode`: `first`, `second` or `both`; `pairs`: number of pairs, 4 or more. `Result` is an `Outcome`.

**Result:** The correlation at each lag (no unit, -1 to 1) and the number of pairs. A positive lag means that `b` follows `a`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Interpolated_Cross_Correlation -->

### `Discrete_Correlation`

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Discrete_Correlation (T_A, A, Std_Dev_A, T_B, B, Std_Dev_B, Lag_Edges : Real_Array; Correlation, Std_Err : in out Real_Array; Pairs : in out Count_Array; Work : in out F64_Array; Result : out Outcome);
```

**Inputs and units:** `a`: samples of series a; `b`: samples of series b; `pairs`: number of pairs, 4 or more. `Result` is an `Outcome`.

**Result:** The correlation of each lag bin (no unit), its standard error and the number of pairs.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Discrete_Correlation -->

### `Excess_Variance`

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Excess_Variance (Y, Std_Dev : Real_Array; Item : out Excess_Variance_Value; Result : out Outcome);
```

**Inputs and units:** `y`: real samples (in a two-signal function: the same length as `x`). `Result` is an `Outcome`.

**Result:** The mean, the variance, the noise variance, the excess variance (unit of `y` squared), the normalized excess variance with its error, and the fractional variability with its error. The fractional variability is missing when the excess variance is not above 0.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Excess_Variance -->

### `Correlation_Interval`

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Correlation_Interval (R : Real; Pairs : Natural; Item : out Correlation_Interval_Value; Result : out Outcome);
```

**Inputs and units:** `r`: correlation coefficient, finite, with |r| below 1; `pairs`: number of pairs, 4 or more. `Result` is an `Outcome`.

**Result:** The lower error and the upper error of `r`, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Correlation_Interval -->

### `Drw_Covariance`

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Drw_Covariance (Lag : Real; W : Walk; Value : out Real; Result : out Outcome);
```

**Inputs and units:** `lag`: lag, 0 or more, in the time unit of `tau`. `Result` is an `Outcome`.

**Result:** The covariance `std_dev^2 exp(-lag / tau)`, in the unit of `y` squared.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** The program `ada/examples/function_examples.adb` calls `Drw_Covariance` in its own part, with a standard deviation of 1 and a time scale of 4, at lag 0. The printed output is:

<!-- output of ada/examples/function_examples.adb: Drw_Covariance -->

```text
covariance = 1.000000
```

The gate runs the program and compares each line of its output with this block.

### `Drw_Structure_Function`

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Drw_Structure_Function (Lag : Real; W : Walk; Value : out Real; Result : out Outcome);
```

**Inputs and units:** `lag`: lag, 0 or more, in the time unit of `tau`. `Result` is an `Outcome`.

**Result:** The structure function of the walk at `lag`, in the unit of `y`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Drw_Structure_Function -->

### `Drw_Power`

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Drw_Power (Frequency : Real; W : Walk; Value : out Real; Result : out Outcome);
```

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit. `Result` is an `Outcome`.

**Result:** The power spectrum of the walk at `frequency`, in the unit of `y` squared times the time unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Drw_Power -->

### `Bending_Power_Law`

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Bending_Power_Law (Frequency, Amplitude, Bend_Frequency, Slope_Low, Slope_High : Real; Value : out Real; Result : out Outcome);
```

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law. `Result` is an `Outcome`.

**Result:** The bending power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Bending_Power_Law -->

### `Broken_Power_Law`

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Broken_Power_Law (Frequency, Amplitude, Break_Frequency, Slope_Low, Slope_High : Real; Value : out Real; Result : out Outcome);
```

**Inputs and units:** `frequency`: frequency, 0 or more, in the inverse of the time unit; `amplitude`: amplitude of the power law. `Result` is an `Outcome`.

**Result:** The broken power law at `frequency`.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Broken_Power_Law -->

### `Drw_Log_Likelihood`

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Drw_Log_Likelihood (T, Y, Std_Dev : Real_Array; Mean : Real; W : Walk; Value : out Real; Result : out Outcome);
```

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`); `mean`: mean of the light curve, in the unit of `y`. `Result` is an `Outcome`.

**Result:** The log-likelihood of the light curve, with no unit.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Drw_Log_Likelihood -->

### `Drw_Fit_Mean`

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Drw_Fit_Mean (T, Y, Std_Dev : Real_Array; W : Walk; Item : out Drw_Mean_Value; Result : out Outcome);
```

**Inputs and units:** `t`: times, finite, in one time unit; `y`: real samples (in a two-signal function: the same length as `x`). `Result` is an `Outcome`.

**Result:** The best constant mean, its standard error and the log-likelihood.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Drw_Fit_Mean -->

### `Drw_Simulate`

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Call:** In `Ricemath_Spectral_Est.Lightcurve`:

```ada
procedure Drw_Simulate (T, Std_Dev : Real_Array; Mean : Real; W : Walk; Seed : Interfaces.Unsigned_64; Out_Buf : in out Real_Array; Result : out Outcome);
```

**Inputs and units:** `t`: times, finite, in one time unit; `mean`: mean of the light curve, in the unit of `y`; `seed`: whole number, 0 to 2^53; the same seed gives the same values. `Result` is an `Outcome`.

**Result:** One simulated light curve at the times `t`; the same seed gives the same values.

**It fails when:** a length is wrong, a value is not finite, or a value is out of its limit. The error names the argument. `Result` is not `Ok`; it names the argument. The outputs do not change.

**Example:** See the example of `Drw_Covariance`. It has the same style of call.

<!-- shared example: Drw_Simulate -->

### Example of the new subprograms

This program calls `Drw_Covariance` and `Drw_Power`. It is built with `gnatmake -gnat2022 -I ada/src`.

```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Spectral_Est;
with Ricemath_Spectral_Est.Lightcurve;

procedure Drw_Example is
   use Ricemath_Spectral_Est;

   package Curve is new Ricemath_Spectral_Est.Lightcurve (Long_Float, F64_Array);

   Walk   : constant Curve.Walk := (Std_Dev => 2.0, Tau => 8.0);
   Value  : Long_Float;
   Result : Outcome;
begin
   Curve.Drw_Covariance (0.0, Walk, Value, Result);
   if not Result.Ok then
      Ada.Text_IO.Put_Line ("error: " & Message (Result.Failure));
      return;
   end if;
   Ada.Text_IO.Put ("covariance = ");
   Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.New_Line;
   Curve.Drw_Power (0.0, Walk, Value, Result);
   Ada.Text_IO.Put ("power = ");
   Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.New_Line;
end Drw_Example;
```

Output:

```text
covariance = 4.000000
power = 128.000000
```

## Light curves and the damped random walk

**In plain words:** The generic package `Ricemath_Spectral_Est.Lightcurve (Real, Real_Array)` works on a light curve: samples `Y` at uneven times `T`, with a noise `Std_Dev` for each sample. `Structure_Function` measures how much the curve changes over a lag. `Interpolated_Cross_Correlation` and `Discrete_Correlation` compare two curves for each lag. `Excess_Variance` and `Correlation_Interval` measure variability and the error of a correlation. The `Drw_*` procedures, `Bending_Power_Law` and `Broken_Power_Law` give the damped random walk, its likelihood and a simulation.

**Call:** The plain call comes first, for example `Drw_Covariance (Lag, (Std_Dev => 2.0, Tau => 8.0), Value, Result)`. `Structure_Function` writes one value for each lag bin; `Work` has `3` places for each bin (`2` for `Discrete_Correlation`). A result with several values is a record, for example `Excess_Variance_Value`.

**Inputs:** Times and lags have one unit. `Std_Dev` has one value or one for each sample. `Lag_Edges` increase strictly. The walk needs `Std_Dev > 0` and `Tau > 0`.

**Result:** Numbers in the unit of `Y`, squared for the structure function. A bin with no pair gives 0.

**Errors:** `Result` is an `Outcome`. A failed outcome names the argument that breaks a rule, the slice of the wrong length, or the likelihood step that is not finite. The outputs do not change on an error.

**Example:** The tests `light curve statistics` and `light curve errors` in `ada/tests/test_lightcurve.adb` give the series `y = 1, 3, 2, 5, 4` at the times 0 to 4: the first bin `[0.5, 1.5)` has 4 pairs and the value 15/4, the mean is 3 and the variance is 5/2. The tests `drw likelihood fixtures` and `drw model and simulation fixtures` replay `tests/fixtures/drw.tsv`; the gate runs them.

**Method:** The procedures follow the Rust code step by step and compute in `Long_Float`.

## Errors

A subprogram does not raise an exception for bad input. It sets `Result` to an `Outcome`. When `Result.Ok` is False, `Result.Failure` is an `Error` of one of four kinds:

| Kind | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` | An argument has a value that is not allowed. `Input_Name` names it. | Change that argument. |
| `Length` | A buffer has the wrong length. `Length_Name`, `Expected` and `Found` say which and how long. | Give a buffer of the right length. |
| `Overflow` | A result does not fit in the number type. | Scale the data, or use `Long_Float`. |
| `Write` | A result cannot be written. | Check the output buffer. |

`Message (Result.Failure)` gives the text of the error, the same as the Rust message. On an input error the output buffer is not changed.

## Number types

Use `Float` (32 bits) or `Long_Float` (64 bits) as `Real`. The work buffers of type `F64_Array` always hold `Long_Float`. The sums inside a subprogram use `Long_Float`.

## Accuracy

The Ada results follow the Rust results. The tests replay the fixture files of `tests/fixtures/` and compare each value with its tolerance. A tool makes each fixture; nobody types it by hand.

## Release notes

Version 0.1.0.

## Help

Open an issue in the repository. Give the call, the error text and your GNAT version.

## Technical notes

- Tests: `ada/tests/` has AUnit tests for `Float` and `Long_Float`. They replay the fixture files. `ada/tests/test_docs.adb` checks this page, the example and `ada/alire.toml`.
- Steps of `tools/gate.sh` for Ada: `gprbuild` with warnings as errors, `gnatformat --check`, `gnatcheck`, `gnatprove` level 2 and the AUnit tests.
- A lint exception is written as `pragma Annotate (GNATcheck, Exempt_On, "Rule", "reason")` with its closing `Exempt_Off`, or `pragma Warnings (Off, "text", Reason => "reason")`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

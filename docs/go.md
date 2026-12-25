# SpectralEst for Go

**Languages:** [Rust](../README.md) | [C](c-api.md) | [Excel](excel.md) | [MATLAB and Octave](matlab.md) | [Perl](perl.md) | Go

SpectralEst tells you which frequencies are in a signal and how much power each one has.
It works on evenly timed and on unevenly timed samples, and it can say how sure it is of each answer.
The Go package `spectralest` is a pure Go port of every function of the Rust library. It uses the Go standard library only.
See [the plain-words guide](pages/functions.md) for the ideas behind each function.

## Install

The module path is `ricemath.com/spectral-est`. The package name is `spectralest`. You need Go 1.24 or newer.
The module is not published. Use it from a clone of the repository. Add a `replace` line to the `go.mod` of your program:

```text
require ricemath.com/spectral-est v0.1.0
replace ricemath.com/spectral-est => ../ricemath-spectral-est/go
```

## Quick start

Copy these parts. They are checked by `go/docs_test.go`. The first part makes a Kaiser window. The second part shows how to catch an error.

```go
window := make([]float64, 5)
if err := spectralest.Kaiser(5.0, window); err != nil {
	fmt.Println("error:", err)
	return
}
for i, w := range window {
	fmt.Printf("window[%d] = %.10g\n", i, w)
}
```

```go
window := make([]float64, 5)
err := spectralest.Kaiser(-1.0, window)
fmt.Println(errors.Is(err, spectralest.ErrInvalidInput))
var invalid *spectralest.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Println("argument:", invalid.Name)
	fmt.Println("reason:", invalid.Reason)
}
```

The printed output is:

<!-- expected output of go/example_test.go -->

```text
window[0] = 0.03671089227
window[1] = 0.5528517697
window[2] = 1
window[3] = 0.5528517697
window[4] = 0.03671089227
true
argument: beta
reason: must be finite and nonnegative
```

`go/example_test.go` has more examples: `ExampleToneFrequency`, `ExampleNewLombScargle` and `ExampleComputeWelch`. `go test` checks their output.

## Functions

A function that works on numbers takes the type set `Float`: `float32` or `float64`. The function is generic, so `spectralest.Kaiser(5.0, out)` takes the type from `out`.
A complex number is `Complex[T]` with the fields `Re` and `Im`. You own every output slice; the function writes into it and does not allocate.
Every function returns an `error`. The name in the table is the Go name; the Rust name is in the second column.

| Go function | Rust function | What it does |
| --- | --- | --- |
| [`Kaiser`](#kaiser) | `kaiser` | Fills a slice with a Kaiser window. |
| [`CoherentGain`](#coherentgain) | `coherent_gain` | Gives the mean of a window. |
| [`NoiseBandwidth`](#noisebandwidth) | `noise_bandwidth` | Gives the equivalent noise bandwidth of a window, in bins. |
| [`Dpss`](#dpss) | `dpss` | Makes Slepian tapers and their concentration ratios. |
| [`Multitaper`](#multitaper) | `multitaper` | Estimates the power density with equal taper weights. |
| [`MultitaperAdaptive`](#multitaperadaptive) | `multitaper_adaptive` | Estimates the power density with adaptive taper weights. |
| [`MultitaperFTest`](#multitaperftest) | `multitaper_f_test` | Tests each frequency for a pure tone. |
| [`MultitaperU`](#multitaperu) | `multitaper_u` | Estimates the power density and its uncertainty. |
| [`ToneFrequency`](#tonefrequency) | `tone_frequency` | Finds the frequency of one tone. |
| [`ToneFrequencyU`](#tonefrequencyu) | `tone_frequency_u` | Finds the frequency of one tone and its uncertainty. |
| [`Naff`](#naff) | `naff` | Finds the strongest frequencies. |
| [`NewPolar`](#newpolar) | `polar` | Turns a complex value and its variance into amplitude and phase. |
| [`Stft`](#stft) | `stft` | Makes the short-time Fourier transform. |
| [`Istft`](#istft) | `istft` | Goes back from frames to samples. |
| [`AnalyticSignal`](#analyticsignal) | `analytic_signal` | Makes the complex analytic signal of a real signal. |
| [`StftU`](#stftu) | `stft_u` | Makes the STFT with the variance of each bin. |
| [`AnalyticSignalU`](#analyticsignalu) | `analytic_signal_u` | Makes the analytic signal with the variance of each sample. |
| [`NewLombScargle`](#newlombscargle) | `lomb_scargle` | Finds periods in samples taken at uneven times. |
| [`FastScratchLen`](#fastscratchlen) | `fast_scratch_len` | Gives the work space size that `LombScargleFast` needs. |
| [`LombScargleFast`](#lombscarglefast) | `lomb_scargle_fast` | Gives a fast approximation of `NewLombScargle`. |
| [`LombScargleU`](#lombscargleu) | `lomb_scargle_u` | Gives `NewLombScargle` with its uncertainty. |
| [`FalseAlarmProbability`](#falsealarmprobability) | `false_alarm_probability` | Gives the chance that noise makes a peak this high. |
| [`ComputeWelch`](#computewelch) | `welch` | Estimates the one-sided power by Welch averaging. |
| [`WelchU`](#welchu) | `welch_u` | Gives `ComputeWelch` with its uncertainty. |
| [`NewCosineWindow`](#newcosinewindow) | `cosine_window` | Makes a cosine-sum window. |

These types are also public: `Float`, `Complex`, `ComplexVariance`, `Polar`, `Tapers`, `Weighting`, `MultitaperUncertainty`, `LombScargle`, `LombScargleUncertainty`, `Scaling`, `Detrend`, `WelchOptions`, `WelchUncertainty`, `Welch` (with `NewWelch`, `Push` and `Finish` for a stream), `CosineWindow` and `Symmetry`.

### `Kaiser`

**In plain words:** Fills a slice with a Kaiser window. The Rust function is `kaiser`.

**Call:** `spectralest.Kaiser(beta, out)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `T` | none | Shape; 0 gives a flat window. | Finite, not negative. |
| `out` | `[]T` | none | Output; its length is the window length. | 1 or more points. |

**Result:** `out` holds the window. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** The code in [Quick start](#quick-start) is a full call with its output.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `CoherentGain`

**In plain words:** Gives the mean of a window. The Rust function is `coherent_gain`.

**Call:** `spectralest.CoherentGain(window)`; returns `(T, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | `[]T` | none | Window values. | Finite; 1 or more points. |

**Result:** The mean of the window, as a `T`. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `coherent_gain` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `NoiseBandwidth`

**In plain words:** Gives the equivalent noise bandwidth of a window, in bins. The Rust function is `noise_bandwidth`.

**Call:** `spectralest.NoiseBandwidth(window)`; returns `(T, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | `[]T` | none | Window values. | Finite; 1 or more points; not all zero. |

**Result:** The bandwidth in bins, as a `T`. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `noise_bandwidth` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `Dpss`

**In plain words:** Makes Slepian tapers and their concentration ratios. The Rust function is `dpss`.

**Call:** `spectralest.Dpss(halfBandwidth, count, out, ratios, work)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `halfBandwidth` | `T` | none | Time-bandwidth product. | Finite; above 0. |
| `count` | `int` | none | Number of tapers. | 1 to the taper length. |
| `out` | `[]T` | none | Output; `count` tapers, one after the other. | Length: count times taper length. |
| `ratios` | `[]T` | none | Output; one ratio for each taper. | Length: `count`. |
| `work` | `[]float64` | none | Work space. | 3 times the taper length or more. |

**Result:** `out` and `ratios` are filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `dpss` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `Multitaper`

**In plain words:** Estimates the power density with equal taper weights. The Rust function is `multitaper`.

**Call:** `spectralest.Multitaper(x, rate, tapers, power, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `rate` | `T` | samples per second | Sample rate. | Finite; above 0. |
| `tapers` | `Tapers[T]` | none | `HalfBandwidth` and `Count`. | See `Dpss`. |
| `power` | `[]T` | signal unit squared per hertz | Output; one value for each bin from 0 to the Nyquist bin. | Length: len(x)/2+1. |
| `scratch` | `[]float64` | none | Work space. | Large enough for the tapers. |

**Result:** `power` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `multitaper` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `MultitaperAdaptive`

**In plain words:** Estimates the power density with adaptive taper weights. The Rust function is `multitaper_adaptive`.

**Call:** `spectralest.MultitaperAdaptive(x, rate, tapers, power, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `rate` | `T` | samples per second | Sample rate. | Finite; above 0. |
| `tapers` | `Tapers[T]` | none | `HalfBandwidth` and `Count`. | See `Dpss`. |
| `power` | `[]T` | signal unit squared per hertz | Output. | Length: len(x)/2+1. |
| `scratch` | `[]float64` | none | Work space. | Large enough for the tapers. |

**Result:** `power` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `multitaper_adaptive` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `MultitaperFTest`

**In plain words:** Tests each frequency for a pure tone. The Rust function is `multitaper_f_test`.

**Call:** `spectralest.MultitaperFTest(x, rate, tapers, f, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `rate` | `T` | samples per second | Sample rate. | Finite; above 0. |
| `tapers` | `Tapers[T]` | none | `HalfBandwidth` and `Count`. | See `Dpss`. |
| `f` | `[]T` | none | Output; the F statistic for each bin. | Length: len(x)/2+1. |
| `scratch` | `[]float64` | none | Work space. | Large enough for the tapers. |

**Result:** `f` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `multitaper_f_test` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `MultitaperU`

**In plain words:** Estimates the power density and its uncertainty. The Rust function is `multitaper_u`.

**Call:** `spectralest.MultitaperU(x, stdDev, rate, tapers, weighting, power, uncertainty, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty of each sample. | Finite; not negative. |
| `rate` | `T` | samples per second | Sample rate. | Finite; above 0. |
| `tapers` | `Tapers[T]` | none | `HalfBandwidth` and `Count`. | See `Dpss`. |
| `weighting` | `Weighting` | none | `WeightingEqual` or `WeightingAdaptive`. | Two values. |
| `power` | `[]T` | signal unit squared per hertz | Output. | Length: len(x)/2+1. |
| `uncertainty` | `MultitaperUncertainty[T]` | as power | Output slices `StdDev`, `Bias`, `DegreesOfFreedom`. | Same length as `power`. |
| `scratch` | `[]float64` | none | Work space. | Large enough for the tapers. |

**Result:** `power` and the slices of `uncertainty` are filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `multitaper_u` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `ToneFrequency`

**In plain words:** Finds the frequency of one tone. The Rust function is `tone_frequency`.

**Call:** `spectralest.ToneFrequency(x, work)`; returns `(T, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]Complex[T]` | signal unit | Complex samples. | 4 or more; finite; not all zero. |
| `work` | `[]Complex[T]` | none | Work space. | len(x) or more. |

**Result:** The frequency in cycles per sample, from -0.5 to 0.5. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** `ExampleToneFrequency` in `go/example_test.go` makes 64 samples of a tone at 0.1234567 cycles per sample and prints `frequency = 0.1234567 cycles per sample`.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `ToneFrequencyU`

**In plain words:** Finds the frequency of one tone and its uncertainty. The Rust function is `tone_frequency_u`.

**Call:** `spectralest.ToneFrequencyU(x, stdDev, work)`; returns `(T, T, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]Complex[T]` | signal unit | Complex samples. | 4 or more; finite; not all zero. |
| `stdDev` | `[]Complex[T]` | signal unit | Standard uncertainty of the real and imaginary part of each sample. | Finite; not negative. |
| `work` | `[]Complex[T]` | none | Work space. | len(x) or more. |

**Result:** The frequency and its standard uncertainty, both in cycles per sample. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `tone_frequency_u` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `Naff`

**In plain words:** Finds the strongest frequencies. The Rust function is `naff`.

**Call:** `spectralest.Naff(x, count, out, work)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]Complex[T]` | signal unit | Complex samples. | 4 or more; finite. |
| `count` | `int` | none | How many frequencies to find. | 1 or more. |
| `out` | `[]T` | cycles per sample | Output. | Length: `count`. |
| `work` | `[]Complex[T]` | none | Work space. | len(x) or more. |

**Result:** `out` holds the frequencies. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `naff` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `NewPolar`

**In plain words:** Turns a complex value and its variance into amplitude and phase. The Rust function is `polar`.

**Call:** `spectralest.NewPolar(value, variance)`; returns `(Polar[T], error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | `Complex[T]` | signal unit | The complex value. | Finite; not zero within its uncertainty. |
| `variance` | `ComplexVariance[T]` | signal unit squared | `Re`, `Im` and `Covariance`. | Finite; a valid covariance. |

**Result:** A `Polar[T]` with `Amplitude`, `AmplitudeStdDev`, `Phase` (radians) and `PhaseStdDev`. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `polar` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `Stft`

**In plain words:** Makes the short-time Fourier transform. The Rust function is `stft`.

**Call:** `spectralest.Stft(x, window, hop, out, scratch)`; returns `(int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `window` | `[]T` | none | Window; its length is the frame length. | Finite. |
| `hop` | `int` | samples | Step between frames. | 1 or more. |
| `out` | `[]Complex[T]` | signal unit | Output frames, one after the other. | Large enough for all frames. |
| `scratch` | `[]Complex[T]` | none | Work space. | Frame length or more. |

**Result:** The number of frames; `out` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `stft` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `Istft`

**In plain words:** Goes back from frames to samples. The Rust function is `istft`.

**Call:** `spectralest.Istft(x, window, hop, out, scratch)`; returns `(int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]Complex[T]` | signal unit | Frames, one after the other. | Whole frames. |
| `window` | `[]T` | none | Window. | Finite. |
| `hop` | `int` | samples | Step between frames. | 1 or more. |
| `out` | `[]T` | signal unit | Output samples. | Large enough. |
| `scratch` | `[]Complex[T]` | none | Work space. | Frame length or more. |

**Result:** The number of samples that are covered; `out` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `istft` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `AnalyticSignal`

**In plain words:** Makes the complex analytic signal of a real signal. The Rust function is `analytic_signal`.

**Call:** `spectralest.AnalyticSignal(x, out, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `out` | `[]Complex[T]` | signal unit | Output. | Length: len(x). |
| `scratch` | `[]Complex[T]` | none | Work space. | len(x) or more. |

**Result:** `out` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `analytic_signal` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `StftU`

**In plain words:** Makes the STFT with the variance of each bin. The Rust function is `stft_u`.

**Call:** `spectralest.StftU(x, stdDev, window, hop, out, variance, scratch)`; returns `(int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty of each sample. | Finite; not negative. |
| `window` | `[]T` | none | Window. | Finite. |
| `hop` | `int` | samples | Step between frames. | 1 or more. |
| `out` | `[]Complex[T]` | signal unit | Output frames. | Large enough. |
| `variance` | `[]ComplexVariance[T]` | signal unit squared | Output; one for each bin. | Same length as `out`. |
| `scratch` | `[]Complex[T]` | none | Work space. | Frame length or more. |

**Result:** The number of frames; `out` and `variance` are filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `stft_u` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `AnalyticSignalU`

**In plain words:** Makes the analytic signal with the variance of each sample. The Rust function is `analytic_signal_u`.

**Call:** `spectralest.AnalyticSignalU(x, stdDev, out, variance, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty of each sample. | Finite; not negative. |
| `out` | `[]Complex[T]` | signal unit | Output. | Length: len(x). |
| `variance` | `[]ComplexVariance[T]` | signal unit squared | Output. | Length: len(x). |
| `scratch` | `[]Complex[T]` | none | Work space. | len(x) or more. |

**Result:** `out` and `variance` are filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `analytic_signal_u` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `NewLombScargle`

**In plain words:** Finds periods in samples taken at uneven times. The Rust function is `lomb_scargle`.

**Call:** `spectralest.NewLombScargle(t, y, stdDev, frequencies, options, power)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `[]T` | seconds | Sample times. | Finite. |
| `y` | `[]T` | signal unit | Sample values. | Finite; same length as `t`. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty of each value; one value is used for all samples. | Finite; above 0. |
| `frequencies` | `[]T` | hertz | Frequencies to test. | Finite; above 0. |
| `options` | `LombScargle` | none | `Terms` (1 to 4) and `FitMean`. | Terms 1 to 4. |
| `power` | `[]T` | none | Output; one value for each frequency. | Same length as `frequencies`. |

**Result:** `power` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** `ExampleNewLombScargle` in `go/example_test.go` uses 30 uneven samples and 6 frequencies. It prints `power(0.125) = 0.199987172` for the second frequency.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `FastScratchLen`

**In plain words:** Gives the work space size that `LombScargleFast` needs. The Rust function is `fast_scratch_len`.

**Call:** `spectralest.FastScratchLen(count, options)`; returns `(int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | `int` | samples | Number of samples. | 1 or more. |
| `options` | `LombScargle` | none | The model. | Terms 1 to 4. |

**Result:** The length of `scratch`, as an `int`. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `fast_scratch_len` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `LombScargleFast`

**In plain words:** Gives a fast approximation of `NewLombScargle`. The Rust function is `lomb_scargle_fast`.

**Call:** `spectralest.LombScargleFast(t, y, stdDev, frequencies, options, power, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `[]T` | seconds | Sample times. | Finite. |
| `y` | `[]T` | signal unit | Sample values. | Finite. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty. | Finite; above 0. |
| `frequencies` | `[]T` | hertz | Frequencies to test. | Evenly spaced. |
| `options` | `LombScargle` | none | The model. | Terms 1 to 4. |
| `power` | `[]T` | none | Output. | Same length as `frequencies`. |
| `scratch` | `[]float64` | none | Work space. | `FastScratchLen` or more. |

**Result:** `power` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `lomb_scargle_fast` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `LombScargleU`

**In plain words:** Gives `NewLombScargle` with its uncertainty. The Rust function is `lomb_scargle_u`.

**Call:** `spectralest.LombScargleU(t, y, stdDev, frequencies, options, power, uncertainty)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `[]T` | seconds | Sample times. | Finite. |
| `y` | `[]T` | signal unit | Sample values. | Finite. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty. | Finite; above 0. |
| `frequencies` | `[]T` | hertz | Frequencies to test. | Finite; above 0. |
| `options` | `LombScargle` | none | The model. | Terms 1 to 4. |
| `power` | `[]T` | none | Output. | Same length as `frequencies`. |
| `uncertainty` | `LombScargleUncertainty[T]` | none | Output slices `StdDev` and `Bias`. | Same length as `frequencies`. |

**Result:** `power` and the slices of `uncertainty` are filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `lomb_scargle_u` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `FalseAlarmProbability`

**In plain words:** Gives the chance that noise makes a peak this high. The Rust function is `false_alarm_probability`.

**Call:** `spectralest.FalseAlarmProbability(power, samples, options)`; returns `(T, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `T` | none | Peak height. | Finite. |
| `samples` | `int` | samples | Number of samples. | More than the number of model terms. |
| `options` | `LombScargle` | none | The model. | Terms 1 to 4. |

**Result:** The probability, from 0 to 1, as a `T`. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `false_alarm_probability` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `ComputeWelch`

**In plain words:** Estimates the one-sided power by Welch averaging. The Rust function is `welch`.

**Call:** `spectralest.ComputeWelch(x, rate, window, options, power, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite; at least one window long. |
| `rate` | `T` | samples per second | Sample rate. | Finite; above 0. |
| `window` | `[]T` | none | Window; its length is the segment length. | Finite. |
| `options` | `WelchOptions` | none | `Overlap`, `Detrend`, `Scaling`. | Overlap below the window length. |
| `power` | `[]T` | signal unit squared per hertz (density) or signal unit squared (spectrum) | Output. | Length: len(window)/2+1. |
| `scratch` | `[]T` | none | Work space. | See the doc comment. |

**Result:** `power` is filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** `ExampleComputeWelch` in `go/example_test.go` uses 16 samples, a Hann window of 16 points and a rate of 8 hertz. It prints `density[0] = 0.05778712005`.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### `WelchU`

**In plain words:** Gives `ComputeWelch` with its uncertainty. The Rust function is `welch_u`.

**Call:** `spectralest.WelchU(x, stdDev, rate, window, options, power, uncertainty, scratch)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `[]T` | signal unit | Samples. | Finite. |
| `stdDev` | `[]T` | signal unit | Standard uncertainty of each sample. | Finite; not negative. |
| `rate` | `T` | samples per second | Sample rate. | Finite; above 0. |
| `window` | `[]T` | none | Window. | Finite. |
| `options` | `WelchOptions` | none | `Overlap`, `Detrend`, `Scaling`. | Overlap below the window length. |
| `power` | `[]T` | as `ComputeWelch` | Output. | Length: len(window)/2+1. |
| `uncertainty` | `WelchUncertainty[T]` | as power | Output slices. | Length: len(window)/2+1. |
| `scratch` | `[]T` | none | Work space. | See the doc comment. |

**Result:** `power` and the slices of `uncertainty` are filled. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `welch_u` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

### Two signals: `CrossSpectrum`, `Coherence`, `TransferH1`, `TransferH2`, `Periodogram`

**In plain words:** These find what two signals share. `CrossSpectrum` gives the shared power and the phase. `Coherence` says from 0 to 1 how fixed the link is. `TransferH1` and `TransferH2` give the gain and phase of a system with input `x` and output `y`. `Periodogram` gives the power of one short record with no averaging. The Rust functions are `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2` and `periodogram`.

**Call:**

- `spectralest.CrossSpectrum(x, y, rate, window, options, out, scratch)`; returns `(int, error)`.
- `spectralest.Coherence(x, y, rate, window, options, out, scratch)`; returns `(int, error)`.
- `spectralest.TransferH1(...)` and `spectralest.TransferH2(...)`: the same arguments as `CrossSpectrum`.
- `spectralest.Periodogram(x, rate, window, scaling, detrend, power, scratch)`; returns `error`.
- `spectralest.CrossSpectrumScratchLen[T](n)`; returns `(int, bool)`.

**Inputs:** `x` and `y` have the same length, at least one window. `rate` is in hertz. `out` has `n/2 + 1` places (`Complex[T]`, or `T` for `Coherence`). `scratch` has `CrossSpectrumScratchLen` places (`2n` for `float64`, `6n` for `float32`); `Periodogram` needs `n` more. `x` is conjugated: a `y` that is `x` delayed by `d` samples has the phase `-2 pi k d / n`.

**Result:** The number of segments. A bin with zero power gives 0 in `Coherence`, `TransferH1` and `TransferH2`.

**Errors:** The errors of `ComputeWelch`. A `y` of another length gives `*LengthError` that names `y`; a `y` that is not finite gives `*InvalidInputError` that names `y`. `Coherence` with one segment gives `*InvalidInputError` that names `x`. `Periodogram` with `len(x)` unlike `len(window)` names `x`.

**Example:** `TestCrossSpectrumExample` in `go/cross_test.go` gives `x` as 4 ones, `y` as 4 twos, rate 2, a window of 4 ones and no detrend. It returns 1 segment and `out[0].Re = 4`.

**Method:** The functions follow the steps of the Rust functions in `src/cross.rs`. Tests replay `tests/fixtures/cross.tsv` with the tolerance of the Rust test.

### Light curves and the damped random walk

**In plain words:** These functions work on a light curve: samples `y` at uneven times `t`, with a noise `stdDev` for each sample. `StructureFunction` measures how much the curve changes over a lag. `InterpolatedCrossCorrelation` and `DiscreteCorrelation` compare two curves for each lag. `ExcessVarianceOf` gives the variance above the noise. `CorrelationIntervalOf` gives the errors of a correlation. The damped random walk functions give the covariance, structure function and power of the walk (`DrwCovariance`, `DrwStructureFunction`, `DrwPower`, each with a `U` form), `BendingPowerLaw` and `BrokenPowerLaw`, the likelihood of a curve (`DrwLogLikelihood`), the best mean (`DrwFitMean`) and a simulated curve (`DrwSimulate`). `DrwFromDrivingAmplitude` and `DrwFromSfInfinity` build a `DampedRandomWalk{StdDev, Tau}`. The Rust functions have the names in `src/lightcurve.rs` and `src/drw.rs`.

**Call:** The plain call comes first, for example `spectralest.DrwCovariance(lag, walk)`, which returns `(T, error)`. `StructureFunction(t, y, stdDev, lagEdges, estimator, squared, pairs, work)` writes one value for each lag bin; `work` has `3` places for each bin (`2` for `DiscreteCorrelation`). `InterpolatedCrossCorrelation` takes the mode `InterpolateFirst`, `InterpolateSecond` or `InterpolateBoth`. A `U` form gives the value and its uncertainty. `ExcessVarianceOf` returns the struct `ExcessVariance[T]`; its fractional fields are valid when `HasFractional` is true.

**Inputs:** Times and lags have one unit. `stdDev` has one value or one for each sample. `lagEdges` increase strictly. The walk needs `StdDev > 0` and `Tau > 0`.

**Result:** Floating-point numbers, in the unit of `y`, squared for the structure function. A bin with no pair gives 0.

**Errors:** `*InvalidInputError` names the argument that breaks a rule. `*LengthError` names a slice of the wrong length. `*OverflowError` means a likelihood step is not finite.

**Example:** `TestLightCurveIdentitiesAndInvalidInput` in `go/drw_test.go` gives the ramp `y = t` at the times 0, 1, 2, 3 with the bins `[0.5, 1.5)` and `[1.5, 3.5)`. `StructureFunction` returns the squares 1 and 17/3. It also gives the excess variance of 1 and 3 (variance 2, normalized 1/2) and one invalid input for each function. Tests replay `tests/fixtures/drw.tsv` with the tolerance of the Rust test.

**Method:** The functions follow the Rust code step by step and compute in `float64`.

### `NewCosineWindow`

**In plain words:** Makes a cosine-sum window. The Rust function is `cosine_window`.

**Call:** `spectralest.NewCosineWindow(window, symmetry, out)`; returns `error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | `CosineWindow` | none | The kind: for example `CosineWindowHann`. | A defined kind. |
| `symmetry` | `Symmetry` | none | `SymmetrySymmetric` or `SymmetryPeriodic`. | Two values. |
| `out` | `[]T` | none | Output; its length is the window length. | 1 or more points. |

**Result:** `out` holds the window. The error is `nil` on success.

**Errors:** `*InvalidInputError` when a value is out of range (its `Name` says which argument); `*LengthError` when a slice has the wrong length; `*OverflowError` when a result does not fit. Fix: change the argument that the error names. On an input error the output is not changed.

**Example:** Call it as the call line shows. The test files `go/*_test.go` replay the fixture rows of `cosine_window` with real data.

**Method:** The function follows the steps of the Rust function. Its doc comment names the rule.

## Errors

Each error is a pointer to a type. Each type matches one sentinel with `errors.Is`. Read the details with `errors.As`.

| Sentinel | Type | Rust variant | Text (the Rust `Display`) | Cause |
| --- | --- | --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` (`Name`, `Reason`) | `InvalidInput` | `<Name>: <Reason>` | A value is out of range. |
| `ErrLength` | `*LengthError` (`Name`, `Expected`, `Found`) | `Length` | `<Name>: length <Found>, expected <Expected>` | A slice has the wrong length. |
| `ErrOverflow` | `*OverflowError` (`Function`) | `Overflow` | `<Function>: the value does not fit` | A result does not fit in its type. |
| `ErrWrite` | `*WriteError` | `Write` | `the writer reported an error` | A writer that you gave reported an error. |

## Number types

Every function is generic over `Float`: `float32` or `float64`. Go computes the `float32` results in `float64` and rounds them. Some work slices are always `float64` (`Dpss`, `Multitaper` and `LombScargleFast` scratch).

## Accuracy

The Go functions take the steps of the Rust code. But the functions of the Go `math` package are not the libm algorithms. So a Go result can differ from the Rust result in the last bits. The Go results are **not bit-identical** to the Rust results.
The Go tests hold every result within the tolerance of each fixture row, the same bounds as the Rust tests.
A product that feeds a sum is written `T(x*y) + z`. So no processor architecture fuses it into an FMA (fused multiply-add) and changes the rounding.

## cgo package

The optional package `spectralestcgo` calls the Rust code itself through the C library of `capi/`.
Use it when you need the exact Rust results. Its import path is `ricemath.com/spectral-est/cgo`.
It needs cgo (`CGO_ENABLED=1` and a C compiler). With `CGO_ENABLED=0` only its package comment is built.
The status of this part of the Go library is done.

Build the static library first. Run this command in the root of the repository:

```text
cargo build --release -p ricemath-spectral-est-capi
```

The package links `target/release/libricemath_spectral_est_capi.a`. It has the names and the arguments of the functions of package `spectralest`. The `float32` forms end in `F32`, for example `KaiserF32`. The package gives the types `spectralest.Complex`, `spectralest.WelchOptions` and the others from the pure Go package. Its errors are the error types of package `spectralest`. A `LengthError` from the C library has its `Name` and no sizes, because the error record of the C library has no sizes.
`NewWelch` and `NewWelchF32` keep the samples of the stream, because the C library keeps no state. Each `Push` replays the history, so its cost grows with the samples so far.
A Rust function without a C function stays in the pure Go package only: the `Complex` methods and the `Float` helpers.

The test `go/cgo/spectralestcgo_test.go` checks that the cgo and the pure Go functions agree on every row of `tests/fixtures/values.tsv`. The two results differ by at most twice the tolerance of the row. With `float32` all 160 rows have equal bits. With `float64` 89 of 160 rows have equal bits.

One run of `go test -bench . -benchtime 2s ./cgo/` on an Intel Xeon E5-2699 v4 gave these times:

| Benchmark | Pure Go (ns/op) | cgo (ns/op) |
| --- | --- | --- |
| `ComputeWelch`, first good row of `welch` | 16982 | 17935 |
| `Kaiser`, first good row of `kaiser` | 96 | 670 |

Each cgo call copies its buffers and crosses the C boundary. So a small input costs more than in pure Go, and a large input costs about the same.
Choose the pure Go package for most programs: it needs no C compiler and no Rust build, and it builds for every target. Choose the cgo package when you need the exact Rust results and you can build the static library.

## Release notes

Version 0.1.0.

## Help

Open an issue in the repository. Give the call, the error text and your Go version.

## Technical notes

- Tests: `go test` replays the fixture files of `tests/fixtures/` against the Go functions. `go/docs_test.go` checks this page against `go/example_test.go`.
- Steps of `tools/gate.sh` for Go: `gofumpt`, `goimports`, `go vet`, `staticcheck`, `golangci-lint` with `go/.golangci.yml`, and `go test -race`.
- Cross builds: linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.
- A lint exception is written as `//nolint:<linter> // reason`.

Written by [justanyone.com](https://justanyone.com).

<!-- user-page -->

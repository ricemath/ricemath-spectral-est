# SpectralEst for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)


SpectralEst tells you which frequencies are in a signal and how much power each one has.
It works on evenly timed and on unevenly timed samples, and it can say how sure it is of each answer.
The Perl module `Math::RiceMath::SpectralEst` calls the C library. The C library does all the math.
See [the plain-words guide](pages/functions.md) for the ideas behind each function.

## Install

The module is not on CPAN. Build it from the source folder.

1. Install `FFI::Platypus` (version 2.00 or later). Tests also need `Test2::V0`.
2. Build the C library: `cargo build --release -p ricemath-spectral-est-capi`.
3. Set `RICEMATH_SPECTRAL_EST_LIB` to the path of the library file. If you do not set it, the module looks in `target/release`.
4. Use `perl -Iperl/lib your_script.pl`, or in `perl/` run `perl Makefile.PL && make && make test`.

## Quick start

Copy this script. Run it from the repository root. It also shows how to catch an error.

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::SpectralEst qw(kaiser coherent_gain noise_bandwidth polar stft);

# A constant window has an exact gain and noise bandwidth.
my @window = (2) x 4;
printf "coherent_gain: %.1f\n",   coherent_gain( \@window );
printf "noise_bandwidth: %.1f\n", noise_bandwidth( \@window );

# A Kaiser window with beta 0 is rectangular.
my @taper = (0) x 5;
kaiser( 0, \@taper );
print 'kaiser: ', join( q{ }, map { sprintf '%.1f', $_ } @taper ), "\n";

# Amplitude of 3 + 4i with no variance.
my $p = polar( { re => 3, im => 4 }, { re => 0, im => 0, covariance => 0 } );
printf "polar amplitude: %.1f\n", $p->{amplitude};

# STFT of four samples with a two-sample window and hop 2.
my @x      = ( 1, 0, 1, 0 );
my @out    = ( { re => 0, im => 0 } ) x 4;
my @scr    = ( { re => 0, im => 0 } ) x 4;
my $frames = stft( \@x, [ 1, 1 ], 2, \@out, \@scr );
print "stft frames: $frames\n";

# An empty output array is an error. The error object has a class and a status.
my $ok  = eval { kaiser( 5, [] ); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa('Math::RiceMath::SpectralEst::Error') ) {
    printf "error: %s (status %d)\n", ref($err) =~ s/.*:://xmsr, $err->status;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
coherent_gain: 2.0
noise_bandwidth: 1.0
kaiser: 1.0 1.0 1.0 1.0 1.0
polar amplitude: 5.0
stft frames: 2
error: Length (status 2)
```

An error is an object. It has the methods `status`, `kind`, `kind_name`, `field` and `reason`.

## Functions

Each function has a single-precision twin with the suffix `_f32` (for example `kaiser_f32`).
The twin takes the same arguments. An input array is an array reference of numbers.
A complex number is a hash reference with `re` and `im`. An output array reference is filled in place on success.

| Function | What it does |
| --- | --- |
| [`kaiser`](#kaiser) | Fills an array with a Kaiser window. |
| [`coherent_gain`](#coherent_gain) | Gives the mean of a window. |
| [`noise_bandwidth`](#noise_bandwidth) | Gives the equivalent noise bandwidth of a window, in bins. |
| [`dpss`](#dpss) | Makes Slepian tapers and their concentration ratios. |
| [`multitaper`](#multitaper) | Estimates the power density with equal taper weights. |
| [`multitaper_adaptive`](#multitaper_adaptive) | Estimates the power density with adaptive taper weights. |
| [`multitaper_f_test`](#multitaper_f_test) | Tests each frequency for a pure tone. |
| [`multitaper_u`](#multitaper_u) | Estimates the power density and its uncertainty. |
| [`tone_frequency`](#tone_frequency) | Finds the frequency of one tone. |
| [`tone_frequency_u`](#tone_frequency_u) | Finds the frequency of one tone and its uncertainty. |
| [`naff`](#naff) | Finds the strongest frequencies. |
| [`polar`](#polar) | Turns a complex value and its variance into amplitude and phase. |
| [`stft`](#stft) | Makes the short-time Fourier transform. |
| [`istft`](#istft) | Goes back from frames to samples. |
| [`analytic_signal`](#analytic_signal) | Makes the complex analytic signal of a real signal. |
| [`stft_u`](#stft_u) | Makes the STFT with the variance of each bin. |
| [`analytic_signal_u`](#analytic_signal_u) | Makes the analytic signal with the variance of each sample. |
| [`lomb_scargle`](#lomb_scargle) | Finds periods in samples taken at uneven times. |
| [`fast_scratch_len`](#fast_scratch_len) | Gives the work space size that `lomb_scargle_fast` needs. |
| [`lomb_scargle_fast`](#lomb_scargle_fast) | Gives a fast approximation of `lomb_scargle`. |
| [`lomb_scargle_u`](#lomb_scargle_u) | Gives `lomb_scargle` with its uncertainty. |
| [`false_alarm_probability`](#false_alarm_probability) | Gives the chance that noise makes a peak this high. |
| [`welch`](#welch) | Estimates the one-sided power by Welch averaging. |
| [`welch_u`](#welch_u) | Gives `welch` with its uncertainty. |
| [`cosine_window`](#cosine_window) | Makes a cosine-sum window. |
| [`periodogram`](#periodogram) | Gives the power of one record. |
| [`cross_spectrum`](#cross_spectrum) | Gives the complex cross spectrum of two signals. |
| [`coherence`](#coherence) | Gives the magnitude-squared coherence of two signals. |
| [`transfer_h1`](#transfer_h1) | Gives the H1 transfer function of two signals. |
| [`transfer_h2`](#transfer_h2) | Gives the H2 transfer function of two signals. |
| [`cross_spectrum_scratch_len`](#cross_spectrum_scratch_len) | Gives the work space size that the cross spectrum functions need. |
| [`welch_new`](#welch_new) | Starts a Welch average that takes its samples in blocks. |
| [`welch_push`](#welch_push) | Adds a block of samples to a Welch stream. |
| [`welch_finish`](#welch_finish) | Ends a Welch stream and gives the mean power. |
| [`excess_variance`](#excess_variance) | Gives the variance of a light curve beyond the measurement noise. |
| [`structure_function`](#structure_function) | Gives the noise-corrected structure function in lag bins. |
| [`interpolated_cross_correlation`](#interpolated_cross_correlation) | Gives the cross-correlation of two light curves at given lags. |
| [`discrete_correlation`](#discrete_correlation) | Gives the discrete correlation function of two light curves, with its error. |
| [`correlation_interval`](#correlation_interval) | Gives a confidence interval of a correlation coefficient. |
| [`drw_covariance`](#drw_covariance) | Gives the damped random walk covariance. |
| [`drw_structure_function`](#drw_structure_function) | Gives the damped random walk structure function. |
| [`drw_power`](#drw_power) | Gives the damped random walk power spectrum. |
| [`drw_covariance_u`](#drw_covariance_u) | Gives the damped random walk covariance with its uncertainty. |
| [`drw_structure_function_u`](#drw_structure_function_u) | Gives the damped random walk structure function with its uncertainty. |
| [`drw_power_u`](#drw_power_u) | Gives the damped random walk power with its uncertainty. |
| [`bending_power_law`](#bending_power_law) | Gives a bending power law spectrum. |
| [`broken_power_law`](#broken_power_law) | Gives a broken power law spectrum. |
| [`drw_from_driving_amplitude`](#drw_from_driving_amplitude) | Gives the damped random walk standard deviation and variance from the driving amplitude. |
| [`drw_from_sf_infinity`](#drw_from_sf_infinity) | Gives the damped random walk parameters from the structure function at infinity. |
| [`drw_log_likelihood`](#drw_log_likelihood) | Gives the damped random walk log likelihood of a light curve. |
| [`drw_fit_mean`](#drw_fit_mean) | Gives the best mean of a damped random walk light curve and its uncertainty. |
| [`drw_simulate`](#drw_simulate) | Makes a damped random walk light curve for a given seed. |

### `kaiser`

**In plain words:** Fills an array with a Kaiser window.

**Call:** `kaiser($beta, \@out)`. The single-precision twin is `kaiser_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | number | none | Shape; 0 gives a flat window. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Output; its length is the window length. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. `@out` holds the window.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:**

```perl
use Math::RiceMath::SpectralEst qw(kaiser);
my @w = (0) x 3;
kaiser( 0, \@w );
print "@w\n";
```

Printed output:

```text
1 1 1
```

**Method:** The C library does the work; this function checks the arguments and calls it.

### `coherent_gain`

**In plain words:** Gives the mean of a window.

**Call:** `coherent_gain(\@window)`. The single-precision twin is `coherent_gain_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | array ref | none | Window values. | Finite numbers; lengths must fit the C library. |

**Result:** The mean, a number.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:**

```perl
use Math::RiceMath::SpectralEst qw(coherent_gain);
my $g = coherent_gain( [ (2) x 4 ] );
print "$g\n";
```

Printed output:

```text
2
```

**Method:** The C library does the work; this function checks the arguments and calls it.

### `noise_bandwidth`

**In plain words:** Gives the equivalent noise bandwidth of a window, in bins.

**Call:** `noise_bandwidth(\@window)`. The single-precision twin is `noise_bandwidth_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | array ref | none | Window values. | Finite numbers; lengths must fit the C library. |

**Result:** The bandwidth, a number.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:**

```perl
use Math::RiceMath::SpectralEst qw(noise_bandwidth);
my $b = noise_bandwidth( [ (2) x 4 ] );
print "$b\n";
```

Printed output:

```text
1
```

**Method:** The C library does the work; this function checks the arguments and calls it.

### `dpss`

**In plain words:** Makes Slepian tapers and their concentration ratios.

**Call:** `dpss($half_bandwidth, $count, \@out, \@ratios, \@work)`. The single-precision twin is `dpss_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `half_bandwidth` | number | none | Time-half-bandwidth product. | Finite numbers; lengths must fit the C library. |
| `count` | integer | none | Number of tapers. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Taper output. | Finite numbers; lengths must fit the C library. |
| `ratios` | array ref | none | Ratio output. | Finite numbers; lengths must fit the C library. |
| `work` | array ref | none | Work space of doubles. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@out` and `@ratios`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `multitaper`

**In plain words:** Estimates the power density with equal taper weights.

**Call:** `multitaper(\@x, $rate, $tapers, \@power, \@scratch)`. The single-precision twin is `multitaper_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `rate` | number | none | Sample rate. | Finite numbers; lengths must fit the C library. |
| `tapers` | hash ref | none | `{ half_bandwidth => $nw, count => $k }`. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space of doubles. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `multitaper_adaptive`

**In plain words:** Estimates the power density with adaptive taper weights.

**Call:** `multitaper_adaptive(\@x, $rate, $tapers, \@power, \@scratch)`. The single-precision twin is `multitaper_adaptive_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `rate` | number | none | Sample rate. | Finite numbers; lengths must fit the C library. |
| `tapers` | hash ref | none | As for `multitaper`. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space of doubles. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `multitaper_f_test`

**In plain words:** Tests each frequency for a pure tone.

**Call:** `multitaper_f_test(\@x, $rate, $tapers, \@f, \@scratch)`. The single-precision twin is `multitaper_f_test_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `rate` | number | none | Sample rate. | Finite numbers; lengths must fit the C library. |
| `tapers` | hash ref | none | As for `multitaper`. | Finite numbers; lengths must fit the C library. |
| `f` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space of doubles. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@f` with the F statistic.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `multitaper_u`

**In plain words:** Estimates the power density and its uncertainty.

**Call:** `multitaper_u(\@x, \@std_dev, $rate, $tapers, $weighting, \@power, $uncertainty, \@scratch)`. The single-precision twin is `multitaper_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviation of each sample. | Finite numbers; lengths must fit the C library. |
| `rate` | number | none | Sample rate. | Finite numbers; lengths must fit the C library. |
| `tapers` | hash ref | none | As for `multitaper`. | Finite numbers; lengths must fit the C library. |
| `weighting` | integer | none | 0 equal, 1 adaptive. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `uncertainty` | hash ref | none | Gets the array refs `std_dev`, `bias`, `degrees_of_freedom`. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space of doubles. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power` and `$uncertainty`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `tone_frequency`

**In plain words:** Finds the frequency of one tone.

**Call:** `tone_frequency(\@x, \@work)`. The single-precision twin is `tone_frequency_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Complex samples (`{ re, im }`). | Finite numbers; lengths must fit the C library. |
| `work` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** The frequency in cycles per sample.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `tone_frequency_u`

**In plain words:** Finds the frequency of one tone and its uncertainty.

**Call:** `tone_frequency_u(\@x, \@std_dev, \@work)`. The single-precision twin is `tone_frequency_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Complex samples. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Complex standard deviations. | Finite numbers; lengths must fit the C library. |
| `work` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** A hash ref `{ frequency, std_dev }`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `naff`

**In plain words:** Finds the strongest frequencies.

**Call:** `naff(\@x, $count, \@out, \@work)`. The single-precision twin is `naff_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Complex samples. | Finite numbers; lengths must fit the C library. |
| `count` | integer | none | Number of frequencies. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `work` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@out`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `polar`

**In plain words:** Turns a complex value and its variance into amplitude and phase.

**Call:** `polar($value, $variance)`. The single-precision twin is `polar_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | hash ref | none | `{ re, im }`. | Finite numbers; lengths must fit the C library. |
| `variance` | hash ref | none | `{ re, im, covariance }`. | Finite numbers; lengths must fit the C library. |

**Result:** A hash ref `{ amplitude, amplitude_std_dev, phase, phase_std_dev }`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:**

```perl
use Math::RiceMath::SpectralEst qw(polar);
my $p = polar( { re => 3, im => 4 }, { re => 0, im => 0, covariance => 0 } );
print "$p->{amplitude}\n";
```

Printed output:

```text
5
```

**Method:** The C library does the work; this function checks the arguments and calls it.

### `stft`

**In plain words:** Makes the short-time Fourier transform.

**Call:** `stft(\@x, \@window, $hop, \@out, \@scratch)`. The single-precision twin is `stft_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `window` | array ref | none | Window. | Finite numbers; lengths must fit the C library. |
| `hop` | integer | none | Step between frames, in samples. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Complex output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** The number of frames.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `istft`

**In plain words:** Goes back from frames to samples.

**Call:** `istft(\@frames, \@window, $hop, \@out, \@scratch)`. The single-precision twin is `istft_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frames` | array ref | none | Complex frames. | Finite numbers; lengths must fit the C library. |
| `window` | array ref | none | Window. | Finite numbers; lengths must fit the C library. |
| `hop` | integer | none | Step between frames. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Real output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** The number of samples covered.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `analytic_signal`

**In plain words:** Makes the complex analytic signal of a real signal.

**Call:** `analytic_signal(\@x, \@out, \@scratch)`. The single-precision twin is `analytic_signal_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Real samples. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Complex output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@out`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `stft_u`

**In plain words:** Makes the STFT with the variance of each bin.

**Call:** `stft_u(\@x, \@std_dev, \@window, $hop, \@out, \@variance, \@scratch)`. The single-precision twin is `stft_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviations. | Finite numbers; lengths must fit the C library. |
| `window` | array ref | none | Window. | Finite numbers; lengths must fit the C library. |
| `hop` | integer | none | Step. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Complex output. | Finite numbers; lengths must fit the C library. |
| `variance` | array ref | none | Output hash refs `{ re, im, covariance }`. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** The number of frames.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `analytic_signal_u`

**In plain words:** Makes the analytic signal with the variance of each sample.

**Call:** `analytic_signal_u(\@x, \@std_dev, \@out, \@variance, \@scratch)`. The single-precision twin is `analytic_signal_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Real samples. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviations. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Complex output. | Finite numbers; lengths must fit the C library. |
| `variance` | array ref | none | Output variances. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Complex work space. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@out` and `@variance`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `lomb_scargle`

**In plain words:** Finds periods in samples taken at uneven times.

**Call:** `lomb_scargle(\@t, \@y, \@std_dev, \@frequencies, $options, \@power)`. The single-precision twin is `lomb_scargle_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | array ref | none | Times. | Finite numbers; lengths must fit the C library. |
| `y` | array ref | none | Values. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviations. | Finite numbers; lengths must fit the C library. |
| `frequencies` | array ref | none | Frequencies to test. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | `{ terms => $n, fit_mean => 0 or 1 }`. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `fast_scratch_len`

**In plain words:** Gives the work space size that `lomb_scargle_fast` needs.

**Call:** `fast_scratch_len($count, $options)`. The single-precision twin is `fast_scratch_len_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | integer | none | Number of samples. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | As for `lomb_scargle`. | Finite numbers; lengths must fit the C library. |

**Result:** The number of doubles.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `lomb_scargle_fast`

**In plain words:** Gives a fast approximation of `lomb_scargle`.

**Call:** `lomb_scargle_fast(\@t, \@y, \@std_dev, \@frequencies, $options, \@power, \@scratch)`. The single-precision twin is `lomb_scargle_fast_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | array ref | none | Times. | Finite numbers; lengths must fit the C library. |
| `y` | array ref | none | Values. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviations. | Finite numbers; lengths must fit the C library. |
| `frequencies` | array ref | none | Frequencies. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | As for `lomb_scargle`. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space of doubles. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `lomb_scargle_u`

**In plain words:** Gives `lomb_scargle` with its uncertainty.

**Call:** `lomb_scargle_u(\@t, \@y, \@std_dev, \@frequencies, $options, \@power, $uncertainty)`. The single-precision twin is `lomb_scargle_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | array ref | none | Times. | Finite numbers; lengths must fit the C library. |
| `y` | array ref | none | Values. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviations. | Finite numbers; lengths must fit the C library. |
| `frequencies` | array ref | none | Frequencies. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | As for `lomb_scargle`. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `uncertainty` | hash ref | none | Gets the array refs `std_dev` and `bias`. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power` and `$uncertainty`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `false_alarm_probability`

**In plain words:** Gives the chance that noise makes a peak this high.

**Call:** `false_alarm_probability($power, $samples, $options)`. The single-precision twin is `false_alarm_probability_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | number | none | Peak power. | Finite numbers; lengths must fit the C library. |
| `samples` | integer | none | Number of samples. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | As for `lomb_scargle`. | Finite numbers; lengths must fit the C library. |

**Result:** The probability, a number.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `welch`

**In plain words:** Estimates the one-sided power by Welch averaging.

**Call:** `welch(\@x, $rate, \@window, $options, \@power, \@scratch)`. The single-precision twin is `welch_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `rate` | number | none | Sample rate. | Finite numbers; lengths must fit the C library. |
| `window` | array ref | none | Window. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | `{ overlap => $n, detrend => 0 or 1, scaling => 0 or 1 }`. Scaling 0 is density, 1 is spectrum. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `welch_u`

**In plain words:** Gives `welch` with its uncertainty.

**Call:** `welch_u(\@x, \@std_dev, $rate, \@window, $options, \@power, $uncertainty, \@scratch)`. The single-precision twin is `welch_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | none | Samples. | Finite numbers; lengths must fit the C library. |
| `std_dev` | array ref | none | Standard deviations. | Finite numbers; lengths must fit the C library. |
| `rate` | number | none | Sample rate. | Finite numbers; lengths must fit the C library. |
| `window` | array ref | none | Window. | Finite numbers; lengths must fit the C library. |
| `options` | hash ref | none | As for `welch`. | Finite numbers; lengths must fit the C library. |
| `power` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |
| `uncertainty` | hash ref | none | Gets `std_dev`, `bias`, `degrees_of_freedom`. | Finite numbers; lengths must fit the C library. |
| `scratch` | array ref | none | Work space. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@power` and `$uncertainty`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `cosine_window`

**In plain words:** Makes a cosine-sum window.

**Call:** `cosine_window($window, $symmetry, \@out)`. The single-precision twin is `cosine_window_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | integer | none | Index of the window kind. | Finite numbers; lengths must fit the C library. |
| `symmetry` | integer | none | 0 symmetric, 1 periodic. | Finite numbers; lengths must fit the C library. |
| `out` | array ref | none | Output. | Finite numbers; lengths must fit the C library. |

**Result:** Returns 1. Fills `@out`.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The checked script in [Quick start](#quick-start) shows a full call with real data.

**Method:** The C library does the work; this function checks the arguments and calls it.


## Errors

When the C library returns a status that is not zero, the function throws an object.
Its class is under `Math::RiceMath::SpectralEst::Error`.

| Class | C status | Cause |
| --- | --- | --- |
| `InvalidInput` | 1 | A value is out of range. |
| `Length` | 2 | An array has the wrong length. |
| `Overflow` | 3 | A size is too large. |
| `NullPointer` | 4 | A required value is missing. |
| `Internal` | 5 | The library found a fault. |
| `LibraryNotFound` | none | The C library file was not found. |

A call with the wrong number of arguments croaks. Catch an error with `eval` and test it with `->isa`.

## Number types

Perl numbers go to the C library as `double`. The `_f32` twins use `float`.
`dpss`, `multitaper` scratch and `lomb_scargle_fast` scratch are always doubles.

## Accuracy

The results equal the results of the Rust core bit for bit. The test `perl/t/10-replay.t` checks every fixture row.

### `periodogram`

**In plain words:** Gives the power of one record.

**Call:** `periodogram(\@x, $rate, \@window, $detrend, $scaling, \@out, \@scratch)`. The single-precision twin is `periodogram_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** Fills `@out` with the Welch power of one segment. `@x` has the length of the window. Returns 1.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `cross_spectrum`

**In plain words:** Gives the complex cross spectrum of two signals.

**Call:** `cross_spectrum(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)`. The single-precision twin is `cross_spectrum_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** Fills `@out` with `mean(conj(X) * Y)` as hash references with `re` and `im`. Returns the segment count.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `coherence`

**In plain words:** Gives the magnitude-squared coherence of two signals.

**Call:** `coherence(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)`. The single-precision twin is `coherence_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** Fills `@out` with values from 0 to 1. Returns the segment count.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `transfer_h1`

**In plain words:** Gives the H1 transfer function of two signals.

**Call:** `transfer_h1(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)`. The single-precision twin is `transfer_h1_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** Fills `@out` with complex values. Returns the segment count.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `transfer_h2`

**In plain words:** Gives the H2 transfer function of two signals.

**Call:** `transfer_h2(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)`. The single-precision twin is `transfer_h2_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** Fills `@out` with complex values. Returns the segment count.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `cross_spectrum_scratch_len`

**In plain words:** Gives the work space size that the cross spectrum functions need.

**Call:** `cross_spectrum_scratch_len($n)`. The single-precision twin is `cross_spectrum_scratch_len_f32`.

**Inputs:** `$n` is the window length, a whole number.

**Result:** Returns the number of scratch entries.

**Errors:** `Math::RiceMath::SpectralEst::Error::InvalidInput` when `$n` is out of range.

**Example:** `my $size = cross_spectrum_scratch_len(8);`

**Method:** The C library does the work; this function checks the arguments and calls it.

### `welch_new`

**In plain words:** Starts a Welch average that takes its samples in blocks.

**Call:** `welch_new($rate, $options, \@window, \@x, \@archive, \@used, \@power, \@scratch)`. The single-precision twin is `welch_new_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** Use the same settings and buffers for all calls of one stream. `@x` is empty and `@used` is `[0]`. `@scratch` has 8 times the window length. Returns 0.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `welch_push`

**In plain words:** Adds a block of samples to a Welch stream.

**Call:** `welch_push($rate, $options, \@window, \@x, \@archive, \@used, \@power, \@scratch)`. The single-precision twin is `welch_push_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** `@x` is the new block. `@archive` holds the samples before the block, then the block. `@used` has the number of samples before the block. `@power` gets the sums that are not yet normalized. Returns 0.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `welch_finish`

**In plain words:** Ends a Welch stream and gives the mean power.

**Call:** `welch_finish($rate, $options, \@window, \@x, \@archive, \@used, \@power, \@scratch)`. The single-precision twin is `welch_finish_f32`.

**Inputs:** The same kinds as `welch`: array references of numbers, `$rate`, and `$options` with `overlap`, `detrend` and `scaling`.

**Result:** `@x` is empty. `@archive` holds all samples and `@used` their number. `@power` gets the mean power. Returns the segment count.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** `perl/t/31-cross.t` calls it with the rows of `tests/fixtures/cross.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `excess_variance`

**In plain words:** Gives the variance of a light curve beyond the measurement noise.

**Call:** `excess_variance(\@y, \@std_dev, \@out)`. The single-precision twin is `excess_variance_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `structure_function`

**In plain words:** Gives the noise-corrected structure function in lag bins.

**Call:** `structure_function(\@t, \@y, \@std_dev, \@lag_edges, $estimator, \@squared, \@pairs, \@work)`. The single-precision twin is `structure_function_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `interpolated_cross_correlation`

**In plain words:** Gives the cross-correlation of two light curves at given lags.

**Call:** `interpolated_cross_correlation(\@t_a, \@a, \@t_b, \@b, \@lags, $mode, $min_pairs, \@correlation, \@pairs)`. The single-precision twin is `interpolated_cross_correlation_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `discrete_correlation`

**In plain words:** Gives the discrete correlation function of two light curves, with its error.

**Call:** `discrete_correlation(\@t_a, \@a, \@std_dev_a, \@t_b, \@b, \@std_dev_b, \@lag_edges, \@correlation, \@std_err, \@pairs, \@work)`. The single-precision twin is `discrete_correlation_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `correlation_interval`

**In plain words:** Gives a confidence interval of a correlation coefficient.

**Call:** `correlation_interval($r, $pairs, \@out)`. The single-precision twin is `correlation_interval_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_covariance`

**In plain words:** Gives the damped random walk covariance.

**Call:** `drw_covariance($x, $std_dev, $tau, \@out)`. The single-precision twin is `drw_covariance_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_structure_function`

**In plain words:** Gives the damped random walk structure function.

**Call:** `drw_structure_function($x, $std_dev, $tau, \@out)`. The single-precision twin is `drw_structure_function_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_power`

**In plain words:** Gives the damped random walk power spectrum.

**Call:** `drw_power($x, $std_dev, $tau, \@out)`. The single-precision twin is `drw_power_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_covariance_u`

**In plain words:** Gives the damped random walk covariance with its uncertainty.

**Call:** `drw_covariance_u($x, $std_dev, $tau, $std_dev_u, $tau_u, \@out)`. The single-precision twin is `drw_covariance_u_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_structure_function_u`

**In plain words:** Gives the damped random walk structure function with its uncertainty.

**Call:** `drw_structure_function_u($x, $std_dev, $tau, $std_dev_u, $tau_u, \@out)`. The single-precision twin is `drw_structure_function_u_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_power_u`

**In plain words:** Gives the damped random walk power with its uncertainty.

**Call:** `drw_power_u($x, $std_dev, $tau, $std_dev_u, $tau_u, \@out)`. The single-precision twin is `drw_power_u_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `bending_power_law`

**In plain words:** Gives a bending power law spectrum.

**Call:** `bending_power_law($frequency, $amplitude, $knee_frequency, $slope_low, $slope_high, \@out)`. The single-precision twin is `bending_power_law_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `broken_power_law`

**In plain words:** Gives a broken power law spectrum.

**Call:** `broken_power_law($frequency, $amplitude, $knee_frequency, $slope_low, $slope_high, \@out)`. The single-precision twin is `broken_power_law_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_from_driving_amplitude`

**In plain words:** Gives the damped random walk standard deviation and variance from the driving amplitude.

**Call:** `drw_from_driving_amplitude($amplitude, $tau, \@out)`. The single-precision twin is `drw_from_driving_amplitude_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_from_sf_infinity`

**In plain words:** Gives the damped random walk parameters from the structure function at infinity.

**Call:** `drw_from_sf_infinity($amplitude, $tau, \@out)`. The single-precision twin is `drw_from_sf_infinity_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_log_likelihood`

**In plain words:** Gives the damped random walk log likelihood of a light curve.

**Call:** `drw_log_likelihood(\@t, \@y, \@std_dev, $mean, $walk_std_dev, $tau, \@out)`. The single-precision twin is `drw_log_likelihood_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_fit_mean`

**In plain words:** Gives the best mean of a damped random walk light curve and its uncertainty.

**Call:** `drw_fit_mean(\@t, \@y, \@std_dev, $walk_std_dev, $tau, \@out)`. The single-precision twin is `drw_fit_mean_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

### `drw_simulate`

**In plain words:** Makes a damped random walk light curve for a given seed.

**Call:** `drw_simulate(\@t, \@std_dev, $mean, $walk_std_dev, $tau, $seed, \@out)`. The single-precision twin is `drw_simulate_f32`.

**Inputs:** The arguments follow the C library; each `\@` name is an array reference and each `$` name is a number. The output arrays are filled in place. The Rust note `docs/expansion/` lists the units: times and lags share one unit, and rates are the inverse of that unit.

**Result:** Returns 1. The output arrays hold the result.

**Errors:** `Math::RiceMath::SpectralEst::Error::Length` when an array has the wrong length; `InvalidInput` when a value is out of range. Fix: change the argument that `->field` names.

**Example:** Call it as shown above. The test `perl/t/30-lightcurve.t` calls it on the reference rows of `tests/fixtures/drw.tsv`.

**Method:** The C library does the work; this function checks the arguments and calls it.

The twins of the light-curve functions are `excess_variance_f32`, `structure_function_f32`, `interpolated_cross_correlation_f32`, `discrete_correlation_f32`, `correlation_interval_f32`, `drw_covariance_f32`, `drw_structure_function_f32`, `drw_power_f32`, `drw_covariance_u_f32`, `drw_structure_function_u_f32`, `drw_power_u_f32`, `bending_power_law_f32`, `broken_power_law_f32`, `drw_from_driving_amplitude_f32`, `drw_from_sf_infinity_f32`, `drw_log_likelihood_f32`, `drw_fit_mean_f32`, `drw_simulate_f32`.

## Release notes

Version 0.1.0.

## Help

Open an issue in the repository. Give the call, the error text and your Perl version.

## Technical notes

- Status: the module is not on CPAN. Do not upload it.
- Why this route: `FFI::Platypus` is the only runtime dependency, and the C library has one stable interface.
- Lint and tests: the gate runs `perl -c`, `podchecker`, `perlcritic`, `perltidy` and `prove -r perl/t`. A lint exception is written as `## no critic (Policy::Name) -- reason`.
- `perl/t/20-docs.t` runs the example and compares its output with this page. `perl/t/21-dist.t` builds the dist in a temporary copy.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

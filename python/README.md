# pyrmathspectralest

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

Spectrum estimation for Python. It has windows, Welch spectra, the short-time Fourier transform,
multitaper spectra with the F-test, Lomb-Scargle power for uneven samples, and the frequency of
tones. Each function that takes measured samples can also return the uncertainty of each output.

The package calls the C library of `ricemath-spectral-est` with `ctypes`. The results have the
same bits as the Rust results. The package has no dependency. It needs Python 3.10 or later.
The licence is MIT or Apache-2.0. The package goes to PyPI on a `py-v` tag.

## Install

Install the release from PyPI:

```text
pip install pyrmathspectralest
```

The release on PyPI can have fewer functions than this page.

### Build from the source

The wheel holds the C library. The repository gate builds the library and the wheel has it in
`pyrmathspectralest/_lib/`. To work in a fresh clone of the repository without a wheel, run these
commands in this order from the root of the clone:

```text
cargo build --release -p ricemath-spectral-est-capi
PYTHONPATH=python python3 -c "import pyrmathspectralest"
```

The package then finds `target/release`. The variable `PYRMATHSPECTRALEST_LIB` can name another
library file.

## Example

```python
import pyrmathspectralest as sp

window = sp.cosine_window("hann", "periodic", 4)
print(window)
result = sp.welch([1.0, 2.0, 3.0, 4.0, 3.0, 2.0, 1.0, 0.0], 1.0, window, overlap=2, std_dev=0.1)
print(result.power)
print(result.std_dev)
```

Output:

```text
[0.0, 0.5, 1.0, 0.5]
[0.4444444444444444, 1.5555555555555556, 0.0]
[0.044444444444444446, 0.11331154474650633, 0.0]
```

## Uncertainty

Give `std_dev` to get the uncertainty. It is one standard uncertainty for each sample, in the
unit of the sample, or one value for all samples. Each value is finite and not negative. The errors
of two samples are independent. For complex samples (`tone_frequency`) a complex value holds the
uncertainty of the real part and of the imaginary part. A `std_dev` of zeros gives an uncertainty
of zero. The value part has the same bits with or without `std_dev`.

A complex output has three numbers: the variance of the real part, the variance of the imaginary
part and their covariance (`ComplexVariance`). For a linear transform (`stft`, `analytic_signal`)
the variances are exact. The other functions use the first derivative. `polar` gives the standard
uncertainty of the amplitude and the phase. At a value that is zero within its uncertainty it
raises an error.

## Errors

Each error is a `SpectralEstError`, which is a `ValueError`. A result that does not fit raises
`SpectralEstOverflowError`, which is also an `OverflowError`. An error has three fields:

```python
try:
    sp.welch([1.0] * 8, 1.0, [1.0] * 4, std_dev=-1.0)
except sp.SpectralEstError as error:
    print(error.kind, error.name, error.reason)
```

```text
input std_dev each value must be finite and nonnegative
```

`kind` is `input`, `length`, `overflow`, `null` or `internal`. `name` is the argument. `reason` is
the rule that it broke.

## Functions

Lists are Python lists. Complex values are Python `complex`. The functions are thread safe.

| Function | What it does |
| --- | --- |
| `cosine_window(window, symmetry, length)` | Cosine-sum window: `rectangular`, `hann`, `hamming`, `blackman`, `blackman_harris`, `flat_top`. |
| `kaiser(beta, length)` | Kaiser window. |
| `dpss(half_bandwidth, count, length)` | Slepian tapers and their concentration ratios. |
| `coherent_gain(window)` | Mean of a window. |
| `noise_bandwidth(window)` | Equivalent noise bandwidth in bins. |
| `polar(value, variance)` | Amplitude and phase with their standard uncertainties. |
| `welch(x, rate, window, overlap, detrend, scaling, std_dev)` | Welch power spectrum. |
| `WelchStream(rate, window, ...)` | Welch spectrum of a long series: `push(block)`, then `finish()`. |
| `stft(x, window, hop, std_dev)` | Short-time Fourier transform: a list of frames. |
| `istft(x, window, hop)` | Inverse of `stft`. |
| `analytic_signal(x, std_dev)` | Analytic signal as complex numbers. |
| `multitaper(x, rate, half_bandwidth, taper_count, weighting, std_dev)` | Multitaper power, `equal` or `adaptive` weights. |
| `multitaper_adaptive(...)` | Multitaper power with adaptive weights. |
| `multitaper_f_test(x, rate, half_bandwidth, taper_count)` | F statistic for a line at each bin. |
| `lomb_scargle(t, y, frequencies, terms, fit_mean, std_dev)` | Lomb-Scargle power for uneven samples. |
| `lomb_scargle_fast(t, y, frequencies, terms, fit_mean, std_dev)` | Fast approximate power for evenly spaced frequencies. |
| `fast_scratch_len(count, terms, fit_mean)` | Work size of the fast method. |
| `false_alarm_probability(power, samples, terms, fit_mean)` | False alarm probability of a power. |
| `tone_frequency(x, std_dev)` | Frequency of the strongest tone in cycles per sample. |
| `naff(x, count)` | Frequencies of `count` tones, strongest first. |
| `periodogram(...)` | The power spectrum of one short record, with no averaging. |
| `cross_spectrum(...)` | The power that two signals share at each frequency, with their phase. |
| `coherence(...)` | How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1. |
| `transfer_h1(...)` | The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output. |
| `transfer_h2(...)` | The same system estimate, best when noise is in the input. |
| `cross_spectrum_scratch_len(...)` | How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows. |
| `structure_function(...)` | Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order. |
| `interpolated_cross_correlation(...)` | For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`. |
| `discrete_correlation(...)` | Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products. |
| `excess_variance(...)` | Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2). |
| `correlation_interval(...)` | None |
| `drw_covariance(...)` | The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`. |
| `drw_structure_function(...)` | The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0. |
| `drw_power(...)` | The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty. |
| `bending_power_law(...)` | `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum. |
| `broken_power_law(...)` | `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum. |
| `drw_log_likelihood(...)` | The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample. |
| `drw_fit_mean(...)` | The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time. |
| `drw_simulate(...)` | One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise. |

The package uses double precision by default; see Number types for the `f32` and ratio forms.

### periodogram

**In plain words:** The power spectrum of one short record, with no averaging.

**Call:** `periodogram(x: Reals, rate: float, window: Reals, scaling: str='density', detrend: str='constant') -> list[float]`

**Inputs and units:** `x` has the length of `window` and any unit U. `rate` is in samples per second. `scaling` is `density` (U squared per hertz) or `spectrum` (U squared). `detrend` is `none` or `constant`.

**Result:** The power spectrum of one segment, `len(window) // 2 + 1` bins from 0 to the Nyquist rate.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### cross_spectrum

**In plain words:** The power that two signals share at each frequency, with their phase.

**Call:** `cross_spectrum(x: Reals, y: Reals, rate: float, window: Reals, overlap: int=0, detrend: str='constant', scaling: str='density') -> list[complex]`

**Inputs and units:** `x` and `y` have the same length. Units: unit of `x` times unit of `y`, per hertz (`density`) or without the hertz (`spectrum`). A `y` that lags `x` by `d` samples has the phase `-2 pi k d / n` at bin `k`.

**Result:** The cross power spectrum `mean(conj(X) * Y)`, `len(window) // 2 + 1` complex bins.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### coherence

**In plain words:** How well `y` follows `x` through a fixed linear link at each frequency: 0 to 1.

**Call:** `coherence(x: Reals, y: Reals, rate: float, window: Reals, overlap: int=0, detrend: str='constant', scaling: str='density') -> list[float]`

**Inputs and units:** At least two segments are needed; one segment raises `SpectralEstError`. A bin with zero power gives 0.

**Result:** The magnitude-squared coherence (0 to 1, no unit), `len(window) // 2 + 1` bins.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### transfer_h1

**In plain words:** The gain and phase of a system from its input `x` to its output `y`, best when noise is in the output.

**Call:** `transfer_h1(x: Reals, y: Reals, rate: float, window: Reals, overlap: int=0, detrend: str='constant', scaling: str='density') -> list[complex]`

**Inputs and units:** A bin with `Pxx = 0` gives 0.

**Result:** The transfer function `H1 = Pxy / Pxx` from input `x` to output `y`, in unit of `y` per unit of `x`.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### transfer_h2

**In plain words:** The same system estimate, best when noise is in the input.

**Call:** `transfer_h2(x: Reals, y: Reals, rate: float, window: Reals, overlap: int=0, detrend: str='constant', scaling: str='density') -> list[complex]`

**Inputs and units:** A bin with `Pxy = 0` gives 0.

**Result:** The transfer function `H2 = Pyy / Pyx`, in unit of `y` per unit of `x`.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### cross_spectrum_scratch_len

**In plain words:** How many `scratch` entries the functions above need for segments of length `n`: `Some(2n)` for `f64`, `Some(6n)` for `f32`, `None` if the size overflows.

**Call:** `cross_spectrum_scratch_len(n: int) -> int`

**Inputs and units:** See the call.

**Result:** The number of work numbers that the cross spectrum functions need for segments of length `n`.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### structure_function

**In plain words:** Measures how much a light curve changes between two times that are a given lag apart, with the noise taken out. The times can be uneven and in any order.

**Call:** `structure_function(t: Reals, y: Reals, std_dev: Reals, lag_edges: Reals, estimator: str='rms') -> StructureFunction`

**Inputs and units:** `t` is in any time unit, `lag_edges` in the same unit (at least 2, strictly increasing, 0 or more). `estimator` is `"rms"` or `"mean_absolute"`. The noise is taken off.

**Result:** The squared structure function of the bins between `lag_edges`, in the unit of `y` squared.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### interpolated_cross_correlation

**In plain words:** For each lag, finds how well series `b` matches series `a` shifted by that lag. A positive lag means that `b` follows `a`.

**Call:** `interpolated_cross_correlation(t_a: Reals, a: Reals, t_b: Reals, b: Reals, lags: Reals, mode: str='both', min_pairs: int=3) -> InterpolatedCorrelation`

**Inputs and units:** Each time list must increase strictly. `mode` is `"first"`, `"second"` or `"both"`. `min_pairs` is 3 or more.

**Result:** The correlation of `a` and `b` at each lag (no unit, from -1 to 1) with linear interpolation.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### discrete_correlation

**In plain words:** Correlates two uneven series without interpolation. Each pair of samples falls in a lag bin; the bin value is the mean of the normalized products.

**Call:** `discrete_correlation(t_a: Reals, a: Reals, std_dev_a: Reals, t_b: Reals, b: Reals, std_dev_b: Reals, lag_edges: Reals) -> DiscreteCorrelation`

**Inputs and units:** The correlation has no unit. `lag_edges` has at least 2 strictly increasing values in the time unit.

**Result:** The discrete correlation function of two light curves for the bins between `lag_edges`.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### excess_variance

**In plain words:** Measures how much a light curve varies beyond what its measurement errors explain: the excess variance, the normalised excess variance and the fractional variability `F_var` (Vaughan et al. 2003, Eq. 6, 8-11, B2).

**Call:** `excess_variance(y: Reals, std_dev: Reals) -> ExcessVariance`

**Inputs and units:** `y` and `std_dev` have the same length, at least 2. The mean of `y` must not be 0. The fractional variability is `None` when the excess variance is not above 0.

**Result:** The excess variance of the samples `y` with the errors `std_dev`, in the unit of `y` squared.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### correlation_interval

**In plain words:** The lower and upper error of a correlation coefficient, found from the number of pairs behind it.

**Call:** `correlation_interval(r: float, pairs: int) -> CorrelationInterval`

**Inputs and units:** `r` is finite with `|r| < 1`; `pairs` is 4 or more.

**Result:** The lower and upper error of the correlation coefficient `r` found from `pairs` pairs.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### drw_covariance

**In plain words:** The covariance `sigma^2 exp(-|lag| / tau)` of the walk at a lag. `drw_covariance_u` adds the first-order standard uncertainty from those of `std_dev` and `tau`.

**Call:** `drw_covariance(lag: float, std_dev: float, tau: float, std_dev_u: float | None=None, tau_u: float | None=None) -> float | tuple[float, float]`

**Inputs and units:** `lag` is 0 or more, in the time unit of `tau`. With `std_dev_u` and `tau_u` (the standard uncertainties of `std_dev` and `tau`) the result is a pair: the value and its uncertainty.

**Result:** The covariance `std_dev^2 exp(-lag / tau)` of a damped random walk, in the unit of `y` squared.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### drw_structure_function

**In plain words:** The structure function `sqrt(2) sigma sqrt(1 - exp(-|lag| / tau))`. It uses `expm1`, so a short lag keeps its accuracy. `drw_structure_function_u` adds the uncertainty; at lag 0 both are 0.

**Call:** `drw_structure_function(lag: float, std_dev: float, tau: float, std_dev_u: float | None=None, tau_u: float | None=None) -> float | tuple[float, float]`

**Inputs and units:** With `std_dev_u` and `tau_u` the result is a pair: the value and its uncertainty.

**Result:** The structure function of a damped random walk at `lag`, in the unit of `y`.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### drw_power

**In plain words:** The one-sided power density `4 sigma^2 tau / (1 + (2 pi tau f)^2)`, with the scaling of `Scaling::Density`. `drw_power_u` adds the uncertainty.

**Call:** `drw_power(frequency: float, std_dev: float, tau: float, std_dev_u: float | None=None, tau_u: float | None=None) -> float | tuple[float, float]`

**Inputs and units:** With `std_dev_u` and `tau_u` the result is a pair: the value and its uncertainty.

**Result:** The power spectrum of a damped random walk at `frequency`, in the unit of `y` squared times the time unit.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### bending_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `bending_power_law(frequency: float, amplitude: float, knee_frequency: float, slope_low: float, slope_high: float) -> float`

**Inputs and units:** See the call.

**Result:** The bending power law at `frequency`; `knee_frequency` is the bend. Frequencies are in one unit.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### broken_power_law

**In plain words:** `bending_power_law(frequency, amplitude, bend_frequency, slope_low, slope_high)` is `amplitude x^(-slope_low) / (1 + x^(slope_high - slope_low))` with `x = frequency / bend_frequency`; at the bend it is `amplitude / 2`. `broken_power_law` is `amplitude x^(-slope_low)` for `x <= 1` and `amplitude x^(-slope_high)` above. A positive slope is a falling spectrum.

**Call:** `broken_power_law(frequency: float, amplitude: float, knee_frequency: float, slope_low: float, slope_high: float) -> float`

**Inputs and units:** See the call.

**Result:** The broken power law at `frequency`; `knee_frequency` is the break. Frequencies are in one unit.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### drw_log_likelihood

**In plain words:** The exact natural logarithm of the Gaussian likelihood of samples at uneven times with independent errors, in O(n) time and constant memory. `std_dev` has one value or one for each sample.

**Call:** `drw_log_likelihood(t: Reals, y: Reals, std_dev: Reals, mean: float, walk_std_dev: float, tau: float) -> float`

**Inputs and units:** `std_dev` is the error of each sample. `t` is strictly increasing. The result has no unit.

**Result:** The log-likelihood of the samples `y` at the times `t` for a walk with the given `mean`.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### drw_fit_mean

**In plain words:** The best constant mean for a given walk (generalized least squares), its standard error and the log-likelihood there, in O(n) time.

**Call:** `drw_fit_mean(t: Reals, y: Reals, std_dev: Reals, walk_std_dev: float, tau: float) -> DrwMean`

**Inputs and units:** See the call.

**Result:** The best constant mean of the light curve for a walk, its standard error and the log-likelihood.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### drw_simulate

**In plain words:** One light curve of the walk at the given times by the exact step, with a fixed generator (`SplitMix64` and Box-Muller), so each language gives the same numbers for one seed. The generator is not for security. `[0.0]` as `std_dev` gives a curve without measurement noise.

**Call:** `drw_simulate(t: Reals, std_dev: Reals, mean: float, walk_std_dev: float, tau: float, seed: int) -> list[float]`

**Inputs and units:** `std_dev` is the error that is added to each sample.

**Result:** One simulated light curve at the times `t`; the same `seed` gives the same values.

**It fails when:** an argument is not valid. The call raises `SpectralEstError` (see Errors).

### Examples of the new functions

Two signals. The power of `x` is shared with `y = 2 x`, so the coherence is 1 and the transfer function is 2.

```python
import pyrmathspectralest as sp

x = [1.0, 2.0, -1.0, 0.5, 0.25, -2.0, 1.5, 1.0]
y = [2.0 * v for v in x]
window = [1.0] * 4
print(sp.periodogram([1.0] * 4, 2.0, window, detrend="none"))
print(sp.cross_spectrum([1.0] * 4, [2.0] * 4, 2.0, window, detrend="none"))
print(sp.coherence(x, y, 1.0, window, overlap=2))
print([round(v.real, 6) for v in sp.transfer_h1(x, y, 1.0, window, overlap=2)])
print(sp.cross_spectrum_scratch_len(8))
```

```text
[2.0, 0.0, 0.0]
[(4+0j), 0j, 0j]
[0.0, 1.0, 1.0]
[0.0, 2.0, 2.0]
16
```

Light curves and the damped random walk.

```python
t = [0.0, 1.0, 2.0, 3.0]
print(sp.structure_function(t, t, [0.0], [0.5, 1.5], "rms").pairs)
print(sp.excess_variance([1.0, 3.0], [0.1, 0.1]).excess_variance)
print(sp.drw_covariance(0.0, 1.0, 4.0), sp.drw_power(0.0, 1.0, 4.0))
print(len(sp.drw_simulate([0.0, 1.0, 2.0], [0.1] * 3, 0.0, 1.0, 2.0, 7)))
```

```text
[3]
1.99
1.0 16.0
3
```

## Number types

Each function keeps one name. The package looks at the types of the real numbers that you give.

| You give | Form | Result |
| --- | --- | --- |
| all `float` | plain (float64) | as before |
| `numpy.float32` in all of them | `f32` | the float32 C function; the result is a Python `float` |
| `int` or `fractions.Fraction`, and no `float` | ratio | the C ratio function, rounded to float64 |
| an `int` beside a `float` | plain | the `int` must be exact in a float64 (2**53 at most) |

```python
import numpy as np
from fractions import Fraction
import pyrmathspectralest as sp

print(sp.drw_covariance(0.0, 1.0, 4.0))
print(sp.drw_covariance(np.float32(0.0), np.float32(1.0), np.float32(4.0)))
print(sp.drw_covariance(0, 1, Fraction(1, 2)))
print(sp.drw_covariance(0, 1.0, 4.0))
```

```text
1.0
1.0
1.0
1.0
```

An `int` above 2**53 is an error (`SpectralEstError`), and so is a `bool`. The package does not
import numpy: it finds a `numpy.float32` by its type name. The ratio form has no exact result
here, because the C ratio functions round: the result is a `float`.

Functions with no such form: `cosine_window` and `cross_spectrum_scratch_len` (no real number
argument), `WelchStream` (it keeps float64 blocks between calls), and `drw_from_driving_amplitude`
and `drw_from_sf_infinity` (the C library has no f32 form of them). There is no ratio form for a
function that takes a list, a structure or complex numbers: the library has no ratio export for
them, so the page has no ratio form for them (no ratio form means the call runs in the plain form).

`drw_covariance_batch`, `drw_structure_function_batch` and `drw_power_batch` take buffers of native doubles.
They have no f32 form and no ratio form in Python. Their C exports accept only double precision.
The input and output buffers must hold native doubles, even when the values fit in another type.
A buffer with another element type raises `TypeError` and leaves the output unchanged.

## Release notes

Version 0.1.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

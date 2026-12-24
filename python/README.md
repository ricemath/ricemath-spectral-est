# pyrmathspectralest

Spectrum estimation for Python. It has windows, Welch spectra, the short-time Fourier transform,
multitaper spectra with the F-test, Lomb-Scargle power for uneven samples, and the frequency of
tones. Each function that takes measured samples can also return the uncertainty of each output.

The package calls the C library of `ricemath-spectral-est` with `ctypes`. The results have the
same bits as the Rust results. The package has no dependency. It needs Python 3.10 or later.
The licence is MIT or Apache-2.0. The package goes to PyPI on a `py-v` tag.

## Install

The wheel holds the C library. The repository gate builds the library and the wheel has it in
`pyrmathspectralest/_lib/`. To work in the repository without a wheel:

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

The package uses double precision. The Rust functions for `f32` have no Python name.

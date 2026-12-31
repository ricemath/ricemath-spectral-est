# Guides

- [Window samples](window-samples.md): make weights before a spectrum estimate.
- [Estimate a power spectrum](estimate-a-power-spectrum.md): average spectra of evenly spaced samples.
- [Search uneven samples](search-uneven-samples.md): test frequencies without filling gaps.
- [Measure a tone frequency](measure-a-tone-frequency.md): find a frequency in complex samples.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): get a result and its standard uncertainty.

## Which function do I need?

| Question or other name | Function | Guide |
| --- | --- | --- |
| How do I reduce leakage? Hann taper or window weights | `cosine_window` | [Window samples](window-samples.md) |
| Where is the signal power? PSD or averaged periodogram | `welch` | [Estimate a power spectrum](estimate-a-power-spectrum.md) |
| What period fits a record with gaps? Uneven sampling or Lomb-Scargle | `lomb_scargle` | [Search uneven samples](search-uneven-samples.md) |
| What is the strongest frequency? Peak refinement or frequency finding | `tone_frequency` | [Measure a tone frequency](measure-a-tone-frequency.md) |
| How much does measurement error affect my result? Standard uncertainty or error propagation | `_u` forms | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

See the [function reference](../pages/functions.md) for other tasks.

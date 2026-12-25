# Methods: tone

Result unit: cycles per sample, from `-0.5` to `0.5`. All sums use `f64`.

## tone_frequency

**Calculates:** the frequency of the strongest tone, to better than one bin.

**Steps:** (1) multiply the samples by a periodic Hann window; (2) the largest bin of the direct transform gives the first estimate; (3) Newton steps on the squared size of the windowed transform at the exact frequency find the top of the peak.

**Range and errors:** see the rustdoc. Source: Laskar 1990 was not read; the function is in the gap list.

## naff

**Calculates:** the frequencies of the `count` strongest tones, strongest first.

**Steps:** each step finds the strongest tone as `tone_frequency` does, removes it by its windowed projection, and searches the residual again. The first tone has the bits of `tone_frequency`. Tones closer than about 4 bins are not separated well.

**Range and errors:** after an error the first places of `out` can hold the tones found. Source: Laskar 1990 was not read; the function is in the gap list.

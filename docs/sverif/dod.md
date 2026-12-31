SVERIF definitions of done, written from the inputs only, 2026-12-26, base 5c8a15dd4d73a61189f5981c537026aee5f9ce75

## Input limits

Read: PLAN.md, AGENTS.md, PROVENANCE.md, all 23 files of spec/, the `pub use` lines of src/lib.rs, `pub fn` lines of src/drw.rs and src/lightcurve.rs, the variants of src/error.rs, the C header enum, the file lists and exported names of capi/, wasm/js/index.d.ts, go/ and python/pyrmathspectralest/.
Not read: function bodies in src/, tests/, capi/tests/, go/*_test.go, python/*/tests/, tools/oracle/. No test was run.
SKIPPED: upstream sources (scipy.signal, astropy.timeseries, numpy, mpmath) were not opened and no download was tried. Names of upstream functions below come from the spec fields and PLAN.md only. Route X (upstream) is "where available" for SVERIF-2. Route O is the crate oracle (tools/oracle/gen_*.py).
SKIPPED: the papers named in PROVENANCE.md (arXiv 1604.05858, 0903.5315, astro-ph/0307420, 1302.1508) were not fetched; docs/sources/ holds none of them ("not kept"). Formula statements cite the spec field, not the paper.
Known doc drift (a doc finding at most): PLAN.md says `drw` and `lightcurve` are not re-exported at the crate root and `drw` is "Rust only for now"; the C header, wasm, Go and Python expose them. PLAN.md says `excess_variance` is done and `correlation_interval` "still to do"; both are exported in the C header.
The fixed rules of every row: tests under 1 minute, no whole-board read, no Petri change.

## Statements

Check codes: R = read or grep, C = command output, O = fresh oracle point (route O), X = upstream point (route X), P = property test or loop.

| Id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D1.1 | Every function of the PLAN.md list `window`, `uncertainty`, `taper` exists in the crate with the spec signature: `cosine_window`, `polar`, `kaiser`, `dpss`, `noise_bandwidth`, `coherent_gain`. | PLAN.md "Functions"; spec/cosine_window, polar, kaiser, dpss, window_figures | R: `grep -n 'pub fn' src/window.rs src/uncertainty.rs src/taper.rs` against `signatures` |
| D1.2 | Every function of `welch` exists: `welch`, `welch_u`, type `Welch`, `WelchOptions`, `WelchUncertainty`, enums `Scaling{Density,Spectrum}`, `Detrend{None,Constant}`. | PLAN.md; spec/welch | R: `grep -n 'pub' src/welch.rs` |
| D1.3 | Every function of module `cross` exists: `periodogram`, `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2`, `cross_spectrum_scratch_len`. | PLAN.md; spec/periodogram, cross_spectrum, coherence, transfer_function | R: `grep -n 'pub fn' src/cross.rs` |
| D1.4 | Every function of `frames` exists: `stft`, `stft_u`, `istft`, `analytic_signal`, `analytic_signal_u`. | PLAN.md; spec/stft, analytic_signal | R: `grep -n 'pub fn' src/frames.rs` |
| D1.5 | Every function of `multitaper` exists: `multitaper`, `multitaper_u`, `multitaper_adaptive`, `multitaper_f_test`, with `Tapers`, `Weighting`, `MultitaperUncertainty`. | PLAN.md; spec/multitaper*, lib.rs:40 | R: `grep -n 'pub' src/multitaper.rs` |
| D1.6 | Every function of `uneven` exists: `lomb_scargle`, `lomb_scargle_u`, `lomb_scargle_fast`, `fast_scratch_len`, `false_alarm_probability`, with `LombScargle`, `LombScargleUncertainty`. | PLAN.md; spec/lomb_scargle*, false_alarm_probability | R: `grep -n 'pub' src/uneven.rs` |
| D1.7 | Every function of `tone` exists: `tone_frequency`, `tone_frequency_u`, `naff`. | PLAN.md; spec/tone_frequency, naff | R: `grep -n 'pub fn' src/tone.rs` |
| D1.8 | Every function of module `lightcurve` listed in PLAN.md exists: `structure_function`, `interpolated_cross_correlation`, `discrete_correlation`, `excess_variance`. | PLAN.md "Functions"; spec/lightcurve | R: `grep -n 'pub fn' src/lightcurve.rs` |
| D1.9 | `correlation_interval` is marked "still to do" in PLAN.md. If it exists in src/lightcurve.rs it is a doc finding (PLAN.md out of date), not a code finding; it must still meet D2 to D6. | PLAN.md; PROVENANCE.md (`correlation_interval` waits for a paper) | R: grep; compare with spec/lightcurve `functions` |
| D1.10 | Every function of module `drw` listed in PLAN.md exists: `DampedRandomWalk`, `drw_covariance`, `drw_structure_function`, `drw_power` each with `_u`, `bending_power_law`, `broken_power_law`, `drw_log_likelihood`, `drw_fit_mean`, `drw_simulate`. | PLAN.md; spec/drw | R: `grep -n 'pub fn' src/drw.rs` |
| D1.11 | Types `Complex` (`new`), `ComplexVariance`, `Polar`, `CosineWindow`, `Symmetry`, `Error`, trait `Float` are exported at the crate root. | PLAN.md; spec/complex; lib.rs:36-52 | R: `grep -n 'pub use' src/lib.rs` |
| D1.12 | `cross` and `drw` and `lightcurve` are public modules; the other modules are re-exported at the root as PLAN.md says. | PLAN.md; lib.rs:20-25 | R |
| D1.13 | Each generic function in spec/ whose `types` field says "f32 and f64" compiles and runs for both `f32` and `f64`. | spec `types` fields (23 files) | C: one call per function with `f32` and `f64` in a scratch crate outside the repo that depends on the crate |
| D1.14 | No `todo!`, `unimplemented!` or `panic!` stub in src/. | AGENTS.md 4.3 | C: `grep -rn 'todo!\|unimplemented!' src/` returns nothing |
| D1.15 | All 23 spec files have `status: implemented`; none has `status: planned`. | spec/*.yaml | C: `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.16 | Every public function of src/ is named in a spec `functions` list. A function in no spec is a finding. | spec/*.yaml `functions` | R: diff the `pub fn` list with the union of `functions` |
| D1.17 | Every public function of the upstream modules (scipy.signal: `welch`, `periodogram`, `csd`, `coherence`, `stft`, `istft`, `hilbert`, `spectrogram`, `get_window`, `windows.*`, `detrend`, `check_COLA`; astropy LombScargle) is in scope or in the PLAN.md "Limits of the scope" or later lists. Candidates in neither: `spectrogram`, `check_COLA`, `check_NOLA`, `detrend(type='linear')`, `get_window`, windows other than the cosine family, Kaiser and DPSS. SVERIF-2 names each one found. Upstream source not read here: this list is from spec and PLAN.md names only. | PLAN.md "Limits of the scope"; spec `citations` | R: upstream `dir()` if present, else SKIPPED note in the report |
| D1.18 | PLAN.md "Rows" 1 to 8 each have the code they describe (taper, welch, frames, multitaper, uneven, tone, C/wasm/Python bindings, exact numbers). | PLAN.md "Rows" | R |
| D1.19 | `CosineWindow` has every kind the spec names. | spec/cosine_window | R: enum variants against `scipy.signal.windows` names |
| D2.1 | `cosine_window` equals the spec formula sum_j (-1)^j a_j cos(2 pi j i / m) at new (kind, symmetry, length) points not in values.tsv, for f64 and f32, and equals scipy.signal.windows. | spec/cosine_window `formula` | O and X: 10 fresh points per kind |
| D2.2 | `kaiser(beta, out)` equals I0(beta sqrt(1 - r^2)) / I0(beta) at fresh (beta, n). | spec/kaiser | O (mpmath I0) and X |
| D2.3 | `dpss` tapers and concentration ratios equal scipy.signal.windows.dpss at fresh (n, NW, K); each taper has sum of squares 1. | spec/dpss | X and P |
| D2.4 | `coherent_gain` = sum(w)/n and `noise_bandwidth` = n sum(w^2) / sum(w)^2 at fresh windows. | spec/window_figures | O |
| D2.5 | `polar` amplitude and phase and their std devs equal the first-derivative formulas at fresh (value, variance). | spec/polar | O |
| D2.6 | `welch` equals scipy.signal.welch for fresh (n, window, overlap, detrend, scaling) incl. both scalings; `welch_u` value part has the same bits as `welch`. | spec/welch; PLAN.md "Uncertainty" | X; C bit compare |
| D2.7 | `periodogram` equals `welch` with one segment and equals scipy.signal.periodogram at fresh points. | spec/periodogram | X |
| D2.8 | `cross_spectrum`, `coherence`, `transfer_h1`, `transfer_h2` equal a direct sum at fresh points (x conjugated); equals scipy.signal.csd and coherence where the scaling matches. | spec/cross_spectrum, coherence, transfer_function | O and X |
| D2.9 | `stft` equals the raw one-sided DFT of windowed frames at 0, hop, 2 hop...; no padding, no scale factor; frame count is `(n - w)/hop + 1`. | spec/stft | O |
| D2.10 | `analytic_signal` equals scipy.signal.hilbert at fresh even and odd lengths, power of two and not. | spec/analytic_signal | X |
| D2.11 | `multitaper`, `multitaper_adaptive`, `multitaper_f_test` equal the Thomson formulas of the spec with scipy tapers at fresh inputs. | spec/multitaper* | O |
| D2.12 | `lomb_scargle` equals a numpy least-squares fit (power = 1 - chi2 ratio) at fresh (t, y, terms, fit_mean, std_dev). | spec/lomb_scargle | O |
| D2.13 | `lomb_scargle_fast` agrees with `lomb_scargle` on an equal-step grid to the tolerance stated in the spec. | spec/lomb_scargle_fast | P with the stated tolerance |
| D2.14 | `false_alarm_probability` equals the upper tail of the beta distribution with shape (terms, (samples - fit_mean - 2 terms)/2) at fresh points (mpmath betainc). | spec/false_alarm_probability | O |
| D2.15 | `tone_frequency` gives the true frequency of a noise-free complex tone to the spec limit (1e-10 in f64) at fresh frequencies in -0.5..0.5; `naff` recovers `count` tones, strongest first, tones more than 4 bins apart. | spec/tone_frequency, naff | O and P |
| D2.16 | `drw_covariance`, `drw_structure_function`, `drw_power` equal s^2 exp(-|x|/t), sqrt(2(C(0)-C(x))), 4 s^2 t / (1 + (2 pi t f)^2) at fresh points. | spec/drw `formula` | O |
| D2.17 | `drw_log_likelihood`, `drw_fit_mean` and `drw_simulate` equal the oracle at fresh irregular series (simulate: fixed seed, exact step of Kozlowski 2016 section 2.6). | spec/drw; PROVENANCE.md | O |
| D2.18 | `bending_power_law` and `broken_power_law` equal their definitions at fresh points. | PLAN.md; PROVENANCE.md (derived from definitions) | O |
| D2.19 | `structure_function` is mean(d^2) - mean(n) per lag bin; a constant series with noise variance v gives -2v. `interpolated_cross_correlation` and `discrete_correlation` equal a direct sum at fresh series. | spec/lightcurve | O and P |
| D2.20 | Each `_u` function gives first-order or exact uncertainty: for a linear transform var(y_k) = sum_j (A_kj s_j)^2, tested against a direct sum; for a nonlinear function against a Monte Carlo run with a fixed seed. | PLAN.md "Uncertainty" | O and P |
| D2.21 | Each function meets the tolerance its spec `validation` or `range_note` states. SVERIF-2 reports measured error against the stated one, in f64 and f32. | spec `validation` | O: max relative error per function |
| D3.1 | Each range_note limit is tested at both ends: smallest valid and largest invalid value (for example `out.len()` 0, 1, `u32::MAX`; `beta` 0; `overlap` n-1 and n; `terms` 0, 1, 4, 5; `hop` 0). | spec `range_note` (23 files) | C: one call per end, check the result |
| D3.2 | Each of the 12 or more explicit float-input functions returns `Error::InvalidInput` naming the argument for NaN and for +/-infinity. | spec `range_note`; PLAN.md "Design" | C: loop of calls |
| D3.3 | Zero, negative, subnormal and `MAX` for each float input give either a finite correct result or a named `Error`; none gives a panic or a silent NaN. | PLAN.md "No function panics for any input" | C and P |
| D3.4 | `Error::Overflow` is returned, not infinity or NaN, where the result does not fit: `noise_bandwidth` (zero sum), `multitaper` (nonfinite result), `multitaper_f_test` (line with no residual), `dpss` (no finite norm). | spec/window_figures, multitaper, multitaper_f_test, dpss | C: a call that triggers each |
| D3.5 | `Error::Length` is reachable from a public call (for example `tone_frequency` with `work` too short, `cosine_window` with an empty buffer). | spec/tone_frequency, cosine_window | C |
| D3.6 | `Error::InvalidInput` is reachable (for example `kaiser(-1)`). | spec/kaiser | C |
| D3.7 | `Error::Write` is reachable from a public call, or is documented as unreachable. A variant with no path is a finding. | src/error.rs | C or R |
| D3.8 | On an input error `out` is unchanged where the spec says so (`kaiser`, `dpss`, `multitaper`, `lomb_scargle`, `structure_function`). | spec `range_note` | C: fill with a sentinel, call, compare |
| D3.9 | Branch switch: power-of-two length uses the FFT and other lengths use the direct sum; both give results within the stated tolerance at neighbouring lengths (for example 127, 128, 129). | spec/analytic_signal, stft | O |
| D3.10 | Window of one point is 1 for each kind and both symmetries; the two halves of a symmetric window have the same bits. | spec/cosine_window | C |
| D3.11 | `coherence` with one segment gives an error naming `x`; with zero Pxx or Pyy in a bin gives 0 in that bin. | spec/coherence | C |
| D3.12 | `polar` of a value that is zero within its uncertainty gives `Error::InvalidInput`; a negative variance too. | spec/polar | C |
| D3.13 | `false_alarm_probability` at power 0 and power 1 gives the limits 1 and 0 (closed forms), and `samples = 2 terms + fit_mean` gives an error naming `samples`. | spec/false_alarm_probability | C |
| D3.14 | `lomb_scargle_fast` with frequencies not on an equal step (beyond 16 eps) or fewer than 2 gives an error naming `frequencies`. | spec/lomb_scargle_fast | C |
| D3.15 | f32 overflow or precision loss where f64 is fine: `welch`, `multitaper` and `dpss` with samples near `f32::MAX` give `Overflow` or a finite value, not NaN; `lomb_scargle` in f32 on samples with large offset stays within the spec. | spec `types` | C and P |
| D3.16 | Tones near the edge frequencies -0.5, 0 and 0.5 are found by `tone_frequency`; tones closer than about 4 bins are documented as not separated by `naff`. | spec/tone_frequency, naff | O |
| D3.17 | `std_dev` of one value and of n values give the same result for a constant array; a wrong length, a negative or a nonfinite value names `std_dev`. | PLAN.md "Uncertainty" | C |
| D3.18 | `istft` of `stft` returns the input where the hop leaves no gap; a gap in the hop gives an error. | spec/stft | P |
| D3.19 | `drw` functions: `tau` or `std_dev` of 0 or negative gives an error naming it; times not strictly rising give an error. | spec/drw | C |
| D3.20 | Lag bin edges that do not rise strictly, or a negative `std_dev`, give an error naming the argument; outputs are unchanged. | spec/lightcurve | C |
| D4.1 | `cosine_window` of kind rectangular is all 1; periodic windows of the Hann family satisfy the constant overlap-add sum at hop n/2. | spec/cosine_window | P |
| D4.2 | `kaiser` is symmetric and equals 1 at the centre; `kaiser(0)` is all 1; the window grows narrower as beta grows. | spec/kaiser | P |
| D4.3 | `dpss` tapers are orthogonal, each has sum of squares 1, ratios are in (0, 1] and fall with the taper order. | spec/dpss | P |
| D4.4 | Parseval for `welch` with `Scaling::Spectrum`: the sum of the power over frequency of a detrended segment equals the mean square of the samples (one segment, rectangular window), within the stated tolerance. | spec/welch | P |
| D4.5 | `welch` density integrates (sum of power times df) to the variance of the signal within sampling error; for white noise of variance v the density is 2 v / rate at interior bins. | spec/welch | P with fixed seed |
| D4.6 | Scaling by a constant a multiplies `welch` power by a^2 and leaves `coherence` unchanged. | spec/welch, coherence | P |
| D4.7 | `coherence` is in [0, 1]; equals 1 for y a delayed copy of x; `transfer_h1` equals `transfer_h2` when the coherence is 1. | spec/coherence, transfer_function | P |
| D4.8 | Pure delay of d samples gives `cross_spectrum` phase of the output minus the input and `transfer_h1` phase -2 pi f d; `cross_spectrum(x, x)` is real and equals `periodogram` (closure with `welch`). | spec/cross_spectrum, transfer_function | P |
| D4.9 | The real part of `analytic_signal(x)` equals `x`; its imaginary part is orthogonal to `x` for even n without DC and Nyquist; its spectrum has no negative frequencies. | spec/analytic_signal | P |
| D4.10 | `istft(stft(x))` round trip returns `x` where windows overlap-add to a constant. | spec/stft | P |
| D4.11 | `multitaper` with one taper (K = 1) equals a single tapered periodogram; normalized squared adaptive weights lie in [0, 1] and sum to 1 (raw d_k lies in [0, 1/sqrt(r_k)] for r_k > 0); the spectrum is within the extremes of the single-taper spectra for white noise. | spec/multitaper* | P |
| D4.12 | `multitaper_f_test` is 0 where no line is present, and rises with the line amplitude for a fixed residual. | spec/multitaper_f_test | P |
| D4.13 | `lomb_scargle` power is in [0, 1]; invariant to a shift of `t`; invariant to adding a constant when `fit_mean` is true; equal for any order of `frequencies`; a pure sinusoid at frequency f gives power near 1 at f. | spec/lomb_scargle | P |
| D4.14 | `false_alarm_probability` is non-increasing in `power` and in the number of samples at fixed power, and is in [0, 1]. | spec/false_alarm_probability | P |
| D4.15 | `tone_frequency` of `x * exp(2 pi i f0 n)` equals the input tone plus f0 (modulo 1 into -0.5..0.5) to the spec limit; conjugating `x` flips the sign. | spec/tone_frequency | P |
| D4.16 | `drw_covariance` is even in lag, falls with |lag|, equals s^2 at lag 0; `drw_power` falls with frequency and `drw_structure_function^2 = 2 (C(0) - C(x))`; SF tends to `sqrt(2) s` for lag much larger than tau. | spec/drw; PROVENANCE.md | P |
| D4.17 | `drw_power` integrates over all frequency to C(0) = s^2 (closure of the pair covariance and power). | spec/drw | P with fine grid |
| D4.18 | `drw_simulate` with a fixed seed gives the same bits in two runs and mean near the stated mean, variance near s^2 over many steps. | spec/drw | P |
| D4.19 | `drw_log_likelihood` is largest near the true `tau` and `std_dev` of a simulated series, on average. | spec/drw | P |
| D4.20 | `_u` forms with `std_dev` all zeros give uncertainty 0 and the value part has the bits of the plain form. | PLAN.md "Uncertainty" | C: bit compare for every `_u` function |
| D4.21 | Bit identity: the same input gives the same bits in two calls and (where CI exists) on other platforms; the crate depends on `libm` only. | PLAN.md "Design"; AGENTS.md 1.3 | C: `cargo tree` shows one dependency |
| D5.1 | The C library `capi/` exports an `rm_spectralest_<name>` function and an `_f32` twin for each public Rust function in D1.1 to D1.10, including `excess_variance`, `correlation_interval`, `drw_from_driving_amplitude`, `drw_from_sf_infinity`, `fast_scratch_len`, `cross_spectrum_scratch_len`. | capi/include/ricemath_spectral_est.h | R: list `rm_spectralest_` names; compare with D1 |
| D5.2 | The C error codes map the Rust variants: `RM_INVALID_INPUT`=1, `RM_LENGTH`=2, `RM_OVERFLOW`=3 for the three input variants, `RM_NULL_POINTER`=4 and `RM_INTERNAL`=5 for C only, `RM_OK`=0; the `rm_detail` holds the argument (64 bytes) and the reason (256 bytes). `Error::Write` has a named code or a stated mapping. | header lines 9-11 | C: call a function per variant, read the code and detail |
| D5.3 | A C call with a null pointer gives `RM_NULL_POINTER`, not a crash. | header enum | C |
| D5.4 | The C library replays tests/fixtures/*.tsv within the route tolerances of the specs, in f64 and f32. | spec `validation`; tests/fixtures | C: SVERIF-2 runs the replay script or a fresh oracle point through the C function |
| D5.5 | wasm (`wasm/js/index.d.ts`) exports the camel-case twin of each function (cosineWindow, kaiser, dpss, coherentGain, noiseBandwidth, polar, welch, WelchStream, stft, istft, analyticSignal, multitaper, multitaperAdaptive, multitaperFTest, lombScargle, lombScargleFast, fastScratchLen, falseAlarmProbability, toneFrequency, naff, structureFunction, interpolatedCrossCorrelation, discreteCorrelation, excessVariance, correlationInterval, drw*). SVERIF-2 checks the whole .d.ts against D1 (the cross-spectrum functions appear later in the file). | wasm/js/index.d.ts | R: `grep -n '^export function' wasm/js/index.d.ts` |
| D5.6 | wasm errors map to `SpectralEstError` with kind in `input`, `length`, `overflow`, `null`, `internal`, `init`, and carry the argument and reason. | index.d.ts:7-11 | C: node script that triggers each reachable kind |
| D5.7 | wasm replays the fixtures within the route tolerances. | spec `validation` | C: node script, fresh point |
| D5.8 | Go pure (`go/`, package files complex, cross, drw, errors, frames, lightcurve, multitaper, taper, tone, uncertainty, uneven, welch, window) exports every public function of D1, and no `require` in go.mod. | go/*.go; AGENTS.md 4.10 | R: `grep -n '^func [A-Z]' go/*.go`; `cat go/go.mod` |
| D5.9 | Go errors map each Rust variant: `ErrInvalidInput`, `ErrLength`, `ErrOverflow`, `ErrWrite`, with the types `InvalidInputError`, `LengthError`, `OverflowError`, `WriteError` and `errors.Is` works. | go/errors.go | C: `go test` of a one-off file outside go/ or read |
| D5.10 | Go cgo (`go/cgo/`) exports the same function names as Go pure for the functions it binds, with `float64` arguments, and maps C codes to the same Go errors. Functions missing from cgo and present in Go pure are listed. | go/cgo/spectralestcgo.go | R and C |
| D5.11 | Go pure and Go cgo replay the fixtures within the route tolerances and agree with each other and with C to the spec tolerance at a fresh point. | spec `validation` | C |
| D5.12 | Python ctypes (`python/pyrmathspectralest/`) exports each public function as snake-case (cosine_window, kaiser, dpss, coherent_gain, noise_bandwidth, polar, welch, periodogram, cross_spectrum, coherence, transfer_h1, transfer_h2, cross_spectrum_scratch_len, stft, istft, analytic_signal, multitaper, multitaper_adaptive, multitaper_f_test, lomb_scargle, fast_scratch_len, lomb_scargle_fast, false_alarm_probability, tone_frequency, naff, excess_variance, structure_function, interpolated_cross_correlation, discrete_correlation, correlation_interval, drw_*). | python/pyrmathspectralest/__init__.py, _lightcurve.py | R: `grep -n '^def [a-z]'` |
| D5.13 | Python errors: `SpectralEstError` (a `ValueError`) for input and length, `SpectralEstOverflowError` (also an `OverflowError`) for overflow; `make_error` maps every kind. Kinds `null` and `internal` map to a named class. | python/pyrmathspectralest/_native.py:20-42 | C: trigger each |
| D5.14 | The optional `std_dev` argument in Python and `stdDev` in JavaScript return the uncertainty of each output, as PLAN.md "Uncertainty" says. | PLAN.md "Uncertainty" | C |
| D5.15 | All bindings agree with the Rust crate at one fresh point per function, in f64, within the larger of the route tolerances. | spec `validation` | C: drive Rust, C, wasm, Go, Python from one point list |
| D5.16 | A binding or function absent on the base (pyo3, SIMD, Excel, other languages) is not a finding when an open row adds it. | task text | R |
| D6.1 | Each public item has a doc comment that states units, valid range, citation and the f32 rule. | AGENTS.md 4.2; owner decision D45 | R: `cargo doc` with `-D missing_docs` and a read of each item |
| D6.2 | The doc of each function says which f32 rule applies: formulas with published f64 coefficients (window coefficients, `kaiser`, Bessel) compute in f64 and round once; general algorithms (`welch`, `stft`, `cross_spectrum`) use the caller's type. | owner decision D45; spec `types` | R |
| D6.3 | Each public function has one example that compiles and runs. | AGENTS.md 4.2 | C: `cargo test --doc` |
| D6.4 | Each function doc lists its errors, and says whether `out` is unchanged. | AGENTS.md 4.2; PLAN.md "Design" | R |
| D6.5 | Each public function has an entry in docs/bibliography/functions.toml and a method section in docs/methods/, or a line with a reason in docs/missing-citations.txt. | AGENTS.md 3.4 | C: `python3 -I tools/bibliography.py --check` |
| D6.6 | The doc of each formula names a source that PROVENANCE.md permits; no source of the "Not permitted" list is named. | AGENTS.md 1.1-1.2; PROVENANCE.md | R: grep `FFTW`, `NFFT3` |
| D6.7 | README.md and CHANGELOG.md list each public function. | AGENTS.md 3.1 | R |
| D6.8 | Code, comments and docs name no build machine, no development branch and no absolute path of a machine. | AGENTS.md 1.4 | C: grep for `/home/` and `/Users/` |
| D6.9 | Documents use short sentences (ASD-STE100); a style finding never blocks. | AGENTS.md 4.6 | R: sample |
| D7.1 | Each fixture row of tests/fixtures/ comes from tools/oracle/gen_*.py, and the generator does not call the crate. | AGENTS.md 2.1, 2.3 | R: `grep -n 'ricemath' tools/oracle/*.py` returns nothing |
| D7.2 | tests/fixtures/ holds only cross.tsv, drw.tsv, values.tsv, and the MANIFEST hash check passes. | task text; MANIFEST | C: the MANIFEST check of tools/gate.sh |
| D7.3 | No test tolerance is wider than the spec states (compare each `validation` entry with the constant in its test). | spec `validation`; AGENTS.md 2.2 | R: per test, for the 23 specs |
| D7.4 | No test is `#[ignore]` without a reason string. | task text | C: `grep -rn '#\[ignore' tests/ src/ capi/ wasm/` |
| D7.5 | No `#[allow]` in the crate; each `#[expect]` has a reason and its count is in tools/lint/baseline.txt. | AGENTS.md 4.1 | C: grep |
| D7.6 | Each `validation` test named in spec/ exists under the named path and name. | spec `validation.test` | C: `cargo test -- --list` against the names |
| D7.7 | Each fixture row count in a spec (for example 60 for `cosine_window`, 32 for `welch`, 24 for the cross rows, 15 for `tone`) equals the row count in the fixture file. | spec `validation.what` | C: `awk` count per function column |
| D7.8 | Route-P and route-S tests (properties, self-consistency) are not the only test of a function that has an oracle available. | spec `validation.route` | R: list functions whose only route is P or S (for example `periodogram`, `false_alarm_probability`, `lomb_scargle_fast`, `structure_function`, `complex`) |
| D7.9 | `tools/gate.sh` ends with `GATE GREEN` on the base without network. | AGENTS.md 4.4 | C: run the gate with run-local TMPDIR and XDG_CACHE_HOME |

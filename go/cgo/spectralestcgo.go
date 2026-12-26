//go:build cgo

package spectralestcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm
#include "ricemath_spectral_est.h"
*/
import "C"

import (
	"math"
	"unsafe"

	se "ricemath.com/spectral-est"
)

// InternalError means the C library caught an unexpected failure (status 5).
type InternalError struct {
	Reason string
}

// Error gives the reason that the C library wrote.
func (e *InternalError) Error() string { return "internal error: " + e.Reason }

// at gives the address of the first element, or nil for an empty slice.
func at[E, T any](s []T) *E {
	if len(s) == 0 {
		return nil
	}
	return (*E)(unsafe.Pointer(unsafe.SliceData(s)))
}

// sz gives a C size. A negative count gives a huge size that the library rejects.
func sz(n int) C.size_t {
	return C.size_t(n)
}

// enum gives a C enumeration value. An unknown value stays unknown for the library.
func enum(n int) C.uint32_t {
	return C.uint32_t(n)
}

// detrendOf maps a Go detrend to the code of the C library (none is 0).
func detrendOf(d se.Detrend) C.uint32_t {
	switch d {
	case se.DetrendNone:
		return 0
	case se.DetrendConstant:
		return 1
	default:
		return enum(int(d) + 2)
	}
}

// text gives the bytes of a zero-terminated array as a string.
func text(a []C.uint8_t) string {
	b := make([]byte, 0, len(a))
	for _, c := range a {
		if c == 0 {
			break
		}
		b = append(b, byte(c))
	}
	return string(b)
}

// status maps the status of a C call and its error record to an error of
// package spectralest. The record has no sizes, so a LengthError has the name only.
func status(s C.int32_t, d *C.rm_detail) error {
	if s == C.RM_OK {
		return nil
	}
	name, reason := text(d.argument[:]), text(d.reason[:])
	switch s {
	case C.RM_LENGTH:
		return &se.LengthError{Name: name}
	case C.RM_OVERFLOW:
		return &se.OverflowError{Function: name}
	case C.RM_INVALID_INPUT, C.RM_NULL_POINTER:
		return &se.InvalidInputError{Name: name, Reason: reason}
	default:
		return &InternalError{Reason: reason}
	}
}

// bufU is a buffer of sizes with its staging array.
func bufU(s []C.size_t) C.rm_buffer_usize {
	return C.rm_buffer_usize{data: at[C.size_t](s), len: sz(len(s)), staging: at[C.size_t](make([]C.size_t, len(s)))}
}

const (
	streamNew = iota
	streamPush
	streamFinish
)

// fit gives the fit_mean code of the options.
func fit(o se.LombScargle) C.uint32_t {
	if o.FitMean {
		return 1
	}
	return 0
}

func viewF64(s []float64) C.rm_view_f64 {
	return C.rm_view_f64{data: at[C.double](s), len: sz(len(s))}
}

func bufF64(s []float64) C.rm_buffer_f64 {
	return C.rm_buffer_f64{data: at[C.double](s), len: sz(len(s)), staging: at[C.double](make([]float64, len(s)))}
}

func viewCF64(s []se.Complex[float64]) C.rm_view_complex_f64 {
	return C.rm_view_complex_f64{data: at[C.rm_complex_f64](s), len: sz(len(s))}
}

func bufCF64(s []se.Complex[float64]) C.rm_buffer_complex_f64 {
	return C.rm_buffer_complex_f64{data: at[C.rm_complex_f64](s), len: sz(len(s)), staging: at[C.rm_complex_f64](make([]se.Complex[float64], len(s)))}
}

func bufVF64(s []se.ComplexVariance[float64]) C.rm_buffer_complexvariance_f64 {
	return C.rm_buffer_complexvariance_f64{data: at[C.rm_complexvariance_f64](s), len: sz(len(s)), staging: at[C.rm_complexvariance_f64](make([]se.ComplexVariance[float64], len(s)))}
}

func cvalF64(c se.Complex[float64]) C.rm_complex_f64 {
	return C.rm_complex_f64{re: C.double(c.Re), im: C.double(c.Im)}
}

func viewF32(s []float32) C.rm_view_f32 {
	return C.rm_view_f32{data: at[C.float](s), len: sz(len(s))}
}

func bufF32(s []float32) C.rm_buffer_f32 {
	return C.rm_buffer_f32{data: at[C.float](s), len: sz(len(s)), staging: at[C.float](make([]float32, len(s)))}
}

func viewCF32(s []se.Complex[float32]) C.rm_view_complex_f32 {
	return C.rm_view_complex_f32{data: at[C.rm_complex_f32](s), len: sz(len(s))}
}

func bufCF32(s []se.Complex[float32]) C.rm_buffer_complex_f32 {
	return C.rm_buffer_complex_f32{data: at[C.rm_complex_f32](s), len: sz(len(s)), staging: at[C.rm_complex_f32](make([]se.Complex[float32], len(s)))}
}

func bufVF32(s []se.ComplexVariance[float32]) C.rm_buffer_complexvariance_f32 {
	return C.rm_buffer_complexvariance_f32{data: at[C.rm_complexvariance_f32](s), len: sz(len(s)), staging: at[C.rm_complexvariance_f32](make([]se.ComplexVariance[float32], len(s)))}
}

func cvalF32(c se.Complex[float32]) C.rm_complex_f32 {
	return C.rm_complex_f32{re: C.float(c.Re), im: C.float(c.Im)}
}

// NewCosineWindow is the Rust function cosine_window over the C library; see spectralest.NewCosineWindow.
func NewCosineWindow(window se.CosineWindow, symmetry se.Symmetry, out []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_cosine_window(C.rm_cosinewindowargs{window: enum(int(window)), symmetry: enum(int(symmetry)), out: bufF64(out)}, &d), &d)
}

// Kaiser is the Rust function kaiser over the C library; see spectralest.Kaiser.
func Kaiser(beta float64, out []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_kaiser(C.rm_kaiserargs{beta: C.double(beta), out: bufF64(out)}, &d), &d)
}

// CoherentGain is the Rust function coherent_gain over the C library; see spectralest.CoherentGain.
func CoherentGain(window []float64) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_coherent_gain(C.rm_coherentgainargs{window: viewF64(window), result: bufF64(r)}, &d), &d)
	return r[0], err
}

// NoiseBandwidth is the Rust function noise_bandwidth over the C library; see spectralest.NoiseBandwidth.
func NoiseBandwidth(window []float64) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_noise_bandwidth(C.rm_noisebandwidthargs{window: viewF64(window), result: bufF64(r)}, &d), &d)
	return r[0], err
}

// Dpss is the Rust function dpss over the C library; see spectralest.Dpss.
func Dpss(halfBandwidth float64, count int, out []float64, ratios []float64, work []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_dpss(C.rm_dpssargs{half_bandwidth: C.double(halfBandwidth), count: sz(count), out: bufF64(out), ratios: bufF64(ratios), work: bufF64(work)}, &d), &d)
}

// ComputeWelch is the Rust function welch over the C library; see spectralest.ComputeWelch.
func ComputeWelch(x []float64, rate float64, window []float64, options se.WelchOptions, power, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_welch(C.rm_welchargs{x: viewF64(x), rate: C.double(rate), window: viewF64(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), power: bufF64(power), scratch: bufF64(scratch)}, &d), &d)
}

// WelchU is the Rust function welch_u over the C library; see spectralest.WelchU.
func WelchU(x []float64, stdDev []float64, rate float64, window []float64, options se.WelchOptions, power []float64, uncertainty se.WelchUncertainty[float64], scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_welch_u(C.rm_welchuargs{x: viewF64(x), std_dev: viewF64(stdDev), rate: C.double(rate), window: viewF64(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), power: bufF64(power), uncertainty_std_dev: bufF64(uncertainty.StdDev), bias: bufF64(uncertainty.Bias), degrees_of_freedom: bufF64(uncertainty.DegreesOfFreedom), scratch: bufF64(scratch)}, &d), &d)
}

// Stft is the Rust function stft over the C library; see spectralest.Stft.
func Stft(x []float64, window []float64, hop int, out []se.Complex[float64], scratch []se.Complex[float64]) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_stft(C.rm_stftargs{x: viewF64(x), window: viewF64(window), hop: sz(hop), out: bufCF64(out), scratch: bufCF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// Istft is the Rust function istft over the C library; see spectralest.Istft.
func Istft(x []se.Complex[float64], window []float64, hop int, out []float64, scratch []se.Complex[float64]) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_istft(C.rm_istftargs{x: viewCF64(x), window: viewF64(window), hop: sz(hop), out: bufF64(out), scratch: bufCF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// AnalyticSignal is the Rust function analytic_signal over the C library; see spectralest.AnalyticSignal.
func AnalyticSignal(x []float64, out []se.Complex[float64], scratch []se.Complex[float64]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_analytic_signal(C.rm_analyticsignalargs{x: viewF64(x), out: bufCF64(out), scratch: bufCF64(scratch)}, &d), &d)
}

// StftU is the Rust function stft_u over the C library; see spectralest.StftU.
func StftU(x []float64, stdDev []float64, window []float64, hop int, out []se.Complex[float64], variance []se.ComplexVariance[float64], scratch []se.Complex[float64]) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_stft_u(C.rm_stftuargs{x: viewF64(x), std_dev: viewF64(stdDev), window: viewF64(window), hop: sz(hop), out: bufCF64(out), variance: bufVF64(variance), scratch: bufCF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// AnalyticSignalU is the Rust function analytic_signal_u over the C library; see spectralest.AnalyticSignalU.
func AnalyticSignalU(x []float64, stdDev []float64, out []se.Complex[float64], variance []se.ComplexVariance[float64], scratch []se.Complex[float64]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_analytic_signal_u(C.rm_analyticsignaluargs{x: viewF64(x), std_dev: viewF64(stdDev), out: bufCF64(out), variance: bufVF64(variance), scratch: bufCF64(scratch)}, &d), &d)
}

// Multitaper is the Rust function multitaper over the C library; see spectralest.Multitaper.
func Multitaper(x []float64, rate float64, tapers se.Tapers[float64], power []float64, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper(C.rm_multitaperargs{x: viewF64(x), rate: C.double(rate), half_bandwidth: C.double(tapers.HalfBandwidth), taper_count: sz(tapers.Count), power: bufF64(power), scratch: bufF64(scratch)}, &d), &d)
}

// MultitaperAdaptive is the Rust function multitaper_adaptive over the C library; see spectralest.MultitaperAdaptive.
func MultitaperAdaptive(x []float64, rate float64, tapers se.Tapers[float64], power []float64, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_adaptive(C.rm_multitaperadaptiveargs{x: viewF64(x), rate: C.double(rate), half_bandwidth: C.double(tapers.HalfBandwidth), taper_count: sz(tapers.Count), power: bufF64(power), scratch: bufF64(scratch)}, &d), &d)
}

// MultitaperFTest is the Rust function multitaper_f_test over the C library; see spectralest.MultitaperFTest.
func MultitaperFTest(x []float64, rate float64, tapers se.Tapers[float64], f []float64, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_f_test(C.rm_multitaperftestargs{x: viewF64(x), rate: C.double(rate), half_bandwidth: C.double(tapers.HalfBandwidth), taper_count: sz(tapers.Count), f: bufF64(f), scratch: bufF64(scratch)}, &d), &d)
}

// MultitaperU is the Rust function multitaper_u over the C library; see spectralest.MultitaperU.
func MultitaperU(x []float64, stdDev []float64, rate float64, tapers se.Tapers[float64], weighting se.Weighting, power []float64, uncertainty se.MultitaperUncertainty[float64], scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_u(C.rm_multitaperuargs{x: viewF64(x), std_dev: viewF64(stdDev), rate: C.double(rate), half_bandwidth: C.double(tapers.HalfBandwidth), taper_count: sz(tapers.Count), weighting: enum(int(weighting)), power: bufF64(power), uncertainty_std_dev: bufF64(uncertainty.StdDev), bias: bufF64(uncertainty.Bias), degrees_of_freedom: bufF64(uncertainty.DegreesOfFreedom), scratch: bufF64(scratch)}, &d), &d)
}

// NewLombScargle is the Rust function lomb_scargle over the C library; see spectralest.NewLombScargle.
func NewLombScargle(t, y, stdDev, frequencies []float64, options se.LombScargle, power []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_lomb_scargle(C.rm_lombscargleargs{t: viewF64(t), y: viewF64(y), std_dev: viewF64(stdDev), frequencies: viewF64(frequencies), terms: sz(options.Terms), fit_mean: fit(options), power: bufF64(power)}, &d), &d)
}

// FastScratchLen is the Rust function fast_scratch_len over the C library; see spectralest.FastScratchLen.
func FastScratchLen(count int, options se.LombScargle) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_fast_scratch_len(C.rm_fastscratchlenargs{count: sz(count), terms: sz(options.Terms), fit_mean: fit(options), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// LombScargleFast is the Rust function lomb_scargle_fast over the C library; see spectralest.LombScargleFast.
func LombScargleFast(t, y, stdDev, frequencies []float64, options se.LombScargle, power []float64, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_lomb_scargle_fast(C.rm_lombscarglefastargs{t: viewF64(t), y: viewF64(y), std_dev: viewF64(stdDev), frequencies: viewF64(frequencies), terms: sz(options.Terms), fit_mean: fit(options), power: bufF64(power), scratch: bufF64(scratch)}, &d), &d)
}

// LombScargleU is the Rust function lomb_scargle_u over the C library; see spectralest.LombScargleU.
func LombScargleU(t, y, stdDev, frequencies []float64, options se.LombScargle, power []float64, uncertainty se.LombScargleUncertainty[float64]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_lomb_scargle_u(C.rm_lombscargleuargs{t: viewF64(t), y: viewF64(y), std_dev: viewF64(stdDev), frequencies: viewF64(frequencies), terms: sz(options.Terms), fit_mean: fit(options), power: bufF64(power), uncertainty_std_dev: bufF64(uncertainty.StdDev), bias: bufF64(uncertainty.Bias)}, &d), &d)
}

// FalseAlarmProbability is the Rust function false_alarm_probability over the C library; see spectralest.FalseAlarmProbability.
func FalseAlarmProbability(power float64, samples int, options se.LombScargle) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_false_alarm_probability(C.rm_falsealarmprobabilityargs{power: C.double(power), samples: sz(samples), terms: sz(options.Terms), fit_mean: fit(options), result: bufF64(r)}, &d), &d)
	return r[0], err
}

// ToneFrequency is the Rust function tone_frequency over the C library; see spectralest.ToneFrequency.
func ToneFrequency(x, work []se.Complex[float64]) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_tone_frequency(C.rm_tonefrequencyargs{x: viewCF64(x), work: bufCF64(work), result: bufF64(r)}, &d), &d)
	return r[0], err
}

// ToneFrequencyU is the Rust function tone_frequency_u over the C library; see spectralest.ToneFrequencyU.
func ToneFrequencyU(x, stdDev, work []se.Complex[float64]) (float64, float64, error) {
	var r, g [1]C.rm_toneresult_f64
	var d C.rm_detail
	err := status(C.rm_spectralest_tone_frequency_u(C.rm_tonefrequencyuargs{x: viewCF64(x), std_dev: viewCF64(stdDev), work: bufCF64(work), result: C.rm_buffer_toneresult_f64{data: &r[0], len: 1, staging: &g[0]}}, &d), &d)
	return float64(r[0].frequency), float64(r[0].std_dev), err
}

// Naff is the Rust function naff over the C library; see spectralest.Naff.
func Naff(x []se.Complex[float64], count int, out []float64, work []se.Complex[float64]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_naff(C.rm_naffargs{x: viewCF64(x), count: sz(count), out: bufF64(out), work: bufCF64(work)}, &d), &d)
}

// NewPolar is the Rust function polar over the C library; see spectralest.NewPolar.
func NewPolar(value se.Complex[float64], variance se.ComplexVariance[float64]) (se.Polar[float64], error) {
	var r, g [1]C.rm_polar_f64
	var d C.rm_detail
	err := status(C.rm_spectralest_polar(C.rm_polarargs{value: cvalF64(value), variance: C.rm_complexvariance_f64{re: C.double(variance.Re), im: C.double(variance.Im), covariance: C.double(variance.Covariance)}, result: C.rm_buffer_polar_f64{data: &r[0], len: 1, staging: &g[0]}}, &d), &d)
	p := se.Polar[float64]{Amplitude: float64(r[0].amplitude), AmplitudeStdDev: float64(r[0].amplitude_std_dev), Phase: float64(r[0].phase), PhaseStdDev: float64(r[0].phase_std_dev)}
	return p, err
}

// Welch is a Welch average that takes its samples in blocks. It is the Rust
// Welch over the C library (rm_spectralest_welch_new, _push and _finish). The
// C library keeps no state, so the value keeps the sample archive and each
// Push replays the history: its cost grows with the samples so far.
type Welch struct {
	rate    float64
	window  []float64
	options se.WelchOptions
	power   []float64
	scratch []float64
	archive []float64
	used    [1]C.size_t
}

// step runs one operation of the stream with the archive and the block x.
func (w *Welch) step(op int, x []float64) (int, error) {
	var d C.rm_detail
	n := make([]C.size_t, 1)
	args := C.rm_welchstreamargs{
		rate: C.double(w.rate), overlap: sz(w.options.Overlap), detrend: detrendOf(w.options.Detrend),
		scaling: enum(int(w.options.Scaling)), window: viewF64(w.window), x: viewF64(x),
		archive: bufF64(w.archive), used: bufU(w.used[:]), result: bufU(n),
		power: bufF64(w.power), scratch: bufF64(w.scratch),
	}
	var s C.int32_t
	switch op {
	case streamNew:
		s = C.rm_spectralest_welch_new(args, &d)
	case streamPush:
		s = C.rm_spectralest_welch_push(args, &d)
	default:
		s = C.rm_spectralest_welch_finish(args, &d)
	}
	err := status(s, &d)
	return int(n[0]), err
}

// NewWelch starts a Welch average (Rust Welch::new); see spectralest.NewWelch.
// The value keeps power and scratch until Finish.
func NewWelch(rate float64, window []float64, options se.WelchOptions, power, scratch []float64) (*Welch, error) {
	w := &Welch{rate: rate, window: window, options: options, power: power, scratch: scratch}
	if _, err := w.step(streamNew, nil); err != nil {
		return nil, err
	}
	return w, nil
}

// Push adds a block of samples (Rust Welch::push). An error changes no data.
func (w *Welch) Push(x []float64) error {
	before := len(w.archive)
	w.archive = append(w.archive, make([]float64, len(x))...)
	if _, err := w.step(streamPush, x); err != nil {
		w.archive = w.archive[:before]
		return err
	}
	return nil
}

// Finish normalizes the power and gives the number of complete segments
// (Rust Welch::finish).
func (w *Welch) Finish() (int, error) { return w.step(streamFinish, nil) }

// NewCosineWindowF32 is the Rust function cosine_window over the C library; see spectralest.NewCosineWindow.
func NewCosineWindowF32(window se.CosineWindow, symmetry se.Symmetry, out []float32) error {
	var d C.rm_detail
	return status(C.rm_spectralest_cosine_window_f32(C.rm_cosinewindowargsf32{window: enum(int(window)), symmetry: enum(int(symmetry)), out: bufF32(out)}, &d), &d)
}

// KaiserF32 is the Rust function kaiser over the C library; see spectralest.Kaiser.
func KaiserF32(beta float32, out []float32) error {
	var d C.rm_detail
	return status(C.rm_spectralest_kaiser_f32(C.rm_kaiserargsf32{beta: C.float(beta), out: bufF32(out)}, &d), &d)
}

// CoherentGainF32 is the Rust function coherent_gain over the C library; see spectralest.CoherentGain.
func CoherentGainF32(window []float32) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_coherent_gain_f32(C.rm_coherentgainargsf32{window: viewF32(window), result: bufF32(r)}, &d), &d)
	return r[0], err
}

// NoiseBandwidthF32 is the Rust function noise_bandwidth over the C library; see spectralest.NoiseBandwidth.
func NoiseBandwidthF32(window []float32) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_noise_bandwidth_f32(C.rm_noisebandwidthargsf32{window: viewF32(window), result: bufF32(r)}, &d), &d)
	return r[0], err
}

// DpssF32 is the Rust function dpss over the C library; see spectralest.Dpss.
func DpssF32(halfBandwidth float32, count int, out []float32, ratios []float32, work []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_dpss_f32(C.rm_dpssargsf32{half_bandwidth: C.float(halfBandwidth), count: sz(count), out: bufF32(out), ratios: bufF32(ratios), work: bufF64(work)}, &d), &d)
}

// ComputeWelchF32 is the Rust function welch over the C library; see spectralest.ComputeWelch.
func ComputeWelchF32(x []float32, rate float32, window []float32, options se.WelchOptions, power, scratch []float32) error {
	var d C.rm_detail
	return status(C.rm_spectralest_welch_f32(C.rm_welchargsf32{x: viewF32(x), rate: C.float(rate), window: viewF32(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), power: bufF32(power), scratch: bufF32(scratch)}, &d), &d)
}

// WelchUF32 is the Rust function welch_u over the C library; see spectralest.WelchU.
func WelchUF32(x []float32, stdDev []float32, rate float32, window []float32, options se.WelchOptions, power []float32, uncertainty se.WelchUncertainty[float32], scratch []float32) error {
	var d C.rm_detail
	return status(C.rm_spectralest_welch_u_f32(C.rm_welchuargsf32{x: viewF32(x), std_dev: viewF32(stdDev), rate: C.float(rate), window: viewF32(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), power: bufF32(power), uncertainty_std_dev: bufF32(uncertainty.StdDev), bias: bufF32(uncertainty.Bias), degrees_of_freedom: bufF32(uncertainty.DegreesOfFreedom), scratch: bufF32(scratch)}, &d), &d)
}

// StftF32 is the Rust function stft over the C library; see spectralest.Stft.
func StftF32(x []float32, window []float32, hop int, out []se.Complex[float32], scratch []se.Complex[float32]) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_stft_f32(C.rm_stftargsf32{x: viewF32(x), window: viewF32(window), hop: sz(hop), out: bufCF32(out), scratch: bufCF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// IstftF32 is the Rust function istft over the C library; see spectralest.Istft.
func IstftF32(x []se.Complex[float32], window []float32, hop int, out []float32, scratch []se.Complex[float32]) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_istft_f32(C.rm_istftargsf32{x: viewCF32(x), window: viewF32(window), hop: sz(hop), out: bufF32(out), scratch: bufCF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// AnalyticSignalF32 is the Rust function analytic_signal over the C library; see spectralest.AnalyticSignal.
func AnalyticSignalF32(x []float32, out []se.Complex[float32], scratch []se.Complex[float32]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_analytic_signal_f32(C.rm_analyticsignalargsf32{x: viewF32(x), out: bufCF32(out), scratch: bufCF32(scratch)}, &d), &d)
}

// StftUF32 is the Rust function stft_u over the C library; see spectralest.StftU.
func StftUF32(x []float32, stdDev []float32, window []float32, hop int, out []se.Complex[float32], variance []se.ComplexVariance[float32], scratch []se.Complex[float32]) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_stft_u_f32(C.rm_stftuargsf32{x: viewF32(x), std_dev: viewF32(stdDev), window: viewF32(window), hop: sz(hop), out: bufCF32(out), variance: bufVF32(variance), scratch: bufCF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// AnalyticSignalUF32 is the Rust function analytic_signal_u over the C library; see spectralest.AnalyticSignalU.
func AnalyticSignalUF32(x []float32, stdDev []float32, out []se.Complex[float32], variance []se.ComplexVariance[float32], scratch []se.Complex[float32]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_analytic_signal_u_f32(C.rm_analyticsignaluargsf32{x: viewF32(x), std_dev: viewF32(stdDev), out: bufCF32(out), variance: bufVF32(variance), scratch: bufCF32(scratch)}, &d), &d)
}

// MultitaperF32 is the Rust function multitaper over the C library; see spectralest.Multitaper.
func MultitaperF32(x []float32, rate float32, tapers se.Tapers[float32], power []float32, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_f32(C.rm_multitaperargsf32{x: viewF32(x), rate: C.float(rate), half_bandwidth: C.float(tapers.HalfBandwidth), taper_count: sz(tapers.Count), power: bufF32(power), scratch: bufF64(scratch)}, &d), &d)
}

// MultitaperAdaptiveF32 is the Rust function multitaper_adaptive over the C library; see spectralest.MultitaperAdaptive.
func MultitaperAdaptiveF32(x []float32, rate float32, tapers se.Tapers[float32], power []float32, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_adaptive_f32(C.rm_multitaperadaptiveargsf32{x: viewF32(x), rate: C.float(rate), half_bandwidth: C.float(tapers.HalfBandwidth), taper_count: sz(tapers.Count), power: bufF32(power), scratch: bufF64(scratch)}, &d), &d)
}

// MultitaperFTestF32 is the Rust function multitaper_f_test over the C library; see spectralest.MultitaperFTest.
func MultitaperFTestF32(x []float32, rate float32, tapers se.Tapers[float32], f []float32, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_f_test_f32(C.rm_multitaperftestargsf32{x: viewF32(x), rate: C.float(rate), half_bandwidth: C.float(tapers.HalfBandwidth), taper_count: sz(tapers.Count), f: bufF32(f), scratch: bufF64(scratch)}, &d), &d)
}

// MultitaperUF32 is the Rust function multitaper_u over the C library; see spectralest.MultitaperU.
func MultitaperUF32(x []float32, stdDev []float32, rate float32, tapers se.Tapers[float32], weighting se.Weighting, power []float32, uncertainty se.MultitaperUncertainty[float32], scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_multitaper_u_f32(C.rm_multitaperuargsf32{x: viewF32(x), std_dev: viewF32(stdDev), rate: C.float(rate), half_bandwidth: C.float(tapers.HalfBandwidth), taper_count: sz(tapers.Count), weighting: enum(int(weighting)), power: bufF32(power), uncertainty_std_dev: bufF32(uncertainty.StdDev), bias: bufF32(uncertainty.Bias), degrees_of_freedom: bufF32(uncertainty.DegreesOfFreedom), scratch: bufF64(scratch)}, &d), &d)
}

// NewLombScargleF32 is the Rust function lomb_scargle over the C library; see spectralest.NewLombScargle.
func NewLombScargleF32(t, y, stdDev, frequencies []float32, options se.LombScargle, power []float32) error {
	var d C.rm_detail
	return status(C.rm_spectralest_lomb_scargle_f32(C.rm_lombscargleargsf32{t: viewF32(t), y: viewF32(y), std_dev: viewF32(stdDev), frequencies: viewF32(frequencies), terms: sz(options.Terms), fit_mean: fit(options), power: bufF32(power)}, &d), &d)
}

// FastScratchLenF32 is the Rust function fast_scratch_len over the C library; see spectralest.FastScratchLen.
func FastScratchLenF32(count int, options se.LombScargle) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_fast_scratch_len_f32(C.rm_fastscratchlenargsf32{count: sz(count), terms: sz(options.Terms), fit_mean: fit(options), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// LombScargleFastF32 is the Rust function lomb_scargle_fast over the C library; see spectralest.LombScargleFast.
func LombScargleFastF32(t, y, stdDev, frequencies []float32, options se.LombScargle, power []float32, scratch []float64) error {
	var d C.rm_detail
	return status(C.rm_spectralest_lomb_scargle_fast_f32(C.rm_lombscarglefastargsf32{t: viewF32(t), y: viewF32(y), std_dev: viewF32(stdDev), frequencies: viewF32(frequencies), terms: sz(options.Terms), fit_mean: fit(options), power: bufF32(power), scratch: bufF64(scratch)}, &d), &d)
}

// LombScargleUF32 is the Rust function lomb_scargle_u over the C library; see spectralest.LombScargleU.
func LombScargleUF32(t, y, stdDev, frequencies []float32, options se.LombScargle, power []float32, uncertainty se.LombScargleUncertainty[float32]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_lomb_scargle_u_f32(C.rm_lombscargleuargsf32{t: viewF32(t), y: viewF32(y), std_dev: viewF32(stdDev), frequencies: viewF32(frequencies), terms: sz(options.Terms), fit_mean: fit(options), power: bufF32(power), uncertainty_std_dev: bufF32(uncertainty.StdDev), bias: bufF32(uncertainty.Bias)}, &d), &d)
}

// FalseAlarmProbabilityF32 is the Rust function false_alarm_probability over the C library; see spectralest.FalseAlarmProbability.
func FalseAlarmProbabilityF32(power float32, samples int, options se.LombScargle) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_false_alarm_probability_f32(C.rm_falsealarmprobabilityargsf32{power: C.float(power), samples: sz(samples), terms: sz(options.Terms), fit_mean: fit(options), result: bufF32(r)}, &d), &d)
	return r[0], err
}

// ToneFrequencyF32 is the Rust function tone_frequency over the C library; see spectralest.ToneFrequency.
func ToneFrequencyF32(x, work []se.Complex[float32]) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_tone_frequency_f32(C.rm_tonefrequencyargsf32{x: viewCF32(x), work: bufCF32(work), result: bufF32(r)}, &d), &d)
	return r[0], err
}

// ToneFrequencyUF32 is the Rust function tone_frequency_u over the C library; see spectralest.ToneFrequencyU.
func ToneFrequencyUF32(x, stdDev, work []se.Complex[float32]) (float32, float32, error) {
	var r, g [1]C.rm_toneresult_f32
	var d C.rm_detail
	err := status(C.rm_spectralest_tone_frequency_u_f32(C.rm_tonefrequencyuargsf32{x: viewCF32(x), std_dev: viewCF32(stdDev), work: bufCF32(work), result: C.rm_buffer_toneresult_f32{data: &r[0], len: 1, staging: &g[0]}}, &d), &d)
	return float32(r[0].frequency), float32(r[0].std_dev), err
}

// NaffF32 is the Rust function naff over the C library; see spectralest.Naff.
func NaffF32(x []se.Complex[float32], count int, out []float32, work []se.Complex[float32]) error {
	var d C.rm_detail
	return status(C.rm_spectralest_naff_f32(C.rm_naffargsf32{x: viewCF32(x), count: sz(count), out: bufF32(out), work: bufCF32(work)}, &d), &d)
}

// NewPolarF32 is the Rust function polar over the C library; see spectralest.NewPolar.
func NewPolarF32(value se.Complex[float32], variance se.ComplexVariance[float32]) (se.Polar[float32], error) {
	var r, g [1]C.rm_polar_f32
	var d C.rm_detail
	err := status(C.rm_spectralest_polar_f32(C.rm_polarargsf32{value: cvalF32(value), variance: C.rm_complexvariance_f32{re: C.float(variance.Re), im: C.float(variance.Im), covariance: C.float(variance.Covariance)}, result: C.rm_buffer_polar_f32{data: &r[0], len: 1, staging: &g[0]}}, &d), &d)
	p := se.Polar[float32]{Amplitude: float32(r[0].amplitude), AmplitudeStdDev: float32(r[0].amplitude_std_dev), Phase: float32(r[0].phase), PhaseStdDev: float32(r[0].phase_std_dev)}
	return p, err
}

// WelchF32 is a Welch average that takes its samples in blocks. It is the Rust
// Welch over the C library (rm_spectralest_welch_new, _push and _finish). The
// C library keeps no state, so the value keeps the sample archive and each
// Push replays the history: its cost grows with the samples so far.
type WelchF32 struct {
	rate    float32
	window  []float32
	options se.WelchOptions
	power   []float32
	scratch []float32
	archive []float32
	used    [1]C.size_t
}

// step runs one operation of the stream with the archive and the block x.
func (w *WelchF32) step(op int, x []float32) (int, error) {
	var d C.rm_detail
	n := make([]C.size_t, 1)
	args := C.rm_welchstreamargsf32{
		rate: C.float(w.rate), overlap: sz(w.options.Overlap), detrend: detrendOf(w.options.Detrend),
		scaling: enum(int(w.options.Scaling)), window: viewF32(w.window), x: viewF32(x),
		archive: bufF32(w.archive), used: bufU(w.used[:]), result: bufU(n),
		power: bufF32(w.power), scratch: bufF32(w.scratch),
	}
	var s C.int32_t
	switch op {
	case streamNew:
		s = C.rm_spectralest_welch_new_f32(args, &d)
	case streamPush:
		s = C.rm_spectralest_welch_push_f32(args, &d)
	default:
		s = C.rm_spectralest_welch_finish_f32(args, &d)
	}
	err := status(s, &d)
	return int(n[0]), err
}

// NewWelchF32 starts a Welch average (Rust Welch::new); see spectralest.NewWelch.
// The value keeps power and scratch until Finish.
func NewWelchF32(rate float32, window []float32, options se.WelchOptions, power, scratch []float32) (*WelchF32, error) {
	w := &WelchF32{rate: rate, window: window, options: options, power: power, scratch: scratch}
	if _, err := w.step(streamNew, nil); err != nil {
		return nil, err
	}
	return w, nil
}

// Push adds a block of samples (Rust Welch::push). An error changes no data.
func (w *WelchF32) Push(x []float32) error {
	before := len(w.archive)
	w.archive = append(w.archive, make([]float32, len(x))...)
	if _, err := w.step(streamPush, x); err != nil {
		w.archive = w.archive[:before]
		return err
	}
	return nil
}

// Finish normalizes the power and gives the number of complete segments
// (Rust Welch::finish).
func (w *WelchF32) Finish() (int, error) { return w.step(streamFinish, nil) }

// bufU64 gives a staged buffer of pair counts.
func bufU64(s []uint64) C.rm_buffer_u64 {
	return C.rm_buffer_u64{data: at[C.uint64_t](s), len: sz(len(s)), staging: at[C.uint64_t](make([]uint64, len(s)))}
}

// Periodogram calls the C library; see spectralest.Periodogram for the rule and errors.
func Periodogram(x []float64, rate float64, window []float64, scaling se.Scaling, detrend se.Detrend, power, scratch []float64) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_periodogram(C.rm_periodogramargs{x: viewF64(x), rate: C.double(rate), window: viewF64(window), scaling: enum(int(scaling)), detrend: detrendOf(detrend), out: bufF64(power), scratch: bufF64(scratch)}, &d), &d)
	return err
}

// CrossSpectrum calls the C library; see spectralest.CrossSpectrum for the rule and errors.
func CrossSpectrum(x, y []float64, rate float64, window []float64, options se.WelchOptions, out []se.Complex[float64], scratch []float64) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_cross_spectrum(C.rm_crossargs{x: viewF64(x), y: viewF64(y), rate: C.double(rate), window: viewF64(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufCF64(out), scratch: bufF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// TransferH1 calls the C library; see spectralest.TransferH1 for the rule and errors.
func TransferH1(x, y []float64, rate float64, window []float64, options se.WelchOptions, out []se.Complex[float64], scratch []float64) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_transfer_h1(C.rm_crossargs{x: viewF64(x), y: viewF64(y), rate: C.double(rate), window: viewF64(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufCF64(out), scratch: bufF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// TransferH2 calls the C library; see spectralest.TransferH2 for the rule and errors.
func TransferH2(x, y []float64, rate float64, window []float64, options se.WelchOptions, out []se.Complex[float64], scratch []float64) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_transfer_h2(C.rm_crossargs{x: viewF64(x), y: viewF64(y), rate: C.double(rate), window: viewF64(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufCF64(out), scratch: bufF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// Coherence calls the C library; see spectralest.Coherence for the rule and errors.
func Coherence(x, y []float64, rate float64, window []float64, options se.WelchOptions, out []float64, scratch []float64) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_coherence(C.rm_coherenceargs{x: viewF64(x), y: viewF64(y), rate: C.double(rate), window: viewF64(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufF64(out), scratch: bufF64(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// CrossSpectrumScratchLen calls the C library; see spectralest.CrossSpectrumScratchLen for the rule and errors.
func CrossSpectrumScratchLen(n int) (int, bool) {
	if n < 0 {
		return 0, false
	}
	r := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_cross_spectrum_scratch_len(C.rm_crossscratchlenargs{n: sz(n), result: bufU(r)}, &d), &d)
	if err != nil || uint64(r[0]) > uint64(^uint(0)>>1) {
		return 0, false
	}
	return int(r[0]), true
}

// DrwCovariance calls the C library; see spectralest.DrwCovariance for the rule and errors.
func DrwCovariance(x float64, walk se.DampedRandomWalk[float64]) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_covariance(C.rm_drwmodelargs{x: C.double(x), std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r)}, &d), &d)
	return r[0], err
}

// DrwCovarianceU calls the C library; see spectralest.DrwCovarianceU for the rule and errors.
func DrwCovarianceU(x float64, walk se.DampedRandomWalk[float64], stdDevU, tauU float64) (float64, float64, error) {
	r := make([]float64, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_covariance_u(C.rm_drwmodeluargs{x: C.double(x), std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r), std_dev_u: C.double(stdDevU), tau_u: C.double(tauU)}, &d), &d)
	return r[0], r[1], err
}

// DrwStructureFunction calls the C library; see spectralest.DrwStructureFunction for the rule and errors.
func DrwStructureFunction(x float64, walk se.DampedRandomWalk[float64]) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_structure_function(C.rm_drwmodelargs{x: C.double(x), std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r)}, &d), &d)
	return r[0], err
}

// DrwStructureFunctionU calls the C library; see spectralest.DrwStructureFunctionU for the rule and errors.
func DrwStructureFunctionU(x float64, walk se.DampedRandomWalk[float64], stdDevU, tauU float64) (float64, float64, error) {
	r := make([]float64, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_structure_function_u(C.rm_drwmodeluargs{x: C.double(x), std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r), std_dev_u: C.double(stdDevU), tau_u: C.double(tauU)}, &d), &d)
	return r[0], r[1], err
}

// DrwPower calls the C library; see spectralest.DrwPower for the rule and errors.
func DrwPower(x float64, walk se.DampedRandomWalk[float64]) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_power(C.rm_drwmodelargs{x: C.double(x), std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r)}, &d), &d)
	return r[0], err
}

// DrwPowerU calls the C library; see spectralest.DrwPowerU for the rule and errors.
func DrwPowerU(x float64, walk se.DampedRandomWalk[float64], stdDevU, tauU float64) (float64, float64, error) {
	r := make([]float64, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_power_u(C.rm_drwmodeluargs{x: C.double(x), std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r), std_dev_u: C.double(stdDevU), tau_u: C.double(tauU)}, &d), &d)
	return r[0], r[1], err
}

// BendingPowerLaw calls the C library; see spectralest.BendingPowerLaw for the rule and errors.
func BendingPowerLaw(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh float64) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_bending_power_law(C.rm_powerlawargs{frequency: C.double(frequency), amplitude: C.double(amplitude), knee_frequency: C.double(kneeFrequency), slope_low: C.double(slopeLow), slope_high: C.double(slopeHigh), out: bufF64(r)}, &d), &d)
	return r[0], err
}

// BrokenPowerLaw calls the C library; see spectralest.BrokenPowerLaw for the rule and errors.
func BrokenPowerLaw(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh float64) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_broken_power_law(C.rm_powerlawargs{frequency: C.double(frequency), amplitude: C.double(amplitude), knee_frequency: C.double(kneeFrequency), slope_low: C.double(slopeLow), slope_high: C.double(slopeHigh), out: bufF64(r)}, &d), &d)
	return r[0], err
}

// DrwFromDrivingAmplitude calls the C library; see spectralest.DrwFromDrivingAmplitude for the rule and errors.
func DrwFromDrivingAmplitude(amplitude, tau float64) (se.DampedRandomWalk[float64], error) {
	r := make([]float64, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_from_driving_amplitude(C.rm_drwwalkargs{amplitude: C.double(amplitude), tau: C.double(tau), out: bufF64(r)}, &d), &d)
	return se.DampedRandomWalk[float64]{StdDev: r[0], Tau: r[1]}, err
}

// DrwFromSfInfinity calls the C library; see spectralest.DrwFromSfInfinity for the rule and errors.
func DrwFromSfInfinity(amplitude, tau float64) (se.DampedRandomWalk[float64], error) {
	r := make([]float64, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_from_sf_infinity(C.rm_drwwalkargs{amplitude: C.double(amplitude), tau: C.double(tau), out: bufF64(r)}, &d), &d)
	return se.DampedRandomWalk[float64]{StdDev: r[0], Tau: r[1]}, err
}

// DrwLogLikelihood calls the C library; see spectralest.DrwLogLikelihood for the rule and errors.
func DrwLogLikelihood(t, y, stdDev []float64, mean float64, walk se.DampedRandomWalk[float64]) (float64, error) {
	r := make([]float64, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_log_likelihood(C.rm_drwlikelihoodargs{t: viewF64(t), y: viewF64(y), std_dev: viewF64(stdDev), mean: C.double(mean), walk_std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r)}, &d), &d)
	return r[0], err
}

// DrwFitMean calls the C library; see spectralest.DrwFitMean for the rule and errors.
func DrwFitMean(t, y, stdDev []float64, walk se.DampedRandomWalk[float64]) (se.DrwMean[float64], error) {
	r := make([]float64, 3)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_fit_mean(C.rm_drwfitmeanargs{t: viewF64(t), y: viewF64(y), std_dev: viewF64(stdDev), walk_std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), out: bufF64(r)}, &d), &d)
	return se.DrwMean[float64]{Mean: r[0], StdErr: r[1], LogLikelihood: r[2]}, err
}

// DrwSimulate calls the C library; see spectralest.DrwSimulate for the rule and errors.
func DrwSimulate(t, stdDev []float64, mean float64, walk se.DampedRandomWalk[float64], seed uint64, out []float64) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_simulate(C.rm_drwsimulateargs{t: viewF64(t), std_dev: viewF64(stdDev), mean: C.double(mean), walk_std_dev: C.double(walk.StdDev), tau: C.double(walk.Tau), seed: C.uint64_t(seed), out: bufF64(out)}, &d), &d)
	return err
}

// StructureFunction calls the C library; see spectralest.StructureFunction for the rule and errors.
func StructureFunction(t, y, stdDev, lagEdges []float64, estimator se.StructureEstimator, squared []float64, pairs []uint64, work []float64) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_structure_function(C.rm_structurefunctionargs{t: viewF64(t), y: viewF64(y), std_dev: viewF64(stdDev), lag_edges: viewF64(lagEdges), estimator: enum(int(estimator)), squared: bufF64(squared), pairs: bufU64(pairs), work: bufF64(work)}, &d), &d)
	return err
}

// InterpolatedCrossCorrelation calls the C library; see spectralest.InterpolatedCrossCorrelation for the rule and errors.
func InterpolatedCrossCorrelation(tA, a, tB, b, lags []float64, mode se.Interpolate, minPairs int, correlation []float64, pairs []int) error {
	if minPairs < 0 {
		return &se.InvalidInputError{Name: "min_pairs", Reason: "at least 3 pairs are needed"}
	}
	p := make([]C.size_t, len(pairs))
	var d C.rm_detail
	err := status(C.rm_spectralest_interpolated_cross_correlation(C.rm_interpolatedcorrelationargs{t_a: viewF64(tA), a: viewF64(a), t_b: viewF64(tB), b: viewF64(b), lags: viewF64(lags), mode: enum(int(mode)), min_pairs: sz(minPairs), correlation: bufF64(correlation), pairs: bufU(p)}, &d), &d)
	if err == nil {
		for i, v := range p {
			pairs[i] = int(v)
		}
	}
	return err
}

// DiscreteCorrelation calls the C library; see spectralest.DiscreteCorrelation for the rule and errors.
func DiscreteCorrelation(tA, a, stdDevA, tB, b, stdDevB, lagEdges []float64, correlation, stdErr []float64, pairs []uint64, work []float64) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_discrete_correlation(C.rm_discretecorrelationargs{t_a: viewF64(tA), a: viewF64(a), std_dev_a: viewF64(stdDevA), t_b: viewF64(tB), b: viewF64(b), std_dev_b: viewF64(stdDevB), lag_edges: viewF64(lagEdges), correlation: bufF64(correlation), std_err: bufF64(stdErr), pairs: bufU64(pairs), work: bufF64(work)}, &d), &d)
	return err
}

// ExcessVarianceOf calls the C library; see spectralest.ExcessVarianceOf for the rule and errors.
func ExcessVarianceOf(y, stdDev []float64) (se.ExcessVariance[float64], error) {
	r := make([]float64, 8)
	var d C.rm_detail
	err := status(C.rm_spectralest_excess_variance(C.rm_excessvarianceargs{y: viewF64(y), std_dev: viewF64(stdDev), out: bufF64(r)}, &d), &d)
	if err != nil {
		return se.ExcessVariance[float64]{}, err
	}
	return se.ExcessVariance[float64]{Mean: r[0], Variance: r[1], NoiseVariance: r[2], ExcessVariance: r[3], Normalized: r[4], NormalizedStdErr: r[5], FractionalVariability: r[6], FractionalVariabilityStdErr: r[7], HasFractional: !math.IsNaN(float64(r[6]))}, nil
}

// CorrelationIntervalOf calls the C library; see spectralest.CorrelationIntervalOf for the rule and errors.
func CorrelationIntervalOf(r float64, pairs int) (se.CorrelationInterval[float64], error) {
	if pairs < 0 {
		return se.CorrelationInterval[float64]{}, &se.InvalidInputError{Name: "pairs", Reason: "at least 4 pairs are needed"}
	}
	out := make([]float64, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_correlation_interval(C.rm_correlationintervalargs{r: C.double(r), pairs: sz(pairs), out: bufF64(out)}, &d), &d)
	return se.CorrelationInterval[float64]{LowerError: out[0], UpperError: out[1]}, err
}

// PeriodogramF32 calls the C library; see spectralest.Periodogram for the rule and errors.
func PeriodogramF32(x []float32, rate float32, window []float32, scaling se.Scaling, detrend se.Detrend, power, scratch []float32) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_periodogram_f32(C.rm_periodogramargsf32{x: viewF32(x), rate: C.float(rate), window: viewF32(window), scaling: enum(int(scaling)), detrend: detrendOf(detrend), out: bufF32(power), scratch: bufF32(scratch)}, &d), &d)
	return err
}

// CrossSpectrumF32 calls the C library; see spectralest.CrossSpectrum for the rule and errors.
func CrossSpectrumF32(x, y []float32, rate float32, window []float32, options se.WelchOptions, out []se.Complex[float32], scratch []float32) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_cross_spectrum_f32(C.rm_crossargsf32{x: viewF32(x), y: viewF32(y), rate: C.float(rate), window: viewF32(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufCF32(out), scratch: bufF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// TransferH1F32 calls the C library; see spectralest.TransferH1 for the rule and errors.
func TransferH1F32(x, y []float32, rate float32, window []float32, options se.WelchOptions, out []se.Complex[float32], scratch []float32) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_transfer_h1_f32(C.rm_crossargsf32{x: viewF32(x), y: viewF32(y), rate: C.float(rate), window: viewF32(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufCF32(out), scratch: bufF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// TransferH2F32 calls the C library; see spectralest.TransferH2 for the rule and errors.
func TransferH2F32(x, y []float32, rate float32, window []float32, options se.WelchOptions, out []se.Complex[float32], scratch []float32) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_transfer_h2_f32(C.rm_crossargsf32{x: viewF32(x), y: viewF32(y), rate: C.float(rate), window: viewF32(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufCF32(out), scratch: bufF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// CoherenceF32 calls the C library; see spectralest.Coherence for the rule and errors.
func CoherenceF32(x, y []float32, rate float32, window []float32, options se.WelchOptions, out []float32, scratch []float32) (int, error) {
	n := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_coherence_f32(C.rm_coherenceargsf32{x: viewF32(x), y: viewF32(y), rate: C.float(rate), window: viewF32(window), overlap: sz(options.Overlap), detrend: detrendOf(options.Detrend), scaling: enum(int(options.Scaling)), out: bufF32(out), scratch: bufF32(scratch), result: bufU(n)}, &d), &d)
	return int(n[0]), err
}

// CrossSpectrumScratchLenF32 calls the C library; see spectralest.CrossSpectrumScratchLen for the rule and errors.
func CrossSpectrumScratchLenF32(n int) (int, bool) {
	if n < 0 {
		return 0, false
	}
	r := make([]C.size_t, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_cross_spectrum_scratch_len_f32(C.rm_crossscratchlenargsf32{n: sz(n), result: bufU(r)}, &d), &d)
	if err != nil || uint64(r[0]) > uint64(^uint(0)>>1) {
		return 0, false
	}
	return int(r[0]), true
}

// DrwCovarianceF32 calls the C library; see spectralest.DrwCovariance for the rule and errors.
func DrwCovarianceF32(x float32, walk se.DampedRandomWalk[float32]) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_covariance_f32(C.rm_drwmodelargsf32{x: C.float(x), std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r)}, &d), &d)
	return r[0], err
}

// DrwCovarianceUF32 calls the C library; see spectralest.DrwCovarianceU for the rule and errors.
func DrwCovarianceUF32(x float32, walk se.DampedRandomWalk[float32], stdDevU, tauU float32) (float32, float32, error) {
	r := make([]float32, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_covariance_u_f32(C.rm_drwmodeluargsf32{x: C.float(x), std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r), std_dev_u: C.float(stdDevU), tau_u: C.float(tauU)}, &d), &d)
	return r[0], r[1], err
}

// DrwStructureFunctionF32 calls the C library; see spectralest.DrwStructureFunction for the rule and errors.
func DrwStructureFunctionF32(x float32, walk se.DampedRandomWalk[float32]) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_structure_function_f32(C.rm_drwmodelargsf32{x: C.float(x), std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r)}, &d), &d)
	return r[0], err
}

// DrwStructureFunctionUF32 calls the C library; see spectralest.DrwStructureFunctionU for the rule and errors.
func DrwStructureFunctionUF32(x float32, walk se.DampedRandomWalk[float32], stdDevU, tauU float32) (float32, float32, error) {
	r := make([]float32, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_structure_function_u_f32(C.rm_drwmodeluargsf32{x: C.float(x), std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r), std_dev_u: C.float(stdDevU), tau_u: C.float(tauU)}, &d), &d)
	return r[0], r[1], err
}

// DrwPowerF32 calls the C library; see spectralest.DrwPower for the rule and errors.
func DrwPowerF32(x float32, walk se.DampedRandomWalk[float32]) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_power_f32(C.rm_drwmodelargsf32{x: C.float(x), std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r)}, &d), &d)
	return r[0], err
}

// DrwPowerUF32 calls the C library; see spectralest.DrwPowerU for the rule and errors.
func DrwPowerUF32(x float32, walk se.DampedRandomWalk[float32], stdDevU, tauU float32) (float32, float32, error) {
	r := make([]float32, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_power_u_f32(C.rm_drwmodeluargsf32{x: C.float(x), std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r), std_dev_u: C.float(stdDevU), tau_u: C.float(tauU)}, &d), &d)
	return r[0], r[1], err
}

// BendingPowerLawF32 calls the C library; see spectralest.BendingPowerLaw for the rule and errors.
func BendingPowerLawF32(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh float32) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_bending_power_law_f32(C.rm_powerlawargsf32{frequency: C.float(frequency), amplitude: C.float(amplitude), knee_frequency: C.float(kneeFrequency), slope_low: C.float(slopeLow), slope_high: C.float(slopeHigh), out: bufF32(r)}, &d), &d)
	return r[0], err
}

// BrokenPowerLawF32 calls the C library; see spectralest.BrokenPowerLaw for the rule and errors.
func BrokenPowerLawF32(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh float32) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_broken_power_law_f32(C.rm_powerlawargsf32{frequency: C.float(frequency), amplitude: C.float(amplitude), knee_frequency: C.float(kneeFrequency), slope_low: C.float(slopeLow), slope_high: C.float(slopeHigh), out: bufF32(r)}, &d), &d)
	return r[0], err
}

// DrwFromDrivingAmplitudeF32 calls the C library; see spectralest.DrwFromDrivingAmplitude for the rule and errors.
func DrwFromDrivingAmplitudeF32(amplitude, tau float32) (se.DampedRandomWalk[float32], error) {
	r := make([]float32, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_from_driving_amplitude_f32(C.rm_drwwalkargsf32{amplitude: C.float(amplitude), tau: C.float(tau), out: bufF32(r)}, &d), &d)
	return se.DampedRandomWalk[float32]{StdDev: r[0], Tau: r[1]}, err
}

// DrwFromSfInfinityF32 calls the C library; see spectralest.DrwFromSfInfinity for the rule and errors.
func DrwFromSfInfinityF32(amplitude, tau float32) (se.DampedRandomWalk[float32], error) {
	r := make([]float32, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_from_sf_infinity_f32(C.rm_drwwalkargsf32{amplitude: C.float(amplitude), tau: C.float(tau), out: bufF32(r)}, &d), &d)
	return se.DampedRandomWalk[float32]{StdDev: r[0], Tau: r[1]}, err
}

// DrwLogLikelihoodF32 calls the C library; see spectralest.DrwLogLikelihood for the rule and errors.
func DrwLogLikelihoodF32(t, y, stdDev []float32, mean float32, walk se.DampedRandomWalk[float32]) (float32, error) {
	r := make([]float32, 1)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_log_likelihood_f32(C.rm_drwlikelihoodargsf32{t: viewF32(t), y: viewF32(y), std_dev: viewF32(stdDev), mean: C.float(mean), walk_std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r)}, &d), &d)
	return r[0], err
}

// DrwFitMeanF32 calls the C library; see spectralest.DrwFitMean for the rule and errors.
func DrwFitMeanF32(t, y, stdDev []float32, walk se.DampedRandomWalk[float32]) (se.DrwMean[float32], error) {
	r := make([]float32, 3)
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_fit_mean_f32(C.rm_drwfitmeanargsf32{t: viewF32(t), y: viewF32(y), std_dev: viewF32(stdDev), walk_std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), out: bufF32(r)}, &d), &d)
	return se.DrwMean[float32]{Mean: r[0], StdErr: r[1], LogLikelihood: r[2]}, err
}

// DrwSimulateF32 calls the C library; see spectralest.DrwSimulate for the rule and errors.
func DrwSimulateF32(t, stdDev []float32, mean float32, walk se.DampedRandomWalk[float32], seed uint64, out []float32) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_drw_simulate_f32(C.rm_drwsimulateargsf32{t: viewF32(t), std_dev: viewF32(stdDev), mean: C.float(mean), walk_std_dev: C.float(walk.StdDev), tau: C.float(walk.Tau), seed: C.uint64_t(seed), out: bufF32(out)}, &d), &d)
	return err
}

// StructureFunctionF32 calls the C library; see spectralest.StructureFunction for the rule and errors.
func StructureFunctionF32(t, y, stdDev, lagEdges []float32, estimator se.StructureEstimator, squared []float32, pairs []uint64, work []float64) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_structure_function_f32(C.rm_structurefunctionargsf32{t: viewF32(t), y: viewF32(y), std_dev: viewF32(stdDev), lag_edges: viewF32(lagEdges), estimator: enum(int(estimator)), squared: bufF32(squared), pairs: bufU64(pairs), work: bufF64(work)}, &d), &d)
	return err
}

// InterpolatedCrossCorrelationF32 calls the C library; see spectralest.InterpolatedCrossCorrelation for the rule and errors.
func InterpolatedCrossCorrelationF32(tA, a, tB, b, lags []float32, mode se.Interpolate, minPairs int, correlation []float32, pairs []int) error {
	if minPairs < 0 {
		return &se.InvalidInputError{Name: "min_pairs", Reason: "at least 3 pairs are needed"}
	}
	p := make([]C.size_t, len(pairs))
	var d C.rm_detail
	err := status(C.rm_spectralest_interpolated_cross_correlation_f32(C.rm_interpolatedcorrelationargsf32{t_a: viewF32(tA), a: viewF32(a), t_b: viewF32(tB), b: viewF32(b), lags: viewF32(lags), mode: enum(int(mode)), min_pairs: sz(minPairs), correlation: bufF32(correlation), pairs: bufU(p)}, &d), &d)
	if err == nil {
		for i, v := range p {
			pairs[i] = int(v)
		}
	}
	return err
}

// DiscreteCorrelationF32 calls the C library; see spectralest.DiscreteCorrelation for the rule and errors.
func DiscreteCorrelationF32(tA, a, stdDevA, tB, b, stdDevB, lagEdges []float32, correlation, stdErr []float32, pairs []uint64, work []float64) error {
	var d C.rm_detail
	err := status(C.rm_spectralest_discrete_correlation_f32(C.rm_discretecorrelationargsf32{t_a: viewF32(tA), a: viewF32(a), std_dev_a: viewF32(stdDevA), t_b: viewF32(tB), b: viewF32(b), std_dev_b: viewF32(stdDevB), lag_edges: viewF32(lagEdges), correlation: bufF32(correlation), std_err: bufF32(stdErr), pairs: bufU64(pairs), work: bufF64(work)}, &d), &d)
	return err
}

// ExcessVarianceOfF32 calls the C library; see spectralest.ExcessVarianceOf for the rule and errors.
func ExcessVarianceOfF32(y, stdDev []float32) (se.ExcessVariance[float32], error) {
	r := make([]float32, 8)
	var d C.rm_detail
	err := status(C.rm_spectralest_excess_variance_f32(C.rm_excessvarianceargsf32{y: viewF32(y), std_dev: viewF32(stdDev), out: bufF32(r)}, &d), &d)
	if err != nil {
		return se.ExcessVariance[float32]{}, err
	}
	return se.ExcessVariance[float32]{Mean: r[0], Variance: r[1], NoiseVariance: r[2], ExcessVariance: r[3], Normalized: r[4], NormalizedStdErr: r[5], FractionalVariability: r[6], FractionalVariabilityStdErr: r[7], HasFractional: !math.IsNaN(float64(r[6]))}, nil
}

// CorrelationIntervalOfF32 calls the C library; see spectralest.CorrelationIntervalOf for the rule and errors.
func CorrelationIntervalOfF32(r float32, pairs int) (se.CorrelationInterval[float32], error) {
	if pairs < 0 {
		return se.CorrelationInterval[float32]{}, &se.InvalidInputError{Name: "pairs", Reason: "at least 4 pairs are needed"}
	}
	out := make([]float32, 2)
	var d C.rm_detail
	err := status(C.rm_spectralest_correlation_interval_f32(C.rm_correlationintervalargsf32{r: C.float(r), pairs: sz(pairs), out: bufF32(out)}, &d), &d)
	return se.CorrelationInterval[float32]{LowerError: out[0], UpperError: out[1]}, err
}

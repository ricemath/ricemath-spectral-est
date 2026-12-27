// Package spectralestcgo gives the Rust results of the crate
// ricemath-spectral-est to Go programs. It calls the C library of the capi/
// directory through cgo. The pure Go package spectralest is the default; use
// this package only when you need the exact Rust results.
//
// The package needs cgo (CGO_ENABLED=1 and a C compiler) and the static
// library target/release/libricemath_spectral_est_capi.a. Build the library
// first:
//
//	cargo build --release -p ricemath-spectral-est-capi
//
// Without cgo only this file is built, and the package has no function.
//
// Each exported function has the name and the arguments of the function of
// package spectralest for float64. The function with the suffix F32 is the
// float32 form. The errors are the error types of package spectralest
// (InvalidInputError, LengthError, OverflowError) and InternalError. The error
// record of the C library holds the name and the reason only, so a LengthError
// has its Name and no sizes.
//
// The package covers the Rust functions cosine_window (NewCosineWindow),
// kaiser, coherent_gain, noise_bandwidth, dpss, welch (ComputeWelch), welch_u,
// stft, istft, analytic_signal, stft_u, analytic_signal_u, multitaper,
// multitaper_adaptive, multitaper_f_test, multitaper_u, lomb_scargle
// (NewLombScargle), fast_scratch_len, lomb_scargle_fast, lomb_scargle_u,
// false_alarm_probability, tone_frequency, tone_frequency_u, naff and polar
// (NewPolar), and the streaming Welch type with NewWelch, Push and Finish.
// It also covers periodogram, cross_spectrum, coherence, transfer_h1,
// transfer_h2, cross_spectrum_scratch_len, every drw function, both power
// laws, structure_function, interpolated_cross_correlation,
// discrete_correlation, excess_variance (ExcessVarianceOf), and
// correlation_interval (CorrelationIntervalOf). Pair counts and result
// structures use the types of package spectralest. A missing fractional
// variability result has HasFractional false and zero fractional fields.
// The C library has no function for the Rust Complex methods, the Float
// trait, the Weighting, Scaling, Detrend and window enumerations or the
// option structures: these stay in package spectralest, which also gives the
// types that the functions take.
//
// The C library keeps no state, so the functions are safe for concurrent
// calls with separate buffers. Each call copies its buffers to staging
// arrays: the cgo functions cost more than the pure Go functions for small
// inputs.
package spectralestcgo

// DO NOT EDIT: written by tools/gen_swift.py from the C header.
import CRiceMathSpectralEst

/// Makes a cosine-family window in float.
/// - Parameter window: the window shape
/// - Parameter symmetry: symmetric or periodic
/// - Parameter length: the number of samples
/// - Returns: the window values
public func cosineWindowF(window: Window, symmetry: Symmetry = .periodic, length: Int) throws -> [Float] {
    let outD = Storage<Float>(count: size(length), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_cosinewindowargsf32()
    a.window = window.rawValue
    a.symmetry = symmetry.rawValue
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_cosine_window_f32(a, &detail), detail)
    return outD.array
}

/// Gives the amplitude and phase of a complex value, with their uncertainties.
/// - Parameter value: the complex value
/// - Parameter variance: the variance of the value
/// - Returns: the amplitude and the phase in radians
public func polar(value: Complex<Float>, variance: ComplexVariance<Float>) throws -> Polar<Float> {
    let resultD = Storage<rm_polar_f32>(count: size(1), zero: rm_polar_f32(amplitude: 0, amplitude_std_dev: 0, phase: 0, phase_std_dev: 0))
    let resultG = Storage<rm_polar_f32>(count: resultD.count, zero: rm_polar_f32(amplitude: 0, amplitude_std_dev: 0, phase: 0, phase_std_dev: 0))
    var a = rm_polarargsf32()
    a.value = rm_complex_f32(re: value.re, im: value.im)
    a.variance = rm_complexvariance_f32(re: variance.re, im: variance.im, covariance: variance.covariance)
    a.result = rm_buffer_polar_f32(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_polar_f32(a, &detail), detail)
    return (resultD.array.map { Polar<Float>(amplitude: $0.amplitude, amplitudeStdDev: $0.amplitude_std_dev, phase: $0.phase, phaseStdDev: $0.phase_std_dev) })[0]
}

/// Makes a Kaiser window.
/// - Parameter beta: the shape number
/// - Parameter length: the number of samples
/// - Returns: the window values
public func kaiser(beta: Float, length: Int) throws -> [Float] {
    let outD = Storage<Float>(count: size(length), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_kaiserargsf32()
    a.beta = beta
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_kaiser_f32(a, &detail), detail)
    return outD.array
}

/// Gives the coherent gain of a window.
/// - Parameter window: the window values
/// - Returns: the mean of the window
public func coherentGain(window: [Float]) throws -> Float {
    let windowS = Storage<Float>(window)
    let resultD = Storage<Float>(count: size(1), zero: 0)
    let resultG = Storage<Float>(count: resultD.count, zero: 0)
    var a = rm_coherentgainargsf32()
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.result = rm_buffer_f32(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_coherent_gain_f32(a, &detail), detail)
    return (resultD.array)[0]
}

/// Gives the noise bandwidth of a window.
/// - Parameter window: the window values
/// - Returns: the noise bandwidth in bins
public func noiseBandwidth(window: [Float]) throws -> Float {
    let windowS = Storage<Float>(window)
    let resultD = Storage<Float>(count: size(1), zero: 0)
    let resultG = Storage<Float>(count: resultD.count, zero: 0)
    var a = rm_noisebandwidthargsf32()
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.result = rm_buffer_f32(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_noise_bandwidth_f32(a, &detail), detail)
    return (resultD.array)[0]
}

/// Makes DPSS tapers. Each taper has a sum of squares of 1.
/// - Parameter halfBandwidth: the time-half-bandwidth product (no unit)
/// - Parameter count: the number of tapers
/// - Parameter length: the number of samples of each taper
/// - Returns: the tapers and their energy ratios
public func dpss(halfBandwidth: Float, count: Int, length: Int) throws -> DpssOutput<Float> {
    let outD = Storage<Float>(count: size(count * length), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    let ratiosD = Storage<Float>(count: size(count), zero: 0)
    let ratiosG = Storage<Float>(count: ratiosD.count, zero: 0)
    let workD = Storage<Double>(count: size(3 * length), zero: 0)
    let workG = Storage<Double>(count: workD.count, zero: 0)
    var a = rm_dpssargsf32()
    a.half_bandwidth = halfBandwidth
    a.count = count
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.ratios = rm_buffer_f32(data: ratiosD.pointer, len: ratiosD.count, staging: ratiosG.pointer)
    a.work = rm_buffer_f64(data: workD.pointer, len: workD.count, staging: workG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_dpss_f32(a, &detail), detail)
    return DpssOutput<Float>(out: outD.array, ratios: ratiosD.array)
}

/// Estimates a Welch power spectrum.
/// - Parameter x: the samples, in any unit U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the segment window
/// - Parameter overlap: the overlap in samples
/// - Parameter detrend: none or constant
/// - Parameter scaling: density (U squared per hertz) or spectrum (U squared)
/// - Returns: the power of each bin
public func welch(x: [Float], rate: Float, window: [Float], overlap: Int = 0, detrend: Detrend = .none, scaling: Scaling = .density) throws -> [Float] {
    let xS = Storage<Float>(x)
    let windowS = Storage<Float>(window)
    let powerD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let scratchD = Storage<Float>(count: size(x.count + 8 * window.count), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    var a = rm_welchargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.overlap = overlap
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_welch_f32(a, &detail), detail)
    return powerD.array
}

/// Estimates a Welch power spectrum with its uncertainty. The error of each sample is independent.
/// - Parameter x: the samples, in any unit U
/// - Parameter stdDev: one standard uncertainty, or one for each sample, in U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the segment window
/// - Parameter overlap: the overlap in samples
/// - Parameter detrend: none or constant
/// - Parameter scaling: density or spectrum
/// - Returns: the power with its uncertainty
public func welchU(x: [Float], stdDev: [Float], rate: Float, window: [Float], overlap: Int = 0, detrend: Detrend = .none, scaling: Scaling = .density) throws -> WelchUOutput<Float> {
    let xS = Storage<Float>(x)
    let stdDevS = Storage<Float>(stdDev)
    let windowS = Storage<Float>(window)
    let powerD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let uncertaintyStdDevD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let uncertaintyStdDevG = Storage<Float>(count: uncertaintyStdDevD.count, zero: 0)
    let biasD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let biasG = Storage<Float>(count: biasD.count, zero: 0)
    let degreesOfFreedomD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let degreesOfFreedomG = Storage<Float>(count: degreesOfFreedomD.count, zero: 0)
    let scratchD = Storage<Float>(count: size(x.count + 8 * window.count), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    var a = rm_welchuargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.overlap = overlap
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.uncertainty_std_dev = rm_buffer_f32(data: uncertaintyStdDevD.pointer, len: uncertaintyStdDevD.count, staging: uncertaintyStdDevG.pointer)
    a.bias = rm_buffer_f32(data: biasD.pointer, len: biasD.count, staging: biasG.pointer)
    a.degrees_of_freedom = rm_buffer_f32(data: degreesOfFreedomD.pointer, len: degreesOfFreedomD.count, staging: degreesOfFreedomG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_welch_u_f32(a, &detail), detail)
    return WelchUOutput<Float>(power: powerD.array, uncertaintyStdDev: uncertaintyStdDevD.array, bias: biasD.array, degreesOfFreedom: degreesOfFreedomD.array)
}

/// Makes short-time Fourier frames.
/// - Parameter x: the samples, in any unit U
/// - Parameter window: the frame window
/// - Parameter hop: the step between frames in samples
/// - Returns: the frames; each has length/2+1 values in U
public func stft(x: [Float], window: [Float], hop: Int) throws -> StftOutput<Float> {
    let xS = Storage<Float>(x)
    let windowS = Storage<Float>(window)
    let outD = Storage<rm_complex_f32>(count: size(stftFrames(x.count, window.count, hop) * (window.count / 2 + 1)), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let scratchD = Storage<rm_complex_f32>(count: size(2 * window.count), zero: rm_complex_f32(re: 0, im: 0))
    let scratchG = Storage<rm_complex_f32>(count: scratchD.count, zero: rm_complex_f32(re: 0, im: 0))
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_stftargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.hop = hop
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_complex_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_stft_f32(a, &detail), detail)
    return StftOutput<Float>(out: outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }, count: (resultD.array)[0])
}

/// Rebuilds samples from Fourier frames.
/// - Parameter x: the frames, each with length/2+1 values
/// - Parameter window: the frame window
/// - Parameter hop: the step between frames in samples
/// - Returns: the samples, in the unit of the values of x
public func istft(x: [Complex<Float>], window: [Float], hop: Int) throws -> IstftOutput<Float> {
    let frames = x.count / (window.count / 2 + 1)
    let xS = Storage<rm_complex_f32>(x.map { rm_complex_f32(re: $0.re, im: $0.im) })
    let windowS = Storage<Float>(window)
    let outD = Storage<Float>(count: size(frames > 0 ? (frames - 1) * hop + window.count : 0), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    let scratchD = Storage<rm_complex_f32>(count: size(2 * window.count), zero: rm_complex_f32(re: 0, im: 0))
    let scratchG = Storage<rm_complex_f32>(count: scratchD.count, zero: rm_complex_f32(re: 0, im: 0))
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_istftargsf32()
    a.x = rm_view_complex_f32(data: xS.constant, len: xS.count)
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.hop = hop
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_complex_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_istft_f32(a, &detail), detail)
    return IstftOutput<Float>(out: outD.array, count: (resultD.array)[0])
}

/// Gives the analytic signal of real samples.
/// - Parameter x: the samples
/// - Returns: the complex samples
public func analyticSignal(x: [Float]) throws -> [Complex<Float>] {
    let xS = Storage<Float>(x)
    let outD = Storage<rm_complex_f32>(count: size(x.count), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let scratchD = Storage<rm_complex_f32>(count: size(2 * x.count), zero: rm_complex_f32(re: 0, im: 0))
    let scratchG = Storage<rm_complex_f32>(count: scratchD.count, zero: rm_complex_f32(re: 0, im: 0))
    var a = rm_analyticsignalargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_complex_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_analytic_signal_f32(a, &detail), detail)
    return outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }
}

/// Makes short-time Fourier frames with the exact variance of each value.
/// - Parameter x: the samples, in any unit U
/// - Parameter stdDev: one standard uncertainty, or one for each sample, in U
/// - Parameter window: the frame window
/// - Parameter hop: the step between frames in samples
/// - Returns: the frames and their variances
public func stftU(x: [Float], stdDev: [Float], window: [Float], hop: Int) throws -> StftUOutput<Float> {
    let xS = Storage<Float>(x)
    let stdDevS = Storage<Float>(stdDev)
    let windowS = Storage<Float>(window)
    let outD = Storage<rm_complex_f32>(count: size(stftFrames(x.count, window.count, hop) * (window.count / 2 + 1)), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let varianceD = Storage<rm_complexvariance_f32>(count: size(stftFrames(x.count, window.count, hop) * (window.count / 2 + 1)), zero: rm_complexvariance_f32(re: 0, im: 0, covariance: 0))
    let varianceG = Storage<rm_complexvariance_f32>(count: varianceD.count, zero: rm_complexvariance_f32(re: 0, im: 0, covariance: 0))
    let scratchD = Storage<rm_complex_f32>(count: size(2 * window.count), zero: rm_complex_f32(re: 0, im: 0))
    let scratchG = Storage<rm_complex_f32>(count: scratchD.count, zero: rm_complex_f32(re: 0, im: 0))
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_stftuargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.hop = hop
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.variance = rm_buffer_complexvariance_f32(data: varianceD.pointer, len: varianceD.count, staging: varianceG.pointer)
    a.scratch = rm_buffer_complex_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_stft_u_f32(a, &detail), detail)
    return StftUOutput<Float>(out: outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }, variance: varianceD.array.map { ComplexVariance<Float>(re: $0.re, im: $0.im, covariance: $0.covariance) }, count: (resultD.array)[0])
}

/// Gives the analytic signal with the exact variance of each sample.
/// - Parameter x: the samples, in any unit U
/// - Parameter stdDev: one standard uncertainty, or one for each sample, in U
/// - Returns: the samples and their variances
public func analyticSignalU(x: [Float], stdDev: [Float]) throws -> AnalyticSignalUOutput<Float> {
    let xS = Storage<Float>(x)
    let stdDevS = Storage<Float>(stdDev)
    let outD = Storage<rm_complex_f32>(count: size(x.count), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let varianceD = Storage<rm_complexvariance_f32>(count: size(x.count), zero: rm_complexvariance_f32(re: 0, im: 0, covariance: 0))
    let varianceG = Storage<rm_complexvariance_f32>(count: varianceD.count, zero: rm_complexvariance_f32(re: 0, im: 0, covariance: 0))
    let scratchD = Storage<rm_complex_f32>(count: size(3 * x.count), zero: rm_complex_f32(re: 0, im: 0))
    let scratchG = Storage<rm_complex_f32>(count: scratchD.count, zero: rm_complex_f32(re: 0, im: 0))
    var a = rm_analyticsignaluargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.variance = rm_buffer_complexvariance_f32(data: varianceD.pointer, len: varianceD.count, staging: varianceG.pointer)
    a.scratch = rm_buffer_complex_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_analytic_signal_u_f32(a, &detail), detail)
    return AnalyticSignalUOutput<Float>(out: outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }, variance: varianceD.array.map { ComplexVariance<Float>(re: $0.re, im: $0.im, covariance: $0.covariance) })
}

/// Estimates a multitaper power spectrum.
/// - Parameter x: the samples, in any unit U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter halfBandwidth: the time-half-bandwidth product
/// - Parameter taperCount: the number of tapers
/// - Returns: the power in U squared per hertz
public func multitaper(x: [Float], rate: Float, halfBandwidth: Float, taperCount: Int) throws -> [Float] {
    let xS = Storage<Float>(x)
    let powerD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let scratchD = Storage<Double>(count: size(taperCount * (x.count + 4) + 5 * x.count), zero: 0)
    let scratchG = Storage<Double>(count: scratchD.count, zero: 0)
    var a = rm_multitaperargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.rate = rate
    a.half_bandwidth = halfBandwidth
    a.taper_count = taperCount
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.scratch = rm_buffer_f64(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_multitaper_f32(a, &detail), detail)
    return powerD.array
}

/// Estimates an adaptively weighted multitaper power spectrum.
/// - Parameter x: the samples, in any unit U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter halfBandwidth: the time-half-bandwidth product
/// - Parameter taperCount: the number of tapers
/// - Returns: the power in U squared per hertz
public func multitaperAdaptive(x: [Float], rate: Float, halfBandwidth: Float, taperCount: Int) throws -> [Float] {
    let xS = Storage<Float>(x)
    let powerD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let scratchD = Storage<Double>(count: size(taperCount * (x.count + 4) + 5 * x.count), zero: 0)
    let scratchG = Storage<Double>(count: scratchD.count, zero: 0)
    var a = rm_multitaperadaptiveargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.rate = rate
    a.half_bandwidth = halfBandwidth
    a.taper_count = taperCount
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.scratch = rm_buffer_f64(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_multitaper_adaptive_f32(a, &detail), detail)
    return powerD.array
}

/// Gives the F-test statistic for a line at each frequency.
/// - Parameter x: the samples, in any unit U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter halfBandwidth: the time-half-bandwidth product
/// - Parameter taperCount: the number of tapers
/// - Returns: the F value of each bin
public func multitaperFTest(x: [Float], rate: Float, halfBandwidth: Float, taperCount: Int) throws -> [Float] {
    let xS = Storage<Float>(x)
    let fD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let fG = Storage<Float>(count: fD.count, zero: 0)
    let scratchD = Storage<Double>(count: size(taperCount * (x.count + 4) + 5 * x.count), zero: 0)
    let scratchG = Storage<Double>(count: scratchD.count, zero: 0)
    var a = rm_multitaperftestargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.rate = rate
    a.half_bandwidth = halfBandwidth
    a.taper_count = taperCount
    a.f = rm_buffer_f32(data: fD.pointer, len: fD.count, staging: fG.pointer)
    a.scratch = rm_buffer_f64(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_multitaper_f_test_f32(a, &detail), detail)
    return fD.array
}

/// Estimates a multitaper power spectrum with its uncertainty.
/// - Parameter x: the samples, in any unit U
/// - Parameter stdDev: one standard uncertainty, or one for each sample, in U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter halfBandwidth: the time-half-bandwidth product
/// - Parameter taperCount: the number of tapers
/// - Parameter weighting: equal or adaptive
/// - Returns: the power with its uncertainty
public func multitaperU(x: [Float], stdDev: [Float], rate: Float, halfBandwidth: Float, taperCount: Int, weighting: Weighting = .equal) throws -> MultitaperUOutput<Float> {
    let xS = Storage<Float>(x)
    let stdDevS = Storage<Float>(stdDev)
    let powerD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let uncertaintyStdDevD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let uncertaintyStdDevG = Storage<Float>(count: uncertaintyStdDevD.count, zero: 0)
    let biasD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let biasG = Storage<Float>(count: biasD.count, zero: 0)
    let degreesOfFreedomD = Storage<Float>(count: size(x.count / 2 + 1), zero: 0)
    let degreesOfFreedomG = Storage<Float>(count: degreesOfFreedomD.count, zero: 0)
    let scratchD = Storage<Double>(count: size(taperCount * (x.count + 4) + 5 * x.count), zero: 0)
    let scratchG = Storage<Double>(count: scratchD.count, zero: 0)
    var a = rm_multitaperuargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.rate = rate
    a.half_bandwidth = halfBandwidth
    a.taper_count = taperCount
    a.weighting = weighting.rawValue
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.uncertainty_std_dev = rm_buffer_f32(data: uncertaintyStdDevD.pointer, len: uncertaintyStdDevD.count, staging: uncertaintyStdDevG.pointer)
    a.bias = rm_buffer_f32(data: biasD.pointer, len: biasD.count, staging: biasG.pointer)
    a.degrees_of_freedom = rm_buffer_f32(data: degreesOfFreedomD.pointer, len: degreesOfFreedomD.count, staging: degreesOfFreedomG.pointer)
    a.scratch = rm_buffer_f64(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_multitaper_u_f32(a, &detail), detail)
    return MultitaperUOutput<Float>(power: powerD.array, uncertaintyStdDev: uncertaintyStdDevD.array, bias: biasD.array, degreesOfFreedom: degreesOfFreedomD.array)
}

/// Gives the Lomb-Scargle power of uneven samples.
/// - Parameter t: the times in seconds
/// - Parameter y: the values, in any unit U
/// - Parameter frequencies: the frequencies in hertz
/// - Parameter terms: the number of harmonics
/// - Parameter fitMean: true to fit a mean
/// - Returns: the power at each frequency
public func lombScargle(t: [Float], y: [Float], stdDev: [Float] = [1], frequencies: [Float], terms: Int = 1, fitMean: Bool = true) throws -> [Float] {
    let tS = Storage<Float>(t)
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let frequenciesS = Storage<Float>(frequencies)
    let powerD = Storage<Float>(count: size(frequencies.count), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    var a = rm_lombscargleargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.frequencies = rm_view_f32(data: frequenciesS.constant, len: frequenciesS.count)
    a.terms = terms
    a.fit_mean = fitMean ? 1 : 0
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_lomb_scargle_f32(a, &detail), detail)
    return powerD.array
}

/// Gives the length of the scratch array that the fast Lomb-Scargle method needs, in float.
/// - Parameter count: the number of frequencies
/// - Parameter terms: the number of harmonics
/// - Parameter fitMean: true to fit a mean
/// - Returns: the length in numbers
public func fastScratchLenF(count: Int, terms: Int = 1, fitMean: Bool = true) throws -> Int {
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_fastscratchlenargsf32()
    a.count = count
    a.terms = terms
    a.fit_mean = fitMean ? 1 : 0
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_fast_scratch_len_f32(a, &detail), detail)
    return (resultD.array)[0]
}

/// Gives the Lomb-Scargle power with the fast method.
/// - Parameter t: the times in seconds
/// - Parameter y: the values, in any unit U
/// - Parameter frequencies: the frequencies in hertz
/// - Parameter terms: the number of harmonics
/// - Parameter fitMean: true to fit a mean
/// - Returns: the power at each frequency
public func lombScargleFast(t: [Float], y: [Float], stdDev: [Float] = [1], frequencies: [Float], terms: Int = 1, fitMean: Bool = true) throws -> [Float] {
    let tS = Storage<Float>(t)
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let frequenciesS = Storage<Float>(frequencies)
    let powerD = Storage<Float>(count: size(frequencies.count), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let scratchD = Storage<Double>(count: size(Int(try fastScratchLenF(count: frequencies.count, terms: terms, fitMean: fitMean))), zero: 0)
    let scratchG = Storage<Double>(count: scratchD.count, zero: 0)
    var a = rm_lombscarglefastargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.frequencies = rm_view_f32(data: frequenciesS.constant, len: frequenciesS.count)
    a.terms = terms
    a.fit_mean = fitMean ? 1 : 0
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.scratch = rm_buffer_f64(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_lomb_scargle_fast_f32(a, &detail), detail)
    return powerD.array
}

/// Gives the Lomb-Scargle power with its uncertainty. The std_dev values weight the samples.
/// - Parameter t: the times in seconds
/// - Parameter y: the values, in any unit U
/// - Parameter stdDev: one standard uncertainty, or one for each sample, in U
/// - Parameter frequencies: the frequencies in hertz
/// - Parameter terms: the number of harmonics
/// - Parameter fitMean: true to fit a mean
/// - Returns: the power with its uncertainty
public func lombScargleU(t: [Float], y: [Float], stdDev: [Float], frequencies: [Float], terms: Int = 1, fitMean: Bool = true) throws -> LombScargleUOutput<Float> {
    let tS = Storage<Float>(t)
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let frequenciesS = Storage<Float>(frequencies)
    let powerD = Storage<Float>(count: size(frequencies.count), zero: 0)
    let powerG = Storage<Float>(count: powerD.count, zero: 0)
    let uncertaintyStdDevD = Storage<Float>(count: size(frequencies.count), zero: 0)
    let uncertaintyStdDevG = Storage<Float>(count: uncertaintyStdDevD.count, zero: 0)
    let biasD = Storage<Float>(count: size(frequencies.count), zero: 0)
    let biasG = Storage<Float>(count: biasD.count, zero: 0)
    var a = rm_lombscargleuargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.frequencies = rm_view_f32(data: frequenciesS.constant, len: frequenciesS.count)
    a.terms = terms
    a.fit_mean = fitMean ? 1 : 0
    a.power = rm_buffer_f32(data: powerD.pointer, len: powerD.count, staging: powerG.pointer)
    a.uncertainty_std_dev = rm_buffer_f32(data: uncertaintyStdDevD.pointer, len: uncertaintyStdDevD.count, staging: uncertaintyStdDevG.pointer)
    a.bias = rm_buffer_f32(data: biasD.pointer, len: biasD.count, staging: biasG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_lomb_scargle_u_f32(a, &detail), detail)
    return LombScargleUOutput<Float>(power: powerD.array, uncertaintyStdDev: uncertaintyStdDevD.array, bias: biasD.array)
}

/// Gives the false alarm probability of a Lomb-Scargle power.
/// - Parameter power: the power
/// - Parameter samples: the number of samples
/// - Parameter terms: the number of harmonics
/// - Parameter fitMean: true if a mean was fitted
/// - Returns: a probability from 0 to 1
public func falseAlarmProbability(power: Float, samples: Int, terms: Int = 1, fitMean: Bool = true) throws -> Float {
    let resultD = Storage<Float>(count: size(1), zero: 0)
    let resultG = Storage<Float>(count: resultD.count, zero: 0)
    var a = rm_falsealarmprobabilityargsf32()
    a.power = power
    a.samples = samples
    a.terms = terms
    a.fit_mean = fitMean ? 1 : 0
    a.result = rm_buffer_f32(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_false_alarm_probability_f32(a, &detail), detail)
    return (resultD.array)[0]
}

/// Finds the frequency of the strongest tone.
/// - Parameter x: the complex samples, in any unit U
/// - Returns: the frequency in cycles per sample
public func toneFrequency(x: [Complex<Float>]) throws -> Float {
    let xS = Storage<rm_complex_f32>(x.map { rm_complex_f32(re: $0.re, im: $0.im) })
    let workD = Storage<rm_complex_f32>(count: size(x.count), zero: rm_complex_f32(re: 0, im: 0))
    let workG = Storage<rm_complex_f32>(count: workD.count, zero: rm_complex_f32(re: 0, im: 0))
    let resultD = Storage<Float>(count: size(1), zero: 0)
    let resultG = Storage<Float>(count: resultD.count, zero: 0)
    var a = rm_tonefrequencyargsf32()
    a.x = rm_view_complex_f32(data: xS.constant, len: xS.count)
    a.work = rm_buffer_complex_f32(data: workD.pointer, len: workD.count, staging: workG.pointer)
    a.result = rm_buffer_f32(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_tone_frequency_f32(a, &detail), detail)
    return (resultD.array)[0]
}

/// Finds the frequency of the strongest tone with its uncertainty.
/// - Parameter x: the complex samples, in any unit U
/// - Parameter stdDev: one value, or one for each sample; the real part holds the uncertainty of the real part and the imaginary part holds the uncertainty of the imaginary part
/// - Returns: the frequency and its standard uncertainty
public func toneFrequencyU(x: [Complex<Float>], stdDev: [Complex<Float>]) throws -> ToneResult<Float> {
    let xS = Storage<rm_complex_f32>(x.map { rm_complex_f32(re: $0.re, im: $0.im) })
    let stdDevS = Storage<rm_complex_f32>(stdDev.map { rm_complex_f32(re: $0.re, im: $0.im) })
    let workD = Storage<rm_complex_f32>(count: size(x.count), zero: rm_complex_f32(re: 0, im: 0))
    let workG = Storage<rm_complex_f32>(count: workD.count, zero: rm_complex_f32(re: 0, im: 0))
    let resultD = Storage<rm_toneresult_f32>(count: size(1), zero: rm_toneresult_f32(frequency: 0, std_dev: 0))
    let resultG = Storage<rm_toneresult_f32>(count: resultD.count, zero: rm_toneresult_f32(frequency: 0, std_dev: 0))
    var a = rm_tonefrequencyuargsf32()
    a.x = rm_view_complex_f32(data: xS.constant, len: xS.count)
    a.std_dev = rm_view_complex_f32(data: stdDevS.constant, len: stdDevS.count)
    a.work = rm_buffer_complex_f32(data: workD.pointer, len: workD.count, staging: workG.pointer)
    a.result = rm_buffer_toneresult_f32(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_tone_frequency_u_f32(a, &detail), detail)
    return (resultD.array.map { ToneResult<Float>(frequency: $0.frequency, stdDev: $0.std_dev) })[0]
}

/// Finds several tones, the strongest first.
/// - Parameter x: the complex samples, in any unit U
/// - Parameter count: the number of tones
/// - Returns: the frequencies in cycles per sample
public func naff(x: [Complex<Float>], count: Int) throws -> [Float] {
    let xS = Storage<rm_complex_f32>(x.map { rm_complex_f32(re: $0.re, im: $0.im) })
    let outD = Storage<Float>(count: size(count), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    let workD = Storage<rm_complex_f32>(count: size(x.count), zero: rm_complex_f32(re: 0, im: 0))
    let workG = Storage<rm_complex_f32>(count: workD.count, zero: rm_complex_f32(re: 0, im: 0))
    var a = rm_naffargsf32()
    a.x = rm_view_complex_f32(data: xS.constant, len: xS.count)
    a.count = count
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.work = rm_buffer_complex_f32(data: workD.pointer, len: workD.count, staging: workG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_naff_f32(a, &detail), detail)
    return outD.array
}

/// Estimates the periodogram of one record. The record and the window have the same length.
/// - Parameter x: the samples, in any unit U
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the window
/// - Parameter detrend: none or constant
/// - Parameter scaling: density (U squared per hertz) or spectrum (U squared)
/// - Returns: the power of each bin
public func periodogram(x: [Float], rate: Float, window: [Float], detrend: Detrend = .none, scaling: Scaling = .density) throws -> [Float] {
    let xS = Storage<Float>(x)
    let windowS = Storage<Float>(window)
    let outD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    let scratchD = Storage<Float>(count: size(x.count + 8 * window.count + 64), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    var a = rm_periodogramargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_periodogram_f32(a, &detail), detail)
    return outD.array
}

/// Estimates the cross spectrum of two records with the Welch method.
/// - Parameter x: the first samples, in any unit U
/// - Parameter y: the second samples, in any unit V, with the length of x
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the segment window
/// - Parameter overlap: the overlap in samples
/// - Parameter detrend: none or constant
/// - Parameter scaling: density (U times V per hertz) or spectrum (U times V)
/// - Returns: the complex cross power of each bin
public func crossSpectrum(x: [Float], y: [Float], rate: Float, window: [Float], overlap: Int = 0, detrend: Detrend = .none, scaling: Scaling = .density) throws -> CrossSpectrumOutput<Float> {
    let xS = Storage<Float>(x)
    let yS = Storage<Float>(y)
    let windowS = Storage<Float>(window)
    let outD = Storage<rm_complex_f32>(count: size(window.count / 2 + 1), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let scratchD = Storage<Float>(count: size(Int(try crossSpectrumScratchLenF(n: window.count)) + x.count + 8 * window.count + 64), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_crossargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.overlap = overlap
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_cross_spectrum_f32(a, &detail), detail)
    return CrossSpectrumOutput<Float>(out: outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }, count: (resultD.array)[0])
}

/// Estimates the H1 transfer function from x to y (cross power of x and y over power of x).
/// - Parameter x: the input samples
/// - Parameter y: the output samples, with the length of x
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the segment window
/// - Parameter overlap: the overlap in samples
/// - Parameter detrend: none or constant
/// - Parameter scaling: density or spectrum
/// - Returns: the complex gain of each bin
public func transferH1(x: [Float], y: [Float], rate: Float, window: [Float], overlap: Int = 0, detrend: Detrend = .none, scaling: Scaling = .density) throws -> TransferH1Output<Float> {
    let xS = Storage<Float>(x)
    let yS = Storage<Float>(y)
    let windowS = Storage<Float>(window)
    let outD = Storage<rm_complex_f32>(count: size(window.count / 2 + 1), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let scratchD = Storage<Float>(count: size(Int(try crossSpectrumScratchLenF(n: window.count)) + x.count + 8 * window.count + 64), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_crossargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.overlap = overlap
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_transfer_h1_f32(a, &detail), detail)
    return TransferH1Output<Float>(out: outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }, count: (resultD.array)[0])
}

/// Estimates the H2 transfer function from x to y (power of y over cross power of y and x).
/// - Parameter x: the input samples
/// - Parameter y: the output samples, with the length of x
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the segment window
/// - Parameter overlap: the overlap in samples
/// - Parameter detrend: none or constant
/// - Parameter scaling: density or spectrum
/// - Returns: the complex gain of each bin
public func transferH2(x: [Float], y: [Float], rate: Float, window: [Float], overlap: Int = 0, detrend: Detrend = .none, scaling: Scaling = .density) throws -> TransferH2Output<Float> {
    let xS = Storage<Float>(x)
    let yS = Storage<Float>(y)
    let windowS = Storage<Float>(window)
    let outD = Storage<rm_complex_f32>(count: size(window.count / 2 + 1), zero: rm_complex_f32(re: 0, im: 0))
    let outG = Storage<rm_complex_f32>(count: outD.count, zero: rm_complex_f32(re: 0, im: 0))
    let scratchD = Storage<Float>(count: size(Int(try crossSpectrumScratchLenF(n: window.count)) + x.count + 8 * window.count + 64), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_crossargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.overlap = overlap
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.out = rm_buffer_complex_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_transfer_h2_f32(a, &detail), detail)
    return TransferH2Output<Float>(out: outD.array.map { Complex<Float>(re: $0.re, im: $0.im) }, count: (resultD.array)[0])
}

/// Estimates the magnitude-squared coherence of two records. Each value is between 0 and 1.
/// - Parameter x: the first samples
/// - Parameter y: the second samples, with the length of x
/// - Parameter rate: the sample rate in samples per second
/// - Parameter window: the segment window
/// - Parameter overlap: the overlap in samples
/// - Parameter detrend: none or constant
/// - Parameter scaling: density or spectrum
/// - Returns: the coherence of each bin
public func coherence(x: [Float], y: [Float], rate: Float, window: [Float], overlap: Int = 0, detrend: Detrend = .none, scaling: Scaling = .density) throws -> CoherenceOutput<Float> {
    let xS = Storage<Float>(x)
    let yS = Storage<Float>(y)
    let windowS = Storage<Float>(window)
    let outD = Storage<Float>(count: size(window.count / 2 + 1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    let scratchD = Storage<Float>(count: size(Int(try crossSpectrumScratchLenF(n: window.count)) + x.count + 8 * window.count + 64), zero: 0)
    let scratchG = Storage<Float>(count: scratchD.count, zero: 0)
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_coherenceargsf32()
    a.x = rm_view_f32(data: xS.constant, len: xS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.rate = rate
    a.window = rm_view_f32(data: windowS.constant, len: windowS.count)
    a.overlap = overlap
    a.detrend = detrend.rawValue
    a.scaling = scaling.rawValue
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    a.scratch = rm_buffer_f32(data: scratchD.pointer, len: scratchD.count, staging: scratchG.pointer)
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_coherence_f32(a, &detail), detail)
    return CoherenceOutput<Float>(out: outD.array, count: (resultD.array)[0])
}

/// Gives the length of the scratch array that the cross spectrum methods need, in float.
/// - Parameter n: the window length in samples
/// - Returns: the length in numbers
public func crossSpectrumScratchLenF(n: Int) throws -> Int {
    let resultD = Storage<Int>(count: size(1), zero: 0)
    let resultG = Storage<Int>(count: resultD.count, zero: 0)
    var a = rm_crossscratchlenargsf32()
    a.n = n
    a.result = rm_buffer_usize(data: resultD.pointer, len: resultD.count, staging: resultG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_cross_spectrum_scratch_len_f32(a, &detail), detail)
    return (resultD.array)[0]
}

/// Finds the excess variance of a light curve, in the unit of y squared.
/// - Parameter y: the samples, at least 2, with a mean that is not 0
/// - Parameter stdDev: the error of each sample, one for each sample
/// - Returns: the mean, variance, noise variance, excess variance and the normalized forms
public func excessVariance(y: [Float], stdDev: [Float]) throws -> [Float] {
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let outD = Storage<Float>(count: size(8), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_excessvarianceargsf32()
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_excess_variance_f32(a, &detail), detail)
    return outD.array
}

/// Finds the squared structure function of the lag bins, with the noise taken off.
/// - Parameter t: the times, in any time unit
/// - Parameter y: the samples
/// - Parameter stdDev: the error of each sample
/// - Parameter lagEdges: the edges of the lag bins, at least 2, strictly increasing, 0 or more, in the time unit
/// - Parameter estimator: the way to sum the pairs
/// - Returns: the squared structure function of each bin and the pair counts
public func structureFunction(t: [Float], y: [Float], stdDev: [Float], lagEdges: [Float], estimator: StructureEstimator) throws -> StructureFunctionOutput<Float> {
    let tS = Storage<Float>(t)
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let lagEdgesS = Storage<Float>(lagEdges)
    let squaredD = Storage<Float>(count: size(lagEdges.count - 1), zero: 0)
    let squaredG = Storage<Float>(count: squaredD.count, zero: 0)
    let pairsD = Storage<UInt64>(count: size(lagEdges.count - 1), zero: 0)
    let pairsG = Storage<UInt64>(count: pairsD.count, zero: 0)
    let workD = Storage<Double>(count: size(3 * (lagEdges.count - 1)), zero: 0)
    let workG = Storage<Double>(count: workD.count, zero: 0)
    var a = rm_structurefunctionargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.lag_edges = rm_view_f32(data: lagEdgesS.constant, len: lagEdgesS.count)
    a.estimator = estimator.rawValue
    a.squared = rm_buffer_f32(data: squaredD.pointer, len: squaredD.count, staging: squaredG.pointer)
    a.pairs = rm_buffer_u64(data: pairsD.pointer, len: pairsD.count, staging: pairsG.pointer)
    a.work = rm_buffer_f64(data: workD.pointer, len: workD.count, staging: workG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_structure_function_f32(a, &detail), detail)
    return StructureFunctionOutput<Float>(squared: squaredD.array, pairs: pairsD.array)
}

/// Finds the correlation of two light curves at each lag with linear interpolation.
/// - Parameter tA: the times of the first curve, strictly increasing
/// - Parameter a: the first curve
/// - Parameter tB: the times of the second curve, strictly increasing
/// - Parameter b: the second curve
/// - Parameter lags: the lags, in the time unit
/// - Parameter mode: which curve to interpolate
/// - Parameter minPairs: the least number of pairs for a lag, 3 or more
/// - Returns: the correlation at each lag and the pair counts
public func interpolatedCrossCorrelation(tA: [Float], a: [Float], tB: [Float], b: [Float], lags: [Float], mode: Interpolate, minPairs: Int) throws -> InterpolatedCrossCorrelationOutput<Float> {
    let tAS = Storage<Float>(tA)
    let aS = Storage<Float>(a)
    let tBS = Storage<Float>(tB)
    let bS = Storage<Float>(b)
    let lagsS = Storage<Float>(lags)
    let correlationD = Storage<Float>(count: size(lags.count), zero: 0)
    let correlationG = Storage<Float>(count: correlationD.count, zero: 0)
    let pairsD = Storage<Int>(count: size(lags.count), zero: 0)
    let pairsG = Storage<Int>(count: pairsD.count, zero: 0)
    var a = rm_interpolatedcorrelationargsf32()
    a.t_a = rm_view_f32(data: tAS.constant, len: tAS.count)
    a.a = rm_view_f32(data: aS.constant, len: aS.count)
    a.t_b = rm_view_f32(data: tBS.constant, len: tBS.count)
    a.b = rm_view_f32(data: bS.constant, len: bS.count)
    a.lags = rm_view_f32(data: lagsS.constant, len: lagsS.count)
    a.mode = mode.rawValue
    a.min_pairs = minPairs
    a.correlation = rm_buffer_f32(data: correlationD.pointer, len: correlationD.count, staging: correlationG.pointer)
    a.pairs = rm_buffer_usize(data: pairsD.pointer, len: pairsD.count, staging: pairsG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_interpolated_cross_correlation_f32(a, &detail), detail)
    return InterpolatedCrossCorrelationOutput<Float>(correlation: correlationD.array, pairs: pairsD.array)
}

/// Finds the discrete correlation function of two light curves.
/// - Parameter tA: the times of the first curve
/// - Parameter a: the first curve
/// - Parameter stdDevA: the error of each sample of the first curve
/// - Parameter tB: the times of the second curve
/// - Parameter b: the second curve
/// - Parameter stdDevB: the error of each sample of the second curve
/// - Parameter lagEdges: the edges of the lag bins, at least 2, strictly increasing, in the time unit
/// - Returns: the correlation of each bin, its standard error and the pair counts
public func discreteCorrelation(tA: [Float], a: [Float], stdDevA: [Float], tB: [Float], b: [Float], stdDevB: [Float], lagEdges: [Float]) throws -> DiscreteCorrelationOutput<Float> {
    let tAS = Storage<Float>(tA)
    let aS = Storage<Float>(a)
    let stdDevAS = Storage<Float>(stdDevA)
    let tBS = Storage<Float>(tB)
    let bS = Storage<Float>(b)
    let stdDevBS = Storage<Float>(stdDevB)
    let lagEdgesS = Storage<Float>(lagEdges)
    let correlationD = Storage<Float>(count: size(lagEdges.count - 1), zero: 0)
    let correlationG = Storage<Float>(count: correlationD.count, zero: 0)
    let stdErrD = Storage<Float>(count: size(lagEdges.count - 1), zero: 0)
    let stdErrG = Storage<Float>(count: stdErrD.count, zero: 0)
    let pairsD = Storage<UInt64>(count: size(lagEdges.count - 1), zero: 0)
    let pairsG = Storage<UInt64>(count: pairsD.count, zero: 0)
    let workD = Storage<Double>(count: size(2 * (lagEdges.count - 1)), zero: 0)
    let workG = Storage<Double>(count: workD.count, zero: 0)
    var a = rm_discretecorrelationargsf32()
    a.t_a = rm_view_f32(data: tAS.constant, len: tAS.count)
    a.a = rm_view_f32(data: aS.constant, len: aS.count)
    a.std_dev_a = rm_view_f32(data: stdDevAS.constant, len: stdDevAS.count)
    a.t_b = rm_view_f32(data: tBS.constant, len: tBS.count)
    a.b = rm_view_f32(data: bS.constant, len: bS.count)
    a.std_dev_b = rm_view_f32(data: stdDevBS.constant, len: stdDevBS.count)
    a.lag_edges = rm_view_f32(data: lagEdgesS.constant, len: lagEdgesS.count)
    a.correlation = rm_buffer_f32(data: correlationD.pointer, len: correlationD.count, staging: correlationG.pointer)
    a.std_err = rm_buffer_f32(data: stdErrD.pointer, len: stdErrD.count, staging: stdErrG.pointer)
    a.pairs = rm_buffer_u64(data: pairsD.pointer, len: pairsD.count, staging: pairsG.pointer)
    a.work = rm_buffer_f64(data: workD.pointer, len: workD.count, staging: workG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_discrete_correlation_f32(a, &detail), detail)
    return DiscreteCorrelationOutput<Float>(correlation: correlationD.array, stdErr: stdErrD.array, pairs: pairsD.array)
}

/// Finds the lower and upper error of a correlation coefficient.
/// - Parameter r: the coefficient, finite, with an absolute value below 1
/// - Parameter pairs: the number of pairs, 4 or more
/// - Returns: the lower and upper error
public func correlationInterval(r: Float, pairs: Int) throws -> [Float] {
    let outD = Storage<Float>(count: size(2), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_correlationintervalargsf32()
    a.r = r
    a.pairs = pairs
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_correlation_interval_f32(a, &detail), detail)
    return outD.array
}

/// Finds the damped random walk covariance.
/// - Parameter x: the lag, or the frequency for the power, in one time unit
/// - Parameter stdDev: the long-term standard deviation of the walk
/// - Parameter tau: the damping time
/// - Returns: the value
public func drwCovariance(x: Float, stdDev: Float, tau: Float) throws -> Float {
    let outD = Storage<Float>(count: size(1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwmodelargsf32()
    a.x = x
    a.std_dev = stdDev
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_covariance_f32(a, &detail), detail)
    return (outD.array)[0]
}

/// Finds the damped random walk structure function.
/// - Parameter x: the lag, or the frequency for the power, in one time unit
/// - Parameter stdDev: the long-term standard deviation of the walk
/// - Parameter tau: the damping time
/// - Returns: the value
public func drwStructureFunction(x: Float, stdDev: Float, tau: Float) throws -> Float {
    let outD = Storage<Float>(count: size(1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwmodelargsf32()
    a.x = x
    a.std_dev = stdDev
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_structure_function_f32(a, &detail), detail)
    return (outD.array)[0]
}

/// Finds the damped random walk power.
/// - Parameter x: the lag, or the frequency for the power, in one time unit
/// - Parameter stdDev: the long-term standard deviation of the walk
/// - Parameter tau: the damping time
/// - Returns: the value
public func drwPower(x: Float, stdDev: Float, tau: Float) throws -> Float {
    let outD = Storage<Float>(count: size(1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwmodelargsf32()
    a.x = x
    a.std_dev = stdDev
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_power_f32(a, &detail), detail)
    return (outD.array)[0]
}

/// Finds the damped random walk covariance with its standard uncertainty.
/// - Parameter x: the lag, or the frequency for the power, in one time unit
/// - Parameter stdDev: the long-term standard deviation of the walk
/// - Parameter tau: the damping time
/// - Parameter stdDevU: the standard uncertainty of stdDev
/// - Parameter tauU: the standard uncertainty of tau
/// - Returns: the value and its uncertainty
public func drwCovarianceU(x: Float, stdDev: Float, tau: Float, stdDevU: Float, tauU: Float) throws -> [Float] {
    let outD = Storage<Float>(count: size(2), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwmodeluargsf32()
    a.x = x
    a.std_dev = stdDev
    a.tau = tau
    a.std_dev_u = stdDevU
    a.tau_u = tauU
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_covariance_u_f32(a, &detail), detail)
    return outD.array
}

/// Finds the damped random walk structure function with its standard uncertainty.
/// - Parameter x: the lag, or the frequency for the power, in one time unit
/// - Parameter stdDev: the long-term standard deviation of the walk
/// - Parameter tau: the damping time
/// - Parameter stdDevU: the standard uncertainty of stdDev
/// - Parameter tauU: the standard uncertainty of tau
/// - Returns: the value and its uncertainty
public func drwStructureFunctionU(x: Float, stdDev: Float, tau: Float, stdDevU: Float, tauU: Float) throws -> [Float] {
    let outD = Storage<Float>(count: size(2), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwmodeluargsf32()
    a.x = x
    a.std_dev = stdDev
    a.tau = tau
    a.std_dev_u = stdDevU
    a.tau_u = tauU
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_structure_function_u_f32(a, &detail), detail)
    return outD.array
}

/// Finds the damped random walk power with its standard uncertainty.
/// - Parameter x: the lag, or the frequency for the power, in one time unit
/// - Parameter stdDev: the long-term standard deviation of the walk
/// - Parameter tau: the damping time
/// - Parameter stdDevU: the standard uncertainty of stdDev
/// - Parameter tauU: the standard uncertainty of tau
/// - Returns: the value and its uncertainty
public func drwPowerU(x: Float, stdDev: Float, tau: Float, stdDevU: Float, tauU: Float) throws -> [Float] {
    let outD = Storage<Float>(count: size(2), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwmodeluargsf32()
    a.x = x
    a.std_dev = stdDev
    a.tau = tau
    a.std_dev_u = stdDevU
    a.tau_u = tauU
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_power_u_f32(a, &detail), detail)
    return outD.array
}

/// Finds the bending power law at a frequency.
/// - Parameter frequency: the frequency
/// - Parameter amplitude: the amplitude
/// - Parameter kneeFrequency: the bend or break frequency, in the unit of frequency
/// - Parameter slopeLow: the slope below the knee
/// - Parameter slopeHigh: the slope above the knee
/// - Returns: the value
public func bendingPowerLaw(frequency: Float, amplitude: Float, kneeFrequency: Float, slopeLow: Float, slopeHigh: Float) throws -> Float {
    let outD = Storage<Float>(count: size(1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_powerlawargsf32()
    a.frequency = frequency
    a.amplitude = amplitude
    a.knee_frequency = kneeFrequency
    a.slope_low = slopeLow
    a.slope_high = slopeHigh
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_bending_power_law_f32(a, &detail), detail)
    return (outD.array)[0]
}

/// Finds the broken power law at a frequency.
/// - Parameter frequency: the frequency
/// - Parameter amplitude: the amplitude
/// - Parameter kneeFrequency: the bend or break frequency, in the unit of frequency
/// - Parameter slopeLow: the slope below the knee
/// - Parameter slopeHigh: the slope above the knee
/// - Returns: the value
public func brokenPowerLaw(frequency: Float, amplitude: Float, kneeFrequency: Float, slopeLow: Float, slopeHigh: Float) throws -> Float {
    let outD = Storage<Float>(count: size(1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_powerlawargsf32()
    a.frequency = frequency
    a.amplitude = amplitude
    a.knee_frequency = kneeFrequency
    a.slope_low = slopeLow
    a.slope_high = slopeHigh
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_broken_power_law_f32(a, &detail), detail)
    return (outD.array)[0]
}

/// Finds the damped random walk for the driving amplitude and the damping time.
/// - Parameter amplitude: the driving amplitude
/// - Parameter tau: the damping time
/// - Returns: the long-term standard deviation and the damping time
public func drwFromDrivingAmplitude(amplitude: Float, tau: Float) throws -> [Float] {
    let outD = Storage<Float>(count: size(2), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwwalkargsf32()
    a.amplitude = amplitude
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_from_driving_amplitude_f32(a, &detail), detail)
    return outD.array
}

/// Finds the damped random walk for the structure function at infinite lag and the damping time.
/// - Parameter amplitude: the structure function at infinite lag
/// - Parameter tau: the damping time
/// - Returns: the long-term standard deviation and the damping time
public func drwFromSfInfinity(amplitude: Float, tau: Float) throws -> [Float] {
    let outD = Storage<Float>(count: size(2), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwwalkargsf32()
    a.amplitude = amplitude
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_from_sf_infinity_f32(a, &detail), detail)
    return outD.array
}

/// Finds the log-likelihood of a light curve for a damped random walk.
/// - Parameter t: the times, strictly increasing
/// - Parameter y: the samples
/// - Parameter stdDev: the error of each sample
/// - Parameter mean: the mean of the walk
/// - Parameter walkStdDev: the long-term standard deviation
/// - Parameter tau: the damping time
/// - Returns: the log-likelihood, with no unit
public func drwLogLikelihood(t: [Float], y: [Float], stdDev: [Float], mean: Float, walkStdDev: Float, tau: Float) throws -> Float {
    let tS = Storage<Float>(t)
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let outD = Storage<Float>(count: size(1), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwlikelihoodargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.mean = mean
    a.walk_std_dev = walkStdDev
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_log_likelihood_f32(a, &detail), detail)
    return (outD.array)[0]
}

/// Finds the best constant mean of a light curve for a damped random walk.
/// - Parameter t: the times, strictly increasing
/// - Parameter y: the samples
/// - Parameter stdDev: the error of each sample
/// - Parameter walkStdDev: the long-term standard deviation
/// - Parameter tau: the damping time
/// - Returns: the mean, its standard error and the log-likelihood
public func drwFitMean(t: [Float], y: [Float], stdDev: [Float], walkStdDev: Float, tau: Float) throws -> [Float] {
    let tS = Storage<Float>(t)
    let yS = Storage<Float>(y)
    let stdDevS = Storage<Float>(stdDev)
    let outD = Storage<Float>(count: size(3), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwfitmeanargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.y = rm_view_f32(data: yS.constant, len: yS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.walk_std_dev = walkStdDev
    a.tau = tau
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_fit_mean_f32(a, &detail), detail)
    return outD.array
}

/// Makes one light curve of a damped random walk; the same seed gives the same values.
/// - Parameter t: the times, strictly increasing
/// - Parameter stdDev: the error that is added to each sample
/// - Parameter mean: the mean of the walk
/// - Parameter walkStdDev: the long-term standard deviation
/// - Parameter tau: the damping time
/// - Parameter seed: the seed, from 0 to 2^53
/// - Returns: the samples
public func drwSimulate(t: [Float], stdDev: [Float], mean: Float, walkStdDev: Float, tau: Float, seed: UInt64) throws -> [Float] {
    let tS = Storage<Float>(t)
    let stdDevS = Storage<Float>(stdDev)
    let outD = Storage<Float>(count: size(t.count), zero: 0)
    let outG = Storage<Float>(count: outD.count, zero: 0)
    var a = rm_drwsimulateargsf32()
    a.t = rm_view_f32(data: tS.constant, len: tS.count)
    a.std_dev = rm_view_f32(data: stdDevS.constant, len: stdDevS.count)
    a.mean = mean
    a.walk_std_dev = walkStdDev
    a.tau = tau
    a.seed = seed
    a.out = rm_buffer_f32(data: outD.pointer, len: outD.count, staging: outG.pointer)
    var detail = rm_detail()
    try check(rm_spectralest_drw_simulate_f32(a, &detail), detail)
    return outD.array
}

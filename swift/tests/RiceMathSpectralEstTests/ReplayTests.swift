import XCTest
import RiceMathSpectralEst

/// Replay the results of the C library through the Swift functions, in Double and in Float.
final class ReplayTests: XCTestCase {
    let x = fill("x", 16)
    let ones = fill("window", 8)
    let sd = [0.1]
    let sdf: [Float] = [0.1]

    func testWindowsAndTapers() throws {
        let ones8 = narrow(ones)
        try both("cosine_window", "out",
            cosineWindow(window: .hann, symmetry: .periodic, length: 8),
            cosineWindowF(window: .hann, symmetry: .periodic, length: 8))
        let p = try polar(value: Complex(re: 3, im: 4), variance: ComplexVariance(re: 0.25, im: 0.25, covariance: 0))
        let pf = try polar(
            value: Complex<Float>(re: 3, im: 4), variance: ComplexVariance<Float>(re: 0.25, im: 0.25, covariance: 0))
        try both("polar", "result", [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev],
            floats: [pf.amplitude, pf.amplitudeStdDev, pf.phase, pf.phaseStdDev].map { Double($0) })
        try both("kaiser", "out", kaiser(beta: 2.0, length: 8), kaiser(beta: Float(2.0), length: 8))
        try both("coherent_gain", "result", [coherentGain(window: ones)], floats: [Double(coherentGain(window: ones8))])
        try both("noise_bandwidth", "result", [noiseBandwidth(window: ones)],
            floats: [Double(noiseBandwidth(window: ones8))])
        let dp = try dpss(halfBandwidth: 2.5, count: 2, length: 16)
        let dpf = try dpss(halfBandwidth: Float(2.5), count: 2, length: 16)
        try both("dpss", "out", dp.out, dpf.out)
        try both("dpss", "ratios", dp.ratios, dpf.ratios)
    }

    func testWelchAndCross() throws {
        let ones8 = narrow(ones)
        let xf = narrow(x)
        try both("welch", "power",
            welch(x: x, rate: 2, window: ones, overlap: 4, detrend: .constant, scaling: .density),
            welch(x: xf, rate: 2, window: ones8, overlap: 4, detrend: .constant, scaling: .density))
        let wu = try welchU(x: x, stdDev: sd, rate: 2, window: ones, overlap: 4, detrend: .constant)
        let wuf = try welchU(x: xf, stdDev: sdf, rate: 2, window: ones8, overlap: 4, detrend: .constant)
        try both("welch_u", "power", wu.power, wuf.power)
        try both("welch_u", "uncertainty_std_dev", wu.uncertaintyStdDev, wuf.uncertaintyStdDev)
        try both("welch_u", "bias", wu.bias, wuf.bias)
        try both("welch_u", "degrees_of_freedom", wu.degreesOfFreedom, wuf.degreesOfFreedom)
        let x8 = Array(x.prefix(8))
        let x8f = narrow(x8)
        try both("periodogram", "out",
            periodogram(x: x8, rate: 2, window: ones, detrend: .constant),
            periodogram(x: x8f, rate: 2, window: ones8, detrend: .constant))
        let cs = try crossSpectrum(x: x8, y: x8, rate: 2, window: ones, overlap: 4, detrend: .constant)
        let csf = try crossSpectrum(x: x8f, y: x8f, rate: 2, window: ones8, overlap: 4, detrend: .constant)
        try both("cross_spectrum", "out", flat(cs.out), floats: flat(csf.out))
        let h1 = try transferH1(x: x8, y: x8, rate: 2, window: ones, overlap: 4, detrend: .constant)
        let h1f = try transferH1(x: x8f, y: x8f, rate: 2, window: ones8, overlap: 4, detrend: .constant)
        try both("transfer_h1", "out", flat(h1.out), floats: flat(h1f.out))
        let h2 = try transferH2(x: x8, y: x8, rate: 2, window: ones, overlap: 4, detrend: .constant)
        let h2f = try transferH2(x: x8f, y: x8f, rate: 2, window: ones8, overlap: 4, detrend: .constant)
        try both("transfer_h2", "out", flat(h2.out), floats: flat(h2f.out))
        let co = try coherence(x: x, y: x, rate: 2, window: ones, overlap: 4, detrend: .constant)
        let cof = try coherence(x: xf, y: xf, rate: 2, window: ones8, overlap: 4, detrend: .constant)
        try both("coherence", "out", co.out, cof.out)
        try both("cross_spectrum_scratch_len", "result",
            [Double(crossSpectrumScratchLen(n: 8))], floats: [Double(crossSpectrumScratchLenF(n: 8))])
    }

    func testFrames() throws {
        let ones8 = narrow(ones)
        let xf = narrow(x)
        let s = try stft(x: x, window: ones, hop: 2)
        let sf = try stft(x: xf, window: ones8, hop: 2)
        try both("stft", "out", flat(s.out), floats: flat(sf.out))
        let su = try stftU(x: x, stdDev: sd, window: ones, hop: 2)
        let suf = try stftU(x: xf, stdDev: sdf, window: ones8, hop: 2)
        try both("stft_u", "out", flat(su.out), floats: flat(suf.out))
        try both("stft_u", "variance", flatVar(su.variance), floats: flatVar(suf.variance))
        let frame = [Complex(re: 8.0, im: 0)] + Array(repeating: Complex(re: 0.0, im: 0), count: 4)
        let back = try istft(x: frame, window: ones, hop: 2)
        XCTAssertEqual(back.out.count, 8)
        try check("istft", "out", single: false, back.out)
        let backf = try istft(x: narrow(frame), window: ones8, hop: 2)
        try check("istft", "out", single: true, backf.out.map { Double($0) })
        try both("analytic_signal", "out", flat(analyticSignal(x: x)), floats: flat(analyticSignal(x: xf)))
        let au = try analyticSignalU(x: x, stdDev: sd)
        let auf = try analyticSignalU(x: xf, stdDev: sdf)
        try both("analytic_signal_u", "out", flat(au.out), floats: flat(auf.out))
        try both("analytic_signal_u", "variance", flatVar(au.variance), floats: flatVar(auf.variance))
    }

    func testMultitaperAndLomb() throws {
        let xf = narrow(x)
        try both("multitaper", "power",
            multitaper(x: x, rate: 2, halfBandwidth: 2.5, taperCount: 3),
            multitaper(x: xf, rate: 2, halfBandwidth: 2.5, taperCount: 3))
        try both("multitaper_adaptive", "power",
            multitaperAdaptive(x: x, rate: 2, halfBandwidth: 2.5, taperCount: 3),
            multitaperAdaptive(x: xf, rate: 2, halfBandwidth: 2.5, taperCount: 3))
        try both("multitaper_f_test", "f",
            multitaperFTest(x: x, rate: 2, halfBandwidth: 2.5, taperCount: 3),
            multitaperFTest(x: xf, rate: 2, halfBandwidth: 2.5, taperCount: 3))
        let mu = try multitaperU(x: x, stdDev: sd, rate: 2, halfBandwidth: 2.5, taperCount: 3, weighting: .adaptive)
        let muf = try multitaperU(
            x: xf, stdDev: sdf, rate: 2, halfBandwidth: 2.5, taperCount: 3, weighting: .adaptive)
        try both("multitaper_u", "power", mu.power, muf.power)
        try both("multitaper_u", "uncertainty_std_dev", mu.uncertaintyStdDev, muf.uncertaintyStdDev)
        try both("multitaper_u", "bias", mu.bias, muf.bias)
        try both("multitaper_u", "degrees_of_freedom", mu.degreesOfFreedom, muf.degreesOfFreedom)

        let t = fill("t", 16)
        let fr = fill("frequencies", 3)
        let none: [Double] = []
        let nonef: [Float] = []
        try both("lomb_scargle", "power",
            lombScargle(t: t, y: x, stdDev: none, frequencies: fr),
            lombScargle(t: narrow(t), y: xf, stdDev: nonef, frequencies: narrow(fr)))
        let lu = try lombScargleU(t: t, y: x, stdDev: sd, frequencies: fr)
        let luf = try lombScargleU(t: narrow(t), y: xf, stdDev: sdf, frequencies: narrow(fr))
        try both("lomb_scargle_u", "power", lu.power, luf.power)
        try both("lomb_scargle_u", "uncertainty_std_dev", lu.uncertaintyStdDev, luf.uncertaintyStdDev)
        try both("lomb_scargle_u", "bias", lu.bias, luf.bias)
        try both("fast_scratch_len", "result",
            [Double(fastScratchLen(count: 3))], floats: [Double(fastScratchLenF(count: 3))])
        try both("lomb_scargle_fast", "power",
            lombScargleFast(t: t, y: x, stdDev: sd, frequencies: fr),
            lombScargleFast(t: narrow(t), y: xf, stdDev: nonef, frequencies: narrow(fr)))
        try both("false_alarm_probability", "result",
            [falseAlarmProbability(power: 0.5, samples: 16)],
            floats: [Double(falseAlarmProbability(power: Float(0.5), samples: 16))])

        let z = tone(16)
        let zs = [Complex(re: 0.01, im: 0.02)]
        try both("tone_frequency", "result", [toneFrequency(x: z)], floats: [Double(toneFrequency(x: narrow(z)))])
        let tr = try toneFrequencyU(x: z, stdDev: zs)
        let trf = try toneFrequencyU(x: narrow(z), stdDev: narrow(zs))
        try both("tone_frequency_u", "result", [tr.frequency, tr.stdDev],
            floats: [Double(trf.frequency), Double(trf.stdDev)])
        try both("naff", "out", naff(x: z, count: 1), naff(x: narrow(z), count: 1))
    }

    func testLightCurves() throws {
        let t = fill("t", 16)
        let y = fill("y", 16)
        let s = fill("std_dev", 16)
        let edges = fill("lag_edges", 4)
        let lags = fill("lags", 3)
        let tf = narrow(t), yf = narrow(y), sf = narrow(s)
        try both("excess_variance", "out", excessVariance(y: y, stdDev: s), excessVariance(y: yf, stdDev: sf))
        let sfn = try structureFunction(t: t, y: y, stdDev: s, lagEdges: edges, estimator: .rootMeanSquare)
        let sffn = try structureFunction(
            t: tf, y: yf, stdDev: sf, lagEdges: narrow(edges), estimator: .rootMeanSquare)
        try both("structure_function", "squared", sfn.squared, sffn.squared)
        try both("structure_function", "pairs", sfn.pairs.map { Double($0) }, floats: sffn.pairs.map { Double($0) })
        let ic = try interpolatedCrossCorrelation(tA: t, a: y, tB: t, b: y, lags: lags, mode: .both, minPairs: 3)
        let icf = try interpolatedCrossCorrelation(
            tA: tf, a: yf, tB: tf, b: yf, lags: narrow(lags), mode: .both, minPairs: 3)
        try both("interpolated_cross_correlation", "correlation", ic.correlation, icf.correlation)
        try both("interpolated_cross_correlation", "pairs", ic.pairs.map { Double($0) },
            floats: icf.pairs.map { Double($0) })
        let dc = try discreteCorrelation(tA: t, a: y, stdDevA: s, tB: t, b: y, stdDevB: s, lagEdges: edges)
        let dcf = try discreteCorrelation(
            tA: tf, a: yf, stdDevA: sf, tB: tf, b: yf, stdDevB: sf, lagEdges: narrow(edges))
        try both("discrete_correlation", "correlation", dc.correlation, dcf.correlation)
        try both("discrete_correlation", "std_err", dc.stdErr, dcf.stdErr)
        try both("discrete_correlation", "pairs", dc.pairs.map { Double($0) }, floats: dcf.pairs.map { Double($0) })
        try both("correlation_interval", "out", correlationInterval(r: Double(0.5), pairs: 10),
            correlationInterval(r: Float(0.5), pairs: 10))
        try both("drw_covariance", "out", [drwCovariance(x: Double(1), stdDev: 1.5, tau: 2)],
            floats: [Double(drwCovariance(x: Double(1), stdDev: 1.5, tau: 2))])
        try both("drw_structure_function", "out", [drwStructureFunction(x: Double(1), stdDev: 1.5, tau: 2)],
            floats: [Double(drwStructureFunction(x: Double(1), stdDev: 1.5, tau: 2))])
        try both("drw_power", "out", [drwPower(x: Double(1), stdDev: 1.5, tau: 2)],
            floats: [Double(drwPower(x: Double(1), stdDev: 1.5, tau: 2))])
        try both("drw_covariance_u", "out", drwCovarianceU(x: Double(1), stdDev: 1.5, tau: 2, stdDevU: 0.1, tauU: 0.1),
            drwCovarianceU(x: Double(1), stdDev: 1.5, tau: 2, stdDevU: 0.1, tauU: 0.1))
        try both("drw_structure_function_u", "out",
            drwStructureFunctionU(x: Double(1), stdDev: 1.5, tau: 2, stdDevU: 0.1, tauU: 0.1),
            drwStructureFunctionU(x: Double(1), stdDev: 1.5, tau: 2, stdDevU: 0.1, tauU: 0.1))
        try both("drw_power_u", "out", drwPowerU(x: Double(1), stdDev: 1.5, tau: 2, stdDevU: 0.1, tauU: 0.1),
            drwPowerU(x: Double(1), stdDev: 1.5, tau: 2, stdDevU: 0.1, tauU: 0.1))
        try both("bending_power_law", "out",
            [bendingPowerLaw(frequency: Double(1), amplitude: 3, kneeFrequency: 1, slopeLow: 1, slopeHigh: 2)],
            floats: [Double(bendingPowerLaw(frequency: Double(1), amplitude: 3, kneeFrequency: 1, slopeLow: 1, slopeHigh: 2))])
        try both("broken_power_law", "out",
            [brokenPowerLaw(frequency: Double(1), amplitude: 3, kneeFrequency: 1, slopeLow: 1, slopeHigh: 2)],
            floats: [Double(brokenPowerLaw(frequency: Double(1), amplitude: 3, kneeFrequency: 1, slopeLow: 1, slopeHigh: 2))])
        try both("drw_from_driving_amplitude", "out", drwFromDrivingAmplitude(amplitude: Double(3), tau: 2),
            drwFromDrivingAmplitude(amplitude: Double(3), tau: 2))
        try both("drw_from_sf_infinity", "out", drwFromSfInfinity(amplitude: Double(3), tau: 2),
            drwFromSfInfinity(amplitude: Double(3), tau: 2))
        try both("drw_log_likelihood", "out",
            [drwLogLikelihood(t: t, y: y, stdDev: s, mean: 0.5, walkStdDev: 1, tau: 2)],
            floats: [Double(drwLogLikelihood(t: tf, y: yf, stdDev: sf, mean: 0.5, walkStdDev: 1, tau: 2))])
        try both("drw_fit_mean", "out", drwFitMean(t: t, y: y, stdDev: s, walkStdDev: 1, tau: 2),
            drwFitMean(t: tf, y: yf, stdDev: sf, walkStdDev: 1, tau: 2))
        try both("drw_simulate", "out", drwSimulate(t: t, stdDev: s, mean: 0.5, walkStdDev: 1, tau: 2, seed: 7),
            drwSimulate(t: tf, stdDev: sf, mean: 0.5, walkStdDev: 1, tau: 2, seed: 7))
    }
}

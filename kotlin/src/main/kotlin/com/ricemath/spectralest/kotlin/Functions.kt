// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.spectralest.kotlin

import com.ricemath.spectralest.SpectralEst

/**
 * Makes a cosine-family window.
 *
 * @param window the window shape
 * @param symmetry symmetric or periodic
 * @param length the number of samples
 * @return the window values
 */
fun cosineWindow(window: Window, symmetry: Symmetry = Symmetry.PERIODIC, length: Int): DoubleArray =
    SpectralEst.cosineWindow(window, symmetry, length)

/**
 * Makes a cosine-family window in float.
 *
 * @param window the window shape
 * @param symmetry symmetric or periodic
 * @param length the number of samples
 * @return the window values
 */
fun cosineWindowF(window: Window, symmetry: Symmetry = Symmetry.PERIODIC, length: Int): FloatArray =
    SpectralEst.cosineWindowF(window, symmetry, length)

/**
 * Makes a Kaiser window.
 *
 * @param beta the shape number
 * @param length the number of samples
 * @return the window values
 */
fun kaiser(beta: Double, length: Int): DoubleArray =
    SpectralEst.kaiser(beta, length)

/**
 * Makes a Kaiser window in float.
 *
 * @param beta the shape number
 * @param length the number of samples
 * @return the window values
 */
fun kaiser(beta: Float, length: Int): FloatArray =
    SpectralEst.kaiser(beta, length)

/**
 * Gives the coherent gain of a window.
 *
 * @param window the window values
 * @return the mean of the window
 */
fun coherentGain(window: DoubleArray): Double =
    SpectralEst.coherentGain(window)

/**
 * Gives the coherent gain of a window in float.
 *
 * @param window the window values
 * @return the mean of the window
 */
fun coherentGain(window: FloatArray): Float =
    SpectralEst.coherentGain(window)

/**
 * Gives the noise bandwidth of a window.
 *
 * @param window the window values
 * @return the noise bandwidth in bins
 */
fun noiseBandwidth(window: DoubleArray): Double =
    SpectralEst.noiseBandwidth(window)

/**
 * Gives the noise bandwidth of a window in float.
 *
 * @param window the window values
 * @return the noise bandwidth in bins
 */
fun noiseBandwidth(window: FloatArray): Float =
    SpectralEst.noiseBandwidth(window)

/**
 * Makes DPSS tapers. Each taper has a sum of squares of 1.
 *
 * @param halfBandwidth the time-half-bandwidth product (no unit)
 * @param count the number of tapers
 * @param length the number of samples of each taper
 * @return the tapers and their energy ratios
 */
fun dpss(halfBandwidth: Double, count: Int, length: Int): Dpss =
    SpectralEst.dpss(halfBandwidth, count, length)

/**
 * Makes DPSS tapers in float.
 *
 * @param halfBandwidth the time-half-bandwidth product (no unit)
 * @param count the number of tapers
 * @param length the number of samples of each taper
 * @return the tapers and their energy ratios
 */
fun dpss(halfBandwidth: Float, count: Int, length: Int): DpssF =
    SpectralEst.dpss(halfBandwidth, count, length)

/**
 * Gives the amplitude and phase of a complex value, with their uncertainties.
 *
 * @param value the complex value
 * @param variance the variance of the value
 * @return the amplitude and the phase in radians
 */
fun polar(value: Complex, variance: ComplexVariance): Polar =
    SpectralEst.polar(value, variance)

/**
 * Gives the amplitude and phase of a complex value in float.
 *
 * @param value the complex value
 * @param variance the variance of the value
 * @return the amplitude and the phase in radians
 */
fun polar(value: ComplexF, variance: ComplexVarianceF): PolarF =
    SpectralEst.polar(value, variance)

/**
 * Estimates a Welch power spectrum.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density (U squared per hertz) or spectrum (U squared)
 * @return the power of each bin
 */
fun welch(x: DoubleArray, rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): DoubleArray =
    SpectralEst.welch(x, rate, window, overlap, detrend, scaling)

/**
 * Estimates a Welch power spectrum in float.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density (U squared per hertz) or spectrum (U squared)
 * @return the power of each bin
 */
fun welch(x: FloatArray, rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): FloatArray =
    SpectralEst.welch(x, rate, window, overlap, detrend, scaling)

/**
 * Estimates a Welch power spectrum with its uncertainty. The error of each sample is independent.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the power with its uncertainty
 */
fun welchU(x: DoubleArray, stdDev: DoubleArray, rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): PowerUncertainty =
    SpectralEst.welchU(x, stdDev, rate, window, overlap, detrend, scaling)

/**
 * Estimates a Welch power spectrum with its uncertainty, in float.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the power with its uncertainty
 */
fun welchU(x: FloatArray, stdDev: FloatArray, rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): PowerUncertaintyF =
    SpectralEst.welchU(x, stdDev, rate, window, overlap, detrend, scaling)

/**
 * Gives the length of the scratch array that the cross spectrum methods need for one window length.
 *
 * @param n the window length in samples
 * @return the length in numbers
 */
fun crossSpectrumScratchLen(n: Int): Long =
    SpectralEst.crossSpectrumScratchLen(n)

/**
 * Gives the length of the scratch array that the cross spectrum methods need, in float.
 *
 * @param n the window length in samples
 * @return the length in numbers
 */
fun crossSpectrumScratchLenF(n: Int): Long =
    SpectralEst.crossSpectrumScratchLenF(n)

/**
 * Estimates the periodogram of one record. The record and the window have the same length.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param window the window
 * @param detrend none or constant
 * @param scaling density (U squared per hertz) or spectrum (U squared)
 * @return the power of each bin
 */
fun periodogram(x: DoubleArray, rate: Double, window: DoubleArray, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): DoubleArray =
    SpectralEst.periodogram(x, rate, window, detrend, scaling)

/**
 * Estimates the periodogram of one record, in float.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param window the window
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the power of each bin
 */
fun periodogram(x: FloatArray, rate: Float, window: FloatArray, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): FloatArray =
    SpectralEst.periodogram(x, rate, window, detrend, scaling)

/**
 * Estimates the cross spectrum of two records with the Welch method.
 *
 * @param x the first samples, in any unit U
 * @param y the second samples, in any unit V, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density (U times V per hertz) or spectrum (U times V)
 * @return the complex cross power of each bin
 */
fun crossSpectrum(x: DoubleArray, y: DoubleArray, rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): Array<Complex> =
    SpectralEst.crossSpectrum(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the cross spectrum of two records, in float.
 *
 * @param x the first samples
 * @param y the second samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the complex cross power of each bin
 */
fun crossSpectrum(x: FloatArray, y: FloatArray, rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): Array<ComplexF> =
    SpectralEst.crossSpectrum(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the H1 transfer function from x to y (cross power of x and y over power of x).
 *
 * @param x the input samples
 * @param y the output samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the complex gain of each bin
 */
fun transferH1(x: DoubleArray, y: DoubleArray, rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): Array<Complex> =
    SpectralEst.transferH1(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the H1 transfer function from x to y, in float.
 *
 * @param x the input samples
 * @param y the output samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the complex gain of each bin
 */
fun transferH1(x: FloatArray, y: FloatArray, rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): Array<ComplexF> =
    SpectralEst.transferH1(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the H2 transfer function from x to y (power of y over cross power of y and x).
 *
 * @param x the input samples
 * @param y the output samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the complex gain of each bin
 */
fun transferH2(x: DoubleArray, y: DoubleArray, rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): Array<Complex> =
    SpectralEst.transferH2(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the H2 transfer function from x to y, in float.
 *
 * @param x the input samples
 * @param y the output samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the complex gain of each bin
 */
fun transferH2(x: FloatArray, y: FloatArray, rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): Array<ComplexF> =
    SpectralEst.transferH2(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the magnitude-squared coherence of two records. Each value is between 0 and 1.
 *
 * @param x the first samples
 * @param y the second samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the coherence of each bin
 */
fun coherence(x: DoubleArray, y: DoubleArray, rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): DoubleArray =
    SpectralEst.coherence(x, y, rate, window, overlap, detrend, scaling)

/**
 * Estimates the magnitude-squared coherence of two records, in float.
 *
 * @param x the first samples
 * @param y the second samples, with the length of x
 * @param rate the sample rate in samples per second
 * @param window the segment window
 * @param overlap the overlap in samples
 * @param detrend none or constant
 * @param scaling density or spectrum
 * @return the coherence of each bin
 */
fun coherence(x: FloatArray, y: FloatArray, rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY): FloatArray =
    SpectralEst.coherence(x, y, rate, window, overlap, detrend, scaling)

/**
 * Makes short-time Fourier frames.
 *
 * @param x the samples, in any unit U
 * @param window the frame window
 * @param hop the step between frames in samples
 * @return the frames; each has length/2+1 values in U
 */
fun stft(x: DoubleArray, window: DoubleArray, hop: Int): Array<Array<Complex>> =
    SpectralEst.stft(x, window, hop)

/**
 * Makes short-time Fourier frames in float.
 *
 * @param x the samples, in any unit U
 * @param window the frame window
 * @param hop the step between frames in samples
 * @return the frames; each has length/2+1 values in U
 */
fun stft(x: FloatArray, window: FloatArray, hop: Int): Array<Array<ComplexF>> =
    SpectralEst.stft(x, window, hop)

/**
 * Makes short-time Fourier frames with the exact variance of each value.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param window the frame window
 * @param hop the step between frames in samples
 * @return the frames and their variances
 */
fun stftU(x: DoubleArray, stdDev: DoubleArray, window: DoubleArray, hop: Int): StftUncertainty =
    SpectralEst.stftU(x, stdDev, window, hop)

/**
 * Makes short-time Fourier frames with the exact variance of each value, in float.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param window the frame window
 * @param hop the step between frames in samples
 * @return the frames and their variances
 */
fun stftU(x: FloatArray, stdDev: FloatArray, window: FloatArray, hop: Int): StftUncertaintyF =
    SpectralEst.stftU(x, stdDev, window, hop)

/**
 * Rebuilds samples from Fourier frames.
 *
 * @param x the frames, each with length/2+1 values
 * @param window the frame window
 * @param hop the step between frames in samples
 * @return the samples, in the unit of the values of x
 */
fun istft(x: Array<Array<Complex>>, window: DoubleArray, hop: Int): DoubleArray =
    SpectralEst.istft(x, window, hop)

/**
 * Rebuilds samples from Fourier frames in float.
 *
 * @param x the frames, each with length/2+1 values
 * @param window the frame window
 * @param hop the step between frames in samples
 * @return the samples, in the unit of the values of x
 */
fun istft(x: Array<Array<ComplexF>>, window: FloatArray, hop: Int): FloatArray =
    SpectralEst.istft(x, window, hop)

/**
 * Gives the analytic signal of real samples.
 *
 * @param x the samples
 * @return the complex samples
 */
fun analyticSignal(x: DoubleArray): Array<Complex> =
    SpectralEst.analyticSignal(x)

/**
 * Gives the analytic signal of real samples in float.
 *
 * @param x the samples
 * @return the complex samples
 */
fun analyticSignal(x: FloatArray): Array<ComplexF> =
    SpectralEst.analyticSignal(x)

/**
 * Gives the analytic signal with the exact variance of each sample.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @return the samples and their variances
 */
fun analyticSignalU(x: DoubleArray, stdDev: DoubleArray): AnalyticUncertainty =
    SpectralEst.analyticSignalU(x, stdDev)

/**
 * Gives the analytic signal with the exact variance of each sample, in float.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @return the samples and their variances
 */
fun analyticSignalU(x: FloatArray, stdDev: FloatArray): AnalyticUncertaintyF =
    SpectralEst.analyticSignalU(x, stdDev)

/**
 * Estimates a multitaper power spectrum.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @return the power in U squared per hertz
 */
fun multitaper(x: DoubleArray, rate: Double, halfBandwidth: Double, taperCount: Int): DoubleArray =
    SpectralEst.multitaper(x, rate, halfBandwidth, taperCount)

/**
 * Estimates a multitaper power spectrum in float.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @return the power in U squared per hertz
 */
fun multitaper(x: FloatArray, rate: Float, halfBandwidth: Float, taperCount: Int): FloatArray =
    SpectralEst.multitaper(x, rate, halfBandwidth, taperCount)

/**
 * Estimates an adaptively weighted multitaper power spectrum.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @return the power in U squared per hertz
 */
fun multitaperAdaptive(x: DoubleArray, rate: Double, halfBandwidth: Double, taperCount: Int): DoubleArray =
    SpectralEst.multitaperAdaptive(x, rate, halfBandwidth, taperCount)

/**
 * Estimates an adaptively weighted multitaper power spectrum in float.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @return the power in U squared per hertz
 */
fun multitaperAdaptive(x: FloatArray, rate: Float, halfBandwidth: Float, taperCount: Int): FloatArray =
    SpectralEst.multitaperAdaptive(x, rate, halfBandwidth, taperCount)

/**
 * Gives the F-test statistic for a line at each frequency.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @return the F value of each bin
 */
fun multitaperFTest(x: DoubleArray, rate: Double, halfBandwidth: Double, taperCount: Int): DoubleArray =
    SpectralEst.multitaperFTest(x, rate, halfBandwidth, taperCount)

/**
 * Gives the F-test statistic for a line at each frequency, in float.
 *
 * @param x the samples, in any unit U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @return the F value of each bin
 */
fun multitaperFTest(x: FloatArray, rate: Float, halfBandwidth: Float, taperCount: Int): FloatArray =
    SpectralEst.multitaperFTest(x, rate, halfBandwidth, taperCount)

/**
 * Estimates a multitaper power spectrum with its uncertainty.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @param weighting equal or adaptive
 * @return the power with its uncertainty
 */
fun multitaperU(x: DoubleArray, stdDev: DoubleArray, rate: Double, halfBandwidth: Double, taperCount: Int, weighting: Weighting = Weighting.EQUAL): PowerUncertainty =
    SpectralEst.multitaperU(x, stdDev, rate, halfBandwidth, taperCount, weighting)

/**
 * Estimates a multitaper power spectrum with its uncertainty, in float.
 *
 * @param x the samples, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param rate the sample rate in samples per second
 * @param halfBandwidth the time-half-bandwidth product
 * @param taperCount the number of tapers
 * @param weighting equal or adaptive
 * @return the power with its uncertainty
 */
fun multitaperU(x: FloatArray, stdDev: FloatArray, rate: Float, halfBandwidth: Float, taperCount: Int, weighting: Weighting = Weighting.EQUAL): PowerUncertaintyF =
    SpectralEst.multitaperU(x, stdDev, rate, halfBandwidth, taperCount, weighting)

/**
 * Gives the Lomb-Scargle power of uneven samples.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power at each frequency
 */
fun lombScargle(t: DoubleArray, y: DoubleArray, frequencies: DoubleArray, terms: Int = 1, fitMean: Boolean = true): DoubleArray =
    SpectralEst.lombScargle(t, y, frequencies, terms, fitMean)

/**
 * Gives the Lomb-Scargle power of uneven samples in float.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power at each frequency
 */
fun lombScargle(t: FloatArray, y: FloatArray, frequencies: FloatArray, terms: Int = 1, fitMean: Boolean = true): FloatArray =
    SpectralEst.lombScargle(t, y, frequencies, terms, fitMean)

/**
 * Gives the Lomb-Scargle power with its uncertainty. The std_dev values weight the samples.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power with its uncertainty
 */
fun lombScargleU(t: DoubleArray, y: DoubleArray, stdDev: DoubleArray, frequencies: DoubleArray, terms: Int = 1, fitMean: Boolean = true): LombScargleUncertainty =
    SpectralEst.lombScargleU(t, y, stdDev, frequencies, terms, fitMean)

/**
 * Gives the Lomb-Scargle power with its uncertainty, in float.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power with its uncertainty
 */
fun lombScargleU(t: FloatArray, y: FloatArray, stdDev: FloatArray, frequencies: FloatArray, terms: Int = 1, fitMean: Boolean = true): LombScargleUncertaintyF =
    SpectralEst.lombScargleU(t, y, stdDev, frequencies, terms, fitMean)

/**
 * Gives the length of the scratch array that the fast Lomb-Scargle method needs.
 *
 * @param count the number of frequencies
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the length in numbers
 */
fun fastScratchLen(count: Int, terms: Int = 1, fitMean: Boolean = true): Long =
    SpectralEst.fastScratchLen(count, terms, fitMean)

/**
 * Gives the length of the scratch array that the fast Lomb-Scargle method needs, in float.
 *
 * @param count the number of frequencies
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the length in numbers
 */
fun fastScratchLenF(count: Int, terms: Int = 1, fitMean: Boolean = true): Long =
    SpectralEst.fastScratchLenF(count, terms, fitMean)

/**
 * Gives the Lomb-Scargle power with the fast method.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power at each frequency
 */
fun lombScargleFast(t: DoubleArray, y: DoubleArray, frequencies: DoubleArray, terms: Int = 1, fitMean: Boolean = true): DoubleArray =
    SpectralEst.lombScargleFast(t, y, frequencies, terms, fitMean)

/**
 * Gives the Lomb-Scargle power with the fast method and a weight for each sample.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param stdDev one standard uncertainty, or one for each sample, in U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power at each frequency
 */
fun lombScargleFast(t: DoubleArray, y: DoubleArray, stdDev: DoubleArray, frequencies: DoubleArray, terms: Int = 1, fitMean: Boolean = true): DoubleArray =
    SpectralEst.lombScargleFast(t, y, stdDev, frequencies, terms, fitMean)

/**
 * Gives the Lomb-Scargle power with the fast method, in float.
 *
 * @param t the times in seconds
 * @param y the values, in any unit U
 * @param frequencies the frequencies in hertz
 * @param terms the number of harmonics
 * @param fitMean true to fit a mean
 * @return the power at each frequency
 */
fun lombScargleFast(t: FloatArray, y: FloatArray, frequencies: FloatArray, terms: Int = 1, fitMean: Boolean = true): FloatArray =
    SpectralEst.lombScargleFast(t, y, frequencies, terms, fitMean)

/**
 * Gives the false alarm probability of a Lomb-Scargle power.
 *
 * @param power the power
 * @param samples the number of samples
 * @param terms the number of harmonics
 * @param fitMean true if a mean was fitted
 * @return a probability from 0 to 1
 */
fun falseAlarmProbability(power: Double, samples: Int, terms: Int = 1, fitMean: Boolean = true): Double =
    SpectralEst.falseAlarmProbability(power, samples, terms, fitMean)

/**
 * Gives the false alarm probability of a Lomb-Scargle power, in float.
 *
 * @param power the power
 * @param samples the number of samples
 * @param terms the number of harmonics
 * @param fitMean true if a mean was fitted
 * @return a probability from 0 to 1
 */
fun falseAlarmProbability(power: Float, samples: Int, terms: Int = 1, fitMean: Boolean = true): Float =
    SpectralEst.falseAlarmProbability(power, samples, terms, fitMean)

/**
 * Finds the frequency of the strongest tone.
 *
 * @param x the complex samples, in any unit U
 * @return the frequency in cycles per sample
 */
fun toneFrequency(x: Array<Complex>): Double =
    SpectralEst.toneFrequency(x)

/**
 * Finds the frequency of the strongest tone, in float.
 *
 * @param x the complex samples, in any unit U
 * @return the frequency in cycles per sample
 */
fun toneFrequency(x: Array<ComplexF>): Float =
    SpectralEst.toneFrequency(x)

/**
 * Finds the frequency of the strongest tone with its uncertainty.
 *
 * @param x the complex samples, in any unit U
 * @param stdDev one value, or one for each sample; the real part holds the uncertainty of the real part and the imaginary part holds the uncertainty of the imaginary part
 * @return the frequency and its standard uncertainty
 */
fun toneFrequencyU(x: Array<Complex>, stdDev: Array<Complex>): ToneResult =
    SpectralEst.toneFrequencyU(x, stdDev)

/**
 * Finds the frequency of the strongest tone with its uncertainty, in float.
 *
 * @param x the complex samples, in any unit U
 * @param stdDev one value, or one for each sample; the real part holds the uncertainty of the real part and the imaginary part holds the uncertainty of the imaginary part
 * @return the frequency and its standard uncertainty
 */
fun toneFrequencyU(x: Array<ComplexF>, stdDev: Array<ComplexF>): ToneResultF =
    SpectralEst.toneFrequencyU(x, stdDev)

/**
 * Finds several tones, the strongest first.
 *
 * @param x the complex samples, in any unit U
 * @param count the number of tones
 * @return the frequencies in cycles per sample
 */
fun naff(x: Array<Complex>, count: Int): DoubleArray =
    SpectralEst.naff(x, count)

/**
 * Finds several tones, the strongest first, in float.
 *
 * @param x the complex samples, in any unit U
 * @param count the number of tones
 * @return the frequencies in cycles per sample
 */
fun naff(x: Array<ComplexF>, count: Int): FloatArray =
    SpectralEst.naff(x, count)

/**
 * Finds the excess variance of a light curve, in the unit of y squared.
 *
 * @param y the samples, at least 2, with a mean that is not 0
 * @param stdDev the error of each sample, one for each sample
 * @return the mean, variance, noise variance, excess variance and the normalized forms
 */
fun excessVariance(y: DoubleArray, stdDev: DoubleArray): ExcessVariance =
    SpectralEst.excessVariance(y, stdDev)

/**
 * Finds the excess variance of a light curve, in the unit of y squared, in float.
 *
 * @param y the samples, at least 2, with a mean that is not 0
 * @param stdDev the error of each sample, one for each sample
 * @return the mean, variance, noise variance, excess variance and the normalized forms
 */
fun excessVarianceF(y: FloatArray, stdDev: FloatArray): ExcessVariance =
    SpectralEst.excessVarianceF(y, stdDev)

/**
 * Finds the squared structure function of the lag bins, with the noise taken off.
 *
 * @param t the times, in any time unit
 * @param y the samples
 * @param stdDev the error of each sample
 * @param lagEdges the edges of the lag bins, at least 2, strictly increasing, 0 or more, in the time unit
 * @param estimator the way to sum the pairs
 * @return the squared structure function of each bin and the pair counts
 */
fun structureFunction(t: DoubleArray, y: DoubleArray, stdDev: DoubleArray, lagEdges: DoubleArray, estimator: StructureEstimator): StructureFunction =
    SpectralEst.structureFunction(t, y, stdDev, lagEdges, estimator)

/**
 * Finds the squared structure function of the lag bins, with the noise taken off, in float.
 *
 * @param t the times, in any time unit
 * @param y the samples
 * @param stdDev the error of each sample
 * @param lagEdges the edges of the lag bins, at least 2, strictly increasing, 0 or more, in the time unit
 * @param estimator the way to sum the pairs
 * @return the squared structure function of each bin and the pair counts
 */
fun structureFunctionF(t: FloatArray, y: FloatArray, stdDev: FloatArray, lagEdges: FloatArray, estimator: StructureEstimator): StructureFunction =
    SpectralEst.structureFunctionF(t, y, stdDev, lagEdges, estimator)

/**
 * Finds the correlation of two light curves at each lag with linear interpolation.
 *
 * @param tA the times of the first curve, strictly increasing
 * @param a the first curve
 * @param tB the times of the second curve, strictly increasing
 * @param b the second curve
 * @param lags the lags, in the time unit
 * @param mode which curve to interpolate
 * @param minPairs the least number of pairs for a lag, 3 or more
 * @return the correlation at each lag and the pair counts
 */
fun interpolatedCrossCorrelation(tA: DoubleArray, a: DoubleArray, tB: DoubleArray, b: DoubleArray, lags: DoubleArray, mode: Interpolate, minPairs: Int): InterpolatedCorrelation =
    SpectralEst.interpolatedCrossCorrelation(tA, a, tB, b, lags, mode, minPairs)

/**
 * Finds the correlation of two light curves at each lag with linear interpolation, in float.
 *
 * @param tA the times of the first curve, strictly increasing
 * @param a the first curve
 * @param tB the times of the second curve, strictly increasing
 * @param b the second curve
 * @param lags the lags, in the time unit
 * @param mode which curve to interpolate
 * @param minPairs the least number of pairs for a lag, 3 or more
 * @return the correlation at each lag and the pair counts
 */
fun interpolatedCrossCorrelationF(tA: FloatArray, a: FloatArray, tB: FloatArray, b: FloatArray, lags: FloatArray, mode: Interpolate, minPairs: Int): InterpolatedCorrelation =
    SpectralEst.interpolatedCrossCorrelationF(tA, a, tB, b, lags, mode, minPairs)

/**
 * Finds the discrete correlation function of two light curves.
 *
 * @param tA the times of the first curve
 * @param a the first curve
 * @param stdDevA the error of each sample of the first curve
 * @param tB the times of the second curve
 * @param b the second curve
 * @param stdDevB the error of each sample of the second curve
 * @param lagEdges the edges of the lag bins, at least 2, strictly increasing, in the time unit
 * @return the correlation of each bin, its standard error and the pair counts
 */
fun discreteCorrelation(tA: DoubleArray, a: DoubleArray, stdDevA: DoubleArray, tB: DoubleArray, b: DoubleArray, stdDevB: DoubleArray, lagEdges: DoubleArray): DiscreteCorrelation =
    SpectralEst.discreteCorrelation(tA, a, stdDevA, tB, b, stdDevB, lagEdges)

/**
 * Finds the discrete correlation function of two light curves, in float.
 *
 * @param tA the times of the first curve
 * @param a the first curve
 * @param stdDevA the error of each sample of the first curve
 * @param tB the times of the second curve
 * @param b the second curve
 * @param stdDevB the error of each sample of the second curve
 * @param lagEdges the edges of the lag bins, at least 2, strictly increasing, in the time unit
 * @return the correlation of each bin, its standard error and the pair counts
 */
fun discreteCorrelationF(tA: FloatArray, a: FloatArray, stdDevA: FloatArray, tB: FloatArray, b: FloatArray, stdDevB: FloatArray, lagEdges: FloatArray): DiscreteCorrelation =
    SpectralEst.discreteCorrelationF(tA, a, stdDevA, tB, b, stdDevB, lagEdges)

/**
 * Finds the lower and upper error of a correlation coefficient.
 *
 * @param r the coefficient, finite, with an absolute value below 1
 * @param pairs the number of pairs, 4 or more
 * @return the lower and upper error
 */
fun correlationInterval(r: Double, pairs: Int): CorrelationInterval =
    SpectralEst.correlationInterval(r, pairs)

/**
 * Finds the lower and upper error of a correlation coefficient, in float.
 *
 * @param r the coefficient, finite, with an absolute value below 1
 * @param pairs the number of pairs, 4 or more
 * @return the lower and upper error
 */
fun correlationIntervalF(r: Float, pairs: Int): CorrelationInterval =
    SpectralEst.correlationIntervalF(r, pairs)

/**
 * Finds the damped random walk covariance.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @return the value
 */
fun drwCovariance(x: Double, stdDev: Double, tau: Double): Double =
    SpectralEst.drwCovariance(x, stdDev, tau)

/**
 * Finds the damped random walk covariance, in float.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @return the value
 */
fun drwCovarianceF(x: Float, stdDev: Float, tau: Float): Double =
    SpectralEst.drwCovarianceF(x, stdDev, tau)

/**
 * Finds the damped random walk covariance with its standard uncertainty.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @param stdDevU the standard uncertainty of stdDev
 * @param tauU the standard uncertainty of tau
 * @return the value and its uncertainty
 */
fun drwCovarianceU(x: Double, stdDev: Double, tau: Double, stdDevU: Double, tauU: Double): ValueU =
    SpectralEst.drwCovarianceU(x, stdDev, tau, stdDevU, tauU)

/**
 * Finds the damped random walk covariance with its standard uncertainty, in float.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @param stdDevU the standard uncertainty of stdDev
 * @param tauU the standard uncertainty of tau
 * @return the value and its uncertainty
 */
fun drwCovarianceUF(x: Float, stdDev: Float, tau: Float, stdDevU: Float, tauU: Float): ValueU =
    SpectralEst.drwCovarianceUF(x, stdDev, tau, stdDevU, tauU)

/**
 * Finds the damped random walk structure function.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @return the value
 */
fun drwStructureFunction(x: Double, stdDev: Double, tau: Double): Double =
    SpectralEst.drwStructureFunction(x, stdDev, tau)

/**
 * Finds the damped random walk structure function, in float.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @return the value
 */
fun drwStructureFunctionF(x: Float, stdDev: Float, tau: Float): Double =
    SpectralEst.drwStructureFunctionF(x, stdDev, tau)

/**
 * Finds the damped random walk structure function with its standard uncertainty.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @param stdDevU the standard uncertainty of stdDev
 * @param tauU the standard uncertainty of tau
 * @return the value and its uncertainty
 */
fun drwStructureFunctionU(x: Double, stdDev: Double, tau: Double, stdDevU: Double, tauU: Double): ValueU =
    SpectralEst.drwStructureFunctionU(x, stdDev, tau, stdDevU, tauU)

/**
 * Finds the damped random walk structure function with its standard uncertainty, in float.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @param stdDevU the standard uncertainty of stdDev
 * @param tauU the standard uncertainty of tau
 * @return the value and its uncertainty
 */
fun drwStructureFunctionUF(x: Float, stdDev: Float, tau: Float, stdDevU: Float, tauU: Float): ValueU =
    SpectralEst.drwStructureFunctionUF(x, stdDev, tau, stdDevU, tauU)

/**
 * Finds the damped random walk power.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @return the value
 */
fun drwPower(x: Double, stdDev: Double, tau: Double): Double =
    SpectralEst.drwPower(x, stdDev, tau)

/**
 * Finds the damped random walk power, in float.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @return the value
 */
fun drwPowerF(x: Float, stdDev: Float, tau: Float): Double =
    SpectralEst.drwPowerF(x, stdDev, tau)

/**
 * Finds the damped random walk power with its standard uncertainty.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @param stdDevU the standard uncertainty of stdDev
 * @param tauU the standard uncertainty of tau
 * @return the value and its uncertainty
 */
fun drwPowerU(x: Double, stdDev: Double, tau: Double, stdDevU: Double, tauU: Double): ValueU =
    SpectralEst.drwPowerU(x, stdDev, tau, stdDevU, tauU)

/**
 * Finds the damped random walk power with its standard uncertainty, in float.
 *
 * @param x the lag, or the frequency for the power, in one time unit
 * @param stdDev the long-term standard deviation of the walk
 * @param tau the damping time
 * @param stdDevU the standard uncertainty of stdDev
 * @param tauU the standard uncertainty of tau
 * @return the value and its uncertainty
 */
fun drwPowerUF(x: Float, stdDev: Float, tau: Float, stdDevU: Float, tauU: Float): ValueU =
    SpectralEst.drwPowerUF(x, stdDev, tau, stdDevU, tauU)

/**
 * Finds the bending power law at a frequency.
 *
 * @param frequency the frequency
 * @param amplitude the amplitude
 * @param kneeFrequency the bend or break frequency, in the unit of frequency
 * @param slopeLow the slope below the knee
 * @param slopeHigh the slope above the knee
 * @return the value
 */
fun bendingPowerLaw(frequency: Double, amplitude: Double, kneeFrequency: Double, slopeLow: Double, slopeHigh: Double): Double =
    SpectralEst.bendingPowerLaw(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh)

/**
 * Finds the bending power law at a frequency, in float.
 *
 * @param frequency the frequency
 * @param amplitude the amplitude
 * @param kneeFrequency the bend or break frequency, in the unit of frequency
 * @param slopeLow the slope below the knee
 * @param slopeHigh the slope above the knee
 * @return the value
 */
fun bendingPowerLawF(frequency: Float, amplitude: Float, kneeFrequency: Float, slopeLow: Float, slopeHigh: Float): Double =
    SpectralEst.bendingPowerLawF(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh)

/**
 * Finds the broken power law at a frequency.
 *
 * @param frequency the frequency
 * @param amplitude the amplitude
 * @param kneeFrequency the bend or break frequency, in the unit of frequency
 * @param slopeLow the slope below the knee
 * @param slopeHigh the slope above the knee
 * @return the value
 */
fun brokenPowerLaw(frequency: Double, amplitude: Double, kneeFrequency: Double, slopeLow: Double, slopeHigh: Double): Double =
    SpectralEst.brokenPowerLaw(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh)

/**
 * Finds the broken power law at a frequency, in float.
 *
 * @param frequency the frequency
 * @param amplitude the amplitude
 * @param kneeFrequency the bend or break frequency, in the unit of frequency
 * @param slopeLow the slope below the knee
 * @param slopeHigh the slope above the knee
 * @return the value
 */
fun brokenPowerLawF(frequency: Float, amplitude: Float, kneeFrequency: Float, slopeLow: Float, slopeHigh: Float): Double =
    SpectralEst.brokenPowerLawF(frequency, amplitude, kneeFrequency, slopeLow, slopeHigh)

/**
 * Finds the damped random walk for the driving amplitude and the damping time.
 *
 * @param amplitude the driving amplitude
 * @param tau the damping time
 * @return the long-term standard deviation and the damping time
 */
fun drwFromDrivingAmplitude(amplitude: Double, tau: Double): Walk =
    SpectralEst.drwFromDrivingAmplitude(amplitude, tau)

/**
 * Finds the damped random walk for the driving amplitude and the damping time, in float.
 *
 * @param amplitude the driving amplitude
 * @param tau the damping time
 * @return the long-term standard deviation and the damping time
 */
fun drwFromDrivingAmplitudeF(amplitude: Float, tau: Float): Walk =
    SpectralEst.drwFromDrivingAmplitudeF(amplitude, tau)

/**
 * Finds the damped random walk for the structure function at infinite lag and the damping time.
 *
 * @param amplitude the structure function at infinite lag
 * @param tau the damping time
 * @return the long-term standard deviation and the damping time
 */
fun drwFromSfInfinity(amplitude: Double, tau: Double): Walk =
    SpectralEst.drwFromSfInfinity(amplitude, tau)

/**
 * Finds the damped random walk for the structure function at infinite lag and the damping time, in float.
 *
 * @param amplitude the structure function at infinite lag
 * @param tau the damping time
 * @return the long-term standard deviation and the damping time
 */
fun drwFromSfInfinityF(amplitude: Float, tau: Float): Walk =
    SpectralEst.drwFromSfInfinityF(amplitude, tau)

/**
 * Finds the log-likelihood of a light curve for a damped random walk.
 *
 * @param t the times, strictly increasing
 * @param y the samples
 * @param stdDev the error of each sample
 * @param mean the mean of the walk
 * @param walkStdDev the long-term standard deviation
 * @param tau the damping time
 * @return the log-likelihood, with no unit
 */
fun drwLogLikelihood(t: DoubleArray, y: DoubleArray, stdDev: DoubleArray, mean: Double, walkStdDev: Double, tau: Double): Double =
    SpectralEst.drwLogLikelihood(t, y, stdDev, mean, walkStdDev, tau)

/**
 * Finds the log-likelihood of a light curve for a damped random walk, in float.
 *
 * @param t the times, strictly increasing
 * @param y the samples
 * @param stdDev the error of each sample
 * @param mean the mean of the walk
 * @param walkStdDev the long-term standard deviation
 * @param tau the damping time
 * @return the log-likelihood, with no unit
 */
fun drwLogLikelihoodF(t: FloatArray, y: FloatArray, stdDev: FloatArray, mean: Float, walkStdDev: Float, tau: Float): Double =
    SpectralEst.drwLogLikelihoodF(t, y, stdDev, mean, walkStdDev, tau)

/**
 * Finds the best constant mean of a light curve for a damped random walk.
 *
 * @param t the times, strictly increasing
 * @param y the samples
 * @param stdDev the error of each sample
 * @param walkStdDev the long-term standard deviation
 * @param tau the damping time
 * @return the mean, its standard error and the log-likelihood
 */
fun drwFitMean(t: DoubleArray, y: DoubleArray, stdDev: DoubleArray, walkStdDev: Double, tau: Double): DrwMean =
    SpectralEst.drwFitMean(t, y, stdDev, walkStdDev, tau)

/**
 * Finds the best constant mean of a light curve for a damped random walk, in float.
 *
 * @param t the times, strictly increasing
 * @param y the samples
 * @param stdDev the error of each sample
 * @param walkStdDev the long-term standard deviation
 * @param tau the damping time
 * @return the mean, its standard error and the log-likelihood
 */
fun drwFitMeanF(t: FloatArray, y: FloatArray, stdDev: FloatArray, walkStdDev: Float, tau: Float): DrwMean =
    SpectralEst.drwFitMeanF(t, y, stdDev, walkStdDev, tau)

/**
 * Makes one light curve of a damped random walk; the same seed gives the same values.
 *
 * @param t the times, strictly increasing
 * @param stdDev the error that is added to each sample
 * @param mean the mean of the walk
 * @param walkStdDev the long-term standard deviation
 * @param tau the damping time
 * @param seed the seed, from 0 to 2^53
 * @return the samples
 */
fun drwSimulate(t: DoubleArray, stdDev: DoubleArray, mean: Double, walkStdDev: Double, tau: Double, seed: Long): DoubleArray =
    SpectralEst.drwSimulate(t, stdDev, mean, walkStdDev, tau, seed)

/**
 * Makes one light curve of a damped random walk; the same seed gives the same values, in float.
 *
 * @param t the times, strictly increasing
 * @param stdDev the error that is added to each sample
 * @param mean the mean of the walk
 * @param walkStdDev the long-term standard deviation
 * @param tau the damping time
 * @param seed the seed, from 0 to 2^53
 * @return the samples
 */
fun drwSimulateF(t: FloatArray, stdDev: FloatArray, mean: Float, walkStdDev: Float, tau: Float, seed: Long): FloatArray =
    SpectralEst.drwSimulateF(t, stdDev, mean, walkStdDev, tau, seed)

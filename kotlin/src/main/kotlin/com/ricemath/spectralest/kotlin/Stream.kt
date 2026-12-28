// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.spectralest.kotlin

import com.ricemath.spectralest.WelchStream as JavaWelchStream

/**
 * A Welch estimate for a long series that arrives in blocks. Call `push` for each
 * block and `finish` once. An object is for one thread at a time.
 */
class WelchStream private constructor(private val inner: JavaWelchStream) {
    /**
     * Starts a stream in double.
     *
     * @param rate the sample rate in samples per second
     * @param window the segment window
     * @param overlap the overlap in samples
     * @param detrend none or constant
     * @param scaling density or spectrum
     */
    constructor(rate: Double, window: DoubleArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY) :
        this(JavaWelchStream(rate, window, overlap, detrend, scaling))

    /**
     * Starts a stream in float.
     *
     * @param rate the sample rate in samples per second
     * @param window the segment window
     * @param overlap the overlap in samples
     * @param detrend none or constant
     * @param scaling density or spectrum
     */
    constructor(rate: Float, window: FloatArray, overlap: Int = 0, detrend: Detrend = Detrend.NONE, scaling: Scaling = Scaling.DENSITY) :
        this(JavaWelchStream(rate, window, overlap, detrend, scaling))

    /**
     * Adds a block of samples.
     *
     * @param block the next samples, in any unit U
     */
    fun push(block: DoubleArray): Unit =
        inner.push(block)

    /**
     * Adds a block of samples in float.
     *
     * @param block the next samples, in any unit U
     */
    fun push(block: FloatArray): Unit =
        inner.push(block)

    /**
     * Ends the series and gives the spectrum.
     *
     * @return the power of each bin
     */
    fun finish(): DoubleArray =
        inner.finish()

    /**
     * Ends the series and gives the spectrum in float.
     *
     * @return the power of each bin
     */
    fun finishF(): FloatArray =
        inner.finishF()
}

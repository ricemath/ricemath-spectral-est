package com.ricemath.spectralest;

import com.ricemath.spectralest.Types.Detrend;
import com.ricemath.spectralest.Types.Scaling;
import java.util.Arrays;

/**
 * A Welch estimate for a long series that arrives in blocks. Call {@link #push} for each block and
 * {@link #finish} once. The result is the same as {@link SpectralEst#welch} on the whole series.
 * An object is not safe for use from more than one thread at the same time.
 */
public final class WelchStream {
    private final boolean single;
    private final double rate;
    private final int overlap;
    private final Detrend detrend;
    private final Scaling scaling;
    private final double[] window;
    private double[] samples = new double[0];

    private WelchStream(boolean single, double rate, double[] window, int overlap, Detrend detrend, Scaling scaling) {
        this.single = single;
        this.rate = rate;
        this.window = window.clone();
        this.overlap = overlap;
        this.detrend = detrend;
        this.scaling = scaling;
        SpectralEst.stream("rm_spectralest_welch_new" + (single ? "_f32" : ""), single, rate, overlap, detrend,
                scaling, this.window, new double[0], samples, 0);
    }

    /**
     * Starts a stream in double.
     *
     * @param rate the sample rate in samples per second
     * @param window the segment window
     * @param overlap the overlap in samples
     * @param detrend none or constant
     * @param scaling density or spectrum
     */
    public WelchStream(double rate, double[] window, int overlap, Detrend detrend, Scaling scaling) {
        this(false, rate, window, overlap, detrend, scaling);
    }

    /**
     * Starts a stream in float.
     *
     * @param rate the sample rate in samples per second
     * @param window the segment window
     * @param overlap the overlap in samples
     * @param detrend none or constant
     * @param scaling density or spectrum
     */
    public WelchStream(float rate, float[] window, int overlap, Detrend detrend, Scaling scaling) {
        this(true, rate, widen(window), overlap, detrend, scaling);
    }

    private static double[] widen(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    private double[] run(String op, double[] block) {
        double[] all = Arrays.copyOf(samples, samples.length + block.length);
        System.arraycopy(block, 0, all, samples.length, block.length);
        return SpectralEst.stream("rm_spectralest_welch_" + op + (single ? "_f32" : ""), single, rate, overlap,
                detrend, scaling, window, op.equals("push") ? block : new double[0], all, samples.length);
    }

    /**
     * Adds a block of samples.
     *
     * @param block the next samples, in any unit U
     */
    public void push(double[] block) {
        run("push", block);
        double[] all = Arrays.copyOf(samples, samples.length + block.length);
        System.arraycopy(block, 0, all, samples.length, block.length);
        samples = all;
    }

    /**
     * Adds a block of samples in float.
     *
     * @param block the next samples, in any unit U
     */
    public void push(float[] block) {
        push(widen(block));
    }

    /**
     * Ends the series and gives the spectrum.
     *
     * @return the power of each bin
     */
    public double[] finish() {
        return run("finish", new double[0]);
    }

    /**
     * Ends the series and gives the spectrum in float.
     *
     * @return the power of each bin
     */
    public float[] finishF() {
        double[] r = finish();
        float[] f = new float[r.length];
        for (int i = 0; i < f.length; i++) {
            f[i] = (float) r[i];
        }
        return f;
    }
}

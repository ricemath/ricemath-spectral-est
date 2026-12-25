package com.ricemath.spectralest;

import com.ricemath.spectralest.Types.AnalyticUncertainty;
import com.ricemath.spectralest.Types.AnalyticUncertaintyF;
import com.ricemath.spectralest.Types.Complex;
import com.ricemath.spectralest.Types.ComplexF;
import com.ricemath.spectralest.Types.ComplexVariance;
import com.ricemath.spectralest.Types.ComplexVarianceF;
import com.ricemath.spectralest.Types.Detrend;
import com.ricemath.spectralest.Types.Dpss;
import com.ricemath.spectralest.Types.DpssF;
import com.ricemath.spectralest.Types.LombScargleUncertainty;
import com.ricemath.spectralest.Types.LombScargleUncertaintyF;
import com.ricemath.spectralest.Types.Polar;
import com.ricemath.spectralest.Types.PolarF;
import com.ricemath.spectralest.Types.PowerUncertainty;
import com.ricemath.spectralest.Types.PowerUncertaintyF;
import com.ricemath.spectralest.Types.Scaling;
import com.ricemath.spectralest.Types.StftUncertainty;
import com.ricemath.spectralest.Types.StftUncertaintyF;
import com.ricemath.spectralest.Types.Symmetry;
import com.ricemath.spectralest.Types.ToneResult;
import com.ricemath.spectralest.Types.ToneResultF;
import com.ricemath.spectralest.Types.Weighting;
import com.ricemath.spectralest.Types.Window;
import com.ricemath.spectralest.Types.CorrelationInterval;
import com.ricemath.spectralest.Types.DiscreteCorrelation;
import com.ricemath.spectralest.Types.DrwMean;
import com.ricemath.spectralest.Types.ExcessVariance;
import com.ricemath.spectralest.Types.InterpolatedCorrelation;
import com.ricemath.spectralest.Types.Interpolate;
import com.ricemath.spectralest.Types.StructureEstimator;
import com.ricemath.spectralest.Types.StructureFunction;
import com.ricemath.spectralest.Types.ValueU;
import com.ricemath.spectralest.Types.Walk;
import java.util.Map;

/**
 * Spectrum estimation: windows, Welch, Fourier frames, multitaper, Lomb-Scargle and tone frequencies.
 * Each method has a double form and a float form. A method that takes a std_dev array has the name
 * of the plain method with U at the end. A failed call throws {@link SpectralEstException}.
 */
public final class SpectralEst {
    private SpectralEst() { }

    // ---- helpers ----

    private static String name(String base, boolean single) {
        return "rm_spectralest_" + base + (single ? "_f32" : "");
    }

    private static Native call(String base, boolean single) {
        return new Native(name(base, single), single);
    }

    private static double[] widen(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    private static float[] narrow(double[] a) {
        float[] r = new float[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = (float) a[i];
        }
        return r;
    }

    private static float[][] narrow(double[][] a) {
        float[][] r = new float[a.length][];
        for (int i = 0; i < a.length; i++) {
            r[i] = narrow(a[i]);
        }
        return r;
    }

    private static double[] flat(Complex[] a) {
        double[] r = new double[2 * a.length];
        for (int i = 0; i < a.length; i++) {
            r[2 * i] = a[i].re();
            r[2 * i + 1] = a[i].im();
        }
        return r;
    }

    private static double[] flat(ComplexF[] a) {
        double[] r = new double[2 * a.length];
        for (int i = 0; i < a.length; i++) {
            r[2 * i] = a[i].re();
            r[2 * i + 1] = a[i].im();
        }
        return r;
    }

    private static double[] flatFrames(Complex[][] a) {
        int total = 0;
        for (Complex[] f : a) {
            total += f.length;
        }
        Complex[] all = new Complex[total];
        int k = 0;
        for (Complex[] f : a) {
            for (Complex c : f) {
                all[k++] = c;
            }
        }
        return flat(all);
    }

    private static double[] flatFrames(ComplexF[][] a) {
        int total = 0;
        for (ComplexF[] f : a) {
            total += f.length;
        }
        ComplexF[] all = new ComplexF[total];
        int k = 0;
        for (ComplexF[] f : a) {
            for (ComplexF c : f) {
                all[k++] = c;
            }
        }
        return flat(all);
    }

    private static Complex[] pairs(double[] v, int count) {
        Complex[] r = new Complex[count];
        for (int i = 0; i < count; i++) {
            r[i] = new Complex(v[2 * i], v[2 * i + 1]);
        }
        return r;
    }

    private static ComplexF[] pairsF(double[] v, int count) {
        ComplexF[] r = new ComplexF[count];
        for (int i = 0; i < count; i++) {
            r[i] = new ComplexF((float) v[2 * i], (float) v[2 * i + 1]);
        }
        return r;
    }

    private static ComplexVariance[] triples(double[] v, int count) {
        ComplexVariance[] r = new ComplexVariance[count];
        for (int i = 0; i < count; i++) {
            r[i] = new ComplexVariance(v[3 * i], v[3 * i + 1], v[3 * i + 2]);
        }
        return r;
    }

    private static ComplexVarianceF[] triplesF(double[] v, int count) {
        ComplexVarianceF[] r = new ComplexVarianceF[count];
        for (int i = 0; i < count; i++) {
            r[i] = new ComplexVarianceF((float) v[3 * i], (float) v[3 * i + 1], (float) v[3 * i + 2]);
        }
        return r;
    }

    private static Complex[][] frames(Complex[] all, int width, int count) {
        Complex[][] r = new Complex[count][];
        for (int i = 0; i < count; i++) {
            r[i] = java.util.Arrays.copyOfRange(all, i * width, (i + 1) * width);
        }
        return r;
    }

    private static ComplexF[][] framesF(ComplexF[] all, int width, int count) {
        ComplexF[][] r = new ComplexF[count][];
        for (int i = 0; i < count; i++) {
            r[i] = java.util.Arrays.copyOfRange(all, i * width, (i + 1) * width);
        }
        return r;
    }

    private static ComplexVariance[][] framesV(ComplexVariance[] all, int width, int count) {
        ComplexVariance[][] r = new ComplexVariance[count][];
        for (int i = 0; i < count; i++) {
            r[i] = java.util.Arrays.copyOfRange(all, i * width, (i + 1) * width);
        }
        return r;
    }

    private static ComplexVarianceF[][] framesVF(ComplexVarianceF[] all, int width, int count) {
        ComplexVarianceF[][] r = new ComplexVarianceF[count][];
        for (int i = 0; i < count; i++) {
            r[i] = java.util.Arrays.copyOfRange(all, i * width, (i + 1) * width);
        }
        return r;
    }

    private static int stftFrames(int samples, int width, int hop) {
        return width > 0 && hop > 0 && samples >= width ? 1 + (samples - width) / hop : 0;
    }

    private static long scratchTapers(long count, int n) {
        return count * ((long) n + 4) + 5L * n;
    }

    private static int flag(boolean b) {
        return b ? 1 : 0;
    }

    // ---- windows and tapers ----

    private static double[] cosineWindowImpl(boolean s, Window w, Symmetry y, int length) {
        return call("cosine_window", s).code("window", w.ordinal()).code("symmetry", y.ordinal())
                .buffer("out", 'f', length).run().get("out");
    }

    /**
     * Makes a cosine-family window.
     *
     * @param window the window shape
     * @param symmetry symmetric or periodic
     * @param length the number of samples
     * @return the window values
     */
    public static double[] cosineWindow(Window window, Symmetry symmetry, int length) {
        return cosineWindowImpl(false, window, symmetry, length);
    }

    /**
     * Makes a cosine-family window in float.
     *
     * @param window the window shape
     * @param symmetry symmetric or periodic
     * @param length the number of samples
     * @return the window values
     */
    public static float[] cosineWindowF(Window window, Symmetry symmetry, int length) {
        return narrow(cosineWindowImpl(true, window, symmetry, length));
    }

    /**
     * Makes a Kaiser window.
     *
     * @param beta the shape number
     * @param length the number of samples
     * @return the window values
     */
    public static double[] kaiser(double beta, int length) {
        return call("kaiser", false).real("beta", beta).buffer("out", 'f', length).run().get("out");
    }

    /**
     * Makes a Kaiser window in float.
     *
     * @param beta the shape number
     * @param length the number of samples
     * @return the window values
     */
    public static float[] kaiser(float beta, int length) {
        return narrow(call("kaiser", true).real("beta", beta).buffer("out", 'f', length).run().get("out"));
    }

    private static double scalar(String base, boolean s, double[] window) {
        return call(base, s).view("window", 'f', window).buffer("result", 'f', 1).run().get("result")[0];
    }

    /**
     * Gives the coherent gain of a window.
     *
     * @param window the window values
     * @return the mean of the window
     */
    public static double coherentGain(double[] window) {
        return scalar("coherent_gain", false, window);
    }

    /**
     * Gives the coherent gain of a window in float.
     *
     * @param window the window values
     * @return the mean of the window
     */
    public static float coherentGain(float[] window) {
        return (float) scalar("coherent_gain", true, widen(window));
    }

    /**
     * Gives the noise bandwidth of a window.
     *
     * @param window the window values
     * @return the noise bandwidth in bins
     */
    public static double noiseBandwidth(double[] window) {
        return scalar("noise_bandwidth", false, window);
    }

    /**
     * Gives the noise bandwidth of a window in float.
     *
     * @param window the window values
     * @return the noise bandwidth in bins
     */
    public static float noiseBandwidth(float[] window) {
        return (float) scalar("noise_bandwidth", true, widen(window));
    }

    private static double[][] dpssImpl(boolean s, double hb, int count, int length, double[][] ratios) {
        long n = length;
        Map<String, double[]> r = call("dpss", s).real("half_bandwidth", hb).size("count", count)
                .buffer("out", 'f', (long) count * n).buffer("ratios", 'f', count).buffer("work", 'F', 3 * n).run();
        double[] flat = r.get("out");
        double[][] tapers = new double[count][];
        for (int k = 0; k < count; k++) {
            tapers[k] = java.util.Arrays.copyOfRange(flat, k * length, (k + 1) * length);
        }
        ratios[0] = r.get("ratios");
        return tapers;
    }

    /**
     * Makes DPSS tapers. Each taper has a sum of squares of 1.
     *
     * @param halfBandwidth the time-half-bandwidth product (no unit)
     * @param count the number of tapers
     * @param length the number of samples of each taper
     * @return the tapers and their energy ratios
     */
    public static Dpss dpss(double halfBandwidth, int count, int length) {
        double[][] ratios = new double[1][];
        double[][] tapers = dpssImpl(false, halfBandwidth, count, length, ratios);
        return new Dpss(tapers, ratios[0]);
    }

    /**
     * Makes DPSS tapers in float.
     *
     * @param halfBandwidth the time-half-bandwidth product (no unit)
     * @param count the number of tapers
     * @param length the number of samples of each taper
     * @return the tapers and their energy ratios
     */
    public static DpssF dpss(float halfBandwidth, int count, int length) {
        double[][] ratios = new double[1][];
        double[][] tapers = dpssImpl(true, halfBandwidth, count, length, ratios);
        return new DpssF(narrow(tapers), narrow(ratios[0]));
    }

    // ---- polar ----

    /**
     * Gives the amplitude and phase of a complex value, with their uncertainties.
     *
     * @param value the complex value
     * @param variance the variance of the value
     * @return the amplitude and the phase in radians
     */
    public static Polar polar(Complex value, ComplexVariance variance) {
        double[] r = call("polar", false).pair("value", value.re(), value.im())
                .triple("variance", variance.re(), variance.im(), variance.covariance())
                .buffer("result", 'p', 1).run().get("result");
        return new Polar(r[0], r[1], r[2], r[3]);
    }

    /**
     * Gives the amplitude and phase of a complex value in float.
     *
     * @param value the complex value
     * @param variance the variance of the value
     * @return the amplitude and the phase in radians
     */
    public static PolarF polar(ComplexF value, ComplexVarianceF variance) {
        double[] r = call("polar", true).pair("value", value.re(), value.im())
                .triple("variance", variance.re(), variance.im(), variance.covariance())
                .buffer("result", 'p', 1).run().get("result");
        return new PolarF((float) r[0], (float) r[1], (float) r[2], (float) r[3]);
    }

    // ---- Welch ----

    private static Native welchBase(boolean s, String base, double[] x, double[] sd, double rate, double[] window,
            int overlap, Detrend d, Scaling sc) {
        Native n = call(base, s).view("x", 'f', x);
        if (sd != null) {
            n.view("std_dev", 'f', sd);
        }
        return n.real("rate", rate).view("window", 'f', window).size("overlap", overlap)
                .code("detrend", d.ordinal()).code("scaling", sc.ordinal());
    }

    private static long welchScratch(double[] x, double[] window) {
        return (long) x.length + 8L * window.length;
    }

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
    public static double[] welch(double[] x, double rate, double[] window, int overlap, Detrend detrend,
            Scaling scaling) {
        return welchBase(false, "welch", x, null, rate, window, overlap, detrend, scaling)
                .buffer("power", 'f', window.length / 2 + 1).buffer("scratch", 'f', welchScratch(x, window))
                .run().get("power");
    }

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
    public static float[] welch(float[] x, float rate, float[] window, int overlap, Detrend detrend,
            Scaling scaling) {
        double[] w = widen(window);
        double[] xs = widen(x);
        return narrow(welchBase(true, "welch", xs, null, rate, w, overlap, detrend, scaling)
                .buffer("power", 'f', w.length / 2 + 1).buffer("scratch", 'f', welchScratch(xs, w))
                .run().get("power"));
    }

    private static Map<String, double[]> welchUImpl(boolean s, double[] x, double[] sd, double rate, double[] w,
            int overlap, Detrend d, Scaling sc) {
        int bins = w.length / 2 + 1;
        return welchBase(s, "welch_u", x, sd, rate, w, overlap, d, sc).buffer("power", 'f', bins)
                .buffer("uncertainty_std_dev", 'f', bins).buffer("bias", 'f', bins)
                .buffer("degrees_of_freedom", 'f', bins).buffer("scratch", 'f', welchScratch(x, w)).run();
    }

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
    public static PowerUncertainty welchU(double[] x, double[] stdDev, double rate, double[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        Map<String, double[]> r = welchUImpl(false, x, stdDev, rate, window, overlap, detrend, scaling);
        return new PowerUncertainty(r.get("power"), r.get("uncertainty_std_dev"), r.get("bias"),
                r.get("degrees_of_freedom"));
    }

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
    public static PowerUncertaintyF welchU(float[] x, float[] stdDev, float rate, float[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        Map<String, double[]> r = welchUImpl(true, widen(x), widen(stdDev), rate, widen(window), overlap, detrend,
                scaling);
        return new PowerUncertaintyF(narrow(r.get("power")), narrow(r.get("uncertainty_std_dev")),
                narrow(r.get("bias")), narrow(r.get("degrees_of_freedom")));
    }

    // ---- cross spectrum, transfer function, coherence and periodogram ----

    private static long crossScratch(int count, int window, boolean s) {
        return crossSpectrumScratchLen(window, s) + count + 8L * window + 64L;
    }

    private static long crossSpectrumScratchLen(int n, boolean s) {
        return (long) call("cross_spectrum_scratch_len", s).size("n", n).buffer("result", 'z', 1).run()
                .get("result")[0];
    }

    /**
     * Gives the length of the scratch array that the cross spectrum methods need for one window length.
     *
     * @param n the window length in samples
     * @return the length in numbers
     */
    public static long crossSpectrumScratchLen(int n) {
        return crossSpectrumScratchLen(n, false);
    }

    /**
     * Gives the length of the scratch array that the cross spectrum methods need, in float.
     *
     * @param n the window length in samples
     * @return the length in numbers
     */
    public static long crossSpectrumScratchLenF(int n) {
        return crossSpectrumScratchLen(n, true);
    }

    private static double[] periodogramImpl(boolean s, double[] x, double rate, double[] w, Detrend d, Scaling sc) {
        return call("periodogram", s).view("x", 'f', x).real("rate", rate).view("window", 'f', w)
                .code("detrend", d.ordinal()).code("scaling", sc.ordinal()).buffer("out", 'f', w.length / 2 + 1)
                .buffer("scratch", 'f', (long) x.length + 8L * w.length + 64L).run().get("out");
    }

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
    public static double[] periodogram(double[] x, double rate, double[] window, Detrend detrend, Scaling scaling) {
        return periodogramImpl(false, x, rate, window, detrend, scaling);
    }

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
    public static float[] periodogram(float[] x, float rate, float[] window, Detrend detrend, Scaling scaling) {
        return narrow(periodogramImpl(true, widen(x), rate, widen(window), detrend, scaling));
    }

    private static Native crossBase(String op, boolean s, double[] x, double[] y, double rate, double[] w,
            int overlap, Detrend d, Scaling sc, char outKind, int bins) {
        return call(op, s).view("x", 'f', x).view("y", 'f', y).real("rate", rate).view("window", 'f', w)
                .size("overlap", overlap).code("detrend", d.ordinal()).code("scaling", sc.ordinal())
                .buffer("out", outKind, bins).buffer("scratch", 'f', crossScratch(x.length, w.length, s))
                .buffer("result", 'z', 1);
    }

    private static Complex[] crossComplex(String op, double[] x, double[] y, double rate, double[] w, int overlap,
            Detrend d, Scaling sc) {
        int bins = w.length / 2 + 1;
        return pairs(crossBase(op, false, x, y, rate, w, overlap, d, sc, 'c', bins).run().get("out"), bins);
    }

    private static ComplexF[] crossComplexF(String op, float[] x, float[] y, float rate, float[] w, int overlap,
            Detrend d, Scaling sc) {
        int bins = w.length / 2 + 1;
        return pairsF(crossBase(op, true, widen(x), widen(y), rate, widen(w), overlap, d, sc, 'c', bins).run()
                .get("out"), bins);
    }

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
    public static Complex[] crossSpectrum(double[] x, double[] y, double rate, double[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossComplex("cross_spectrum", x, y, rate, window, overlap, detrend, scaling);
    }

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
    public static ComplexF[] crossSpectrum(float[] x, float[] y, float rate, float[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossComplexF("cross_spectrum", x, y, rate, window, overlap, detrend, scaling);
    }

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
    public static Complex[] transferH1(double[] x, double[] y, double rate, double[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossComplex("transfer_h1", x, y, rate, window, overlap, detrend, scaling);
    }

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
    public static ComplexF[] transferH1(float[] x, float[] y, float rate, float[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossComplexF("transfer_h1", x, y, rate, window, overlap, detrend, scaling);
    }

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
    public static Complex[] transferH2(double[] x, double[] y, double rate, double[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossComplex("transfer_h2", x, y, rate, window, overlap, detrend, scaling);
    }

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
    public static ComplexF[] transferH2(float[] x, float[] y, float rate, float[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossComplexF("transfer_h2", x, y, rate, window, overlap, detrend, scaling);
    }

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
    public static double[] coherence(double[] x, double[] y, double rate, double[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return crossBase("coherence", false, x, y, rate, window, overlap, detrend, scaling, 'f',
                window.length / 2 + 1).run().get("out");
    }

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
    public static float[] coherence(float[] x, float[] y, float rate, float[] window, int overlap,
            Detrend detrend, Scaling scaling) {
        return narrow(crossBase("coherence", true, widen(x), widen(y), rate, widen(window), overlap, detrend,
                scaling, 'f', window.length / 2 + 1).run().get("out"));
    }

    // ---- Fourier frames ----

    private static Map<String, double[]> stftImpl(boolean s, double[] x, double[] sd, double[] w, int hop) {
        int frames = stftFrames(x.length, w.length, hop);
        long size = (long) frames * (w.length / 2 + 1);
        Native n = call(sd == null ? "stft" : "stft_u", s).view("x", 'f', x);
        if (sd != null) {
            n.view("std_dev", 'f', sd);
        }
        n.view("window", 'f', w).size("hop", hop).buffer("out", 'c', size);
        if (sd != null) {
            n.buffer("variance", 'v', size);
        }
        return n.buffer("scratch", 'c', 2L * w.length).buffer("result", 'z', 1).run();
    }

    /**
     * Makes short-time Fourier frames.
     *
     * @param x the samples, in any unit U
     * @param window the frame window
     * @param hop the step between frames in samples
     * @return the frames; each has length/2+1 values in U
     */
    public static Complex[][] stft(double[] x, double[] window, int hop) {
        Map<String, double[]> r = stftImpl(false, x, null, window, hop);
        int count = (int) r.get("result")[0];
        int bins = window.length / 2 + 1;
        return frames(pairs(r.get("out"), count * bins), bins, count);
    }

    /**
     * Makes short-time Fourier frames in float.
     *
     * @param x the samples, in any unit U
     * @param window the frame window
     * @param hop the step between frames in samples
     * @return the frames; each has length/2+1 values in U
     */
    public static ComplexF[][] stft(float[] x, float[] window, int hop) {
        Map<String, double[]> r = stftImpl(true, widen(x), null, widen(window), hop);
        int count = (int) r.get("result")[0];
        int bins = window.length / 2 + 1;
        return framesF(pairsF(r.get("out"), count * bins), bins, count);
    }

    /**
     * Makes short-time Fourier frames with the exact variance of each value.
     *
     * @param x the samples, in any unit U
     * @param stdDev one standard uncertainty, or one for each sample, in U
     * @param window the frame window
     * @param hop the step between frames in samples
     * @return the frames and their variances
     */
    public static StftUncertainty stftU(double[] x, double[] stdDev, double[] window, int hop) {
        Map<String, double[]> r = stftImpl(false, x, stdDev, window, hop);
        int count = (int) r.get("result")[0];
        int bins = window.length / 2 + 1;
        return new StftUncertainty(frames(pairs(r.get("out"), count * bins), bins, count),
                framesV(triples(r.get("variance"), count * bins), bins, count));
    }

    /**
     * Makes short-time Fourier frames with the exact variance of each value, in float.
     *
     * @param x the samples, in any unit U
     * @param stdDev one standard uncertainty, or one for each sample, in U
     * @param window the frame window
     * @param hop the step between frames in samples
     * @return the frames and their variances
     */
    public static StftUncertaintyF stftU(float[] x, float[] stdDev, float[] window, int hop) {
        Map<String, double[]> r = stftImpl(true, widen(x), widen(stdDev), widen(window), hop);
        int count = (int) r.get("result")[0];
        int bins = window.length / 2 + 1;
        return new StftUncertaintyF(framesF(pairsF(r.get("out"), count * bins), bins, count),
                framesVF(triplesF(r.get("variance"), count * bins), bins, count));
    }

    private static double[] istftImpl(boolean s, double[] flatX, int frames, double[] w, int hop) {
        long covered = frames > 0 ? (long) (frames - 1) * hop + w.length : 0;
        Map<String, double[]> r = call("istft", s).view("x", 'c', flatX).view("window", 'f', w).size("hop", hop)
                .buffer("out", 'f', covered).buffer("scratch", 'c', 2L * w.length).buffer("result", 'z', 1).run();
        return java.util.Arrays.copyOf(r.get("out"), (int) r.get("result")[0]);
    }

    /**
     * Rebuilds samples from Fourier frames.
     *
     * @param x the frames, each with length/2+1 values
     * @param window the frame window
     * @param hop the step between frames in samples
     * @return the samples, in the unit of the values of x
     */
    public static double[] istft(Complex[][] x, double[] window, int hop) {
        return istftImpl(false, flatFrames(x), x.length, window, hop);
    }

    /**
     * Rebuilds samples from Fourier frames in float.
     *
     * @param x the frames, each with length/2+1 values
     * @param window the frame window
     * @param hop the step between frames in samples
     * @return the samples, in the unit of the values of x
     */
    public static float[] istft(ComplexF[][] x, float[] window, int hop) {
        return narrow(istftImpl(true, flatFrames(x), x.length, widen(window), hop));
    }

    /**
     * Gives the analytic signal of real samples.
     *
     * @param x the samples
     * @return the complex samples
     */
    public static Complex[] analyticSignal(double[] x) {
        double[] out = call("analytic_signal", false).view("x", 'f', x).buffer("out", 'c', x.length)
                .buffer("scratch", 'c', 2L * x.length).run().get("out");
        return pairs(out, x.length);
    }

    /**
     * Gives the analytic signal of real samples in float.
     *
     * @param x the samples
     * @return the complex samples
     */
    public static ComplexF[] analyticSignal(float[] x) {
        double[] out = call("analytic_signal", true).view("x", 'f', widen(x)).buffer("out", 'c', x.length)
                .buffer("scratch", 'c', 2L * x.length).run().get("out");
        return pairsF(out, x.length);
    }

    private static Map<String, double[]> analyticUImpl(boolean s, double[] x, double[] sd) {
        return call("analytic_signal_u", s).view("x", 'f', x).view("std_dev", 'f', sd).buffer("out", 'c', x.length)
                .buffer("variance", 'v', x.length).buffer("scratch", 'c', 3L * x.length).run();
    }

    /**
     * Gives the analytic signal with the exact variance of each sample.
     *
     * @param x the samples, in any unit U
     * @param stdDev one standard uncertainty, or one for each sample, in U
     * @return the samples and their variances
     */
    public static AnalyticUncertainty analyticSignalU(double[] x, double[] stdDev) {
        Map<String, double[]> r = analyticUImpl(false, x, stdDev);
        return new AnalyticUncertainty(pairs(r.get("out"), x.length), triples(r.get("variance"), x.length));
    }

    /**
     * Gives the analytic signal with the exact variance of each sample, in float.
     *
     * @param x the samples, in any unit U
     * @param stdDev one standard uncertainty, or one for each sample, in U
     * @return the samples and their variances
     */
    public static AnalyticUncertaintyF analyticSignalU(float[] x, float[] stdDev) {
        Map<String, double[]> r = analyticUImpl(true, widen(x), widen(stdDev));
        return new AnalyticUncertaintyF(pairsF(r.get("out"), x.length), triplesF(r.get("variance"), x.length));
    }

    // ---- multitaper ----

    private static double[] taperImpl(String base, String out, boolean s, double[] x, double rate, double hb,
            int count) {
        int n = x.length;
        return call(base, s).view("x", 'f', x).real("rate", rate).real("half_bandwidth", hb).size("taper_count", count)
                .buffer(out, 'f', n / 2 + 1).buffer("scratch", 'F', scratchTapers(count, n)).run().get(out);
    }

    /**
     * Estimates a multitaper power spectrum.
     *
     * @param x the samples, in any unit U
     * @param rate the sample rate in samples per second
     * @param halfBandwidth the time-half-bandwidth product
     * @param taperCount the number of tapers
     * @return the power in U squared per hertz
     */
    public static double[] multitaper(double[] x, double rate, double halfBandwidth, int taperCount) {
        return taperImpl("multitaper", "power", false, x, rate, halfBandwidth, taperCount);
    }

    /**
     * Estimates a multitaper power spectrum in float.
     *
     * @param x the samples, in any unit U
     * @param rate the sample rate in samples per second
     * @param halfBandwidth the time-half-bandwidth product
     * @param taperCount the number of tapers
     * @return the power in U squared per hertz
     */
    public static float[] multitaper(float[] x, float rate, float halfBandwidth, int taperCount) {
        return narrow(taperImpl("multitaper", "power", true, widen(x), rate, halfBandwidth, taperCount));
    }

    /**
     * Estimates an adaptively weighted multitaper power spectrum.
     *
     * @param x the samples, in any unit U
     * @param rate the sample rate in samples per second
     * @param halfBandwidth the time-half-bandwidth product
     * @param taperCount the number of tapers
     * @return the power in U squared per hertz
     */
    public static double[] multitaperAdaptive(double[] x, double rate, double halfBandwidth, int taperCount) {
        return taperImpl("multitaper_adaptive", "power", false, x, rate, halfBandwidth, taperCount);
    }

    /**
     * Estimates an adaptively weighted multitaper power spectrum in float.
     *
     * @param x the samples, in any unit U
     * @param rate the sample rate in samples per second
     * @param halfBandwidth the time-half-bandwidth product
     * @param taperCount the number of tapers
     * @return the power in U squared per hertz
     */
    public static float[] multitaperAdaptive(float[] x, float rate, float halfBandwidth, int taperCount) {
        return narrow(taperImpl("multitaper_adaptive", "power", true, widen(x), rate, halfBandwidth, taperCount));
    }

    /**
     * Gives the F-test statistic for a line at each frequency.
     *
     * @param x the samples, in any unit U
     * @param rate the sample rate in samples per second
     * @param halfBandwidth the time-half-bandwidth product
     * @param taperCount the number of tapers
     * @return the F value of each bin
     */
    public static double[] multitaperFTest(double[] x, double rate, double halfBandwidth, int taperCount) {
        return taperImpl("multitaper_f_test", "f", false, x, rate, halfBandwidth, taperCount);
    }

    /**
     * Gives the F-test statistic for a line at each frequency, in float.
     *
     * @param x the samples, in any unit U
     * @param rate the sample rate in samples per second
     * @param halfBandwidth the time-half-bandwidth product
     * @param taperCount the number of tapers
     * @return the F value of each bin
     */
    public static float[] multitaperFTest(float[] x, float rate, float halfBandwidth, int taperCount) {
        return narrow(taperImpl("multitaper_f_test", "f", true, widen(x), rate, halfBandwidth, taperCount));
    }

    private static Map<String, double[]> multitaperUImpl(boolean s, double[] x, double[] sd, double rate, double hb,
            int count, Weighting w) {
        int n = x.length;
        int bins = n / 2 + 1;
        return call("multitaper_u", s).view("x", 'f', x).view("std_dev", 'f', sd).real("rate", rate)
                .real("half_bandwidth", hb).size("taper_count", count).code("weighting", w.ordinal())
                .buffer("power", 'f', bins).buffer("uncertainty_std_dev", 'f', bins).buffer("bias", 'f', bins)
                .buffer("degrees_of_freedom", 'f', bins).buffer("scratch", 'F', scratchTapers(count, n)).run();
    }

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
    public static PowerUncertainty multitaperU(double[] x, double[] stdDev, double rate, double halfBandwidth,
            int taperCount, Weighting weighting) {
        Map<String, double[]> r = multitaperUImpl(false, x, stdDev, rate, halfBandwidth, taperCount, weighting);
        return new PowerUncertainty(r.get("power"), r.get("uncertainty_std_dev"), r.get("bias"),
                r.get("degrees_of_freedom"));
    }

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
    public static PowerUncertaintyF multitaperU(float[] x, float[] stdDev, float rate, float halfBandwidth,
            int taperCount, Weighting weighting) {
        Map<String, double[]> r = multitaperUImpl(true, widen(x), widen(stdDev), rate, halfBandwidth, taperCount,
                weighting);
        return new PowerUncertaintyF(narrow(r.get("power")), narrow(r.get("uncertainty_std_dev")),
                narrow(r.get("bias")), narrow(r.get("degrees_of_freedom")));
    }

    // ---- Lomb-Scargle ----

    private static Native lombBase(String base, boolean s, double[] t, double[] y, double[] sd, double[] f,
            int terms, boolean fitMean) {
        return call(base, s).view("t", 'f', t).view("y", 'f', y).view("std_dev", 'f', sd).view("frequencies", 'f', f)
                .size("terms", terms).code("fit_mean", flag(fitMean)).buffer("power", 'f', f.length);
    }

    private static final double[] UNIT = {1.0};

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
    public static double[] lombScargle(double[] t, double[] y, double[] frequencies, int terms, boolean fitMean) {
        return lombBase("lomb_scargle", false, t, y, UNIT, frequencies, terms, fitMean).run().get("power");
    }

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
    public static float[] lombScargle(float[] t, float[] y, float[] frequencies, int terms, boolean fitMean) {
        return narrow(lombBase("lomb_scargle", true, widen(t), widen(y), UNIT, widen(frequencies), terms, fitMean)
                .run().get("power"));
    }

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
    public static LombScargleUncertainty lombScargleU(double[] t, double[] y, double[] stdDev, double[] frequencies,
            int terms, boolean fitMean) {
        Map<String, double[]> r = lombBase("lomb_scargle_u", false, t, y, stdDev, frequencies, terms, fitMean)
                .buffer("uncertainty_std_dev", 'f', frequencies.length).buffer("bias", 'f', frequencies.length).run();
        return new LombScargleUncertainty(r.get("power"), r.get("uncertainty_std_dev"), r.get("bias"));
    }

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
    public static LombScargleUncertaintyF lombScargleU(float[] t, float[] y, float[] stdDev, float[] frequencies,
            int terms, boolean fitMean) {
        Map<String, double[]> r = lombBase("lomb_scargle_u", true, widen(t), widen(y), widen(stdDev),
                widen(frequencies), terms, fitMean).buffer("uncertainty_std_dev", 'f', frequencies.length)
                .buffer("bias", 'f', frequencies.length).run();
        return new LombScargleUncertaintyF(narrow(r.get("power")), narrow(r.get("uncertainty_std_dev")),
                narrow(r.get("bias")));
    }

    /**
     * Gives the length of the scratch array that the fast Lomb-Scargle method needs.
     *
     * @param count the number of frequencies
     * @param terms the number of harmonics
     * @param fitMean true to fit a mean
     * @return the length in numbers
     */
    public static long fastScratchLen(int count, int terms, boolean fitMean) {
        return (long) call("fast_scratch_len", false).size("count", count).size("terms", terms)
                .code("fit_mean", flag(fitMean)).buffer("result", 'z', 1).run().get("result")[0];
    }

    /**
     * Gives the length of the scratch array that the fast Lomb-Scargle method needs, in float.
     *
     * @param count the number of frequencies
     * @param terms the number of harmonics
     * @param fitMean true to fit a mean
     * @return the length in numbers
     */
    public static long fastScratchLenF(int count, int terms, boolean fitMean) {
        return (long) call("fast_scratch_len", true).size("count", count).size("terms", terms)
                .code("fit_mean", flag(fitMean)).buffer("result", 'z', 1).run().get("result")[0];
    }

    private static double[] lombFastImpl(boolean s, double[] t, double[] y, double[] sd, double[] f, int terms,
            boolean fitMean) {
        long scratch = fastScratchLen(f.length, terms, fitMean);
        return lombBase("lomb_scargle_fast", s, t, y, sd, f, terms, fitMean).buffer("scratch", 'F', scratch).run()
                .get("power");
    }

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
    public static double[] lombScargleFast(double[] t, double[] y, double[] frequencies, int terms,
            boolean fitMean) {
        return lombFastImpl(false, t, y, UNIT, frequencies, terms, fitMean);
    }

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
    public static double[] lombScargleFast(double[] t, double[] y, double[] stdDev, double[] frequencies, int terms,
            boolean fitMean) {
        return lombFastImpl(false, t, y, stdDev, frequencies, terms, fitMean);
    }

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
    public static float[] lombScargleFast(float[] t, float[] y, float[] frequencies, int terms, boolean fitMean) {
        return narrow(lombFastImpl(true, widen(t), widen(y), UNIT, widen(frequencies), terms, fitMean));
    }

    /**
     * Gives the false alarm probability of a Lomb-Scargle power.
     *
     * @param power the power
     * @param samples the number of samples
     * @param terms the number of harmonics
     * @param fitMean true if a mean was fitted
     * @return a probability from 0 to 1
     */
    public static double falseAlarmProbability(double power, int samples, int terms, boolean fitMean) {
        return call("false_alarm_probability", false).real("power", power).size("samples", samples)
                .size("terms", terms).code("fit_mean", flag(fitMean)).buffer("result", 'f', 1).run().get("result")[0];
    }

    /**
     * Gives the false alarm probability of a Lomb-Scargle power, in float.
     *
     * @param power the power
     * @param samples the number of samples
     * @param terms the number of harmonics
     * @param fitMean true if a mean was fitted
     * @return a probability from 0 to 1
     */
    public static float falseAlarmProbability(float power, int samples, int terms, boolean fitMean) {
        return (float) call("false_alarm_probability", true).real("power", power).size("samples", samples)
                .size("terms", terms).code("fit_mean", flag(fitMean)).buffer("result", 'f', 1).run().get("result")[0];
    }

    // ---- tones ----

    /**
     * Finds the frequency of the strongest tone.
     *
     * @param x the complex samples, in any unit U
     * @return the frequency in cycles per sample
     */
    public static double toneFrequency(Complex[] x) {
        return call("tone_frequency", false).view("x", 'c', flat(x)).buffer("work", 'c', x.length)
                .buffer("result", 'f', 1).run().get("result")[0];
    }

    /**
     * Finds the frequency of the strongest tone, in float.
     *
     * @param x the complex samples, in any unit U
     * @return the frequency in cycles per sample
     */
    public static float toneFrequency(ComplexF[] x) {
        return (float) call("tone_frequency", true).view("x", 'c', flat(x)).buffer("work", 'c', x.length)
                .buffer("result", 'f', 1).run().get("result")[0];
    }

    /**
     * Finds the frequency of the strongest tone with its uncertainty.
     *
     * @param x the complex samples, in any unit U
     * @param stdDev one value, or one for each sample; the real part holds the uncertainty of the real
     *     part and the imaginary part holds the uncertainty of the imaginary part
     * @return the frequency and its standard uncertainty
     */
    public static ToneResult toneFrequencyU(Complex[] x, Complex[] stdDev) {
        double[] r = call("tone_frequency_u", false).view("x", 'c', flat(x)).view("std_dev", 'c', flat(stdDev))
                .buffer("work", 'c', x.length).buffer("result", 't', 1).run().get("result");
        return new ToneResult(r[0], r[1]);
    }

    /**
     * Finds the frequency of the strongest tone with its uncertainty, in float.
     *
     * @param x the complex samples, in any unit U
     * @param stdDev one value, or one for each sample; the real part holds the uncertainty of the real
     *     part and the imaginary part holds the uncertainty of the imaginary part
     * @return the frequency and its standard uncertainty
     */
    public static ToneResultF toneFrequencyU(ComplexF[] x, ComplexF[] stdDev) {
        double[] r = call("tone_frequency_u", true).view("x", 'c', flat(x)).view("std_dev", 'c', flat(stdDev))
                .buffer("work", 'c', x.length).buffer("result", 't', 1).run().get("result");
        return new ToneResultF((float) r[0], (float) r[1]);
    }

    /**
     * Finds several tones, the strongest first.
     *
     * @param x the complex samples, in any unit U
     * @param count the number of tones
     * @return the frequencies in cycles per sample
     */
    public static double[] naff(Complex[] x, int count) {
        return call("naff", false).view("x", 'c', flat(x)).size("count", count).buffer("out", 'f', count)
                .buffer("work", 'c', x.length).run().get("out");
    }

    /**
     * Finds several tones, the strongest first, in float.
     *
     * @param x the complex samples, in any unit U
     * @param count the number of tones
     * @return the frequencies in cycles per sample
     */
    public static float[] naff(ComplexF[] x, int count) {
        return narrow(call("naff", true).view("x", 'c', flat(x)).size("count", count).buffer("out", 'f', count)
                .buffer("work", 'c', x.length).run().get("out"));
    }

    // ---- light curves and the damped random walk ----

    private static long[] longs(double[] a) {
        long[] r = new long[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = (long) a[i];
        }
        return r;
    }

    /**
     * Finds the excess variance of a light curve, in the unit of y squared.
     *
     * @param y the samples, at least 2, with a mean that is not 0
     * @param stdDev the error of each sample, one for each sample
     * @return the mean, variance, noise variance, excess variance and the normalized forms
     */
    public static ExcessVariance excessVariance(double[] y, double[] stdDev) {
        double[] r = call("excess_variance", false).view("y", 'f', y).view("std_dev", 'f', stdDev)
                .buffer("out", 'f', 8).run().get("out");
        return new ExcessVariance(r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7]);
    }

    /**
     * Finds the excess variance of a light curve, in the unit of y squared, in float.
     *
     * @param y the samples, at least 2, with a mean that is not 0
     * @param stdDev the error of each sample, one for each sample
     * @return the mean, variance, noise variance, excess variance and the normalized forms
     */
    public static ExcessVariance excessVarianceF(float[] y, float[] stdDev) {
        double[] r = call("excess_variance", true).view("y", 'f', widen(y)).view("std_dev", 'f', widen(stdDev))
                .buffer("out", 'f', 8).run().get("out");
        return new ExcessVariance(r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7]);
    }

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
    public static StructureFunction structureFunction(double[] t, double[] y, double[] stdDev, double[] lagEdges, StructureEstimator estimator) {
        int bins = Math.max(lagEdges.length - 1, 0);
        Map<String, double[]> r = call("structure_function", false).view("t", 'f', t).view("y", 'f', y)
                .view("std_dev", 'f', stdDev).view("lag_edges", 'f', lagEdges).code("estimator", estimator.ordinal())
                .buffer("squared", 'f', bins).buffer("pairs", 'z', bins).buffer("work", 'F', 3L * bins).run();
        return new StructureFunction(r.get("squared"), longs(r.get("pairs")));
    }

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
    public static StructureFunction structureFunctionF(float[] t, float[] y, float[] stdDev, float[] lagEdges, StructureEstimator estimator) {
        int bins = Math.max(lagEdges.length - 1, 0);
        Map<String, double[]> r = call("structure_function", true).view("t", 'f', widen(t)).view("y", 'f', widen(y))
                .view("std_dev", 'f', widen(stdDev)).view("lag_edges", 'f', widen(lagEdges)).code("estimator", estimator.ordinal())
                .buffer("squared", 'f', bins).buffer("pairs", 'z', bins).buffer("work", 'F', 3L * bins).run();
        return new StructureFunction(r.get("squared"), longs(r.get("pairs")));
    }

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
    public static InterpolatedCorrelation interpolatedCrossCorrelation(double[] tA, double[] a, double[] tB, double[] b, double[] lags, Interpolate mode, int minPairs) {
        Map<String, double[]> r = call("interpolated_cross_correlation", false).view("t_a", 'f', tA).view("a", 'f', a)
                .view("t_b", 'f', tB).view("b", 'f', b).view("lags", 'f', lags).code("mode", mode.ordinal())
                .size("min_pairs", minPairs).buffer("correlation", 'f', lags.length).buffer("pairs", 'z', lags.length).run();
        return new InterpolatedCorrelation(r.get("correlation"), longs(r.get("pairs")));
    }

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
    public static InterpolatedCorrelation interpolatedCrossCorrelationF(float[] tA, float[] a, float[] tB, float[] b, float[] lags, Interpolate mode, int minPairs) {
        Map<String, double[]> r = call("interpolated_cross_correlation", true).view("t_a", 'f', widen(tA)).view("a", 'f', widen(a))
                .view("t_b", 'f', widen(tB)).view("b", 'f', widen(b)).view("lags", 'f', widen(lags)).code("mode", mode.ordinal())
                .size("min_pairs", minPairs).buffer("correlation", 'f', lags.length).buffer("pairs", 'z', lags.length).run();
        return new InterpolatedCorrelation(r.get("correlation"), longs(r.get("pairs")));
    }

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
    public static DiscreteCorrelation discreteCorrelation(double[] tA, double[] a, double[] stdDevA, double[] tB, double[] b, double[] stdDevB, double[] lagEdges) {
        int bins = Math.max(lagEdges.length - 1, 0);
        Map<String, double[]> r = call("discrete_correlation", false).view("t_a", 'f', tA).view("a", 'f', a)
                .view("std_dev_a", 'f', stdDevA).view("t_b", 'f', tB).view("b", 'f', b)
                .view("std_dev_b", 'f', stdDevB).view("lag_edges", 'f', lagEdges)
                .buffer("correlation", 'f', bins).buffer("std_err", 'f', bins).buffer("pairs", 'z', bins)
                .buffer("work", 'F', 2L * bins).run();
        return new DiscreteCorrelation(r.get("correlation"), r.get("std_err"), longs(r.get("pairs")));
    }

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
    public static DiscreteCorrelation discreteCorrelationF(float[] tA, float[] a, float[] stdDevA, float[] tB, float[] b, float[] stdDevB, float[] lagEdges) {
        int bins = Math.max(lagEdges.length - 1, 0);
        Map<String, double[]> r = call("discrete_correlation", true).view("t_a", 'f', widen(tA)).view("a", 'f', widen(a))
                .view("std_dev_a", 'f', widen(stdDevA)).view("t_b", 'f', widen(tB)).view("b", 'f', widen(b))
                .view("std_dev_b", 'f', widen(stdDevB)).view("lag_edges", 'f', widen(lagEdges))
                .buffer("correlation", 'f', bins).buffer("std_err", 'f', bins).buffer("pairs", 'z', bins)
                .buffer("work", 'F', 2L * bins).run();
        return new DiscreteCorrelation(r.get("correlation"), r.get("std_err"), longs(r.get("pairs")));
    }

    /**
     * Finds the lower and upper error of a correlation coefficient.
     *
     * @param r the coefficient, finite, with an absolute value below 1
     * @param pairs the number of pairs, 4 or more
     * @return the lower and upper error
     */
    public static CorrelationInterval correlationInterval(double r, int pairs) {
        double[] r = call("correlation_interval", false).real("r", r).size("pairs", pairs).buffer("out", 'f', 2).run().get("out");
        return new CorrelationInterval(r[0], r[1]);
    }

    /**
     * Finds the lower and upper error of a correlation coefficient, in float.
     *
     * @param r the coefficient, finite, with an absolute value below 1
     * @param pairs the number of pairs, 4 or more
     * @return the lower and upper error
     */
    public static CorrelationInterval correlationIntervalF(float r, int pairs) {
        double[] r = call("correlation_interval", true).real("r", r).size("pairs", pairs).buffer("out", 'f', 2).run().get("out");
        return new CorrelationInterval(r[0], r[1]);
    }

    /**
     * Finds the damped random walk covariance.
     *
     * @param x the lag, or the frequency for the power, in one time unit
     * @param stdDev the long-term standard deviation of the walk
     * @param tau the damping time
     * @return the value
     */
    public static double drwCovariance(double x, double stdDev, double tau) {
        return (double) call("drw_covariance", false).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

    /**
     * Finds the damped random walk covariance, in float.
     *
     * @param x the lag, or the frequency for the power, in one time unit
     * @param stdDev the long-term standard deviation of the walk
     * @param tau the damping time
     * @return the value
     */
    public static double drwCovarianceF(float x, float stdDev, float tau) {
        return (float) call("drw_covariance", true).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static ValueU drwCovarianceU(double x, double stdDev, double tau, double stdDevU, double tauU) {
        double[] r = call("drw_covariance_u", false).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .real("std_dev_u", stdDevU).real("tau_u", tauU).buffer("out", 'f', 2).run().get("out");
        return new ValueU(r[0], r[1]);
    }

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
    public static ValueU drwCovarianceUF(float x, float stdDev, float tau, float stdDevU, float tauU) {
        double[] r = call("drw_covariance_u", true).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .real("std_dev_u", stdDevU).real("tau_u", tauU).buffer("out", 'f', 2).run().get("out");
        return new ValueU(r[0], r[1]);
    }

    /**
     * Finds the damped random walk structure function.
     *
     * @param x the lag, or the frequency for the power, in one time unit
     * @param stdDev the long-term standard deviation of the walk
     * @param tau the damping time
     * @return the value
     */
    public static double drwStructureFunction(double x, double stdDev, double tau) {
        return (double) call("drw_structure_function", false).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

    /**
     * Finds the damped random walk structure function, in float.
     *
     * @param x the lag, or the frequency for the power, in one time unit
     * @param stdDev the long-term standard deviation of the walk
     * @param tau the damping time
     * @return the value
     */
    public static double drwStructureFunctionF(float x, float stdDev, float tau) {
        return (float) call("drw_structure_function", true).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static ValueU drwStructureFunctionU(double x, double stdDev, double tau, double stdDevU, double tauU) {
        double[] r = call("drw_structure_function_u", false).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .real("std_dev_u", stdDevU).real("tau_u", tauU).buffer("out", 'f', 2).run().get("out");
        return new ValueU(r[0], r[1]);
    }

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
    public static ValueU drwStructureFunctionUF(float x, float stdDev, float tau, float stdDevU, float tauU) {
        double[] r = call("drw_structure_function_u", true).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .real("std_dev_u", stdDevU).real("tau_u", tauU).buffer("out", 'f', 2).run().get("out");
        return new ValueU(r[0], r[1]);
    }

    /**
     * Finds the damped random walk power.
     *
     * @param x the lag, or the frequency for the power, in one time unit
     * @param stdDev the long-term standard deviation of the walk
     * @param tau the damping time
     * @return the value
     */
    public static double drwPower(double x, double stdDev, double tau) {
        return (double) call("drw_power", false).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

    /**
     * Finds the damped random walk power, in float.
     *
     * @param x the lag, or the frequency for the power, in one time unit
     * @param stdDev the long-term standard deviation of the walk
     * @param tau the damping time
     * @return the value
     */
    public static double drwPowerF(float x, float stdDev, float tau) {
        return (float) call("drw_power", true).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static ValueU drwPowerU(double x, double stdDev, double tau, double stdDevU, double tauU) {
        double[] r = call("drw_power_u", false).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .real("std_dev_u", stdDevU).real("tau_u", tauU).buffer("out", 'f', 2).run().get("out");
        return new ValueU(r[0], r[1]);
    }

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
    public static ValueU drwPowerUF(float x, float stdDev, float tau, float stdDevU, float tauU) {
        double[] r = call("drw_power_u", true).real("x", x).real("std_dev", stdDev).real("tau", tau)
                .real("std_dev_u", stdDevU).real("tau_u", tauU).buffer("out", 'f', 2).run().get("out");
        return new ValueU(r[0], r[1]);
    }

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
    public static double bendingPowerLaw(double frequency, double amplitude, double kneeFrequency, double slopeLow, double slopeHigh) {
        return (double) call("bending_power_law", false).real("frequency", frequency).real("amplitude", amplitude)
                .real("knee_frequency", kneeFrequency).real("slope_low", slopeLow).real("slope_high", slopeHigh)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static double bendingPowerLawF(float frequency, float amplitude, float kneeFrequency, float slopeLow, float slopeHigh) {
        return (float) call("bending_power_law", true).real("frequency", frequency).real("amplitude", amplitude)
                .real("knee_frequency", kneeFrequency).real("slope_low", slopeLow).real("slope_high", slopeHigh)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static double brokenPowerLaw(double frequency, double amplitude, double kneeFrequency, double slopeLow, double slopeHigh) {
        return (double) call("broken_power_law", false).real("frequency", frequency).real("amplitude", amplitude)
                .real("knee_frequency", kneeFrequency).real("slope_low", slopeLow).real("slope_high", slopeHigh)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static double brokenPowerLawF(float frequency, float amplitude, float kneeFrequency, float slopeLow, float slopeHigh) {
        return (float) call("broken_power_law", true).real("frequency", frequency).real("amplitude", amplitude)
                .real("knee_frequency", kneeFrequency).real("slope_low", slopeLow).real("slope_high", slopeHigh)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

    /**
     * Finds the damped random walk for the driving amplitude and the damping time.
     *
     * @param amplitude the driving amplitude
     * @param tau the damping time
     * @return the long-term standard deviation and the damping time
     */
    public static Walk drwFromDrivingAmplitude(double amplitude, double tau) {
        double[] r = call("drw_from_driving_amplitude", false).real("amplitude", amplitude).real("tau", tau).buffer("out", 'f', 2).run().get("out");
        return new Walk(r[0], r[1]);
    }

    /**
     * Finds the damped random walk for the driving amplitude and the damping time, in float.
     *
     * @param amplitude the driving amplitude
     * @param tau the damping time
     * @return the long-term standard deviation and the damping time
     */
    public static Walk drwFromDrivingAmplitudeF(float amplitude, float tau) {
        double[] r = call("drw_from_driving_amplitude", true).real("amplitude", amplitude).real("tau", tau).buffer("out", 'f', 2).run().get("out");
        return new Walk(r[0], r[1]);
    }

    /**
     * Finds the damped random walk for the structure function at infinite lag and the damping time.
     *
     * @param amplitude the structure function at infinite lag
     * @param tau the damping time
     * @return the long-term standard deviation and the damping time
     */
    public static Walk drwFromSfInfinity(double amplitude, double tau) {
        double[] r = call("drw_from_sf_infinity", false).real("amplitude", amplitude).real("tau", tau).buffer("out", 'f', 2).run().get("out");
        return new Walk(r[0], r[1]);
    }

    /**
     * Finds the damped random walk for the structure function at infinite lag and the damping time, in float.
     *
     * @param amplitude the structure function at infinite lag
     * @param tau the damping time
     * @return the long-term standard deviation and the damping time
     */
    public static Walk drwFromSfInfinityF(float amplitude, float tau) {
        double[] r = call("drw_from_sf_infinity", true).real("amplitude", amplitude).real("tau", tau).buffer("out", 'f', 2).run().get("out");
        return new Walk(r[0], r[1]);
    }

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
    public static double drwLogLikelihood(double[] t, double[] y, double[] stdDev, double mean, double walkStdDev, double tau) {
        return (double) call("drw_log_likelihood", false).view("t", 'f', t).view("y", 'f', y)
                .view("std_dev", 'f', stdDev).real("mean", mean).real("walk_std_dev", walkStdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static double drwLogLikelihoodF(float[] t, float[] y, float[] stdDev, float mean, float walkStdDev, float tau) {
        return (float) call("drw_log_likelihood", true).view("t", 'f', widen(t)).view("y", 'f', widen(y))
                .view("std_dev", 'f', widen(stdDev)).real("mean", mean).real("walk_std_dev", walkStdDev).real("tau", tau)
                .buffer("out", 'f', 1).run().get("out")[0];
    }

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
    public static DrwMean drwFitMean(double[] t, double[] y, double[] stdDev, double walkStdDev, double tau) {
        double[] r = call("drw_fit_mean", false).view("t", 'f', t).view("y", 'f', y)
                .view("std_dev", 'f', stdDev).real("walk_std_dev", walkStdDev).real("tau", tau)
                .buffer("out", 'f', 3).run().get("out");
        return new DrwMean(r[0], r[1], r[2]);
    }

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
    public static DrwMean drwFitMeanF(float[] t, float[] y, float[] stdDev, float walkStdDev, float tau) {
        double[] r = call("drw_fit_mean", true).view("t", 'f', widen(t)).view("y", 'f', widen(y))
                .view("std_dev", 'f', widen(stdDev)).real("walk_std_dev", walkStdDev).real("tau", tau)
                .buffer("out", 'f', 3).run().get("out");
        return new DrwMean(r[0], r[1], r[2]);
    }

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
    public static double[] drwSimulate(double[] t, double[] stdDev, double mean, double walkStdDev, double tau, long seed) {
        if (seed < 0 || seed > (1L << 53)) {
            throw new SpectralEstException(SpectralEstException.Kind.INVALID_INPUT, "seed", "must be from 0 to 2^53");
        }
        return call("drw_simulate", false).view("t", 'f', t).view("std_dev", 'f', stdDev)
                .real("mean", mean).real("walk_std_dev", walkStdDev).real("tau", tau).size("seed", seed)
                .buffer("out", 'f', t.length).run().get("out");
    }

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
    public static float[] drwSimulateF(float[] t, float[] stdDev, float mean, float walkStdDev, float tau, long seed) {
        if (seed < 0 || seed > (1L << 53)) {
            throw new SpectralEstException(SpectralEstException.Kind.INVALID_INPUT, "seed", "must be from 0 to 2^53");
        }
        return narrow(call("drw_simulate", true).view("t", 'f', widen(t)).view("std_dev", 'f', widen(stdDev))
                .real("mean", mean).real("walk_std_dev", walkStdDev).real("tau", tau).size("seed", seed)
                .buffer("out", 'f', t.length).run().get("out"));
    }


    // ---- streaming Welch (used by WelchStream) ----

    static double[] stream(String op, boolean s, double rate, int overlap, Detrend d, Scaling sc, double[] window,
            double[] block, double[] archive, int used) {
        Map<String, double[]> r = new Native(op, s).real("rate", rate).size("overlap", overlap).code("detrend", d.ordinal())
                .code("scaling", sc.ordinal()).view("window", 'f', window).view("x", 'f', block)
                .buffer("archive", 'f', archive).buffer("used", 'z', new double[] {used}).buffer("result", 'z', 1)
                .buffer("power", 'f', window.length / 2 + 1).buffer("scratch", 'f', 8L * window.length).run();
        return r.get("power");
    }
}

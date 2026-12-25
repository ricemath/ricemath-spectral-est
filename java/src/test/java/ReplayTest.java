import com.ricemath.spectralest.SpectralEst;
import com.ricemath.spectralest.SpectralEstException;
import com.ricemath.spectralest.Types.AnalyticUncertainty;
import com.ricemath.spectralest.Types.Complex;
import com.ricemath.spectralest.Types.ComplexF;
import com.ricemath.spectralest.Types.ComplexVariance;
import com.ricemath.spectralest.Types.ComplexVarianceF;
import com.ricemath.spectralest.Types.Detrend;
import com.ricemath.spectralest.Types.Interpolate;
import com.ricemath.spectralest.Types.StructureEstimator;
import com.ricemath.spectralest.Types.Dpss;
import com.ricemath.spectralest.Types.LombScargleUncertainty;
import com.ricemath.spectralest.Types.Polar;
import com.ricemath.spectralest.Types.PowerUncertainty;
import com.ricemath.spectralest.Types.Scaling;
import com.ricemath.spectralest.Types.StftUncertainty;
import com.ricemath.spectralest.Types.Symmetry;
import com.ricemath.spectralest.Types.ToneResult;
import com.ricemath.spectralest.Types.Weighting;
import com.ricemath.spectralest.Types.Window;
import com.ricemath.spectralest.WelchStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Replays the results of the C library (made by r/tests/oracle.c, one line for each output) through
 * the Java methods, in double and in float. Run: ReplayTest oracle.tsv
 */
public final class ReplayTest {
    private static final Map<String, double[]> EXPECTED = new HashMap<>();
    private static int checked;

    private ReplayTest() { }

    private static double sample(String name, int i) {
        return switch (name) {
            case "window" -> 1;
            case "std_dev", "std_dev_a", "std_dev_b" -> 0.1;
            case "lags" -> 0.5 * i;
            case "lag_edges" -> 2.0 * i;
            case "t_a", "t_b" -> i + 0.01 * Math.sin(i);
            case "frequencies" -> 0.1 + 0.1 * i;
            case "t" -> i + 0.01 * Math.sin(i);
            default -> Math.sin(0.7 * i) + 0.1 * i;
        };
    }

    private static double[] fill(String name, int n) {
        double[] r = new double[n];
        for (int i = 0; i < n; i++) {
            r[i] = sample(name, i);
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

    private static double[] widen(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    private static Complex[] tone(int n, boolean fixedStd) {
        Complex[] r = new Complex[n];
        for (int i = 0; i < n; i++) {
            r[i] = fixedStd ? new Complex(0.01, 0.02)
                    : new Complex(Math.cos(2 * Math.PI * 0.2 * i), Math.sin(2 * Math.PI * 0.2 * i));
        }
        return r;
    }

    private static ComplexF[] narrow(Complex[] a) {
        ComplexF[] r = new ComplexF[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = new ComplexF((float) a[i].re(), (float) a[i].im());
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
        return flat(widenC(a));
    }

    private static Complex[] widenC(ComplexF[] a) {
        Complex[] r = new Complex[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = new Complex(a[i].re(), a[i].im());
        }
        return r;
    }

    private static double[] flatVar(ComplexVariance[] v) {
        double[] r = new double[3 * v.length];
        for (int i = 0; i < v.length; i++) {
            r[3 * i] = v[i].re();
            r[3 * i + 1] = v[i].im();
            r[3 * i + 2] = v[i].covariance();
        }
        return r;
    }

    private static double[] flatVar(ComplexVarianceF[] v) {
        double[] r = new double[3 * v.length];
        for (int i = 0; i < v.length; i++) {
            r[3 * i] = v[i].re();
            r[3 * i + 1] = v[i].im();
            r[3 * i + 2] = v[i].covariance();
        }
        return r;
    }

    private static <T> List<T> rows(T[][] frames) {
        List<T> all = new ArrayList<>();
        for (T[] f : frames) {
            all.addAll(List.of(f));
        }
        return all;
    }

    private static void check(String op, String name, boolean single, double[] got) {
        double[] want = EXPECTED.get(op + (single ? "_f32" : "") + "/" + name);
        if (want == null) {
            throw new AssertionError("no expected line for " + op + "/" + name);
        }
        int n = Math.min(want.length, got.length);
        if (n == 0 || got.length < want.length) {
            throw new AssertionError(op + "/" + name + ": got " + got.length + " numbers, want " + want.length);
        }
        double rel = single ? 2e-4 : 1e-9;
        for (int i = 0; i < n; i++) {
            double tol = rel * Math.max(1.0, Math.abs(want[i]));
            if (!(Math.abs(want[i] - got[i]) <= tol)) {
                throw new AssertionError(op + "/" + name + "[" + i + "]: got " + got[i] + ", want " + want[i]);
            }
        }
        checked++;
    }

    private static void both(String op, String name, double[] d, double[] f) {
        check(op, name, false, d);
        check(op, name, true, f);
    }

    private static void replay() {
        double[] x = fill("x", 16);
        float[] xf = narrow(x);
        double[] ones8 = fill("window", 8);
        float[] ones8f = narrow(ones8);
        double[] sd = {0.1};
        float[] sdf = {0.1f};
        double[] t = fill("t", 16);
        double[] fr = fill("frequencies", 3);
        Complex[] z = tone(16, false);
        Complex[] zs = {new Complex(0.01, 0.02)};

        both("cosine_window", "out", SpectralEst.cosineWindow(Window.HANN, Symmetry.PERIODIC, 8),
                widen(SpectralEst.cosineWindowF(Window.HANN, Symmetry.PERIODIC, 8)));
        Polar p = SpectralEst.polar(new Complex(3, 4), new ComplexVariance(0.25, 0.25, 0));
        var pf = SpectralEst.polar(new ComplexF(3, 4), new ComplexVarianceF(0.25f, 0.25f, 0));
        both("polar", "result", new double[] {p.amplitude(), p.amplitudeStdDev(), p.phase(), p.phaseStdDev()},
                new double[] {pf.amplitude(), pf.amplitudeStdDev(), pf.phase(), pf.phaseStdDev()});
        both("kaiser", "out", SpectralEst.kaiser(2.0, 8), widen(SpectralEst.kaiser(2.0f, 8)));
        both("coherent_gain", "result", new double[] {SpectralEst.coherentGain(ones8)},
                new double[] {SpectralEst.coherentGain(ones8f)});
        both("noise_bandwidth", "result", new double[] {SpectralEst.noiseBandwidth(ones8)},
                new double[] {SpectralEst.noiseBandwidth(ones8f)});
        Dpss dp = SpectralEst.dpss(2.5, 2, 16);
        var dpf = SpectralEst.dpss(2.5f, 2, 16);
        double[] tapers = new double[32];
        double[] tapersF = new double[32];
        for (int k = 0; k < 2; k++) {
            System.arraycopy(dp.tapers()[k], 0, tapers, 16 * k, 16);
            System.arraycopy(widen(dpf.tapers()[k]), 0, tapersF, 16 * k, 16);
        }
        both("dpss", "out", tapers, tapersF);
        both("dpss", "ratios", dp.ratios(), widen(dpf.ratios()));
        both("welch", "power", SpectralEst.welch(x, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY),
                widen(SpectralEst.welch(xf, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)));
        PowerUncertainty wu = SpectralEst.welchU(x, sd, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY);
        var wuf = SpectralEst.welchU(xf, sdf, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY);
        powerAll("welch_u", wu, wuf.power(), wuf.stdDev(), wuf.bias(), wuf.degreesOfFreedom());
        double[] x8 = java.util.Arrays.copyOf(x, 8);
        float[] x8f = narrow(x8);
        both("periodogram", "out", SpectralEst.periodogram(x8, 2, ones8, Detrend.CONSTANT, Scaling.DENSITY),
                widen(SpectralEst.periodogram(x8f, 2f, ones8f, Detrend.CONSTANT, Scaling.DENSITY)));
        both("cross_spectrum", "out",
                flat(SpectralEst.crossSpectrum(x8, x8, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)),
                flat(SpectralEst.crossSpectrum(x8f, x8f, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)));
        both("transfer_h1", "out",
                flat(SpectralEst.transferH1(x8, x8, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)),
                flat(SpectralEst.transferH1(x8f, x8f, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)));
        both("transfer_h2", "out",
                flat(SpectralEst.transferH2(x8, x8, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)),
                flat(SpectralEst.transferH2(x8f, x8f, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)));
        both("coherence", "out", SpectralEst.coherence(x, x, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY),
                widen(SpectralEst.coherence(xf, xf, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)));
        both("cross_spectrum_scratch_len", "result", new double[] {SpectralEst.crossSpectrumScratchLen(8)},
                new double[] {SpectralEst.crossSpectrumScratchLenF(8)});

        both("stft", "out", flat(rows(SpectralEst.stft(x, ones8, 2)).toArray(new Complex[0])),
                flat(rows(SpectralEst.stft(xf, ones8f, 2)).toArray(new ComplexF[0])));
        StftUncertainty su = SpectralEst.stftU(x, sd, ones8, 2);
        var suf = SpectralEst.stftU(xf, sdf, ones8f, 2);
        both("stft_u", "out", flat(rows(su.values()).toArray(new Complex[0])),
                flat(rows(suf.values()).toArray(new ComplexF[0])));
        both("stft_u", "variance", flatVar(rows(su.variance()).toArray(new ComplexVariance[0])),
                flatVar(rows(suf.variance()).toArray(new ComplexVarianceF[0])));

        Complex[][] spike = new Complex[5][1];
        for (int i = 0; i < 5; i++) {
            spike[i][0] = new Complex(i == 0 ? 8 : 0, 0);
        }
        // The C case has one array of five values; Java takes frames of five bins: use one frame.
        Complex[][] oneFrame = {{new Complex(8, 0), new Complex(0, 0), new Complex(0, 0), new Complex(0, 0),
            new Complex(0, 0)}};
        double[] back = SpectralEst.istft(oneFrame, ones8, 2);
        if (back.length != 8) {
            throw new AssertionError("istft length " + back.length);
        }
        check("istft", "out", false, back);
        ComplexF[][] oneFrameF = {narrow(oneFrame[0])};
        check("istft", "out", true, widen(SpectralEst.istft(oneFrameF, ones8f, 2)));

        both("analytic_signal", "out", flat(SpectralEst.analyticSignal(x)), flat(SpectralEst.analyticSignal(xf)));
        AnalyticUncertainty au = SpectralEst.analyticSignalU(x, sd);
        var auf = SpectralEst.analyticSignalU(xf, sdf);
        both("analytic_signal_u", "out", flat(au.values()), flat(auf.values()));
        both("analytic_signal_u", "variance", flatVar(au.variance()), flatVar(auf.variance()));

        both("multitaper", "power", SpectralEst.multitaper(x, 2, 2.5, 3),
                widen(SpectralEst.multitaper(xf, 2f, 2.5f, 3)));
        both("multitaper_adaptive", "power", SpectralEst.multitaperAdaptive(x, 2, 2.5, 3),
                widen(SpectralEst.multitaperAdaptive(xf, 2f, 2.5f, 3)));
        both("multitaper_f_test", "f", SpectralEst.multitaperFTest(x, 2, 2.5, 3),
                widen(SpectralEst.multitaperFTest(xf, 2f, 2.5f, 3)));
        PowerUncertainty mu = SpectralEst.multitaperU(x, sd, 2, 2.5, 3, Weighting.ADAPTIVE);
        var muf = SpectralEst.multitaperU(xf, sdf, 2f, 2.5f, 3, Weighting.ADAPTIVE);
        powerAll("multitaper_u", mu, muf.power(), muf.stdDev(), muf.bias(), muf.degreesOfFreedom());

        double[] y = fill("x", 16);
        double[] sdl = {0.1};
        both("lomb_scargle", "power", SpectralEst.lombScargle(t, y, fr, 1, true),
                widen(SpectralEst.lombScargle(narrow(t), narrow(y), narrow(fr), 1, true)));
        LombScargleUncertainty lu = SpectralEst.lombScargleU(t, y, sdl, fr, 1, true);
        var luf = SpectralEst.lombScargleU(narrow(t), narrow(y), narrow(sdl), narrow(fr), 1, true);
        both("lomb_scargle_u", "power", lu.power(), widen(luf.power()));
        both("lomb_scargle_u", "uncertainty_std_dev", lu.stdDev(), widen(luf.stdDev()));
        both("lomb_scargle_u", "bias", lu.bias(), widen(luf.bias()));
        both("fast_scratch_len", "result", new double[] {SpectralEst.fastScratchLen(3, 1, true)},
                new double[] {SpectralEst.fastScratchLenF(3, 1, true)});
        both("lomb_scargle_fast", "power", SpectralEst.lombScargleFast(t, y, sdl, fr, 1, true),
                widen(SpectralEst.lombScargleFast(narrow(t), narrow(y), narrow(fr), 1, true)));
        both("false_alarm_probability", "result", new double[] {SpectralEst.falseAlarmProbability(0.5, 16, 1, true)},
                new double[] {SpectralEst.falseAlarmProbability(0.5f, 16, 1, true)});

        both("tone_frequency", "result", new double[] {SpectralEst.toneFrequency(z)},
                new double[] {SpectralEst.toneFrequency(narrow(z))});
        ToneResult tr = SpectralEst.toneFrequencyU(z, zs);
        var trf = SpectralEst.toneFrequencyU(narrow(z), narrow(zs));
        both("tone_frequency_u", "result", new double[] {tr.frequency(), tr.stdDev()},
                new double[] {trf.frequency(), trf.stdDev()});
        both("naff", "out", SpectralEst.naff(z, 1), widen(SpectralEst.naff(narrow(z), 1)));

        WelchStream ws = new WelchStream(2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY);
        ws.push(x);
        double[] streamed = ws.finish();
        WelchStream wsf = new WelchStream(2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY);
        wsf.push(xf);
        both("welch_finish", "power", streamed, widen(wsf.finishF()));
        double[] whole = SpectralEst.welch(x, 2, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY);
        for (int i = 0; i < whole.length; i++) {
            if (Math.abs(whole[i] - streamed[i]) > 1e-12 * Math.max(1, Math.abs(whole[i]))) {
                throw new AssertionError("stream differs from welch at " + i);
            }
        }
    }

    private static void powerAll(String op, PowerUncertainty d, float[] p, float[] s, float[] b, float[] f) {
        both(op, "power", d.power(), widen(p));
        both(op, "uncertainty_std_dev", d.stdDev(), widen(s));
        both(op, "bias", d.bias(), widen(b));
        both(op, "degrees_of_freedom", d.degreesOfFreedom(), widen(f));
    }

    private static double[] vec(double... v) {
        return v;
    }

    private static double[] longsToDoubles(long[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    /** Given the C replay lines, when the light-curve and walk methods run, then each agrees with the C library. */
    private static void lightCurves() {
        double[] t = fill("t", 16);
        double[] y = fill("y", 16);
        double[] sd = fill("std_dev", 16);
        double[] edges = fill("lag_edges", 4);
        double[] lags = fill("lags", 3);
        float[] tf = narrow(t);
        float[] yf = narrow(y);
        float[] sdf = narrow(sd);
        var ev = SpectralEst.excessVariance(y, sd);
        var evf = SpectralEst.excessVarianceF(yf, sdf);
        both("excess_variance", "out", vec(ev.mean(), ev.variance(), ev.noiseVariance(), ev.excessVariance(),
                ev.normalized(), ev.normalizedStdErr(), ev.fractionalVariability(), ev.fractionalVariabilityStdErr()),
                vec(evf.mean(), evf.variance(), evf.noiseVariance(), evf.excessVariance(), evf.normalized(),
                        evf.normalizedStdErr(), evf.fractionalVariability(), evf.fractionalVariabilityStdErr()));
        var sf = SpectralEst.structureFunction(t, y, sd, edges, StructureEstimator.ROOT_MEAN_SQUARE);
        var sff = SpectralEst.structureFunctionF(tf, yf, sdf, narrow(edges), StructureEstimator.ROOT_MEAN_SQUARE);
        both("structure_function", "squared", sf.squared(), sff.squared());
        both("structure_function", "pairs", longsToDoubles(sf.pairs()), longsToDoubles(sff.pairs()));
        var ic = SpectralEst.interpolatedCrossCorrelation(t, y, t, y, lags, Interpolate.BOTH, 3);
        var icf = SpectralEst.interpolatedCrossCorrelationF(tf, yf, tf, yf, narrow(lags), Interpolate.BOTH, 3);
        both("interpolated_cross_correlation", "correlation", ic.correlation(), icf.correlation());
        both("interpolated_cross_correlation", "pairs", longsToDoubles(ic.pairs()), longsToDoubles(icf.pairs()));
        var dc = SpectralEst.discreteCorrelation(t, y, sd, t, y, sd, edges);
        var dcf = SpectralEst.discreteCorrelationF(tf, yf, sdf, tf, yf, sdf, narrow(edges));
        both("discrete_correlation", "correlation", dc.correlation(), dcf.correlation());
        both("discrete_correlation", "std_err", dc.stdErr(), dcf.stdErr());
        both("discrete_correlation", "pairs", longsToDoubles(dc.pairs()), longsToDoubles(dcf.pairs()));
        var ci = SpectralEst.correlationInterval(0.5, 10);
        var cif = SpectralEst.correlationIntervalF(0.5f, 10);
        both("correlation_interval", "out", vec(ci.lowerError(), ci.upperError()), vec(cif.lowerError(), cif.upperError()));
        both("drw_covariance", "out", vec(SpectralEst.drwCovariance(1, 1.5, 2)), vec(SpectralEst.drwCovarianceF(1, 1.5f, 2)));
        both("drw_structure_function", "out", vec(SpectralEst.drwStructureFunction(1, 1.5, 2)),
                vec(SpectralEst.drwStructureFunctionF(1, 1.5f, 2)));
        both("drw_power", "out", vec(SpectralEst.drwPower(1, 1.5, 2)), vec(SpectralEst.drwPowerF(1, 1.5f, 2)));
        var cu = SpectralEst.drwCovarianceU(1, 1.5, 2, 0.1, 0.1);
        var cuf = SpectralEst.drwCovarianceUF(1, 1.5f, 2, 0.1f, 0.1f);
        both("drw_covariance_u", "out", vec(cu.value(), cu.uncertainty()), vec(cuf.value(), cuf.uncertainty()));
        var su = SpectralEst.drwStructureFunctionU(1, 1.5, 2, 0.1, 0.1);
        var suf = SpectralEst.drwStructureFunctionUF(1, 1.5f, 2, 0.1f, 0.1f);
        both("drw_structure_function_u", "out", vec(su.value(), su.uncertainty()), vec(suf.value(), suf.uncertainty()));
        var pu = SpectralEst.drwPowerU(1, 1.5, 2, 0.1, 0.1);
        var puf = SpectralEst.drwPowerUF(1, 1.5f, 2, 0.1f, 0.1f);
        both("drw_power_u", "out", vec(pu.value(), pu.uncertainty()), vec(puf.value(), puf.uncertainty()));
        both("bending_power_law", "out", vec(SpectralEst.bendingPowerLaw(1, 3, 1, 1, 2)),
                vec(SpectralEst.bendingPowerLawF(1, 3, 1, 1, 2)));
        both("broken_power_law", "out", vec(SpectralEst.brokenPowerLaw(1, 3, 1, 1, 2)),
                vec(SpectralEst.brokenPowerLawF(1, 3, 1, 1, 2)));
        var wd = SpectralEst.drwFromDrivingAmplitude(3, 2);
        var wdf = SpectralEst.drwFromDrivingAmplitudeF(3, 2);
        both("drw_from_driving_amplitude", "out", vec(wd.stdDev(), wd.tau()), vec(wdf.stdDev(), wdf.tau()));
        var ws = SpectralEst.drwFromSfInfinity(3, 2);
        var wsf = SpectralEst.drwFromSfInfinityF(3, 2);
        both("drw_from_sf_infinity", "out", vec(ws.stdDev(), ws.tau()), vec(wsf.stdDev(), wsf.tau()));
        both("drw_log_likelihood", "out", vec(SpectralEst.drwLogLikelihood(t, y, sd, 0.5, 1, 2)),
                vec(SpectralEst.drwLogLikelihoodF(tf, yf, sdf, 0.5f, 1, 2)));
        var fm = SpectralEst.drwFitMean(t, y, sd, 1, 2);
        var fmf = SpectralEst.drwFitMeanF(tf, yf, sdf, 1, 2);
        both("drw_fit_mean", "out", vec(fm.mean(), fm.stdErr(), fm.logLikelihood()),
                vec(fmf.mean(), fmf.stdErr(), fmf.logLikelihood()));
        both("drw_simulate", "out", SpectralEst.drwSimulate(t, sd, 0.5, 1, 2, 7),
                widen(SpectralEst.drwSimulateF(tf, sdf, 0.5f, 1, 2, 7)));
        // Given an invalid input, when each method runs, then it throws and the process stays alive.
        try {
            SpectralEst.excessVariance(new double[] {1}, new double[] {0.1});
            throw new AssertionError("one sample must fail");
        } catch (SpectralEstException e) {
            if (e.kind() != SpectralEstException.Kind.INVALID_INPUT && e.kind() != SpectralEstException.Kind.LENGTH) {
                throw new AssertionError("wrong kind " + e.kind());
            }
        }
        try {
            SpectralEst.correlationInterval(1.5, 10);
            throw new AssertionError("r above 1 must fail");
        } catch (SpectralEstException e) {
            if (e.argument() == null || e.reason().isEmpty()) {
                throw new AssertionError("error fields are missing: " + e);
            }
        }
        try {
            SpectralEst.drwSimulate(t, sd, 0, 1, 2, -1);
            throw new AssertionError("negative seed must fail");
        } catch (SpectralEstException e) {
            if (!"seed".equals(e.argument())) {
                throw new AssertionError("wrong argument " + e.argument());
            }
        }
    }

    private static void errors() {
        try {
            SpectralEst.welch(new double[] {1, 2, 3, 4}, 1.0, new double[0], 0, Detrend.NONE, Scaling.DENSITY);
            throw new AssertionError("empty window must fail");
        } catch (SpectralEstException e) {
            if (e.kind() == null || e.argument() == null || e.reason().isEmpty()) {
                throw new AssertionError("error fields are missing: " + e);
            }
            System.out.println("error example: " + e.kind() + " " + e.argument() + " " + e.reason());
        }
        try {
            SpectralEst.welch(new double[] {1, 2, 3, 4}, 1.0, new double[] {1, 1, 1, 1}, 9, Detrend.NONE,
                    Scaling.DENSITY);
            throw new AssertionError("overlap too large must fail");
        } catch (SpectralEstException e) {
            if (e.kind() != SpectralEstException.Kind.INVALID_INPUT) {
                throw new AssertionError("wrong kind " + e.kind());
            }
        }
        try {
            SpectralEst.crossSpectrum(new double[] {1, 2, 3, 4}, new double[] {1, 2}, 1.0, new double[] {1, 1}, 0,
                    Detrend.NONE, Scaling.DENSITY);
            throw new AssertionError("different lengths must fail");
        } catch (SpectralEstException e) {
            if (e.kind() != SpectralEstException.Kind.LENGTH) {
                throw new AssertionError("wrong kind " + e.kind());
            }
        }
        // The process is still alive and a good call works.
        if (SpectralEst.kaiser(0.0, 3).length != 3) {
            throw new AssertionError("call after error");
        }
    }

    private static void threads() throws InterruptedException {
        double[] x = fill("x", 16);
        double[] w = fill("window", 8);
        double[] want = SpectralEst.welch(x, 2, w, 4, Detrend.CONSTANT, Scaling.DENSITY);
        List<Throwable> failures = java.util.Collections.synchronizedList(new ArrayList<>());
        Thread[] pool = new Thread[4];
        for (int k = 0; k < pool.length; k++) {
            pool[k] = new Thread(() -> {
                try {
                    for (int i = 0; i < 200; i++) {
                        double[] got = SpectralEst.welch(x, 2, w, 4, Detrend.CONSTANT, Scaling.DENSITY);
                        if (!java.util.Arrays.equals(got, want)) {
                            throw new AssertionError("different result in a thread");
                        }
                    }
                } catch (Throwable e) {
                    failures.add(e);
                }
            });
            pool[k].start();
        }
        for (Thread th : pool) {
            th.join();
        }
        if (!failures.isEmpty()) {
            throw new AssertionError("thread failure: " + failures.get(0));
        }
    }

    /** Given a platform that the jar does not hold, when the loader runs, the error names it and the property. */
    private static void unknownPlatform() {
        if (System.getProperty("ricemath.spectral-est.lib") != null || System.getenv("RICEMATH_SPECTRAL_EST_LIB") != null) {
            return;
        }
        System.setProperty("ricemath.spectral-est.platform", "plan9-riscv");
        System.setProperty("ricemath.spectral-est.mode", "jar-only");
        try {
            SpectralEst.kaiser(5.0, 4);
            throw new AssertionError("the loader accepted an unknown platform");
        } catch (SpectralEstException e) {
            String m = e.getMessage();
            if (!m.contains("plan9-riscv") || !m.contains("ricemath.spectral-est.lib")) {
                throw new AssertionError("the error does not name the platform and the property: " + m);
            }
        } finally {
            System.clearProperty("ricemath.spectral-est.platform");
        }
    }

    /**
     * Runs the tests.
     *
     * @param args the path of the oracle result file (.tsv), or of the oracle program
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        List<String> lines;
        if (args[0].endsWith(".tsv")) {
            lines = Files.readAllLines(Path.of(args[0]));
        } else {
            Process oracle = new ProcessBuilder(args[0]).redirectErrorStream(false).start();
            lines = new String(oracle.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8)
                    .lines().toList();
            if (oracle.waitFor() != 0) {
                throw new AssertionError("the oracle program failed");
            }
        }
        for (String line : lines) {
            String[] part = line.split("\t");
            if (part.length < 3) {
                continue;
            }
            String[] nums = part[2].split(",");
            double[] v = new double[nums.length];
            for (int i = 0; i < nums.length; i++) {
                v[i] = Double.parseDouble(nums[i]);
            }
            EXPECTED.put(part[0] + "/" + part[1], v);
        }
        unknownPlatform();
        replay();
        lightCurves();
        errors();
        threads();
        System.out.println("ReplayTest ok: " + checked + " outputs agree");
    }
}

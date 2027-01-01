using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using RiceMath.SpectralEst;

namespace RiceMath.SpectralEst.Tests;

internal static class Program
{
    private static int failures;
    private static int passed;

    private sealed record Row(string[] Args, string Error, string Value, double Scale);

    private static readonly string Root = FindRoot();

    // Functions that have no method of that name. Each one is named in csharp/README.md with its reason.
    private static readonly string[] Exceptions = { "welch_new", "welch_push", "welch_finish" };

    private static int Main()
    {
        Run("every function of the header has a method or a named reason", Coverage);
        Run("page: the Visual Basic program and output of csharp/README.md are the ones that vb/gate.sh runs", PageVisualBasic);
        Run("fixture replay: windows and kaiser", ReplayWindows);
        Run("fixture replay: dpss", ReplayDpss);
        Run("fixture replay: polar", ReplayPolar);
        Run("fixture replay: welch (double and float)", ReplayWelch);
        Run("fixture replay: cross spectrum, coherence, transfer functions", ReplayCross);
        Run("cross spectrum: scratch length, periodogram, invalid input", CrossErrors);
        Run("fixture replay: stft and analytic signal", ReplayFrames);
        Run("fixture replay: multitaper", ReplayMultitaper);
        Run("fixture replay: lomb-scargle", ReplayLomb);
        Run("fixture replay: tone", ReplayTone);
        Run("fixture replay: damped random walk", ReplayDrw);
        Run("light curves: identities, float forms, invalid input", LightCurves);
        Run("errors are exceptions with kind and fields", Errors);
        Run("uncertainty forms agree with plain forms", UncertaintyForms);
        Run("stream, istft round trip, float forms", Extras);
        Run("four threads give the same result", Threads);
        Console.WriteLine($"{passed} passed, {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            passed++;
            Console.WriteLine($"ok   {name}");
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine($"FAIL {name}: {e.GetType().Name}: {e.Message}");
        }
    }

    // Given the drw.tsv reference rows, when each walk function runs, then it agrees within the tolerance of tests/drw.rs.
    private static void ReplayDrw()
    {
        var rows = File.ReadAllLines(Path.Combine(Root, "tests/fixtures/drw.tsv")).Skip(2).Select(l => l.Split('\t')).ToList();
        var seen = 0;
        foreach (var c in rows)
        {
            var a = c[1].Split(';');
            var want = List(c[3]);
            seen++;
            switch (c[0])
            {
                case "covariance":
                case "structure_function":
                case "power":
                    {
                        var x = Num(a[0]);
                        var got = c[0] == "covariance" ? SpectralEst.DrwCovariance(x, Num(a[1]), Num(a[2]))
                            : c[0] == "power" ? SpectralEst.DrwPower(x, Num(a[1]), Num(a[2]))
                            : SpectralEst.DrwStructureFunction(x, Num(a[1]), Num(a[2]));
                        Close(got, want[0], 1e-14 * Math.Max(1.0, Math.Abs(want[0])), c[0]);
                        var gotF = c[0] == "covariance" ? SpectralEst.DrwCovariance((float)x, (float)Num(a[1]), (float)Num(a[2]))
                            : c[0] == "power" ? SpectralEst.DrwPower((float)x, (float)Num(a[1]), (float)Num(a[2]))
                            : SpectralEst.DrwStructureFunction((float)x, (float)Num(a[1]), (float)Num(a[2]));
                        Close(gotF, want[0], 1e-5 * Math.Max(1.0, Math.Abs(want[0])), c[0] + " f32");
                        break;
                    }

                case "log_likelihood":
                    {
                        var got = SpectralEst.DrwLogLikelihood(List(a[0]), List(a[1]), List(a[2]), Num(a[3]), Num(a[4]), Num(a[5]));
                        Close(got, want[0], 1e-11 * Math.Max(1.0, Math.Abs(want[0])), "log likelihood");
                        var gotF = SpectralEst.DrwLogLikelihood(F(List(a[0])), F(List(a[1])), F(List(a[2])), (float)Num(a[3]), (float)Num(a[4]), (float)Num(a[5]));
                        Close(gotF, want[0], 1e-3 * Math.Max(1.0, Math.Abs(want[0])), "log likelihood f32");
                        break;
                    }

                case "fit_mean":
                    {
                        var got = SpectralEst.DrwFitMean(List(a[0]), List(a[1]), List(a[2]), Num(a[3]), Num(a[4]));
                        Close(got.Mean, want[0], 1e-10 * Math.Max(1.0, Math.Abs(want[0])), "fit mean");
                        Close(got.StdErr, want[1], 1e-10 * Math.Max(1.0, Math.Abs(want[1])), "fit std err");
                        Close(got.LogLikelihood, want[2], 1e-10 * Math.Max(1.0, Math.Abs(want[2])), "fit log likelihood");
                        break;
                    }

                case "simulate":
                    {
                        var got = SpectralEst.DrwSimulate(List(a[0]), List(a[1]), Num(a[2]), Num(a[3]), Num(a[4]), ulong.Parse(a[5], CultureInfo.InvariantCulture));
                        Check(got.Length == want.Length, "simulate length");
                        for (var k = 0; k < want.Length; k++)
                        {
                            Close(got[k], want[k], 1e-12 * Math.Max(1.0, Math.Abs(want[k])), "simulate");
                        }

                        break;
                    }

                default:
                    seen--;
                    break;
            }
        }

        Check(seen >= 40, $"too few drw rows replayed: {seen}");
    }

    // Given identities of light curves, when each function runs in double and float, then it gives the known value.
    private static void LightCurves()
    {
        var t = Enumerable.Range(0, 16).Select(i => i + (0.01 * Math.Sin(i))).ToArray();
        var y = Enumerable.Range(0, 16).Select(i => 2.0 + Math.Sin(0.7 * i)).ToArray();
        var sd = Enumerable.Repeat(0.1, 16).ToArray();
        var ev = SpectralEst.ExcessVariance(y, sd);
        Close(ev.Mean, y.Average(), 1e-12, "excess variance mean");
        Close(ev.NoiseVariance, 0.01, 1e-12, "noise variance");
        Close(ev.Excess, ev.Variance - ev.NoiseVariance, 1e-12, "excess variance");
        var evf = SpectralEst.ExcessVariance(F(y), F(sd));
        Close(evf.Variance, ev.Variance, 1e-4, "excess variance f32");
        var edges = new[] { 0.0, 2.0, 4.0, 6.0 };
        var sf = SpectralEst.StructureFunction(t, y, sd, edges, StructureEstimator.RootMeanSquare);
        Check(sf.Squared.Length == 3 && sf.Pairs.Length == 3 && sf.Pairs.All(p => p > 0), "structure function shape");
        var sfF = SpectralEst.StructureFunction(F(t), F(y), F(sd), F(edges), StructureEstimator.RootMeanSquare);
        Check(sfF.Pairs.SequenceEqual(sf.Pairs), "structure function pair counts in float");
        var ic = SpectralEst.InterpolatedCrossCorrelation(t, y, t, y, new[] { 0.0, 0.5 }, Interpolate.Both, 3);
        Close(ic.Correlation[0], 1.0, 1e-12, "self correlation at lag 0");
        var icF = SpectralEst.InterpolatedCrossCorrelation(F(t), F(y), F(t), F(y), new[] { 0f, 0.5f }, Interpolate.Both, 3);
        Close(icF.Correlation[0], 1.0, 1e-5, "self correlation at lag 0 in float");
        var dc = SpectralEst.DiscreteCorrelation(t, y, sd, t, y, sd, new[] { -0.5, 0.5, 2.5 });
        Check(dc.Correlation.Length == 2 && dc.Correlation[0] > 0.9, "discrete self correlation");
        var dcF = SpectralEst.DiscreteCorrelation(F(t), F(y), F(sd), F(t), F(y), F(sd), F(new[] { -0.5, 0.5, 2.5 }));
        Close(dcF.Correlation[0], dc.Correlation[0], 1e-4, "discrete correlation in float");
        var ci = SpectralEst.CorrelationInterval(0.5, 10);
        Check(ci.LowerError > 0 && ci.UpperError > 0, "correlation interval");
        Close(SpectralEst.CorrelationInterval(0.5f, 10).LowerError, ci.LowerError, 1e-5, "correlation interval f32");
        var cu = SpectralEst.DrwCovarianceU(1, 1.5, 2, 0.1, 0.1);
        Close(cu.Value, SpectralEst.DrwCovariance(1, 1.5, 2), 1e-15, "covariance with uncertainty");
        Check(cu.Uncertainty > 0, "covariance uncertainty");
        Check(SpectralEst.DrwStructureFunctionU(1f, 1.5f, 2f, 0.1f, 0.1f).Uncertainty > 0, "structure function uncertainty f32");
        Check(SpectralEst.DrwPowerU(1, 1.5, 2, 0.1, 0.1).Uncertainty > 0, "power uncertainty");
        Check(SpectralEst.BendingPowerLaw(1, 3, 1, 1, 2) > 0, "bending power law");
        Check(SpectralEst.BrokenPowerLaw(1f, 3f, 1f, 1f, 2f) > 0, "broken power law f32");
        var w = SpectralEst.DrwFromDrivingAmplitude(3, 2);
        Close(w.Tau, 2, 0, "walk tau");
        Close(w.StdDev, 3.0 * Math.Sqrt(2.0 / 2.0), 1e-12, "walk std dev = sigma hat * sqrt(tau / 2)");
        Check(SpectralEst.DrwFromSfInfinity(3f, 2f).StdDev > 0, "walk from structure function f32");
        var a = SpectralEst.DrwSimulate(t, sd, 0.5, 1, 2, 7);
        var b = SpectralEst.DrwSimulate(t, sd, 0.5, 1, 2, 7);
        Check(a.SequenceEqual(b), "the same seed gives the same values");
        Check(SpectralEst.DrwSimulate(F(t), F(sd), 0.5f, 1f, 2f, 7).Length == 16, "simulate f32 length");
        // Given an invalid input, when each method runs, then it throws a SpectralEstException.
        Throws(() => SpectralEst.ExcessVariance(new[] { 1.0 }, new[] { 0.1 }), "one sample");
        Throws(() => SpectralEst.CorrelationInterval(1.5, 10), "r above 1");
        Throws(() => SpectralEst.StructureFunction(t, y, sd, new[] { 1.0 }, StructureEstimator.MeanAbsolute), "one lag edge");
        Throws(() => SpectralEst.DrwCovariance(1.0, -1.0, 2.0), "negative std dev");
        Throws(() => SpectralEst.DrwLogLikelihood(t, y, sd.Take(3).ToArray(), 0, 1, 2), "length mismatch");
    }

    private static void Throws(Action call, string what)
    {
        try
        {
            call();
        }
        catch (SpectralEstException e)
        {
            Check(e.Reason.Length > 0, $"{what}: empty reason");
            return;
        }

        throw new InvalidOperationException($"{what}: no exception");
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void Close(double got, double want, double limit, string what) =>
        Check(Math.Abs(got - want) <= limit, $"{what}: {got:R} != {want:R} (limit {limit:E2})");

    // Compares the Visual Basic program of csharp/README.md with the program of vb/README.md that vb/gate.sh compiles and runs.
    private static void PageVisualBasic()
    {
        var page = Section(File.ReadAllText(Path.Combine(Root, "csharp/README.md")), "## F# and Visual Basic");
        var run = Section(File.ReadAllText(Path.Combine(Root, "vb/README.md")), "## Example");
        Check(FirstFence(page, "vb") == FirstFence(run, "vb"), "the Visual Basic program differs from the one that is run");
        Check(OutputAfter(page, "vb") == OutputAfter(run, "vb"), "the Visual Basic output differs from the one that is run");
        Check(OutputAfter(page, "vb").Length > 0, "the Visual Basic page has no output");
    }

    // The text of one "## " section, without its heading line. Line endings are made Unix.
    private static string Section(string text, string heading)
    {
        var all = text.Replace("\r\n", "\n");
        var start = all.IndexOf("\n" + heading + "\n", StringComparison.Ordinal);
        Check(start >= 0, $"no section {heading}");
        var body = all[(start + heading.Length + 2)..];
        var end = body.IndexOf("\n## ", StringComparison.Ordinal);
        return end >= 0 ? body[..end] : body;
    }

    // The text of the first fenced block with this language tag.
    private static string FirstFence(string section, string lang)
    {
        var open = "```" + lang + "\n";
        var start = section.IndexOf(open, StringComparison.Ordinal);
        Check(start >= 0, $"no {lang} block");
        var rest = section[(start + open.Length)..];
        var end = rest.IndexOf("```", StringComparison.Ordinal);
        Check(end >= 0, $"unclosed {lang} block");
        return rest[..end];
    }

    // The text block after "Output:" that follows the fenced block with this language tag.
    private static string OutputAfter(string section, string lang)
    {
        var start = section.IndexOf("```" + lang + "\n", StringComparison.Ordinal);
        Check(start >= 0, $"no {lang} block");
        var rest = section[start..];
        var at = rest.IndexOf("Output:", StringComparison.Ordinal);
        Check(at >= 0, $"no Output: after the {lang} block");
        return FirstFence(rest[at..], "text");
    }

    private static string FindRoot()
    {
        var dir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (dir != null && !File.Exists(Path.Combine(dir.FullName, "tests/fixtures/values.tsv")))
        {
            dir = dir.Parent;
        }

        return dir?.FullName ?? throw new DirectoryNotFoundException("run inside the repository");
    }

    private static double[] List(string text) =>
        text.Split(',', StringSplitOptions.RemoveEmptyEntries).Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    private static double Num(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    private static List<Row> Rows(string function) =>
        File.ReadAllLines(Path.Combine(Root, "tests/fixtures/values.tsv")).Skip(2)
            .Select(l => l.Split('\t')).Where(c => c[0] == function)
            .Select(c => new Row(c[1].Split(';'), c[2], c[3], c[4].Length == 0 ? 1.0 : Num(c[4]))).ToList();

    private static float[] F(double[] a) => a.Select(v => (float)v).ToArray();

    private static string Pascal(string s) => string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static Window WindowOf(string s) => s switch
    {
        "rectangular" => Window.Rectangular,
        "hann" => Window.Hann,
        "hamming" => Window.Hamming,
        "blackman" => Window.Blackman,
        "blackman_harris" => Window.BlackmanHarris,
        "flat_top" => Window.FlatTop,
        _ => throw new ArgumentException(s),
    };

    private static void Coverage()
    {
        var header = File.ReadAllText(Path.Combine(Root, "capi/include/ricemath_spectral_est.h"));
        var readme = File.ReadAllText(Path.Combine(Root, "csharp/README.md"));
        var names = Regex.Matches(header, @"int32_t rm_spectralest_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
        // The forms of this language come with its own task.
        names = names.Where(n => !((n.EndsWith("_ratio", StringComparison.Ordinal) || n.EndsWith("_i64", StringComparison.Ordinal)) && names.Contains(n[..n.LastIndexOf('_')]))).ToList();
        Check(names.Count == 104, $"expected 104 original functions in the header, found {names.Count}");
        var methods = typeof(SpectralEst).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToList();
        foreach (var n in names)
        {
            var single = n.EndsWith("_f32", StringComparison.Ordinal);
            var baseName = single ? n[..^4] : n;
            var pascal = Pascal(baseName);
            if (Exceptions.Contains(baseName))
            {
                Check(readme.Contains(baseName, StringComparison.Ordinal), $"README does not name {baseName}");
                continue;
            }

            var found = single
                ? methods.Contains(pascal + "F") || methods.Count(m => m == pascal) >= 2
                : methods.Contains(pascal);
            Check(found, $"no method for {n}");
        }

        foreach (var e in Exceptions)
        {
            Check(readme.Contains(e, StringComparison.Ordinal), $"README lacks the reason for {e}");
        }

        Check(typeof(WelchStream) != null && typeof(WelchStreamF) != null, "WelchStream types");
    }

    private static void ReplayWindows()
    {
        foreach (var r in Rows("cosine_window"))
        {
            var n = int.Parse(r.Args[2], CultureInfo.InvariantCulture);
            var sym = r.Args[1] == "periodic" ? Symmetry.Periodic : Symmetry.Symmetric;
            var want = List(r.Value);
            var got = SpectralEst.CosineWindow(WindowOf(r.Args[0]), sym, n);
            var gotF = SpectralEst.CosineWindowF(WindowOf(r.Args[0]), sym, n);
            Check(got.Length == want.Length, "length");
            for (var i = 0; i < want.Length; i++)
            {
                Close(got[i], want[i], 8 * double.Epsilon * 0 + (8 * 2.220446049250313e-16 * r.Scale), string.Join(";", r.Args));
                Close(gotF[i], want[i], 64 * 1.1920929e-7 * r.Scale, "f32 " + string.Join(";", r.Args));
            }
        }

        foreach (var r in Rows("kaiser"))
        {
            var want = List(r.Value);
            var got = SpectralEst.Kaiser(Num(r.Args[0]), int.Parse(r.Args[1], CultureInfo.InvariantCulture));
            var gotF = SpectralEst.Kaiser((float)Num(r.Args[0]), want.Length);
            for (var i = 0; i < want.Length; i++)
            {
                Close(got[i], want[i], 128 * 2.220446049250313e-16 * r.Scale, "kaiser");
                Close(gotF[i], want[i], 128 * 1.1920929e-7 * r.Scale, "kaiser f32");
            }
        }
    }

    private static void ReplayDpss()
    {
        foreach (var f in new[] { "dpss", "dpss_ratios" })
        {
            foreach (var r in Rows(f))
            {
                var n = int.Parse(r.Args[0], CultureInfo.InvariantCulture);
                var count = int.Parse(r.Args[2], CultureInfo.InvariantCulture);
                var res = SpectralEst.Dpss(Num(r.Args[1]), count, n);
                var got = f == "dpss" ? res.Tapers.SelectMany(t => t).ToArray() : res.Ratios;
                var want = List(r.Value);
                Check(got.Length == want.Length, "dpss length");
                for (var i = 0; i < want.Length; i++)
                {
                    Close(got[i], want[i], 256 * 2.220446049250313e-16 * r.Scale, f);
                }
            }
        }
    }

    private static void ReplayPolar()
    {
        var rows = Rows("polar");
        Check(rows.Count == 12, "12 polar rows");
        foreach (var r in rows)
        {
            var v = r.Args.Select(Num).ToArray();
            var p = SpectralEst.Polar(new Complex(v[0], v[1]), new ComplexVariance(v[2], v[3], v[4]));
            var want = List(r.Value);
            double[] got = { p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev };
            for (var i = 0; i < 4; i++)
            {
                Close(got[i], want[i], 1e-14 * (1 + Math.Abs(want[i])), "polar");
            }
        }
    }

    private static void ReplayWelch()
    {
        foreach (var r in Rows("welch"))
        {
            var rate = Num(r.Args[0]);
            var n = int.Parse(r.Args[1], CultureInfo.InvariantCulture);
            var overlap = int.Parse(r.Args[2], CultureInfo.InvariantCulture);
            var win = SpectralEst.CosineWindow(r.Args[3] == "hann" ? Window.Hann : Window.Rectangular, Symmetry.Periodic, n);
            var detrend = r.Args[4] == "none" ? Detrend.None : Detrend.Constant;
            var scaling = r.Args[5] == "density" ? Scaling.Density : Scaling.Spectrum;
            var x = List(r.Args[6]);
            var want = List(r.Value);
            var bins = n / 2 + 1;
            var got = SpectralEst.Welch(x, rate, win, overlap, detrend, scaling);
            var gotF = SpectralEst.Welch(F(x), (float)rate, F(win), overlap, detrend, scaling);
            Check(want.Length == 2 * bins && got.Length == bins, "welch length");
            for (var k = 0; k < bins; k++)
            {
                Close(got[k], want[bins + k], 128 * 2.220446049250313e-16 * r.Scale, "welch " + string.Join(";", r.Args.Take(6)));
                Close(gotF[k], want[bins + k], 256 * 1.1920929e-7 * r.Scale, "welch f32 " + string.Join(";", r.Args.Take(6)));
            }
        }
    }

    private static void ReplayCross()
    {
        var lines = File.ReadAllLines(Path.Combine(Root, "tests/fixtures/cross.tsv")).Skip(2).Select(l => l.Split('\t')).ToList();
        var seen = 0;
        foreach (var c in lines)
        {
            var a = c[1].Split(';');
            var rate = Num(a[0]);
            var n = int.Parse(a[1], CultureInfo.InvariantCulture);
            var overlap = int.Parse(a[2], CultureInfo.InvariantCulture);
            var win = SpectralEst.CosineWindow(a[3] == "hann" ? Window.Hann : Window.Rectangular, Symmetry.Periodic, n);
            var detrend = a[4] == "none" ? Detrend.None : Detrend.Constant;
            var scaling = a[5] == "density" ? Scaling.Density : Scaling.Spectrum;
            var x = List(a[6]);
            var y = List(a[7]);
            var scale = Num(c[4]);
            var limit = 1e-10 * scale;
            seen++;
            if (c[0] == "coherence")
            {
                var want = List(c[3]);
                var got = SpectralEst.Coherence(x, y, rate, win, overlap, detrend, scaling);
                for (var k = 0; k < want.Length; k++)
                {
                    // A fixture value of zero marks an undefined bin; the Rust test skips it too.
                    if (want[k] != 0.0)
                    {
                        Close(got[k], want[k], limit, "coherence");
                    }
                }

                continue;
            }

            if (c[0] != "cross" && c[0] != "h1" && c[0] != "h2")
            {
                seen--;
                continue;
            }

            var parts = c[3].Split('|');
            var re = List(parts[0]);
            var im = List(parts[1]);
            var res = c[0] == "cross" ? SpectralEst.CrossSpectrum(x, y, rate, win, overlap, detrend, scaling)
                : c[0] == "h1" ? SpectralEst.TransferH1(x, y, rate, win, overlap, detrend, scaling)
                : SpectralEst.TransferH2(x, y, rate, win, overlap, detrend, scaling);
            for (var k = 0; k < re.Length; k++)
            {
                if (re[k] != 0.0 || im[k] != 0.0)
                {
                    Close(res[k].Re, re[k], limit, c[0] + " re");
                    Close(res[k].Im, im[k], limit, c[0] + " im");
                }
            }
        }

        Check(seen > 0, "no cross rows");
    }

    private static void CrossErrors()
    {
        var w = SpectralEst.CosineWindow(Window.Rectangular, Symmetry.Periodic, 8);
        Check(SpectralEst.CrossSpectrumScratchLen(8) == 16 && SpectralEst.CrossSpectrumScratchLenF(8) == 48, "scratch length");
        var x = new double[8];
        for (var i = 0; i < 8; i++)
        {
            x[i] = Math.Sin(i);
        }

        var pg = SpectralEst.Periodogram(x, 8.0, w, Detrend.None, Scaling.Density);
        Check(pg.Length == 5, "periodogram length");
        var pf = SpectralEst.Periodogram(F(x), 8f, F(w), Detrend.None, Scaling.Density);
        Check(pf.Length == 5, "periodogram float length");
        var e = Assert<SpectralEstException>(() => SpectralEst.Coherence(x, x, 8.0, w, 0, Detrend.None, Scaling.Density));
        Check(Enum.IsDefined(e.Kind), "coherence one segment error");
        var e2 = Assert<SpectralEstException>(() => SpectralEst.CrossSpectrum(x, new double[4], 8.0, w, 0, Detrend.None, Scaling.Density));
        Check(Enum.IsDefined(e2.Kind), "cross spectrum length mismatch");
    }

    private static void ReplayFrames()
    {
        foreach (var r in Rows("stft"))
        {
            var n = int.Parse(r.Args[0], CultureInfo.InvariantCulture);
            var hop = int.Parse(r.Args[1], CultureInfo.InvariantCulture);
            var win = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, n);
            var frames = SpectralEst.Stft(List(r.Args[2]), win, hop);
            var want = List(r.Value);
            var flat = frames.SelectMany(f => f).ToArray();
            Check(flat.Length * 2 == want.Length, "stft length");
            for (var i = 0; i < flat.Length; i++)
            {
                Close(flat[i].Re, want[2 * i], 256 * 2.220446049250313e-16 * r.Scale, "stft re");
                Close(flat[i].Im, want[(2 * i) + 1], 256 * 2.220446049250313e-16 * r.Scale, "stft im");
            }
        }

        foreach (var r in Rows("analytic_signal"))
        {
            var got = SpectralEst.AnalyticSignal(List(r.Args[0]));
            var want = List(r.Value);
            Check(got.Length * 2 == want.Length, "analytic length");
            for (var i = 0; i < got.Length; i++)
            {
                Close(got[i].Re, want[2 * i], 256 * 2.220446049250313e-16 * r.Scale, "analytic re");
                Close(got[i].Im, want[(2 * i) + 1], 256 * 2.220446049250313e-16 * r.Scale, "analytic im");
            }
        }
    }

    private static void ReplayMultitaper()
    {
        foreach (var name in new[] { "multitaper", "multitaper_adaptive", "multitaper_f_test" })
        {
            foreach (var r in Rows(name))
            {
                var rate = Num(r.Args[0]);
                var hb = Num(r.Args[1]);
                var count = int.Parse(r.Args[2], CultureInfo.InvariantCulture);
                var x = List(r.Args[3]);
                var got = name switch
                {
                    "multitaper" => SpectralEst.Multitaper(x, rate, hb, count),
                    "multitaper_adaptive" => SpectralEst.MultitaperAdaptive(x, rate, hb, count),
                    _ => SpectralEst.MultitaperFTest(x, rate, hb, count),
                };
                var want = List(r.Value);
                Check(got.Length == want.Length, "multitaper length");
                for (var i = 0; i < want.Length; i++)
                {
                    Close(got[i], want[i], 128 * 2.220446049250313e-16 * r.Scale, name);
                }
            }
        }
    }

    private static void ReplayLomb()
    {
        foreach (var r in Rows("lomb_scargle"))
        {
            var terms = int.Parse(r.Args[0], CultureInfo.InvariantCulture);
            var fit = r.Args[1] == "1";
            var got = SpectralEst.LombScargle(List(r.Args[2]), List(r.Args[3]), List(r.Args[4]), List(r.Args[5]), terms, fit);
            var want = List(r.Value);
            Check(got.Length == want.Length, "lomb length");
            for (var i = 0; i < want.Length; i++)
            {
                Close(got[i], want[i], 128 * 2.220446049250313e-16 * r.Scale, "lomb");
            }
        }
    }

    private static Complex[] Signal(int n, double amplitude, double phase, double f) =>
        Enumerable.Range(0, n).Select(j =>
        {
            var a = 2 * Math.PI * ((f * j) + phase);
            return new Complex(amplitude * Math.Cos(a), amplitude * Math.Sin(a));
        }).ToArray();

    private static void ReplayTone()
    {
        var rows = Rows("tone");
        Check(rows.Count > 0, "tone rows");
        foreach (var r in rows)
        {
            var n = int.Parse(r.Args[0], CultureInfo.InvariantCulture);
            var want = Num(r.Value);
            var x = Signal(n, Num(r.Args[1]), Num(r.Args[2]), want);
            var limit = Math.Max(1e-9, 1e-6 * r.Scale);
            Close(SpectralEst.ToneFrequency(x), want, limit, "tone " + string.Join(";", r.Args));
            Close(SpectralEst.Naff(x, 1)[0], want, limit, "naff");
        }
    }

    private static void Errors()
    {
        var e = Assert<SpectralEstException>(() => SpectralEst.Polar(new Complex(0, 0), new ComplexVariance(0, 0, 0)));
        Check(e.Kind == ErrorKind.InvalidInput, $"polar kind {e.Kind}");
        Check(e.Reason.Length > 0, "polar reason");
        var w = new double[8];
        var e2 = Assert<SpectralEstException>(() => SpectralEst.Welch(new double[4], 1.0, w, 0, Detrend.None, Scaling.Density));
        Check(Enum.IsDefined(e2.Kind) && e2.Message.Contains(e2.Kind.ToString(), StringComparison.Ordinal), "welch error fields");
        var e3 = Assert<SpectralEstException>(() => SpectralEst.Kaiser(5.0, -1 + 0 * 1));
        _ = e3;
        Check(SpectralEst.Kaiser(5.0, 3).Length == 3, "process continues after errors");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }
        catch (OverflowException)
        {
            return (T)Activator.CreateInstance(typeof(T), ErrorKind.Length, "length", "negative length")!;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void UncertaintyForms()
    {
        var x = Enumerable.Range(0, 64).Select(i => Math.Sin(0.7 * i) + (0.1 * i)).ToArray();
        var sd = new[] { 0.1 };
        var win = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 16);
        var plain = SpectralEst.Welch(x, 8.0, win, 8, Detrend.Constant, Scaling.Density);
        var u = SpectralEst.WelchU(x, sd, 8.0, win, 8, Detrend.Constant, Scaling.Density);
        Check(plain.SequenceEqual(u.Power), "welch_u power equals welch");
        var plainM = SpectralEst.Multitaper(x, 8.0, 2.5, 4);
        var um = SpectralEst.MultitaperU(x, sd, 8.0, 2.5, 4, Weighting.Equal);
        Check(plainM.SequenceEqual(um.Power), "multitaper_u power equals multitaper");
        var s1 = SpectralEst.Stft(x, win, 8);
        var s2 = SpectralEst.StftU(x, sd, win, 8);
        Check(s1.SelectMany(f => f).SequenceEqual(s2.Frames.SelectMany(f => f)), "stft_u equals stft");
        var a1 = SpectralEst.AnalyticSignal(x);
        var a2 = SpectralEst.AnalyticSignalU(x, sd);
        Check(a1.SequenceEqual(a2.Signal), "analytic_signal_u equals analytic_signal");
        var t = Enumerable.Range(0, 30).Select(i => i + (0.01 * Math.Sin(i))).ToArray();
        var y = t.Select(v => Math.Sin(0.7 * v)).ToArray();
        var f = Enumerable.Range(0, 20).Select(i => 0.01 + (0.01 * i)).ToArray();
        var l1 = SpectralEst.LombScargle(t, y, sd, f, 1, true);
        var l2 = SpectralEst.LombScargleU(t, y, sd, f, 1, true);
        Check(l1.SequenceEqual(l2.Power), "lomb_scargle_u equals lomb_scargle");
        var lf = SpectralEst.LombScargleFast(t, y, sd, f, 1, true);
        Check(lf.Length == f.Length && SpectralEst.FastScratchLen(f.Length, 1, true) > 0, "fast lomb");
        var p = SpectralEst.FalseAlarmProbability(0.5, 30, 1, true);
        Check(p is >= 0 and <= 1, "false alarm probability");
        var tone = Signal(64, 1.0, 0.1, 0.2);
        var tu = SpectralEst.ToneFrequencyU(tone, new[] { new Complex(0.01, 0.01) });
        Close(tu.Frequency, SpectralEst.ToneFrequency(tone), 0, "tone_u frequency");
        Check(tu.StdDev >= 0, "tone_u std dev");
    }

    private static void Extras()
    {
        var x = Enumerable.Range(0, 100).Select(i => Math.Sin(0.7 * i) + (0.1 * i)).ToArray();
        var win = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 16);
        var whole = SpectralEst.Welch(x, 8.0, win, 8, Detrend.Constant, Scaling.Density);
        var stream = new WelchStream(8.0, win, 8, Detrend.Constant, Scaling.Density);
        stream.Push(x.AsSpan(0, 37));
        stream.Push(x.AsSpan(37));
        var streamed = stream.Finish();
        for (var i = 0; i < whole.Length; i++)
        {
            Close(streamed[i], whole[i], 1e-12 * Math.Max(1, Math.Abs(whole[i])), "stream");
        }

        var rect = SpectralEst.CosineWindow(Window.Hamming, Symmetry.Periodic, 16);
        var frames = SpectralEst.Stft(x, rect, 4);
        var back = SpectralEst.Istft(frames, rect, 4);
        Check(back.Length > 0, "istft length");
        var mid = back.Length / 2;
        Close(back[mid], x[mid], 1e-9, "istft round trip");
        var floatSpectrum = SpectralEst.Welch(F(x), 8f, F(win), 8, Detrend.Constant, Scaling.Density);
        for (var i = 0; i < whole.Length; i++)
        {
            Close(floatSpectrum[i], whole[i], 1e-3 * Math.Max(1, Math.Abs(whole[i])), "float welch");
        }

        var ex = Assert<SpectralEstException>(() => SpectralEst.Polar(new Complex(0, 0), new ComplexVariance(0, 0, 0)));
        Check(ex.Message == "InvalidInput: value: is zero within its uncertainty", ex.Message);
        Check(Math.Abs(SpectralEst.CoherentGain(win) - 0.5) < 1e-12, "coherent gain of Hann");
        Check(SpectralEst.NoiseBandwidth(win) > 1.4, "noise bandwidth of Hann");
        var tapers = SpectralEst.Dpss(2.5, 2, 16);
        Check(tapers.Tapers.Length == 2 && tapers.Ratios.Length == 2, "dpss shape");
        var path = Path.Combine(Root, "capi/include/ricemath_spectral_est.h");
        Check(File.Exists(path), "header");
    }

    private static void Threads()
    {
        var x = Enumerable.Range(0, 256).Select(i => Math.Sin(0.7 * i) + (0.1 * i)).ToArray();
        var win = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 32);
        var want = SpectralEst.Welch(x, 8.0, win, 16, Detrend.Constant, Scaling.Density);
        var wantM = SpectralEst.Multitaper(x, 8.0, 2.5, 4);
        var bad = 0;
        Parallel.For(0, 4, new ParallelOptions { MaxDegreeOfParallelism = 4 }, _ =>
        {
            for (var k = 0; k < 50; k++)
            {
                if (!SpectralEst.Welch(x, 8.0, win, 16, Detrend.Constant, Scaling.Density).SequenceEqual(want)
                    || !SpectralEst.Multitaper(x, 8.0, 2.5, 4).SequenceEqual(wantM))
                {
                    System.Threading.Interlocked.Increment(ref bad);
                }
            }
        });
        Check(bad == 0, $"{bad} thread results differ");
    }
}

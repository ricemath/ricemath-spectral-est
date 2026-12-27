import com.ricemath.spectralest.kotlin.*
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.sin

// The tests of the Kotlin package. Run: TestMain <coverage|replay|errors|page> <paths...>

private val expected = HashMap<String, DoubleArray>()
private val seen = HashSet<String>()
private var checked = 0

private fun fail(text: String): Nothing = throw AssertionError(text)

private fun sample(name: String, i: Int): Double = when (name) {
    "window" -> 1.0
    "std_dev", "std_dev_a", "std_dev_b" -> 0.1
    "lags" -> 0.5 * i
    "lag_edges" -> 2.0 * i
    "t_a", "t_b", "t" -> i + 0.01 * sin(i.toDouble())
    "frequencies" -> 0.1 + 0.1 * i
    else -> sin(0.7 * i) + 0.1 * i
}

private fun fill(name: String, n: Int) = DoubleArray(n) { sample(name, it) }
private fun narrow(a: DoubleArray) = FloatArray(a.size) { a[it].toFloat() }
private fun widen(a: FloatArray) = DoubleArray(a.size) { a[it].toDouble() }
private fun narrowC(a: Array<Complex>) = Array(a.size) { ComplexF(a[it].re.toFloat(), a[it].im.toFloat()) }
private fun flat(a: Array<Complex>) = DoubleArray(2 * a.size) { if (it % 2 == 0) a[it / 2].re else a[it / 2].im }
private fun flatF(a: Array<ComplexF>) = flat(Array(a.size) { Complex(a[it].re.toDouble(), a[it].im.toDouble()) })
private fun flatVar(v: Array<ComplexVariance>) = DoubleArray(3 * v.size) {
    when (it % 3) { 0 -> v[it / 3].re; 1 -> v[it / 3].im; else -> v[it / 3].covariance }
}
private fun flatVarF(v: Array<ComplexVarianceF>) = flatVar(Array(v.size) {
    ComplexVariance(v[it].re.toDouble(), v[it].im.toDouble(), v[it].covariance.toDouble())
})
private fun longs(a: LongArray) = DoubleArray(a.size) { a[it].toDouble() }
private fun vec(vararg v: Double) = v
private fun vecF(vararg v: Float) = DoubleArray(v.size) { v[it].toDouble() }

private fun check(op: String, name: String, single: Boolean, got: DoubleArray) {
    val key = op + (if (single) "_f32" else "") + "/" + name
    val want = expected[key] ?: fail("no expected line for $op/$name")
    if (got.size < want.size) fail("$op/$name: got ${got.size} numbers, want ${want.size}")
    val rel = if (single) 2e-4 else 1e-9
    for (i in want.indices) {
        val tol = rel * max(1.0, abs(want[i]))
        if (!(abs(want[i] - got[i]) <= tol)) fail("$op/$name[$i]: got ${got[i]}, want ${want[i]}")
    }
    seen.add(op)
    checked++
}

private fun both(op: String, name: String, d: DoubleArray, f: DoubleArray) {
    check(op, name, false, d)
    check(op, name, true, f)
}

private fun powerAll(op: String, d: PowerUncertainty, f: PowerUncertaintyF) {
    both(op, "power", d.power, widen(f.power))
    both(op, "uncertainty_std_dev", d.stdDev, widen(f.stdDev))
    both(op, "bias", d.bias, widen(f.bias))
    both(op, "degrees_of_freedom", d.degreesOfFreedom, widen(f.degreesOfFreedom))
}

private fun replay(oracle: String, header: String) {
    for (line in Files.readAllLines(Path.of(oracle))) {
        val part = line.split("\t")
        if (part.size < 3) continue
        expected[part[0] + "/" + part[1]] = part[2].split(",").map { it.toDouble() }.toDoubleArray()
    }
    val x = fill("x", 16); val xf = narrow(x)
    val ones8 = fill("window", 8); val ones8f = narrow(ones8)
    val sd = doubleArrayOf(0.1); val sdf = floatArrayOf(0.1f)
    val t = fill("t", 16); val fr = fill("frequencies", 3)
    val z = Array(16) { Complex(cos(2 * PI * 0.2 * it), sin(2 * PI * 0.2 * it)) }
    val zs = arrayOf(Complex(0.01, 0.02))

    both("cosine_window", "out", cosineWindow(Window.HANN, Symmetry.PERIODIC, 8),
        widen(cosineWindowF(Window.HANN, Symmetry.PERIODIC, 8)))
    val p = polar(Complex(3.0, 4.0), ComplexVariance(0.25, 0.25, 0.0))
    val pf = polar(ComplexF(3f, 4f), ComplexVarianceF(0.25f, 0.25f, 0f))
    both("polar", "result", vec(p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev),
        vecF(pf.amplitude, pf.amplitudeStdDev, pf.phase, pf.phaseStdDev))
    both("kaiser", "out", kaiser(2.0, 8), widen(kaiser(2.0f, 8)))
    both("coherent_gain", "result", vec(coherentGain(ones8)), vecF(coherentGain(ones8f)))
    both("noise_bandwidth", "result", vec(noiseBandwidth(ones8)), vecF(noiseBandwidth(ones8f)))
    val dp = dpss(2.5, 2, 16)
    val dpf = dpss(2.5f, 2, 16)
    both("dpss", "out", dp.tapers.flatMap { it.toList() }.toDoubleArray(),
        dpf.tapers.flatMap { widen(it).toList() }.toDoubleArray())
    both("dpss", "ratios", dp.ratios, widen(dpf.ratios))
    both("welch", "power", welch(x, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY),
        widen(welch(xf, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)))
    powerAll("welch_u", welchU(x, sd, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY),
        welchU(xf, sdf, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY))
    val x8 = x.copyOf(8); val x8f = narrow(x8)
    both("periodogram", "out", periodogram(x8, 2.0, ones8, Detrend.CONSTANT, Scaling.DENSITY),
        widen(periodogram(x8f, 2f, ones8f, Detrend.CONSTANT, Scaling.DENSITY)))
    both("cross_spectrum", "out", flat(crossSpectrum(x8, x8, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)),
        flatF(crossSpectrum(x8f, x8f, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)))
    both("transfer_h1", "out", flat(transferH1(x8, x8, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)),
        flatF(transferH1(x8f, x8f, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)))
    both("transfer_h2", "out", flat(transferH2(x8, x8, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)),
        flatF(transferH2(x8f, x8f, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)))
    both("coherence", "out", coherence(x, x, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY),
        widen(coherence(xf, xf, 2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)))
    both("cross_spectrum_scratch_len", "result", vec(crossSpectrumScratchLen(8).toDouble()),
        vec(crossSpectrumScratchLenF(8).toDouble()))

    both("stft", "out", flat(stft(x, ones8, 2).flatten().toTypedArray()),
        flatF(stft(xf, ones8f, 2).flatten().toTypedArray()))
    val su = stftU(x, sd, ones8, 2)
    val suf = stftU(xf, sdf, ones8f, 2)
    both("stft_u", "out", flat(su.values.flatten().toTypedArray()), flatF(suf.values.flatten().toTypedArray()))
    both("stft_u", "variance", flatVar(su.variance.flatten().toTypedArray()),
        flatVarF(suf.variance.flatten().toTypedArray()))

    val frame = arrayOf(Complex(8.0, 0.0), Complex(0.0, 0.0), Complex(0.0, 0.0), Complex(0.0, 0.0), Complex(0.0, 0.0))
    val back = istft(arrayOf(frame), ones8, 2)
    if (back.size != 8) fail("istft length ${back.size}")
    check("istft", "out", false, back)
    check("istft", "out", true, widen(istft(arrayOf(narrowC(frame)), ones8f, 2)))

    both("analytic_signal", "out", flat(analyticSignal(x)), flatF(analyticSignal(xf)))
    val au = analyticSignalU(x, sd)
    val auf = analyticSignalU(xf, sdf)
    both("analytic_signal_u", "out", flat(au.values), flatF(auf.values))
    both("analytic_signal_u", "variance", flatVar(au.variance), flatVarF(auf.variance))

    both("multitaper", "power", multitaper(x, 2.0, 2.5, 3), widen(multitaper(xf, 2f, 2.5f, 3)))
    both("multitaper_adaptive", "power", multitaperAdaptive(x, 2.0, 2.5, 3), widen(multitaperAdaptive(xf, 2f, 2.5f, 3)))
    both("multitaper_f_test", "f", multitaperFTest(x, 2.0, 2.5, 3), widen(multitaperFTest(xf, 2f, 2.5f, 3)))
    powerAll("multitaper_u", multitaperU(x, sd, 2.0, 2.5, 3, Weighting.ADAPTIVE),
        multitaperU(xf, sdf, 2f, 2.5f, 3, Weighting.ADAPTIVE))

    val y = fill("x", 16)
    both("lomb_scargle", "power", lombScargle(t, y, fr, 1, true),
        widen(lombScargle(narrow(t), narrow(y), narrow(fr), 1, true)))
    val lu = lombScargleU(t, y, sd, fr, 1, true)
    val luf = lombScargleU(narrow(t), narrow(y), sdf, narrow(fr), 1, true)
    both("lomb_scargle_u", "power", lu.power, widen(luf.power))
    both("lomb_scargle_u", "uncertainty_std_dev", lu.stdDev, widen(luf.stdDev))
    both("lomb_scargle_u", "bias", lu.bias, widen(luf.bias))
    both("fast_scratch_len", "result", vec(fastScratchLen(3, 1, true).toDouble()),
        vec(fastScratchLenF(3, 1, true).toDouble()))
    both("lomb_scargle_fast", "power", lombScargleFast(t, y, sd, fr, 1, true),
        widen(lombScargleFast(narrow(t), narrow(y), narrow(fr), 1, true)))
    both("false_alarm_probability", "result", vec(falseAlarmProbability(0.5, 16, 1, true)),
        vecF(falseAlarmProbability(0.5f, 16, 1, true)))

    both("tone_frequency", "result", vec(toneFrequency(z)), vecF(toneFrequency(narrowC(z))))
    val tr = toneFrequencyU(z, zs)
    val trf = toneFrequencyU(narrowC(z), narrowC(zs))
    both("tone_frequency_u", "result", vec(tr.frequency, tr.stdDev), vecF(trf.frequency, trf.stdDev))
    both("naff", "out", naff(z, 1), widen(naff(narrowC(z), 1)))

    val ws = WelchStream(2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)
    ws.push(x)
    val streamed = ws.finish()
    val wsf = WelchStream(2f, ones8f, 4, Detrend.CONSTANT, Scaling.DENSITY)
    wsf.push(xf)
    both("welch_finish", "power", streamed, widen(wsf.finishF()))
    val whole = welch(x, 2.0, ones8, 4, Detrend.CONSTANT, Scaling.DENSITY)
    for (i in whole.indices) {
        if (abs(whole[i] - streamed[i]) > 1e-12 * max(1.0, abs(whole[i]))) fail("stream differs from welch at $i")
    }
    seen.add("welch_new"); seen.add("welch_push")
    lightCurves()
    noReplayData(header)
    println("replay ok: $checked outputs agree")
}

private fun lightCurves() {
    val t = fill("t", 16); val y = fill("y", 16); val sd = fill("std_dev", 16)
    val edges = fill("lag_edges", 4); val lags = fill("lags", 3)
    val tf = narrow(t); val yf = narrow(y); val sdf = narrow(sd)
    val ev = excessVariance(y, sd)
    val evf = excessVarianceF(yf, sdf)
    both("excess_variance", "out",
        vec(ev.mean, ev.variance, ev.noiseVariance, ev.excessVariance, ev.normalized, ev.normalizedStdErr,
            ev.fractionalVariability, ev.fractionalVariabilityStdErr),
        vec(evf.mean, evf.variance, evf.noiseVariance, evf.excessVariance, evf.normalized, evf.normalizedStdErr,
            evf.fractionalVariability, evf.fractionalVariabilityStdErr))
    val sf = structureFunction(t, y, sd, edges, StructureEstimator.ROOT_MEAN_SQUARE)
    val sff = structureFunctionF(tf, yf, sdf, narrow(edges), StructureEstimator.ROOT_MEAN_SQUARE)
    both("structure_function", "squared", sf.squared, sff.squared)
    both("structure_function", "pairs", longs(sf.pairs), longs(sff.pairs))
    val ic = interpolatedCrossCorrelation(t, y, t, y, lags, Interpolate.BOTH, 3)
    val icf = interpolatedCrossCorrelationF(tf, yf, tf, yf, narrow(lags), Interpolate.BOTH, 3)
    both("interpolated_cross_correlation", "correlation", ic.correlation, icf.correlation)
    both("interpolated_cross_correlation", "pairs", longs(ic.pairs), longs(icf.pairs))
    val dc = discreteCorrelation(t, y, sd, t, y, sd, edges)
    val dcf = discreteCorrelationF(tf, yf, sdf, tf, yf, sdf, narrow(edges))
    both("discrete_correlation", "correlation", dc.correlation, dcf.correlation)
    both("discrete_correlation", "std_err", dc.stdErr, dcf.stdErr)
    both("discrete_correlation", "pairs", longs(dc.pairs), longs(dcf.pairs))
    val ci = correlationInterval(0.5, 10)
    val cif = correlationIntervalF(0.5f, 10)
    both("correlation_interval", "out", vec(ci.lowerError, ci.upperError), vec(cif.lowerError, cif.upperError))
    both("drw_covariance", "out", vec(drwCovariance(1.0, 1.5, 2.0)), vec(drwCovarianceF(1f, 1.5f, 2f)))
    both("drw_structure_function", "out", vec(drwStructureFunction(1.0, 1.5, 2.0)),
        vec(drwStructureFunctionF(1f, 1.5f, 2f)))
    both("drw_power", "out", vec(drwPower(1.0, 1.5, 2.0)), vec(drwPowerF(1f, 1.5f, 2f)))
    val cu = drwCovarianceU(1.0, 1.5, 2.0, 0.1, 0.1)
    val cuf = drwCovarianceUF(1f, 1.5f, 2f, 0.1f, 0.1f)
    both("drw_covariance_u", "out", vec(cu.value, cu.uncertainty), vec(cuf.value, cuf.uncertainty))
    val su = drwStructureFunctionU(1.0, 1.5, 2.0, 0.1, 0.1)
    val suf = drwStructureFunctionUF(1f, 1.5f, 2f, 0.1f, 0.1f)
    both("drw_structure_function_u", "out", vec(su.value, su.uncertainty), vec(suf.value, suf.uncertainty))
    val pu = drwPowerU(1.0, 1.5, 2.0, 0.1, 0.1)
    val puf = drwPowerUF(1f, 1.5f, 2f, 0.1f, 0.1f)
    both("drw_power_u", "out", vec(pu.value, pu.uncertainty), vec(puf.value, puf.uncertainty))
    both("bending_power_law", "out", vec(bendingPowerLaw(1.0, 3.0, 1.0, 1.0, 2.0)),
        vec(bendingPowerLawF(1f, 3f, 1f, 1f, 2f)))
    both("broken_power_law", "out", vec(brokenPowerLaw(1.0, 3.0, 1.0, 1.0, 2.0)),
        vec(brokenPowerLawF(1f, 3f, 1f, 1f, 2f)))
    val wd = drwFromDrivingAmplitude(3.0, 2.0)
    val wdf = drwFromDrivingAmplitudeF(3f, 2f)
    both("drw_from_driving_amplitude", "out", vec(wd.stdDev, wd.tau), vec(wdf.stdDev, wdf.tau))
    val wi = drwFromSfInfinity(3.0, 2.0)
    val wif = drwFromSfInfinityF(3f, 2f)
    both("drw_from_sf_infinity", "out", vec(wi.stdDev, wi.tau), vec(wif.stdDev, wif.tau))
    both("drw_log_likelihood", "out", vec(drwLogLikelihood(t, y, sd, 0.5, 1.0, 2.0)),
        vec(drwLogLikelihoodF(tf, yf, sdf, 0.5f, 1f, 2f)))
    val fm = drwFitMean(t, y, sd, 1.0, 2.0)
    val fmf = drwFitMeanF(tf, yf, sdf, 1f, 2f)
    both("drw_fit_mean", "out", vec(fm.mean, fm.stdErr, fm.logLikelihood),
        vec(fmf.mean, fmf.stdErr, fmf.logLikelihood))
    both("drw_simulate", "out", drwSimulate(t, sd, 0.5, 1.0, 2.0, 7L), widen(drwSimulateF(tf, sdf, 0.5f, 1f, 2f, 7L)))
}

private fun headerNames(header: String): List<String> =
    Regex("rm_spectralest_([a-z0-9_]+)\\(").findAll(Files.readString(Path.of(header)))
        .map { it.groupValues[1].removeSuffix("_f32") }.distinct().toList()

private fun camel(name: String): String =
    name.split("_").mapIndexed { i, s -> if (i == 0) s else s.replaceFirstChar(Char::uppercase) }.joinToString("")

private fun listedNames(tsv: String): Set<String> =
    Files.readAllLines(Path.of(tsv)).filter { it.isNotBlank() && !it.startsWith("#") }
        .map { it.split("\t")[0] }.toSet()

private fun noReplayData(header: String) {
    for (name in headerNames(header)) {
        if (name !in seen) println("no replay data: $name (the oracle program has no line for this function)")
    }
}

private inline fun expectError(what: String, block: () -> Unit): SpectralEstException {
    try {
        block()
    } catch (e: SpectralEstException) {
        return e
    }
    fail("$what must fail")
}

private fun errors() {
    val e1 = expectError("empty window") {
        welch(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 1.0, DoubleArray(0), 0, Detrend.NONE, Scaling.DENSITY)
    }
    if (e1.argument().isEmpty() || e1.reason().isEmpty()) fail("error fields are missing: $e1")
    println("error example: ${e1.kind()} ${e1.argument()} ${e1.reason()}")
    val e2 = expectError("overlap too large") {
        welch(doubleArrayOf(1.0, 2.0, 3.0, 4.0), 1.0, doubleArrayOf(1.0, 1.0, 1.0, 1.0), overlap = 9)
    }
    if (e2.kind() != SpectralEstException.Kind.INVALID_INPUT) fail("wrong kind ${e2.kind()}")
    val e3 = expectError("different lengths") {
        crossSpectrum(doubleArrayOf(1.0, 2.0, 3.0, 4.0), doubleArrayOf(1.0, 2.0), 1.0, doubleArrayOf(1.0, 1.0))
    }
    if (e3.kind() != SpectralEstException.Kind.LENGTH) fail("wrong kind ${e3.kind()}")
    val e4 = expectError("r above 1") { correlationInterval(1.5, 10) }
    if (e4.reason().isEmpty()) fail("reason is empty")
    // The process is alive and a good call works.
    if (kaiser(0.0, 3).size != 3) fail("call after error")
    println("errors ok")
}

private fun coverage(header: String, dir: String, tsv: String) {
    val names = headerNames(header)
    if (names.isEmpty()) fail("no function name found in $header")
    val sources = Files.walk(Path.of(dir)).use { s -> s.filter { it.toString().endsWith(".kt") }.toList() }
        .joinToString("\n") { Files.readString(it) }
    val calls = Regex("SpectralEst\\.(\\w+)\\(").findAll(sources).map { it.groupValues[1] }.toSet()
    val stream = mapOf("welch_new" to "JavaWelchStream(", "welch_push" to "inner.push(",
        "welch_finish" to "inner.finish(")
    val listed = listedNames(tsv)
    val missing = names.filter { n ->
        val hit = stream[n]?.let { it in sources } ?: (camel(n) in calls || camel(n) + "F" in calls)
        !hit && n !in listed
    }
    if (missing.isNotEmpty()) fail("without a Kotlin call and without a line in $tsv: ${missing.joinToString(", ")}")
    println("coverage ok: ${names.size} header functions covered")
}

private fun page(readme: String, header: String, tsv: String) {
    val text = Files.readString(Path.of(readme))
    if ("<!-- package: in preparation -->" in text) fail("the page still says: in preparation")
    for (needed in listOf("## Release notes", "## Errors", "## Install", "## Example")) {
        if (needed !in text) fail("the page has no section $needed")
    }
    val table = text.substringAfter("<!-- functions:begin").substringBefore("<!-- functions:end -->")
    val cells = Regex("(?m)^\\|([^|]*)\\|").findAll(table).joinToString(" ") { it.groupValues[1] }
    val listed = listedNames(tsv)
    val missing = headerNames(header).filter { n ->
        val name = camel(n)
        n !in listed && "`$name`" !in cells && "`${name.removeSuffix("U")}`" !in cells && "`$n`" !in cells
    }
    if (missing.isNotEmpty()) fail("the function table has no line for: ${missing.joinToString(", ")}")
    println("page ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage(args[1], args[2], args[3])
        "replay" -> replay(args[1], args[2])
        "errors" -> errors()
        "page" -> page(args[1], args[2], args[3])
        else -> fail("usage: TestMain coverage|replay|errors|page <paths>")
    }
}

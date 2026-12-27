<?php

declare(strict_types=1);

// Replay: the results of the C library (target/php/oracle.tsv, made by the C oracle program) agree
// with the PHP calls, in double and in float, at the tolerances of the Java replay test.
require_once __DIR__ . '/bootstrap.php';

use RiceMath\SpectralEst\Complex;
use RiceMath\SpectralEst\ComplexVariance;
use RiceMath\SpectralEst\Detrend;
use RiceMath\SpectralEst\Interpolate;
use RiceMath\SpectralEst\Scaling;
use RiceMath\SpectralEst\SpectralEst as S;
use RiceMath\SpectralEst\StructureEstimator;
use RiceMath\SpectralEst\Symmetry;
use RiceMath\SpectralEst\Weighting;
use RiceMath\SpectralEst\Window;
use RiceMath\SpectralEst\WelchStream;

/** @var array<string, list<float>> $expected */
$expected = [];
$checked = 0;
$seen = [];

/** The test sample of a named input, the same as in the Java replay test. */
function sample(string $name, int $i): float
{
    return match ($name) {
        'window' => 1.0,
        'std_dev', 'std_dev_a', 'std_dev_b' => 0.1,
        'lags' => 0.5 * $i,
        'lag_edges' => 2.0 * $i,
        't_a', 't_b', 't' => $i + 0.01 * sin($i),
        'frequencies' => 0.1 + 0.1 * $i,
        default => sin(0.7 * $i) + 0.1 * $i,
    };
}

/** @return list<float> */
function fill(string $name, int $n): array
{
    $out = [];
    for ($i = 0; $i < $n; ++$i) {
        $out[] = sample($name, $i);
    }
    return $out;
}

/** @return list<Complex> */
function tone(int $n): array
{
    $out = [];
    for ($i = 0; $i < $n; ++$i) {
        $out[] = new Complex(cos(2 * M_PI * 0.2 * $i), sin(2 * M_PI * 0.2 * $i));
    }
    return $out;
}

/**
 * Flatten values to numbers: floats, ints, Complex (2 numbers), ComplexVariance (3), nested lists.
 *
 * @return list<float>
 */
function nums(mixed $value): array
{
    if (is_array($value)) {
        return array_merge([], ...array_map('nums', array_values($value)));
    }
    if ($value instanceof Complex) {
        return [$value->re, $value->im];
    }
    if ($value instanceof ComplexVariance) {
        return [$value->re, $value->im, $value->covariance];
    }
    return [(float) $value];
}

/** @param mixed $got the PHP result in double, @param mixed $gotF the PHP result in float */
function both(string $op, string $name, mixed $got, mixed $gotF): void
{
    compare($op, $name, false, nums($got));
    compare($op, $name, true, nums($gotF));
}

/** @param list<float> $got */
function compare(string $op, string $name, bool $single, array $got): void
{
    global $expected, $checked, $seen;
    $key = $op . ($single ? '_f32' : '') . '/' . $name;
    $want = $expected[$key] ?? fail("no expected line for $key");
    if ($got === [] || count($got) < count($want)) {
        fail("$key: got " . count($got) . ' numbers, want ' . count($want));
    }
    $rel = $single ? 2e-4 : 1e-9;
    foreach ($want as $i => $w) {
        $tol = $rel * max(1.0, abs($w));
        if (!(abs($w - $got[$i]) <= $tol)) {
            fail("$key[$i]: got {$got[$i]}, want $w");
        }
    }
    $seen[$op] = true;
    ++$checked;
}

$lines = file($argv[1] ?? fail('usage: replay.php oracle.tsv'), FILE_IGNORE_NEW_LINES) ?: [];
foreach ($lines as $line) {
    $part = explode("\t", $line);
    if (count($part) >= 3) {
        $expected[$part[0] . '/' . $part[1]] = array_map('floatval', array_filter(explode(',', $part[2]), static fn (string $v) => $v !== ''));
    }
}
check($expected !== [], 'the oracle file has no data');

$x = fill('x', 16);
$ones8 = fill('window', 8);
$sd = [0.1];
$t = fill('t', 16);
$fr = fill('frequencies', 3);
$z = tone(16);
$zs = [new Complex(0.01, 0.02)];
$x8 = array_slice($x, 0, 8);
$c = Detrend::Constant;
$d = Scaling::Density;

both('cosine_window', 'out', S::cosineWindow(Window::Hann, Symmetry::Periodic, 8), S::cosineWindowF32(Window::Hann, Symmetry::Periodic, 8));
$p = S::polar(new Complex(3.0, 4.0), new ComplexVariance(0.25, 0.25, 0.0));
$pf = S::polarF32(new Complex(3.0, 4.0), new ComplexVariance(0.25, 0.25, 0.0));
both('polar', 'result', [$p->amplitude, $p->amplitudeStdDev, $p->phase, $p->phaseStdDev], [$pf->amplitude, $pf->amplitudeStdDev, $pf->phase, $pf->phaseStdDev]);
both('kaiser', 'out', S::kaiser(2.0, 8), S::kaiserF32(2.0, 8));
both('coherent_gain', 'result', S::coherentGain($ones8), S::coherentGainF32($ones8));
both('noise_bandwidth', 'result', S::noiseBandwidth($ones8), S::noiseBandwidthF32($ones8));
$dp = S::dpss(2.5, 2, 16);
$dpf = S::dpssF32(2.5, 2, 16);
both('dpss', 'out', $dp->out, $dpf->out);
both('dpss', 'ratios', $dp->ratios, $dpf->ratios);
both('welch', 'power', S::welch($x, 2.0, $ones8, 4, $c, $d), S::welchF32($x, 2.0, $ones8, 4, $c, $d));
$wu = S::welchU($x, $sd, 2.0, $ones8, 4, $c, $d);
$wuf = S::welchUF32($x, $sd, 2.0, $ones8, 4, $c, $d);
foreach (['power', 'uncertaintyStdDev' => 'uncertainty_std_dev', 'bias', 'degreesOfFreedom' => 'degrees_of_freedom'] as $prop => $name) {
    $prop = is_int($prop) ? $name : $prop;
    both('welch_u', $name, $wu->$prop, $wuf->$prop);
}
both('periodogram', 'out', S::periodogram($x8, 2.0, $ones8, $c, $d), S::periodogramF32($x8, 2.0, $ones8, $c, $d));
both('cross_spectrum', 'out', S::crossSpectrum($x8, $x8, 2.0, $ones8, 4, $c, $d), S::crossSpectrumF32($x8, $x8, 2.0, $ones8, 4, $c, $d));
both('transfer_h1', 'out', S::transferH1($x8, $x8, 2.0, $ones8, 4, $c, $d), S::transferH1F32($x8, $x8, 2.0, $ones8, 4, $c, $d));
both('transfer_h2', 'out', S::transferH2($x8, $x8, 2.0, $ones8, 4, $c, $d), S::transferH2F32($x8, $x8, 2.0, $ones8, 4, $c, $d));
both('coherence', 'out', S::coherence($x, $x, 2.0, $ones8, 4, $c, $d), S::coherenceF32($x, $x, 2.0, $ones8, 4, $c, $d));
both('cross_spectrum_scratch_len', 'result', S::crossSpectrumScratchLen(8), S::crossSpectrumScratchLenF32(8));

both('stft', 'out', S::stft($x, $ones8, 2), S::stftF32($x, $ones8, 2));
$su = S::stftU($x, $sd, $ones8, 2);
$suf = S::stftUF32($x, $sd, $ones8, 2);
both('stft_u', 'out', $su->out, $suf->out);
both('stft_u', 'variance', $su->variance, $suf->variance);
$zero = new Complex(0.0, 0.0);
$frame = [[new Complex(8.0, 0.0), $zero, $zero, $zero, $zero]];
compare('istft', 'out', false, nums(S::istft($frame, $ones8, 2)));
compare('istft', 'out', true, nums(S::istftF32($frame, $ones8, 2)));
check(count(S::istft($frame, $ones8, 2)) === 8, 'istft length');
both('analytic_signal', 'out', S::analyticSignal($x), S::analyticSignalF32($x));
$au = S::analyticSignalU($x, $sd);
$auf = S::analyticSignalUF32($x, $sd);
both('analytic_signal_u', 'out', $au->out, $auf->out);
both('analytic_signal_u', 'variance', $au->variance, $auf->variance);

both('multitaper', 'power', S::multitaper($x, 2.0, 2.5, 3), S::multitaperF32($x, 2.0, 2.5, 3));
both('multitaper_adaptive', 'power', S::multitaperAdaptive($x, 2.0, 2.5, 3), S::multitaperAdaptiveF32($x, 2.0, 2.5, 3));
both('multitaper_f_test', 'f', S::multitaperFTest($x, 2.0, 2.5, 3), S::multitaperFTestF32($x, 2.0, 2.5, 3));
$mu = S::multitaperU($x, $sd, 2.0, 2.5, 3, Weighting::Adaptive);
$muf = S::multitaperUF32($x, $sd, 2.0, 2.5, 3, Weighting::Adaptive);
foreach (['power' => 'power', 'uncertaintyStdDev' => 'uncertainty_std_dev', 'bias' => 'bias', 'degreesOfFreedom' => 'degrees_of_freedom'] as $prop => $name) {
    both('multitaper_u', $name, $mu->$prop, $muf->$prop);
}

both('lomb_scargle', 'power', S::lombScargle($t, $x, $sd, $fr, 1, true), S::lombScargleF32($t, $x, $sd, $fr, 1, true));
$lu = S::lombScargleU($t, $x, $sd, $fr, 1, true);
$luf = S::lombScargleUF32($t, $x, $sd, $fr, 1, true);
both('lomb_scargle_u', 'power', $lu->power, $luf->power);
both('lomb_scargle_u', 'uncertainty_std_dev', $lu->uncertaintyStdDev, $luf->uncertaintyStdDev);
both('lomb_scargle_u', 'bias', $lu->bias, $luf->bias);
both('fast_scratch_len', 'result', S::fastScratchLen(3, 1, true), S::fastScratchLenF32(3, 1, true));
both('lomb_scargle_fast', 'power', S::lombScargleFast($t, $x, $sd, $fr, 1, true), S::lombScargleFastF32($t, $x, $sd, $fr, 1, true));
both('false_alarm_probability', 'result', S::falseAlarmProbability(0.5, 16, 1, true), S::falseAlarmProbabilityF32(0.5, 16, 1, true));
both('tone_frequency', 'result', S::toneFrequency($z), S::toneFrequencyF32($z));
$tr = S::toneFrequencyU($z, $zs);
$trf = S::toneFrequencyUF32($z, $zs);
both('tone_frequency_u', 'result', [$tr->frequency, $tr->stdDev], [$trf->frequency, $trf->stdDev]);
both('naff', 'out', S::naff($z, 1), S::naffF32($z, 1));

$ws = new WelchStream(2.0, $ones8, 4, $c, $d);
$ws->push($x);
$streamed = $ws->finish();
$wsf = new WelchStream(2.0, $ones8, 4, $c, $d, true);
$wsf->push($x);
both('welch_finish', 'power', $streamed, $wsf->finish());
$whole = S::welch($x, 2.0, $ones8, 4, $c, $d);
foreach ($whole as $i => $w) {
    check(abs($w - $streamed[$i]) <= 1e-12 * max(1.0, abs($w)), "stream differs from welch at $i");
}
foreach (['welch_new', 'welch_push'] as $op) {
    $seen[$op] = true;
}

// Light curves, the dampend random walk and the model functions.
$y = fill('y', 16);
$sdl = fill('std_dev', 16);
$edges = fill('lag_edges', 4);
$lags = fill('lags', 3);
both('excess_variance', 'out', S::excessVariance($y, $sdl), S::excessVarianceF32($y, $sdl));
$sf = S::structureFunction($t, $y, $sdl, $edges, StructureEstimator::RootMeanSquare);
$sff = S::structureFunctionF32($t, $y, $sdl, $edges, StructureEstimator::RootMeanSquare);
both('structure_function', 'squared', $sf->squared, $sff->squared);
both('structure_function', 'pairs', $sf->pairs, $sff->pairs);
$ic = S::interpolatedCrossCorrelation($t, $y, $t, $y, $lags, Interpolate::Both, 3);
$icf = S::interpolatedCrossCorrelationF32($t, $y, $t, $y, $lags, Interpolate::Both, 3);
both('interpolated_cross_correlation', 'correlation', $ic->correlation, $icf->correlation);
both('interpolated_cross_correlation', 'pairs', $ic->pairs, $icf->pairs);
$dc = S::discreteCorrelation($t, $y, $sdl, $t, $y, $sdl, $edges);
$dcf = S::discreteCorrelationF32($t, $y, $sdl, $t, $y, $sdl, $edges);
both('discrete_correlation', 'correlation', $dc->correlation, $dcf->correlation);
both('discrete_correlation', 'std_err', $dc->stdErr, $dcf->stdErr);
both('discrete_correlation', 'pairs', $dc->pairs, $dcf->pairs);
both('correlation_interval', 'out', S::correlationInterval(0.5, 10), S::correlationIntervalF32(0.5, 10));
both('drw_covariance', 'out', S::drwCovariance(1.0, 1.5, 2.0), S::drwCovarianceF32(1.0, 1.5, 2.0));
both('drw_structure_function', 'out', S::drwStructureFunction(1.0, 1.5, 2.0), S::drwStructureFunctionF32(1.0, 1.5, 2.0));
both('drw_power', 'out', S::drwPower(1.0, 1.5, 2.0), S::drwPowerF32(1.0, 1.5, 2.0));
both('drw_covariance_u', 'out', S::drwCovarianceU(1.0, 1.5, 2.0, 0.1, 0.1), S::drwCovarianceUF32(1.0, 1.5, 2.0, 0.1, 0.1));
both('drw_structure_function_u', 'out', S::drwStructureFunctionU(1.0, 1.5, 2.0, 0.1, 0.1), S::drwStructureFunctionUF32(1.0, 1.5, 2.0, 0.1, 0.1));
both('drw_power_u', 'out', S::drwPowerU(1.0, 1.5, 2.0, 0.1, 0.1), S::drwPowerUF32(1.0, 1.5, 2.0, 0.1, 0.1));
both('bending_power_law', 'out', S::bendingPowerLaw(1.0, 3.0, 1.0, 1.0, 2.0), S::bendingPowerLawF32(1.0, 3.0, 1.0, 1.0, 2.0));
both('broken_power_law', 'out', S::brokenPowerLaw(1.0, 3.0, 1.0, 1.0, 2.0), S::brokenPowerLawF32(1.0, 3.0, 1.0, 1.0, 2.0));
both('drw_from_driving_amplitude', 'out', S::drwFromDrivingAmplitude(3.0, 2.0), S::drwFromDrivingAmplitudeF32(3.0, 2.0));
both('drw_from_sf_infinity', 'out', S::drwFromSfInfinity(3.0, 2.0), S::drwFromSfInfinityF32(3.0, 2.0));
both('drw_log_likelihood', 'out', S::drwLogLikelihood($t, $y, $sdl, 0.5, 1.0, 2.0), S::drwLogLikelihoodF32($t, $y, $sdl, 0.5, 1.0, 2.0));
both('drw_fit_mean', 'out', S::drwFitMean($t, $y, $sdl, 1.0, 2.0), S::drwFitMeanF32($t, $y, $sdl, 1.0, 2.0));
both('drw_simulate', 'out', S::drwSimulate($t, $sdl, 0.5, 1.0, 2.0, 7), S::drwSimulateF32($t, $sdl, 0.5, 1.0, 2.0, 7));

// A function with no replay data is named here with the reason. It is not a failure.
$header = (string) file_get_contents(repoRoot() . '/capi/include/ricemath_spectral_est.h');
preg_match_all('/\brm_spectralest_(\w+)\s*\(/', $header, $names);
foreach (array_unique($names[1]) as $name) {
    $base = preg_replace('/_f32$/', '', $name);
    if (!isset($seen[$base]) && $base === $name) {
        echo "no replay data: $name: the C oracle program has no line for this function\n";
    }
}
echo "replay ok: $checked outputs agree\n";

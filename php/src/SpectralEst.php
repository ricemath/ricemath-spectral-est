<?php
// DO NOT EDIT. Made by tools/gen_php.py from the C header.
declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** Spectrum estimation. Each method calls one function of the C library. */
final class SpectralEst
{
    /**
     * Call the C function `rm_spectralest_cosine_window`.
     * @param Window $window
     * @param Symmetry $symmetry
     * @param int $length
     * @throws SpectralEstException when the library gives an error
     */
    public static function cosineWindow(
        Window $window,
        Symmetry $symmetry,
        int $length,
    ): array {
        $r = Native::call('rm_spectralest_cosine_window', 'rm_cosinewindowargs', [
            'window' => ['s', $window->value],
            'symmetry' => ['s', $symmetry->value],
            'out' => ['b', 'f64', $length],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_polar`.
     * @param Complex $value
     * @param ComplexVariance $variance
     * @throws SpectralEstException when the library gives an error
     */
    public static function polar(Complex $value, ComplexVariance $variance): Polar {
        $r = Native::call('rm_spectralest_polar', 'rm_polarargs', [
            'value' => ['t', 'complex_f64', $value],
            'variance' => ['t', 'complexvariance_f64', $variance],
            'result' => ['b', 'polar_f64', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_kaiser`.
     * @param float $beta
     * @param int $length
     * @throws SpectralEstException when the library gives an error
     */
    public static function kaiser(float $beta, int $length): array {
        $r = Native::call('rm_spectralest_kaiser', 'rm_kaiserargs', [
            'beta' => ['s', $beta],
            'out' => ['b', 'f64', $length],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_coherent_gain`.
     * @param array $window
     * @throws SpectralEstException when the library gives an error
     */
    public static function coherentGain(array $window): float {
        $r = Native::call('rm_spectralest_coherent_gain', 'rm_coherentgainargs', [
            'window' => ['v', 'f64', $window],
            'result' => ['b', 'f64', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_noise_bandwidth`.
     * @param array $window
     * @throws SpectralEstException when the library gives an error
     */
    public static function noiseBandwidth(array $window): float {
        $r = Native::call('rm_spectralest_noise_bandwidth', 'rm_noisebandwidthargs', [
            'window' => ['v', 'f64', $window],
            'result' => ['b', 'f64', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_dpss`.
     * @param float $halfBandwidth
     * @param int $count
     * @param int $length
     * @throws SpectralEstException when the library gives an error
     */
    public static function dpss(float $halfBandwidth, int $count, int $length): DpssResult {
        $r = Native::call('rm_spectralest_dpss', 'rm_dpssargs', [
            'half_bandwidth' => ['s', $halfBandwidth],
            'count' => ['s', $count],
            'out' => ['b', 'f64', $count * $length],
            'ratios' => ['b', 'f64', $count],
            'work' => ['b', 'f64', 3 * $length],
        ]);
        return new DpssResult(
            out: Native::rows($r['out'], $length, intdiv(count($r['out']), $length)),
            ratios: $r['ratios'],
        );
    }

    /**
     * Call the C function `rm_spectralest_welch`.
     * @param array $x
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function welch(
        array $x,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_welch', 'rm_welchargs', [
            'x' => ['v', 'f64', $x],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'power' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', count($x) + 2 * count($window) + 2 * count($window)],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_welch_u`.
     * @param array $x
     * @param array $stdDev
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function welchU(
        array $x,
        array $stdDev,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): WelchUResult {
        $r = Native::call('rm_spectralest_welch_u', 'rm_welchuargs', [
            'x' => ['v', 'f64', $x],
            'std_dev' => ['v', 'f64', $stdDev],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'power' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'uncertainty_std_dev' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'bias' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'degrees_of_freedom' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', count($x) + 2 * count($window) + 2 * count($window)],
        ]);
        return new WelchUResult(
            power: $r['power'],
            uncertaintyStdDev: $r['uncertainty_std_dev'],
            bias: $r['bias'],
            degreesOfFreedom: $r['degrees_of_freedom'],
        );
    }

    /**
     * Call the C function `rm_spectralest_stft`.
     * @param array $x
     * @param array $window
     * @param int $hop
     * @throws SpectralEstException when the library gives an error
     */
    public static function stft(array $x, array $window, int $hop): array {
        $r = Native::call('rm_spectralest_stft', 'rm_stftargs', [
            'x' => ['v', 'f64', $x],
            'window' => ['v', 'f64', $window],
            'hop' => ['s', $hop],
            'out' => ['b', 'complex_f64', Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)],
            'scratch' => ['b', 'complex_f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return Native::rows($r['out'], intdiv(count($window), 2) + 1, $r['result'][0]);
    }

    /**
     * Call the C function `rm_spectralest_istft`.
     * @param array $frames
     * @param array $window
     * @param int $hop
     * @throws SpectralEstException when the library gives an error
     */
    public static function istft(array $frames, array $window, int $hop): array {
        $r = Native::call('rm_spectralest_istft', 'rm_istftargs', [
            'x' => ['v', 'complex_f64', Native::flatten($frames)],
            'window' => ['v', 'f64', $window],
            'hop' => ['s', $hop],
            'out' => ['b', 'f64', count($frames) > 0 ? (count($frames) - 1) * $hop + count($window) : 0],
            'scratch' => ['b', 'complex_f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return array_slice($r['out'], 0, $r['result'][0]);
    }

    /**
     * Call the C function `rm_spectralest_analytic_signal`.
     * @param array $x
     * @throws SpectralEstException when the library gives an error
     */
    public static function analyticSignal(array $x): array {
        $r = Native::call('rm_spectralest_analytic_signal', 'rm_analyticsignalargs', [
            'x' => ['v', 'f64', $x],
            'out' => ['b', 'complex_f64', count($x)],
            'scratch' => ['b', 'complex_f64', 2 * count($x)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_stft_u`.
     * @param array $x
     * @param array $stdDev
     * @param array $window
     * @param int $hop
     * @throws SpectralEstException when the library gives an error
     */
    public static function stftU(
        array $x,
        array $stdDev,
        array $window,
        int $hop,
    ): StftUResult {
        $r = Native::call('rm_spectralest_stft_u', 'rm_stftuargs', [
            'x' => ['v', 'f64', $x],
            'std_dev' => ['v', 'f64', $stdDev],
            'window' => ['v', 'f64', $window],
            'hop' => ['s', $hop],
            'out' => ['b', 'complex_f64', Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)],
            'variance' => ['b', 'complexvariance_f64', Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)],
            'scratch' => ['b', 'complex_f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return new StftUResult(
            out: Native::rows($r['out'], intdiv(count($window), 2) + 1, $r['result'][0]),
            variance: Native::rows($r['variance'], intdiv(count($window), 2) + 1, $r['result'][0]),
        );
    }

    /**
     * Call the C function `rm_spectralest_analytic_signal_u`.
     * @param array $x
     * @param array $stdDev
     * @throws SpectralEstException when the library gives an error
     */
    public static function analyticSignalU(array $x, array $stdDev): AnalyticSignalUResult {
        $r = Native::call('rm_spectralest_analytic_signal_u', 'rm_analyticsignaluargs', [
            'x' => ['v', 'f64', $x],
            'std_dev' => ['v', 'f64', $stdDev],
            'out' => ['b', 'complex_f64', count($x)],
            'variance' => ['b', 'complexvariance_f64', count($x)],
            'scratch' => ['b', 'complex_f64', 3 * count($x)],
        ]);
        return new AnalyticSignalUResult(
            out: $r['out'],
            variance: $r['variance'],
        );
    }

    /**
     * Call the C function `rm_spectralest_multitaper`.
     * @param array $x
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaper(
        array $x,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
    ): array {
        $r = Native::call('rm_spectralest_multitaper', 'rm_multitaperargs', [
            'x' => ['v', 'f64', $x],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'power' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_multitaper_adaptive`.
     * @param array $x
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperAdaptive(
        array $x,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
    ): array {
        $r = Native::call('rm_spectralest_multitaper_adaptive', 'rm_multitaperadaptiveargs', [
            'x' => ['v', 'f64', $x],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'power' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_multitaper_f_test`.
     * @param array $x
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperFTest(
        array $x,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
    ): array {
        $r = Native::call('rm_spectralest_multitaper_f_test', 'rm_multitaperftestargs', [
            'x' => ['v', 'f64', $x],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'f' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return $r['f'];
    }

    /**
     * Call the C function `rm_spectralest_multitaper_u`.
     * @param array $x
     * @param array $stdDev
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @param Weighting $weighting
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperU(
        array $x,
        array $stdDev,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
        Weighting $weighting,
    ): MultitaperUResult {
        $r = Native::call('rm_spectralest_multitaper_u', 'rm_multitaperuargs', [
            'x' => ['v', 'f64', $x],
            'std_dev' => ['v', 'f64', $stdDev],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'weighting' => ['s', $weighting->value],
            'power' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'uncertainty_std_dev' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'bias' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'degrees_of_freedom' => ['b', 'f64', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return new MultitaperUResult(
            power: $r['power'],
            uncertaintyStdDev: $r['uncertainty_std_dev'],
            bias: $r['bias'],
            degreesOfFreedom: $r['degrees_of_freedom'],
        );
    }

    /**
     * Call the C function `rm_spectralest_lomb_scargle`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $frequencies
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function lombScargle(
        array $t,
        array $y,
        array $stdDev,
        array $frequencies,
        int $terms,
        bool $fitMean,
    ): array {
        $r = Native::call('rm_spectralest_lomb_scargle', 'rm_lombscargleargs', [
            't' => ['v', 'f64', $t],
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'frequencies' => ['v', 'f64', $frequencies],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'power' => ['b', 'f64', count($frequencies)],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_fast_scratch_len`.
     * @param int $count
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function fastScratchLen(int $count, int $terms, bool $fitMean): int {
        $r = Native::call('rm_spectralest_fast_scratch_len', 'rm_fastscratchlenargs', [
            'count' => ['s', $count],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_lomb_scargle_fast`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $frequencies
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function lombScargleFast(
        array $t,
        array $y,
        array $stdDev,
        array $frequencies,
        int $terms,
        bool $fitMean,
    ): array {
        $r = Native::call('rm_spectralest_lomb_scargle_fast', 'rm_lombscarglefastargs', [
            't' => ['v', 'f64', $t],
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'frequencies' => ['v', 'f64', $frequencies],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'power' => ['b', 'f64', count($frequencies)],
            'scratch' => ['b', 'f64', self::fastScratchLen(count($frequencies), $terms, $fitMean)],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_lomb_scargle_u`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $frequencies
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function lombScargleU(
        array $t,
        array $y,
        array $stdDev,
        array $frequencies,
        int $terms,
        bool $fitMean,
    ): LombScargleUResult {
        $r = Native::call('rm_spectralest_lomb_scargle_u', 'rm_lombscargleuargs', [
            't' => ['v', 'f64', $t],
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'frequencies' => ['v', 'f64', $frequencies],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'power' => ['b', 'f64', count($frequencies)],
            'uncertainty_std_dev' => ['b', 'f64', count($frequencies)],
            'bias' => ['b', 'f64', count($frequencies)],
        ]);
        return new LombScargleUResult(
            power: $r['power'],
            uncertaintyStdDev: $r['uncertainty_std_dev'],
            bias: $r['bias'],
        );
    }

    /**
     * Call the C function `rm_spectralest_false_alarm_probability`.
     * @param float $power
     * @param int $samples
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function falseAlarmProbability(
        float $power,
        int $samples,
        int $terms,
        bool $fitMean,
    ): float {
        $r = Native::call('rm_spectralest_false_alarm_probability', 'rm_falsealarmprobabilityargs', [
            'power' => ['s', $power],
            'samples' => ['s', $samples],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'result' => ['b', 'f64', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_tone_frequency`.
     * @param array $x
     * @throws SpectralEstException when the library gives an error
     */
    public static function toneFrequency(array $x): float {
        $r = Native::call('rm_spectralest_tone_frequency', 'rm_tonefrequencyargs', [
            'x' => ['v', 'complex_f64', $x],
            'work' => ['b', 'complex_f64', count($x)],
            'result' => ['b', 'f64', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_tone_frequency_u`.
     * @param array $x
     * @param array $stdDev
     * @throws SpectralEstException when the library gives an error
     */
    public static function toneFrequencyU(array $x, array $stdDev): ToneResult {
        $r = Native::call('rm_spectralest_tone_frequency_u', 'rm_tonefrequencyuargs', [
            'x' => ['v', 'complex_f64', $x],
            'std_dev' => ['v', 'complex_f64', $stdDev],
            'work' => ['b', 'complex_f64', count($x)],
            'result' => ['b', 'toneresult_f64', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_naff`.
     * @param array $x
     * @param int $count
     * @throws SpectralEstException when the library gives an error
     */
    public static function naff(array $x, int $count): array {
        $r = Native::call('rm_spectralest_naff', 'rm_naffargs', [
            'x' => ['v', 'complex_f64', $x],
            'count' => ['s', $count],
            'out' => ['b', 'f64', $count],
            'work' => ['b', 'complex_f64', count($x)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_periodogram`.
     * @param array $x
     * @param float $rate
     * @param array $window
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function periodogram(
        array $x,
        float $rate,
        array $window,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_periodogram', 'rm_periodogramargs', [
            'x' => ['v', 'f64', $x],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', 3 * count($window)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_cross_spectrum`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function crossSpectrum(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_cross_spectrum', 'rm_crossargs', [
            'x' => ['v', 'f64', $x],
            'y' => ['v', 'f64', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'complex_f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_transfer_h1`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function transferH1(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_transfer_h1', 'rm_crossargs', [
            'x' => ['v', 'f64', $x],
            'y' => ['v', 'f64', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'complex_f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_transfer_h2`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function transferH2(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_transfer_h2', 'rm_crossargs', [
            'x' => ['v', 'f64', $x],
            'y' => ['v', 'f64', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'complex_f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_coherence`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function coherence(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_coherence', 'rm_coherenceargs', [
            'x' => ['v', 'f64', $x],
            'y' => ['v', 'f64', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f64', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'f64', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f64', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_cross_spectrum_scratch_len`.
     * @param int $n
     * @throws SpectralEstException when the library gives an error
     */
    public static function crossSpectrumScratchLen(int $n): int {
        $r = Native::call('rm_spectralest_cross_spectrum_scratch_len', 'rm_crossscratchlenargs', [
            'n' => ['s', $n],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_cosine_window_f32`.
     * @param Window $window
     * @param Symmetry $symmetry
     * @param int $length
     * @throws SpectralEstException when the library gives an error
     */
    public static function cosineWindowF32(
        Window $window,
        Symmetry $symmetry,
        int $length,
    ): array {
        $r = Native::call('rm_spectralest_cosine_window_f32', 'rm_cosinewindowargsf32', [
            'window' => ['s', $window->value],
            'symmetry' => ['s', $symmetry->value],
            'out' => ['b', 'f32', $length],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_polar_f32`.
     * @param Complex $value
     * @param ComplexVariance $variance
     * @throws SpectralEstException when the library gives an error
     */
    public static function polarF32(Complex $value, ComplexVariance $variance): Polar {
        $r = Native::call('rm_spectralest_polar_f32', 'rm_polarargsf32', [
            'value' => ['t', 'complex_f32', $value],
            'variance' => ['t', 'complexvariance_f32', $variance],
            'result' => ['b', 'polar_f32', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_kaiser_f32`.
     * @param float $beta
     * @param int $length
     * @throws SpectralEstException when the library gives an error
     */
    public static function kaiserF32(float $beta, int $length): array {
        $r = Native::call('rm_spectralest_kaiser_f32', 'rm_kaiserargsf32', [
            'beta' => ['s', $beta],
            'out' => ['b', 'f32', $length],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_coherent_gain_f32`.
     * @param array $window
     * @throws SpectralEstException when the library gives an error
     */
    public static function coherentGainF32(array $window): float {
        $r = Native::call('rm_spectralest_coherent_gain_f32', 'rm_coherentgainargsf32', [
            'window' => ['v', 'f32', $window],
            'result' => ['b', 'f32', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_noise_bandwidth_f32`.
     * @param array $window
     * @throws SpectralEstException when the library gives an error
     */
    public static function noiseBandwidthF32(array $window): float {
        $r = Native::call('rm_spectralest_noise_bandwidth_f32', 'rm_noisebandwidthargsf32', [
            'window' => ['v', 'f32', $window],
            'result' => ['b', 'f32', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_dpss_f32`.
     * @param float $halfBandwidth
     * @param int $count
     * @param int $length
     * @throws SpectralEstException when the library gives an error
     */
    public static function dpssF32(float $halfBandwidth, int $count, int $length): DpssResult {
        $r = Native::call('rm_spectralest_dpss_f32', 'rm_dpssargsf32', [
            'half_bandwidth' => ['s', $halfBandwidth],
            'count' => ['s', $count],
            'out' => ['b', 'f32', $count * $length],
            'ratios' => ['b', 'f32', $count],
            'work' => ['b', 'f64', 3 * $length],
        ]);
        return new DpssResult(
            out: Native::rows($r['out'], $length, intdiv(count($r['out']), $length)),
            ratios: $r['ratios'],
        );
    }

    /**
     * Call the C function `rm_spectralest_welch_f32`.
     * @param array $x
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function welchF32(
        array $x,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_welch_f32', 'rm_welchargsf32', [
            'x' => ['v', 'f32', $x],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'power' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', count($x) + 2 * count($window) + 6 * count($window)],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_welch_u_f32`.
     * @param array $x
     * @param array $stdDev
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function welchUF32(
        array $x,
        array $stdDev,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): WelchUResult {
        $r = Native::call('rm_spectralest_welch_u_f32', 'rm_welchuargsf32', [
            'x' => ['v', 'f32', $x],
            'std_dev' => ['v', 'f32', $stdDev],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'power' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'uncertainty_std_dev' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'bias' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'degrees_of_freedom' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', count($x) + 2 * count($window) + 6 * count($window)],
        ]);
        return new WelchUResult(
            power: $r['power'],
            uncertaintyStdDev: $r['uncertainty_std_dev'],
            bias: $r['bias'],
            degreesOfFreedom: $r['degrees_of_freedom'],
        );
    }

    /**
     * Call the C function `rm_spectralest_stft_f32`.
     * @param array $x
     * @param array $window
     * @param int $hop
     * @throws SpectralEstException when the library gives an error
     */
    public static function stftF32(array $x, array $window, int $hop): array {
        $r = Native::call('rm_spectralest_stft_f32', 'rm_stftargsf32', [
            'x' => ['v', 'f32', $x],
            'window' => ['v', 'f32', $window],
            'hop' => ['s', $hop],
            'out' => ['b', 'complex_f32', Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)],
            'scratch' => ['b', 'complex_f32', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return Native::rows($r['out'], intdiv(count($window), 2) + 1, $r['result'][0]);
    }

    /**
     * Call the C function `rm_spectralest_istft_f32`.
     * @param array $frames
     * @param array $window
     * @param int $hop
     * @throws SpectralEstException when the library gives an error
     */
    public static function istftF32(array $frames, array $window, int $hop): array {
        $r = Native::call('rm_spectralest_istft_f32', 'rm_istftargsf32', [
            'x' => ['v', 'complex_f32', Native::flatten($frames)],
            'window' => ['v', 'f32', $window],
            'hop' => ['s', $hop],
            'out' => ['b', 'f32', count($frames) > 0 ? (count($frames) - 1) * $hop + count($window) : 0],
            'scratch' => ['b', 'complex_f32', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return array_slice($r['out'], 0, $r['result'][0]);
    }

    /**
     * Call the C function `rm_spectralest_analytic_signal_f32`.
     * @param array $x
     * @throws SpectralEstException when the library gives an error
     */
    public static function analyticSignalF32(array $x): array {
        $r = Native::call('rm_spectralest_analytic_signal_f32', 'rm_analyticsignalargsf32', [
            'x' => ['v', 'f32', $x],
            'out' => ['b', 'complex_f32', count($x)],
            'scratch' => ['b', 'complex_f32', 2 * count($x)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_stft_u_f32`.
     * @param array $x
     * @param array $stdDev
     * @param array $window
     * @param int $hop
     * @throws SpectralEstException when the library gives an error
     */
    public static function stftUF32(
        array $x,
        array $stdDev,
        array $window,
        int $hop,
    ): StftUResult {
        $r = Native::call('rm_spectralest_stft_u_f32', 'rm_stftuargsf32', [
            'x' => ['v', 'f32', $x],
            'std_dev' => ['v', 'f32', $stdDev],
            'window' => ['v', 'f32', $window],
            'hop' => ['s', $hop],
            'out' => ['b', 'complex_f32', Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)],
            'variance' => ['b', 'complexvariance_f32', Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)],
            'scratch' => ['b', 'complex_f32', 2 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return new StftUResult(
            out: Native::rows($r['out'], intdiv(count($window), 2) + 1, $r['result'][0]),
            variance: Native::rows($r['variance'], intdiv(count($window), 2) + 1, $r['result'][0]),
        );
    }

    /**
     * Call the C function `rm_spectralest_analytic_signal_u_f32`.
     * @param array $x
     * @param array $stdDev
     * @throws SpectralEstException when the library gives an error
     */
    public static function analyticSignalUF32(array $x, array $stdDev): AnalyticSignalUResult {
        $r = Native::call('rm_spectralest_analytic_signal_u_f32', 'rm_analyticsignaluargsf32', [
            'x' => ['v', 'f32', $x],
            'std_dev' => ['v', 'f32', $stdDev],
            'out' => ['b', 'complex_f32', count($x)],
            'variance' => ['b', 'complexvariance_f32', count($x)],
            'scratch' => ['b', 'complex_f32', 3 * count($x)],
        ]);
        return new AnalyticSignalUResult(
            out: $r['out'],
            variance: $r['variance'],
        );
    }

    /**
     * Call the C function `rm_spectralest_multitaper_f32`.
     * @param array $x
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperF32(
        array $x,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
    ): array {
        $r = Native::call('rm_spectralest_multitaper_f32', 'rm_multitaperargsf32', [
            'x' => ['v', 'f32', $x],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'power' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_multitaper_adaptive_f32`.
     * @param array $x
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperAdaptiveF32(
        array $x,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
    ): array {
        $r = Native::call('rm_spectralest_multitaper_adaptive_f32', 'rm_multitaperadaptiveargsf32', [
            'x' => ['v', 'f32', $x],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'power' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_multitaper_f_test_f32`.
     * @param array $x
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperFTestF32(
        array $x,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
    ): array {
        $r = Native::call('rm_spectralest_multitaper_f_test_f32', 'rm_multitaperftestargsf32', [
            'x' => ['v', 'f32', $x],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'f' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return $r['f'];
    }

    /**
     * Call the C function `rm_spectralest_multitaper_u_f32`.
     * @param array $x
     * @param array $stdDev
     * @param float $rate
     * @param float $halfBandwidth
     * @param int $taperCount
     * @param Weighting $weighting
     * @throws SpectralEstException when the library gives an error
     */
    public static function multitaperUF32(
        array $x,
        array $stdDev,
        float $rate,
        float $halfBandwidth,
        int $taperCount,
        Weighting $weighting,
    ): MultitaperUResult {
        $r = Native::call('rm_spectralest_multitaper_u_f32', 'rm_multitaperuargsf32', [
            'x' => ['v', 'f32', $x],
            'std_dev' => ['v', 'f32', $stdDev],
            'rate' => ['s', $rate],
            'half_bandwidth' => ['s', $halfBandwidth],
            'taper_count' => ['s', $taperCount],
            'weighting' => ['s', $weighting->value],
            'power' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'uncertainty_std_dev' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'bias' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'degrees_of_freedom' => ['b', 'f32', intdiv(count($x), 2) + 1],
            'scratch' => ['b', 'f64', Native::taperScratch($taperCount, count($x))],
        ]);
        return new MultitaperUResult(
            power: $r['power'],
            uncertaintyStdDev: $r['uncertainty_std_dev'],
            bias: $r['bias'],
            degreesOfFreedom: $r['degrees_of_freedom'],
        );
    }

    /**
     * Call the C function `rm_spectralest_lomb_scargle_f32`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $frequencies
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function lombScargleF32(
        array $t,
        array $y,
        array $stdDev,
        array $frequencies,
        int $terms,
        bool $fitMean,
    ): array {
        $r = Native::call('rm_spectralest_lomb_scargle_f32', 'rm_lombscargleargsf32', [
            't' => ['v', 'f32', $t],
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'frequencies' => ['v', 'f32', $frequencies],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'power' => ['b', 'f32', count($frequencies)],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_fast_scratch_len_f32`.
     * @param int $count
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function fastScratchLenF32(
        int $count,
        int $terms,
        bool $fitMean,
    ): int {
        $r = Native::call('rm_spectralest_fast_scratch_len_f32', 'rm_fastscratchlenargsf32', [
            'count' => ['s', $count],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_lomb_scargle_fast_f32`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $frequencies
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function lombScargleFastF32(
        array $t,
        array $y,
        array $stdDev,
        array $frequencies,
        int $terms,
        bool $fitMean,
    ): array {
        $r = Native::call('rm_spectralest_lomb_scargle_fast_f32', 'rm_lombscarglefastargsf32', [
            't' => ['v', 'f32', $t],
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'frequencies' => ['v', 'f32', $frequencies],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'power' => ['b', 'f32', count($frequencies)],
            'scratch' => ['b', 'f64', self::fastScratchLenF32(count($frequencies), $terms, $fitMean)],
        ]);
        return $r['power'];
    }

    /**
     * Call the C function `rm_spectralest_lomb_scargle_u_f32`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $frequencies
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function lombScargleUF32(
        array $t,
        array $y,
        array $stdDev,
        array $frequencies,
        int $terms,
        bool $fitMean,
    ): LombScargleUResult {
        $r = Native::call('rm_spectralest_lomb_scargle_u_f32', 'rm_lombscargleuargsf32', [
            't' => ['v', 'f32', $t],
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'frequencies' => ['v', 'f32', $frequencies],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'power' => ['b', 'f32', count($frequencies)],
            'uncertainty_std_dev' => ['b', 'f32', count($frequencies)],
            'bias' => ['b', 'f32', count($frequencies)],
        ]);
        return new LombScargleUResult(
            power: $r['power'],
            uncertaintyStdDev: $r['uncertainty_std_dev'],
            bias: $r['bias'],
        );
    }

    /**
     * Call the C function `rm_spectralest_false_alarm_probability_f32`.
     * @param float $power
     * @param int $samples
     * @param int $terms
     * @param bool $fitMean
     * @throws SpectralEstException when the library gives an error
     */
    public static function falseAlarmProbabilityF32(
        float $power,
        int $samples,
        int $terms,
        bool $fitMean,
    ): float {
        $r = Native::call('rm_spectralest_false_alarm_probability_f32', 'rm_falsealarmprobabilityargsf32', [
            'power' => ['s', $power],
            'samples' => ['s', $samples],
            'terms' => ['s', $terms],
            'fit_mean' => ['s', $fitMean ? 1 : 0],
            'result' => ['b', 'f32', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_tone_frequency_f32`.
     * @param array $x
     * @throws SpectralEstException when the library gives an error
     */
    public static function toneFrequencyF32(array $x): float {
        $r = Native::call('rm_spectralest_tone_frequency_f32', 'rm_tonefrequencyargsf32', [
            'x' => ['v', 'complex_f32', $x],
            'work' => ['b', 'complex_f32', count($x)],
            'result' => ['b', 'f32', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_tone_frequency_u_f32`.
     * @param array $x
     * @param array $stdDev
     * @throws SpectralEstException when the library gives an error
     */
    public static function toneFrequencyUF32(array $x, array $stdDev): ToneResult {
        $r = Native::call('rm_spectralest_tone_frequency_u_f32', 'rm_tonefrequencyuargsf32', [
            'x' => ['v', 'complex_f32', $x],
            'std_dev' => ['v', 'complex_f32', $stdDev],
            'work' => ['b', 'complex_f32', count($x)],
            'result' => ['b', 'toneresult_f32', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_naff_f32`.
     * @param array $x
     * @param int $count
     * @throws SpectralEstException when the library gives an error
     */
    public static function naffF32(array $x, int $count): array {
        $r = Native::call('rm_spectralest_naff_f32', 'rm_naffargsf32', [
            'x' => ['v', 'complex_f32', $x],
            'count' => ['s', $count],
            'out' => ['b', 'f32', $count],
            'work' => ['b', 'complex_f32', count($x)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_periodogram_f32`.
     * @param array $x
     * @param float $rate
     * @param array $window
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function periodogramF32(
        array $x,
        float $rate,
        array $window,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_periodogram_f32', 'rm_periodogramargsf32', [
            'x' => ['v', 'f32', $x],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', 7 * count($window)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_cross_spectrum_f32`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function crossSpectrumF32(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_cross_spectrum_f32', 'rm_crossargsf32', [
            'x' => ['v', 'f32', $x],
            'y' => ['v', 'f32', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'complex_f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', 6 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_transfer_h1_f32`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function transferH1F32(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_transfer_h1_f32', 'rm_crossargsf32', [
            'x' => ['v', 'f32', $x],
            'y' => ['v', 'f32', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'complex_f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', 6 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_transfer_h2_f32`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function transferH2F32(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_transfer_h2_f32', 'rm_crossargsf32', [
            'x' => ['v', 'f32', $x],
            'y' => ['v', 'f32', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'complex_f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', 6 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_coherence_f32`.
     * @param array $x
     * @param array $y
     * @param float $rate
     * @param array $window
     * @param int $overlap
     * @param Detrend $detrend
     * @param Scaling $scaling
     * @throws SpectralEstException when the library gives an error
     */
    public static function coherenceF32(
        array $x,
        array $y,
        float $rate,
        array $window,
        int $overlap,
        Detrend $detrend,
        Scaling $scaling,
    ): array {
        $r = Native::call('rm_spectralest_coherence_f32', 'rm_coherenceargsf32', [
            'x' => ['v', 'f32', $x],
            'y' => ['v', 'f32', $y],
            'rate' => ['s', $rate],
            'window' => ['v', 'f32', $window],
            'overlap' => ['s', $overlap],
            'detrend' => ['s', $detrend->value],
            'scaling' => ['s', $scaling->value],
            'out' => ['b', 'f32', intdiv(count($window), 2) + 1],
            'scratch' => ['b', 'f32', 6 * count($window)],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_cross_spectrum_scratch_len_f32`.
     * @param int $n
     * @throws SpectralEstException when the library gives an error
     */
    public static function crossSpectrumScratchLenF32(int $n): int {
        $r = Native::call('rm_spectralest_cross_spectrum_scratch_len_f32', 'rm_crossscratchlenargsf32', [
            'n' => ['s', $n],
            'result' => ['b', 'usize', 1],
        ]);
        return $r['result'][0];
    }

    /**
     * Call the C function `rm_spectralest_excess_variance`.
     * @param array $y
     * @param array $stdDev
     * @throws SpectralEstException when the library gives an error
     */
    public static function excessVariance(array $y, array $stdDev): array {
        $r = Native::call('rm_spectralest_excess_variance', 'rm_excessvarianceargs', [
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'out' => ['b', 'f64', 8],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_structure_function`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $lagEdges
     * @param StructureEstimator $estimator
     * @throws SpectralEstException when the library gives an error
     */
    public static function structureFunction(
        array $t,
        array $y,
        array $stdDev,
        array $lagEdges,
        StructureEstimator $estimator,
    ): StructureFunctionResult {
        $r = Native::call('rm_spectralest_structure_function', 'rm_structurefunctionargs', [
            't' => ['v', 'f64', $t],
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'lag_edges' => ['v', 'f64', $lagEdges],
            'estimator' => ['s', $estimator->value],
            'squared' => ['b', 'f64', max(count($lagEdges) - 1, 0)],
            'pairs' => ['b', 'u64', max(count($lagEdges) - 1, 0)],
            'work' => ['b', 'f64', 3 * max(count($lagEdges) - 1, 0)],
        ]);
        return new StructureFunctionResult(
            squared: $r['squared'],
            pairs: $r['pairs'],
        );
    }

    /**
     * Call the C function `rm_spectralest_interpolated_cross_correlation`.
     * @param array $tA
     * @param array $a
     * @param array $tB
     * @param array $b
     * @param array $lags
     * @param Interpolate $mode
     * @param int $minPairs
     * @throws SpectralEstException when the library gives an error
     */
    public static function interpolatedCrossCorrelation(
        array $tA,
        array $a,
        array $tB,
        array $b,
        array $lags,
        Interpolate $mode,
        int $minPairs,
    ): InterpolatedCrossCorrelationResult {
        $r = Native::call('rm_spectralest_interpolated_cross_correlation', 'rm_interpolatedcorrelationargs', [
            't_a' => ['v', 'f64', $tA],
            'a' => ['v', 'f64', $a],
            't_b' => ['v', 'f64', $tB],
            'b' => ['v', 'f64', $b],
            'lags' => ['v', 'f64', $lags],
            'mode' => ['s', $mode->value],
            'min_pairs' => ['s', $minPairs],
            'correlation' => ['b', 'f64', count($lags)],
            'pairs' => ['b', 'usize', count($lags)],
        ]);
        return new InterpolatedCrossCorrelationResult(
            correlation: $r['correlation'],
            pairs: $r['pairs'],
        );
    }

    /**
     * Call the C function `rm_spectralest_discrete_correlation`.
     * @param array $tA
     * @param array $a
     * @param array $stdDevA
     * @param array $tB
     * @param array $b
     * @param array $stdDevB
     * @param array $lagEdges
     * @throws SpectralEstException when the library gives an error
     */
    public static function discreteCorrelation(
        array $tA,
        array $a,
        array $stdDevA,
        array $tB,
        array $b,
        array $stdDevB,
        array $lagEdges,
    ): DiscreteCorrelationResult {
        $r = Native::call('rm_spectralest_discrete_correlation', 'rm_discretecorrelationargs', [
            't_a' => ['v', 'f64', $tA],
            'a' => ['v', 'f64', $a],
            'std_dev_a' => ['v', 'f64', $stdDevA],
            't_b' => ['v', 'f64', $tB],
            'b' => ['v', 'f64', $b],
            'std_dev_b' => ['v', 'f64', $stdDevB],
            'lag_edges' => ['v', 'f64', $lagEdges],
            'correlation' => ['b', 'f64', max(count($lagEdges) - 1, 0)],
            'std_err' => ['b', 'f64', max(count($lagEdges) - 1, 0)],
            'pairs' => ['b', 'u64', max(count($lagEdges) - 1, 0)],
            'work' => ['b', 'f64', 2 * max(count($lagEdges) - 1, 0)],
        ]);
        return new DiscreteCorrelationResult(
            correlation: $r['correlation'],
            stdErr: $r['std_err'],
            pairs: $r['pairs'],
        );
    }

    /**
     * Call the C function `rm_spectralest_correlation_interval`.
     * @param float $r
     * @param int $pairs
     * @throws SpectralEstException when the library gives an error
     */
    public static function correlationInterval(float $r, int $pairs): array {
        $r = Native::call('rm_spectralest_correlation_interval', 'rm_correlationintervalargs', [
            'r' => ['s', $r],
            'pairs' => ['s', $pairs],
            'out' => ['b', 'f64', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_covariance`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwCovariance(float $x, float $stdDev, float $tau): float {
        $r = Native::call('rm_spectralest_drw_covariance', 'rm_drwmodelargs', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_structure_function`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwStructureFunction(
        float $x,
        float $stdDev,
        float $tau,
    ): float {
        $r = Native::call('rm_spectralest_drw_structure_function', 'rm_drwmodelargs', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_power`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwPower(float $x, float $stdDev, float $tau): float {
        $r = Native::call('rm_spectralest_drw_power', 'rm_drwmodelargs', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_covariance_u`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @param float $stdDevU
     * @param float $tauU
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwCovarianceU(
        float $x,
        float $stdDev,
        float $tau,
        float $stdDevU,
        float $tauU,
    ): array {
        $r = Native::call('rm_spectralest_drw_covariance_u', 'rm_drwmodeluargs', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'std_dev_u' => ['s', $stdDevU],
            'tau_u' => ['s', $tauU],
            'out' => ['b', 'f64', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_structure_function_u`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @param float $stdDevU
     * @param float $tauU
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwStructureFunctionU(
        float $x,
        float $stdDev,
        float $tau,
        float $stdDevU,
        float $tauU,
    ): array {
        $r = Native::call('rm_spectralest_drw_structure_function_u', 'rm_drwmodeluargs', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'std_dev_u' => ['s', $stdDevU],
            'tau_u' => ['s', $tauU],
            'out' => ['b', 'f64', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_power_u`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @param float $stdDevU
     * @param float $tauU
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwPowerU(
        float $x,
        float $stdDev,
        float $tau,
        float $stdDevU,
        float $tauU,
    ): array {
        $r = Native::call('rm_spectralest_drw_power_u', 'rm_drwmodeluargs', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'std_dev_u' => ['s', $stdDevU],
            'tau_u' => ['s', $tauU],
            'out' => ['b', 'f64', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_bending_power_law`.
     * @param float $frequency
     * @param float $amplitude
     * @param float $kneeFrequency
     * @param float $slopeLow
     * @param float $slopeHigh
     * @throws SpectralEstException when the library gives an error
     */
    public static function bendingPowerLaw(
        float $frequency,
        float $amplitude,
        float $kneeFrequency,
        float $slopeLow,
        float $slopeHigh,
    ): float {
        $r = Native::call('rm_spectralest_bending_power_law', 'rm_powerlawargs', [
            'frequency' => ['s', $frequency],
            'amplitude' => ['s', $amplitude],
            'knee_frequency' => ['s', $kneeFrequency],
            'slope_low' => ['s', $slopeLow],
            'slope_high' => ['s', $slopeHigh],
            'out' => ['b', 'f64', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_broken_power_law`.
     * @param float $frequency
     * @param float $amplitude
     * @param float $kneeFrequency
     * @param float $slopeLow
     * @param float $slopeHigh
     * @throws SpectralEstException when the library gives an error
     */
    public static function brokenPowerLaw(
        float $frequency,
        float $amplitude,
        float $kneeFrequency,
        float $slopeLow,
        float $slopeHigh,
    ): float {
        $r = Native::call('rm_spectralest_broken_power_law', 'rm_powerlawargs', [
            'frequency' => ['s', $frequency],
            'amplitude' => ['s', $amplitude],
            'knee_frequency' => ['s', $kneeFrequency],
            'slope_low' => ['s', $slopeLow],
            'slope_high' => ['s', $slopeHigh],
            'out' => ['b', 'f64', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_from_driving_amplitude`.
     * @param float $amplitude
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwFromDrivingAmplitude(float $amplitude, float $tau): array {
        $r = Native::call('rm_spectralest_drw_from_driving_amplitude', 'rm_drwwalkargs', [
            'amplitude' => ['s', $amplitude],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_from_sf_infinity`.
     * @param float $amplitude
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwFromSfInfinity(float $amplitude, float $tau): array {
        $r = Native::call('rm_spectralest_drw_from_sf_infinity', 'rm_drwwalkargs', [
            'amplitude' => ['s', $amplitude],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_log_likelihood`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param float $mean
     * @param float $walkStdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwLogLikelihood(
        array $t,
        array $y,
        array $stdDev,
        float $mean,
        float $walkStdDev,
        float $tau,
    ): float {
        $r = Native::call('rm_spectralest_drw_log_likelihood', 'rm_drwlikelihoodargs', [
            't' => ['v', 'f64', $t],
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'mean' => ['s', $mean],
            'walk_std_dev' => ['s', $walkStdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_fit_mean`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param float $walkStdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwFitMean(
        array $t,
        array $y,
        array $stdDev,
        float $walkStdDev,
        float $tau,
    ): array {
        $r = Native::call('rm_spectralest_drw_fit_mean', 'rm_drwfitmeanargs', [
            't' => ['v', 'f64', $t],
            'y' => ['v', 'f64', $y],
            'std_dev' => ['v', 'f64', $stdDev],
            'walk_std_dev' => ['s', $walkStdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f64', 3],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_simulate`.
     * @param array $t
     * @param array $stdDev
     * @param float $mean
     * @param float $walkStdDev
     * @param float $tau
     * @param int $seed
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwSimulate(
        array $t,
        array $stdDev,
        float $mean,
        float $walkStdDev,
        float $tau,
        int $seed,
    ): array {
        $r = Native::call('rm_spectralest_drw_simulate', 'rm_drwsimulateargs', [
            't' => ['v', 'f64', $t],
            'std_dev' => ['v', 'f64', $stdDev],
            'mean' => ['s', $mean],
            'walk_std_dev' => ['s', $walkStdDev],
            'tau' => ['s', $tau],
            'seed' => ['s', $seed],
            'out' => ['b', 'f64', count($t)],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_excess_variance_f32`.
     * @param array $y
     * @param array $stdDev
     * @throws SpectralEstException when the library gives an error
     */
    public static function excessVarianceF32(array $y, array $stdDev): array {
        $r = Native::call('rm_spectralest_excess_variance_f32', 'rm_excessvarianceargsf32', [
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'out' => ['b', 'f32', 8],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_structure_function_f32`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param array $lagEdges
     * @param StructureEstimator $estimator
     * @throws SpectralEstException when the library gives an error
     */
    public static function structureFunctionF32(
        array $t,
        array $y,
        array $stdDev,
        array $lagEdges,
        StructureEstimator $estimator,
    ): StructureFunctionResult {
        $r = Native::call('rm_spectralest_structure_function_f32', 'rm_structurefunctionargsf32', [
            't' => ['v', 'f32', $t],
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'lag_edges' => ['v', 'f32', $lagEdges],
            'estimator' => ['s', $estimator->value],
            'squared' => ['b', 'f32', max(count($lagEdges) - 1, 0)],
            'pairs' => ['b', 'u64', max(count($lagEdges) - 1, 0)],
            'work' => ['b', 'f64', 3 * max(count($lagEdges) - 1, 0)],
        ]);
        return new StructureFunctionResult(
            squared: $r['squared'],
            pairs: $r['pairs'],
        );
    }

    /**
     * Call the C function `rm_spectralest_interpolated_cross_correlation_f32`.
     * @param array $tA
     * @param array $a
     * @param array $tB
     * @param array $b
     * @param array $lags
     * @param Interpolate $mode
     * @param int $minPairs
     * @throws SpectralEstException when the library gives an error
     */
    public static function interpolatedCrossCorrelationF32(
        array $tA,
        array $a,
        array $tB,
        array $b,
        array $lags,
        Interpolate $mode,
        int $minPairs,
    ): InterpolatedCrossCorrelationResult {
        $r = Native::call('rm_spectralest_interpolated_cross_correlation_f32', 'rm_interpolatedcorrelationargsf32', [
            't_a' => ['v', 'f32', $tA],
            'a' => ['v', 'f32', $a],
            't_b' => ['v', 'f32', $tB],
            'b' => ['v', 'f32', $b],
            'lags' => ['v', 'f32', $lags],
            'mode' => ['s', $mode->value],
            'min_pairs' => ['s', $minPairs],
            'correlation' => ['b', 'f32', count($lags)],
            'pairs' => ['b', 'usize', count($lags)],
        ]);
        return new InterpolatedCrossCorrelationResult(
            correlation: $r['correlation'],
            pairs: $r['pairs'],
        );
    }

    /**
     * Call the C function `rm_spectralest_discrete_correlation_f32`.
     * @param array $tA
     * @param array $a
     * @param array $stdDevA
     * @param array $tB
     * @param array $b
     * @param array $stdDevB
     * @param array $lagEdges
     * @throws SpectralEstException when the library gives an error
     */
    public static function discreteCorrelationF32(
        array $tA,
        array $a,
        array $stdDevA,
        array $tB,
        array $b,
        array $stdDevB,
        array $lagEdges,
    ): DiscreteCorrelationResult {
        $r = Native::call('rm_spectralest_discrete_correlation_f32', 'rm_discretecorrelationargsf32', [
            't_a' => ['v', 'f32', $tA],
            'a' => ['v', 'f32', $a],
            'std_dev_a' => ['v', 'f32', $stdDevA],
            't_b' => ['v', 'f32', $tB],
            'b' => ['v', 'f32', $b],
            'std_dev_b' => ['v', 'f32', $stdDevB],
            'lag_edges' => ['v', 'f32', $lagEdges],
            'correlation' => ['b', 'f32', max(count($lagEdges) - 1, 0)],
            'std_err' => ['b', 'f32', max(count($lagEdges) - 1, 0)],
            'pairs' => ['b', 'u64', max(count($lagEdges) - 1, 0)],
            'work' => ['b', 'f64', 2 * max(count($lagEdges) - 1, 0)],
        ]);
        return new DiscreteCorrelationResult(
            correlation: $r['correlation'],
            stdErr: $r['std_err'],
            pairs: $r['pairs'],
        );
    }

    /**
     * Call the C function `rm_spectralest_correlation_interval_f32`.
     * @param float $r
     * @param int $pairs
     * @throws SpectralEstException when the library gives an error
     */
    public static function correlationIntervalF32(float $r, int $pairs): array {
        $r = Native::call('rm_spectralest_correlation_interval_f32', 'rm_correlationintervalargsf32', [
            'r' => ['s', $r],
            'pairs' => ['s', $pairs],
            'out' => ['b', 'f32', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_covariance_f32`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwCovarianceF32(float $x, float $stdDev, float $tau): float {
        $r = Native::call('rm_spectralest_drw_covariance_f32', 'rm_drwmodelargsf32', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_structure_function_f32`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwStructureFunctionF32(
        float $x,
        float $stdDev,
        float $tau,
    ): float {
        $r = Native::call('rm_spectralest_drw_structure_function_f32', 'rm_drwmodelargsf32', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_power_f32`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwPowerF32(float $x, float $stdDev, float $tau): float {
        $r = Native::call('rm_spectralest_drw_power_f32', 'rm_drwmodelargsf32', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_covariance_u_f32`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @param float $stdDevU
     * @param float $tauU
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwCovarianceUF32(
        float $x,
        float $stdDev,
        float $tau,
        float $stdDevU,
        float $tauU,
    ): array {
        $r = Native::call('rm_spectralest_drw_covariance_u_f32', 'rm_drwmodeluargsf32', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'std_dev_u' => ['s', $stdDevU],
            'tau_u' => ['s', $tauU],
            'out' => ['b', 'f32', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_structure_function_u_f32`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @param float $stdDevU
     * @param float $tauU
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwStructureFunctionUF32(
        float $x,
        float $stdDev,
        float $tau,
        float $stdDevU,
        float $tauU,
    ): array {
        $r = Native::call('rm_spectralest_drw_structure_function_u_f32', 'rm_drwmodeluargsf32', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'std_dev_u' => ['s', $stdDevU],
            'tau_u' => ['s', $tauU],
            'out' => ['b', 'f32', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_power_u_f32`.
     * @param float $x
     * @param float $stdDev
     * @param float $tau
     * @param float $stdDevU
     * @param float $tauU
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwPowerUF32(
        float $x,
        float $stdDev,
        float $tau,
        float $stdDevU,
        float $tauU,
    ): array {
        $r = Native::call('rm_spectralest_drw_power_u_f32', 'rm_drwmodeluargsf32', [
            'x' => ['s', $x],
            'std_dev' => ['s', $stdDev],
            'tau' => ['s', $tau],
            'std_dev_u' => ['s', $stdDevU],
            'tau_u' => ['s', $tauU],
            'out' => ['b', 'f32', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_bending_power_law_f32`.
     * @param float $frequency
     * @param float $amplitude
     * @param float $kneeFrequency
     * @param float $slopeLow
     * @param float $slopeHigh
     * @throws SpectralEstException when the library gives an error
     */
    public static function bendingPowerLawF32(
        float $frequency,
        float $amplitude,
        float $kneeFrequency,
        float $slopeLow,
        float $slopeHigh,
    ): float {
        $r = Native::call('rm_spectralest_bending_power_law_f32', 'rm_powerlawargsf32', [
            'frequency' => ['s', $frequency],
            'amplitude' => ['s', $amplitude],
            'knee_frequency' => ['s', $kneeFrequency],
            'slope_low' => ['s', $slopeLow],
            'slope_high' => ['s', $slopeHigh],
            'out' => ['b', 'f32', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_broken_power_law_f32`.
     * @param float $frequency
     * @param float $amplitude
     * @param float $kneeFrequency
     * @param float $slopeLow
     * @param float $slopeHigh
     * @throws SpectralEstException when the library gives an error
     */
    public static function brokenPowerLawF32(
        float $frequency,
        float $amplitude,
        float $kneeFrequency,
        float $slopeLow,
        float $slopeHigh,
    ): float {
        $r = Native::call('rm_spectralest_broken_power_law_f32', 'rm_powerlawargsf32', [
            'frequency' => ['s', $frequency],
            'amplitude' => ['s', $amplitude],
            'knee_frequency' => ['s', $kneeFrequency],
            'slope_low' => ['s', $slopeLow],
            'slope_high' => ['s', $slopeHigh],
            'out' => ['b', 'f32', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_from_driving_amplitude_f32`.
     * @param float $amplitude
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwFromDrivingAmplitudeF32(
        float $amplitude,
        float $tau,
    ): array {
        $r = Native::call('rm_spectralest_drw_from_driving_amplitude_f32', 'rm_drwwalkargsf32', [
            'amplitude' => ['s', $amplitude],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_from_sf_infinity_f32`.
     * @param float $amplitude
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwFromSfInfinityF32(float $amplitude, float $tau): array {
        $r = Native::call('rm_spectralest_drw_from_sf_infinity_f32', 'rm_drwwalkargsf32', [
            'amplitude' => ['s', $amplitude],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 2],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_log_likelihood_f32`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param float $mean
     * @param float $walkStdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwLogLikelihoodF32(
        array $t,
        array $y,
        array $stdDev,
        float $mean,
        float $walkStdDev,
        float $tau,
    ): float {
        $r = Native::call('rm_spectralest_drw_log_likelihood_f32', 'rm_drwlikelihoodargsf32', [
            't' => ['v', 'f32', $t],
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'mean' => ['s', $mean],
            'walk_std_dev' => ['s', $walkStdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 1],
        ]);
        return $r['out'][0];
    }

    /**
     * Call the C function `rm_spectralest_drw_fit_mean_f32`.
     * @param array $t
     * @param array $y
     * @param array $stdDev
     * @param float $walkStdDev
     * @param float $tau
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwFitMeanF32(
        array $t,
        array $y,
        array $stdDev,
        float $walkStdDev,
        float $tau,
    ): array {
        $r = Native::call('rm_spectralest_drw_fit_mean_f32', 'rm_drwfitmeanargsf32', [
            't' => ['v', 'f32', $t],
            'y' => ['v', 'f32', $y],
            'std_dev' => ['v', 'f32', $stdDev],
            'walk_std_dev' => ['s', $walkStdDev],
            'tau' => ['s', $tau],
            'out' => ['b', 'f32', 3],
        ]);
        return $r['out'];
    }

    /**
     * Call the C function `rm_spectralest_drw_simulate_f32`.
     * @param array $t
     * @param array $stdDev
     * @param float $mean
     * @param float $walkStdDev
     * @param float $tau
     * @param int $seed
     * @throws SpectralEstException when the library gives an error
     */
    public static function drwSimulateF32(
        array $t,
        array $stdDev,
        float $mean,
        float $walkStdDev,
        float $tau,
        int $seed,
    ): array {
        $r = Native::call('rm_spectralest_drw_simulate_f32', 'rm_drwsimulateargsf32', [
            't' => ['v', 'f32', $t],
            'std_dev' => ['v', 'f32', $stdDev],
            'mean' => ['s', $mean],
            'walk_std_dev' => ['s', $walkStdDev],
            'tau' => ['s', $tau],
            'seed' => ['s', $seed],
            'out' => ['b', 'f32', count($t)],
        ]);
        return $r['out'];
    }

    /**
     * Call one of the three streaming Welch functions: `rm_spectralest_welch_new`,
     * `rm_spectralest_welch_push` or `rm_spectralest_welch_finish`.
     * Use the class WelchStream: it holds the state between calls.
     *
     * @param string $op 'new', 'push' or 'finish'
     * @param array<string, mixed> $s the settings and buffers of the stream
     * @return array<string, mixed> the buffers after the call
     */
    public static function welchStreamCall(string $op, bool $single, array $s): array
    {
        $names = [
            'new' => 'welch_new',
            'push' => 'welch_push',
            'finish' => 'welch_finish',
        ];
        $fn = 'rm_spectralest_' . $names[$op] . ($single ? '_f32' : '');
        return Native::call($fn, $single ? 'rm_welchstreamargsf32' : 'rm_welchstreamargs', $s);
    }

}

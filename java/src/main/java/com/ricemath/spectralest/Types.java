package com.ricemath.spectralest;

/** The value types of the library. The names that end in F are the float forms. */
public final class Types {
    private Types() { }

    /** A window shape. */
    public enum Window {
        /** The rectangular value. */
        RECTANGULAR,
        /** The hann value. */
        HANN,
        /** The hamming value. */
        HAMMING,
        /** The blackman value. */
        BLACKMAN,
        /** The blackman harris value. */
        BLACKMAN_HARRIS,
        /** The flat top value. */
        FLAT_TOP
    }

    /** The symmetry of a window. */
    public enum Symmetry {
        /** The symmetric value. */
        SYMMETRIC,
        /** The periodic value. */
        PERIODIC
    }

    /** The detrend rule of a Welch segment. */
    public enum Detrend {
        /** The none value. */
        NONE,
        /** The constant value. */
        CONSTANT
    }

    /** The scaling of a Welch spectrum. */
    public enum Scaling {
        /** The density value. */
        DENSITY,
        /** The spectrum value. */
        SPECTRUM
    }

    /** The weighting of tapers in a multitaper spectrum. */
    public enum Weighting {
        /** The equal value. */
        EQUAL,
        /** The adaptive value. */
        ADAPTIVE
    }

    /**
     * A complex number.
     *
     * @param re the real part
     * @param im the imaginary part
     */
    public record Complex(double re, double im) { }

    /**
     * A complex number in float.
     *
     * @param re the real part
     * @param im the imaginary part
     */
    public record ComplexF(float re, float im) { }

    /**
     * The variance of a complex value.
     *
     * @param re the variance of the real part
     * @param im the variance of the imaginary part
     * @param covariance the covariance of the two parts
     */
    public record ComplexVariance(double re, double im, double covariance) { }

    /**
     * The variance of a complex value in float.
     *
     * @param re the variance of the real part
     * @param im the variance of the imaginary part
     * @param covariance the covariance of the two parts
     */
    public record ComplexVarianceF(float re, float im, float covariance) { }

    /**
     * An amplitude and a phase with their uncertainties.
     *
     * @param amplitude the amplitude
     * @param amplitudeStdDev the standard uncertainty of the amplitude
     * @param phase the phase in radians
     * @param phaseStdDev the standard uncertainty of the phase in radians
     */
    public record Polar(double amplitude, double amplitudeStdDev, double phase, double phaseStdDev) { }

    /**
     * An amplitude and a phase with their uncertainties, in float.
     *
     * @param amplitude the amplitude
     * @param amplitudeStdDev the standard uncertainty of the amplitude
     * @param phase the phase in radians
     * @param phaseStdDev the standard uncertainty of the phase in radians
     */
    public record PolarF(float amplitude, float amplitudeStdDev, float phase, float phaseStdDev) { }

    /**
     * A tone frequency with its uncertainty.
     *
     * @param frequency the frequency in cycles per sample
     * @param stdDev the standard uncertainty of the frequency
     */
    public record ToneResult(double frequency, double stdDev) { }

    /**
     * A tone frequency with its uncertainty, in float.
     *
     * @param frequency the frequency in cycles per sample
     * @param stdDev the standard uncertainty of the frequency
     */
    public record ToneResultF(float frequency, float stdDev) { }

    /**
     * A power spectrum with its uncertainty.
     *
     * @param power the power of each bin
     * @param stdDev the standard uncertainty of the power
     * @param bias the bias of the power
     * @param degreesOfFreedom the degrees of freedom of the power
     */
    public record PowerUncertainty(double[] power, double[] stdDev, double[] bias, double[] degreesOfFreedom) { }

    /**
     * A power spectrum with its uncertainty, in float.
     *
     * @param power the power of each bin
     * @param stdDev the standard uncertainty of the power
     * @param bias the bias of the power
     * @param degreesOfFreedom the degrees of freedom of the power
     */
    public record PowerUncertaintyF(float[] power, float[] stdDev, float[] bias, float[] degreesOfFreedom) { }

    /**
     * A Lomb-Scargle power with its uncertainty.
     *
     * @param power the power at each frequency
     * @param stdDev the standard uncertainty of the power
     * @param bias the bias of the power
     */
    public record LombScargleUncertainty(double[] power, double[] stdDev, double[] bias) { }

    /**
     * A Lomb-Scargle power with its uncertainty, in float.
     *
     * @param power the power at each frequency
     * @param stdDev the standard uncertainty of the power
     * @param bias the bias of the power
     */
    public record LombScargleUncertaintyF(float[] power, float[] stdDev, float[] bias) { }

    /**
     * The tapers of a DPSS set.
     *
     * @param tapers one array for each taper
     * @param ratios the energy ratio of each taper
     */
    public record Dpss(double[][] tapers, double[] ratios) { }

    /**
     * The tapers of a DPSS set, in float.
     *
     * @param tapers one array for each taper
     * @param ratios the energy ratio of each taper
     */
    public record DpssF(float[][] tapers, float[] ratios) { }

    /**
     * Fourier frames with their variances.
     *
     * @param values the frames
     * @param variance the variance of each value
     */
    public record StftUncertainty(Complex[][] values, ComplexVariance[][] variance) { }

    /**
     * Fourier frames with their variances, in float.
     *
     * @param values the frames
     * @param variance the variance of each value
     */
    public record StftUncertaintyF(ComplexF[][] values, ComplexVarianceF[][] variance) { }

    /**
     * An analytic signal with its variances.
     *
     * @param values the samples
     * @param variance the variance of each sample
     */
    public record AnalyticUncertainty(Complex[] values, ComplexVariance[] variance) { }

    /**
     * An analytic signal with its variances, in float.
     *
     * @param values the samples
     * @param variance the variance of each sample
     */
    public record AnalyticUncertaintyF(ComplexF[] values, ComplexVarianceF[] variance) { }

    /** The way that the structure function sums the pairs of a lag bin. */
    public enum StructureEstimator {
        /** The root mean square of the differences. */
        ROOT_MEAN_SQUARE,
        /** The mean of the absolute differences. */
        MEAN_ABSOLUTE
    }

    /** Which light curve is interpolated in the interpolated cross correlation. */
    public enum Interpolate {
        /** Interpolate the first curve. */
        FIRST,
        /** Interpolate the second curve. */
        SECOND,
        /** Interpolate both curves and take the mean of the two results. */
        BOTH
    }

    /**
     * The excess variance of a light curve. A value that is not defined is NaN.
     *
     * @param mean the mean of the samples
     * @param variance the sample variance
     * @param noiseVariance the mean of the squared errors
     * @param excessVariance the variance minus the noise variance
     * @param normalized the excess variance divided by the squared mean
     * @param normalizedStdErr the standard error of the normalized value
     * @param fractionalVariability the square root of the normalized value, NaN when it is not above 0
     * @param fractionalVariabilityStdErr the standard error of the fractional variability, NaN when not defined
     */
    public record ExcessVariance(double mean, double variance, double noiseVariance, double excessVariance,
            double normalized, double normalizedStdErr, double fractionalVariability,
            double fractionalVariabilityStdErr) { }

    /**
     * The squared structure function of each lag bin.
     *
     * @param squared the squared structure function of each bin, in the unit of y squared
     * @param pairs the number of pairs in each bin
     */
    public record StructureFunction(double[] squared, long[] pairs) { }

    /**
     * The correlation at each lag.
     *
     * @param correlation the correlation at each lag, from -1 to 1
     * @param pairs the number of pairs behind each value
     */
    public record InterpolatedCorrelation(double[] correlation, long[] pairs) { }

    /**
     * The discrete correlation function.
     *
     * @param correlation the correlation of each bin
     * @param stdErr the standard error of each value
     * @param pairs the number of pairs in each bin
     */
    public record DiscreteCorrelation(double[] correlation, double[] stdErr, long[] pairs) { }

    /**
     * The errors of a correlation coefficient.
     *
     * @param lowerError the lower error
     * @param upperError the upper error
     */
    public record CorrelationInterval(double lowerError, double upperError) { }

    /**
     * A value with its standard uncertainty.
     *
     * @param value the value
     * @param uncertainty the standard uncertainty of the value
     */
    public record ValueU(double value, double uncertainty) { }

    /**
     * A damped random walk.
     *
     * @param stdDev the long-term standard deviation
     * @param tau the damping time
     */
    public record Walk(double stdDev, double tau) { }

    /**
     * The best constant mean of a light curve for a walk.
     *
     * @param mean the mean
     * @param stdErr the standard error of the mean
     * @param logLikelihood the log-likelihood at the mean
     */
    public record DrwMean(double mean, double stdErr, double logLikelihood) { }
}

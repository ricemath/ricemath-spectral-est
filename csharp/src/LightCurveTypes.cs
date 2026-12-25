namespace RiceMath.SpectralEst;

/// <summary>The way to sum the pairs of a structure function.</summary>
public enum StructureEstimator : uint { RootMeanSquare = 0, MeanAbsolute = 1 }

/// <summary>Which light curve to interpolate in a cross correlation.</summary>
public enum Interpolate : uint { First = 0, Second = 1, Both = 2 }

/// <summary>The excess variance of a light curve. The fractional variability values are NaN when the excess variance is not above 0.</summary>
public readonly record struct ExcessVariance<T>(
    T Mean, T Variance, T NoiseVariance, T Excess, T Normalized, T NormalizedStdErr,
    T FractionalVariability, T FractionalVariabilityStdErr)
    where T : unmanaged;

/// <summary>The squared structure function of each lag bin and the pair count of each bin.</summary>
public readonly record struct StructureFunction<T>(T[] Squared, ulong[] Pairs)
    where T : unmanaged;

/// <summary>The interpolated cross correlation at each lag and the pair count of each lag.</summary>
public readonly record struct InterpolatedCorrelation<T>(T[] Correlation, ulong[] Pairs)
    where T : unmanaged;

/// <summary>The discrete correlation function of each lag bin, its standard error and the pair counts.</summary>
public readonly record struct DiscreteCorrelation<T>(T[] Correlation, T[] StdErr, ulong[] Pairs)
    where T : unmanaged;

/// <summary>The lower and upper error of a correlation coefficient.</summary>
public readonly record struct CorrelationInterval<T>(T LowerError, T UpperError)
    where T : unmanaged;

/// <summary>A value with its standard uncertainty.</summary>
public readonly record struct ValueU<T>(T Value, T Uncertainty)
    where T : unmanaged;

/// <summary>A damped random walk: the long-term standard deviation and the damping time.</summary>
public readonly record struct Walk<T>(T StdDev, T Tau)
    where T : unmanaged;

/// <summary>The best mean of a light curve for a damped random walk, its standard error and the log-likelihood.</summary>
public readonly record struct DrwMean<T>(T Mean, T StdErr, T LogLikelihood)
    where T : unmanaged;

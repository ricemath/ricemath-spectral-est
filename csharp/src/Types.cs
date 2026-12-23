using System;
using System.Runtime.InteropServices;

namespace RiceMath.SpectralEst;

/// <summary>Cosine window kinds.</summary>
public enum Window : uint { Rectangular = 0, Hann = 1, Hamming = 2, Blackman = 3, BlackmanHarris = 4, FlatTop = 5 }

/// <summary>Window symmetry.</summary>
public enum Symmetry : uint { Symmetric = 0, Periodic = 1 }

/// <summary>Segment detrending.</summary>
public enum Detrend : uint { None = 0, Constant = 1 }

/// <summary>Power scaling.</summary>
public enum Scaling : uint { Density = 0, Spectrum = 1 }

/// <summary>Taper weighting.</summary>
public enum Weighting : uint { Equal = 0, Adaptive = 1 }

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    InvalidInput = 1,
    Length = 2,
    Overflow = 3,
    NullPointer = 4,
    Internal = 5,
}

/// <summary>A failed call. It has the kind, the argument name and the reason of the C error detail.</summary>
public sealed class SpectralEstException : Exception
{
    /// <summary>Makes an error from its three fields.</summary>
    public SpectralEstException(ErrorKind kind, string argument, string reason)
        : base($"{kind}: {argument}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The name of the argument, or an empty text.</summary>
    public string Argument { get; }

    /// <summary>The reason, in plain words.</summary>
    public string Reason { get; }
}

/// <summary>A complex number (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex(double Re, double Im);

/// <summary>A complex number (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComplexF(float Re, float Im);

/// <summary>The variance of a complex value (double), in sample units squared.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComplexVariance(double Re, double Im, double Covariance);

/// <summary>The variance of a complex value (float), in sample units squared.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComplexVarianceF(float Re, float Im, float Covariance);

/// <summary>Amplitude and phase with standard uncertainties (double). The phase is in radians.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Polar(double Amplitude, double AmplitudeStdDev, double Phase, double PhaseStdDev);

/// <summary>Amplitude and phase with standard uncertainties (float). The phase is in radians.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PolarF(float Amplitude, float AmplitudeStdDev, float Phase, float PhaseStdDev);

/// <summary>A tone frequency and its standard uncertainty, in cycles per sample (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ToneResult(double Frequency, double StdDev);

/// <summary>A tone frequency and its standard uncertainty, in cycles per sample (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ToneResultF(float Frequency, float StdDev);

/// <summary>Discrete prolate spheroidal tapers (double): one row per taper, and the concentration ratios.</summary>
public readonly record struct DpssTapers(double[][] Tapers, double[] Ratios);

/// <summary>Discrete prolate spheroidal tapers (float): one row per taper, and the concentration ratios.</summary>
public readonly record struct DpssTapersF(float[][] Tapers, float[] Ratios);

/// <summary>Power with its standard uncertainty, noise bias and degrees of freedom (double).</summary>
public readonly record struct PowerUncertainty(double[] Power, double[] UncertaintyStdDev, double[] Bias, double[] DegreesOfFreedom);

/// <summary>Power with its standard uncertainty, noise bias and degrees of freedom (float).</summary>
public readonly record struct PowerUncertaintyF(float[] Power, float[] UncertaintyStdDev, float[] Bias, float[] DegreesOfFreedom);

/// <summary>Lomb-Scargle power with its standard uncertainty and bias (double).</summary>
public readonly record struct LombScargleUncertainty(double[] Power, double[] UncertaintyStdDev, double[] Bias);

/// <summary>Lomb-Scargle power with its standard uncertainty and bias (float).</summary>
public readonly record struct LombScargleUncertaintyF(float[] Power, float[] UncertaintyStdDev, float[] Bias);

/// <summary>Short-time Fourier frames with the variance of each value (double).</summary>
public readonly record struct StftUncertainty(Complex[][] Frames, ComplexVariance[][] Variances);

/// <summary>Short-time Fourier frames with the variance of each value (float).</summary>
public readonly record struct StftUncertaintyF(ComplexF[][] Frames, ComplexVarianceF[][] Variances);

/// <summary>Analytic samples with the variance of each sample (double).</summary>
public readonly record struct AnalyticUncertainty(Complex[] Signal, ComplexVariance[] Variance);

/// <summary>Analytic samples with the variance of each sample (float).</summary>
public readonly record struct AnalyticUncertaintyF(ComplexF[] Signal, ComplexVarianceF[] Variance);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct View<T>
    where T : unmanaged
{
    public T* Data;
    public nuint Len;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Buffer<T>
    where T : unmanaged
{
    public T* Data;
    public nuint Len;
    public T* Staging;
}

internal sealed class Out<T>
    where T : unmanaged
{
    public Out(T[] data, Buffer<T> native)
    {
        Data = data;
        Native = native;
    }

    public T[] Data { get; }

    public Buffer<T> Native { get; }
}

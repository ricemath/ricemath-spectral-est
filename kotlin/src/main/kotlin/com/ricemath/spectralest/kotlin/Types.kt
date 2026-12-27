// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.spectralest.kotlin

/** A window shape. */
typealias Window = com.ricemath.spectralest.Types.Window

/** The symmetry of a window. */
typealias Symmetry = com.ricemath.spectralest.Types.Symmetry

/** The detrend rule of a Welch segment. */
typealias Detrend = com.ricemath.spectralest.Types.Detrend

/** The scaling of a Welch spectrum. */
typealias Scaling = com.ricemath.spectralest.Types.Scaling

/** The weighting of tapers in a multitaper spectrum. */
typealias Weighting = com.ricemath.spectralest.Types.Weighting

/** A complex number. */
typealias Complex = com.ricemath.spectralest.Types.Complex

/** A complex number in float. */
typealias ComplexF = com.ricemath.spectralest.Types.ComplexF

/** The variance of a complex value. */
typealias ComplexVariance = com.ricemath.spectralest.Types.ComplexVariance

/** The variance of a complex value in float. */
typealias ComplexVarianceF = com.ricemath.spectralest.Types.ComplexVarianceF

/** An amplitude and a phase with their uncertainties. */
typealias Polar = com.ricemath.spectralest.Types.Polar

/** An amplitude and a phase with their uncertainties, in float. */
typealias PolarF = com.ricemath.spectralest.Types.PolarF

/** A tone frequency with its uncertainty. */
typealias ToneResult = com.ricemath.spectralest.Types.ToneResult

/** A tone frequency with its uncertainty, in float. */
typealias ToneResultF = com.ricemath.spectralest.Types.ToneResultF

/** A power spectrum with its uncertainty. */
typealias PowerUncertainty = com.ricemath.spectralest.Types.PowerUncertainty

/** A power spectrum with its uncertainty, in float. */
typealias PowerUncertaintyF = com.ricemath.spectralest.Types.PowerUncertaintyF

/** A Lomb-Scargle power with its uncertainty. */
typealias LombScargleUncertainty = com.ricemath.spectralest.Types.LombScargleUncertainty

/** A Lomb-Scargle power with its uncertainty, in float. */
typealias LombScargleUncertaintyF = com.ricemath.spectralest.Types.LombScargleUncertaintyF

/** The tapers of a DPSS set. */
typealias Dpss = com.ricemath.spectralest.Types.Dpss

/** The tapers of a DPSS set, in float. */
typealias DpssF = com.ricemath.spectralest.Types.DpssF

/** Fourier frames with their variances. */
typealias StftUncertainty = com.ricemath.spectralest.Types.StftUncertainty

/** Fourier frames with their variances, in float. */
typealias StftUncertaintyF = com.ricemath.spectralest.Types.StftUncertaintyF

/** An analytic signal with its variances. */
typealias AnalyticUncertainty = com.ricemath.spectralest.Types.AnalyticUncertainty

/** An analytic signal with its variances, in float. */
typealias AnalyticUncertaintyF = com.ricemath.spectralest.Types.AnalyticUncertaintyF

/** The way that the structure function sums the pairs of a lag bin. */
typealias StructureEstimator = com.ricemath.spectralest.Types.StructureEstimator

/** Which light curve is interpolated in the interpolated cross correlation. */
typealias Interpolate = com.ricemath.spectralest.Types.Interpolate

/** The excess variance of a light curve. A value that is not defined is NaN. */
typealias ExcessVariance = com.ricemath.spectralest.Types.ExcessVariance

/** The squared structure function of each lag bin. */
typealias StructureFunction = com.ricemath.spectralest.Types.StructureFunction

/** The correlation at each lag. */
typealias InterpolatedCorrelation = com.ricemath.spectralest.Types.InterpolatedCorrelation

/** The discrete correlation function. */
typealias DiscreteCorrelation = com.ricemath.spectralest.Types.DiscreteCorrelation

/** The errors of a correlation coefficient. */
typealias CorrelationInterval = com.ricemath.spectralest.Types.CorrelationInterval

/** A value with its standard uncertainty. */
typealias ValueU = com.ricemath.spectralest.Types.ValueU

/** A damped random walk. */
typealias Walk = com.ricemath.spectralest.Types.Walk

/** The best constant mean of a light curve for a walk. */
typealias DrwMean = com.ricemath.spectralest.Types.DrwMean

/** The error of a library call. It carries the error kind and the detail of the C library. */
typealias SpectralEstException = com.ricemath.spectralest.SpectralEstException

/** The kind of an error. */
typealias ErrorKind = com.ricemath.spectralest.SpectralEstException.Kind

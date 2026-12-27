<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** The cosine window kinds. */
enum Window: int
{
    case Rectangular = 0;
    case Hann = 1;
    case Hamming = 2;
    case Blackman = 3;
    case BlackmanHarris = 4;
    case FlatTop = 5;
}

/** Symmetric windows are for filter design. Periodic windows are for spectra. */
enum Symmetry: int
{
    case Symmetric = 0;
    case Periodic = 1;
}

/** What to remove from each segment before the transform. */
enum Detrend: int
{
    case None = 0;
    case Constant = 1;
}

/** The scale of a power spectrum: a density per rate unit, or the power in each bin. */
enum Scaling: int
{
    case Density = 0;
    case Spectrum = 1;
}

/** The taper weights of a multitaper spectrum. */
enum Weighting: int
{
    case Equal = 0;
    case Adaptive = 1;
}

/** The estimator of a structure function. */
enum StructureEstimator: int
{
    case RootMeanSquare = 0;
    case MeanAbsolute = 1;
}

/** The series to interpolate in an interpolated cross-correlation. */
enum Interpolate: int
{
    case First = 0;
    case Second = 1;
    case Both = 2;
}

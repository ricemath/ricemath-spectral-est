/// A complex number.
public struct Complex<T: Sendable & Equatable>: Sendable, Equatable {
    /// The real part.
    public var re: T
    /// The imaginary part.
    public var im: T

    /// Make a complex number from its two parts.
    public init(re: T, im: T) {
        self.re = re
        self.im = im
    }
}

/// The variance of a complex value: the variance of each part and their covariance.
public struct ComplexVariance<T: Sendable & Equatable>: Sendable, Equatable {
    /// The variance of the real part.
    public var re: T
    /// The variance of the imaginary part.
    public var im: T
    /// The covariance of the two parts.
    public var covariance: T

    /// Make a variance from its three numbers.
    public init(re: T, im: T, covariance: T) {
        self.re = re
        self.im = im
        self.covariance = covariance
    }
}

/// A complex value in polar form, with the standard deviation of each part.
public struct Polar<T: Sendable & Equatable>: Sendable, Equatable {
    /// The amplitude, in the unit of the sample.
    public var amplitude: T
    /// The standard deviation of the amplitude.
    public var amplitudeStdDev: T
    /// The phase, in radians.
    public var phase: T
    /// The standard deviation of the phase, in radians.
    public var phaseStdDev: T

    /// Make a polar value from its four numbers.
    public init(amplitude: T, amplitudeStdDev: T, phase: T, phaseStdDev: T) {
        self.amplitude = amplitude
        self.amplitudeStdDev = amplitudeStdDev
        self.phase = phase
        self.phaseStdDev = phaseStdDev
    }
}

/// A tone frequency with its standard deviation.
public struct ToneResult<T: Sendable & Equatable>: Sendable, Equatable {
    /// The frequency, in cycles per sample.
    public var frequency: T
    /// The standard deviation of the frequency.
    public var stdDev: T

    /// Make a tone result from its two numbers.
    public init(frequency: T, stdDev: T) {
        self.frequency = frequency
        self.stdDev = stdDev
    }
}

/// The shape of a cosine-family window.
public enum Window: UInt32, Sendable {
    case rectangular = 0, hann, hamming, blackman, blackmanHarris, flatTop
}

/// Symmetric or periodic window.
public enum Symmetry: UInt32, Sendable {
    case symmetric = 0, periodic
}

/// How to remove the trend of each segment.
public enum Detrend: UInt32, Sendable {
    case none = 0, constant
}

/// Power as density (unit squared per hertz) or as spectrum (unit squared).
public enum Scaling: UInt32, Sendable {
    case density = 0, spectrum
}

/// How a multitaper estimate weights its tapers.
public enum Weighting: UInt32, Sendable {
    case equal = 0, adaptive
}

/// How a structure function sums the pairs.
public enum StructureEstimator: UInt32, Sendable {
    case rootMeanSquare = 0, meanAbsolute
}

/// Which light curve an interpolated cross correlation interpolates.
public enum Interpolate: UInt32, Sendable {
    case first = 0, second, both
}

/// The kind of an error.
public enum ErrorKind: Int, Sendable {
    case invalidInput = 1, length, overflow, nullPointer, internalError
}

/// The error of a failed call: its kind, the name of the argument and the reason.
public struct SpectralEstError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the argument that caused it.
    public let argument: String
    /// The reason, in words.
    public let reason: String

    /// The error as one line of text.
    public var description: String { "\(kind) \(argument): \(reason)" }
}

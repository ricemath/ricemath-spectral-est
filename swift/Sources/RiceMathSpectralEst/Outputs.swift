// DO NOT EDIT: written by tools/gen_swift.py from the C header.

/// The outputs of `dpss`.
public struct DpssOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [T]
    /// The output `ratios`.
    public let ratios: [T]
}

/// The outputs of `welchU`.
public struct WelchUOutput<T: Sendable & Equatable>: Sendable {
    /// The output `power`.
    public let power: [T]
    /// The output `uncertainty_std_dev`.
    public let uncertaintyStdDev: [T]
    /// The output `bias`.
    public let bias: [T]
    /// The output `degrees_of_freedom`.
    public let degreesOfFreedom: [T]
}

/// The outputs of `stft`.
public struct StftOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [Complex<T>]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `istft`.
public struct IstftOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [T]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `stftU`.
public struct StftUOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [Complex<T>]
    /// The output `variance`.
    public let variance: [ComplexVariance<T>]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `analyticSignalU`.
public struct AnalyticSignalUOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [Complex<T>]
    /// The output `variance`.
    public let variance: [ComplexVariance<T>]
}

/// The outputs of `multitaperU`.
public struct MultitaperUOutput<T: Sendable & Equatable>: Sendable {
    /// The output `power`.
    public let power: [T]
    /// The output `uncertainty_std_dev`.
    public let uncertaintyStdDev: [T]
    /// The output `bias`.
    public let bias: [T]
    /// The output `degrees_of_freedom`.
    public let degreesOfFreedom: [T]
}

/// The outputs of `lombScargleU`.
public struct LombScargleUOutput<T: Sendable & Equatable>: Sendable {
    /// The output `power`.
    public let power: [T]
    /// The output `uncertainty_std_dev`.
    public let uncertaintyStdDev: [T]
    /// The output `bias`.
    public let bias: [T]
}

/// The outputs of `crossSpectrum`.
public struct CrossSpectrumOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [Complex<T>]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `transferH1`.
public struct TransferH1Output<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [Complex<T>]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `transferH2`.
public struct TransferH2Output<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [Complex<T>]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `coherence`.
public struct CoherenceOutput<T: Sendable & Equatable>: Sendable {
    /// The output `out`.
    public let out: [T]
    /// The output `result`.
    public let count: Int
}

/// The outputs of `structureFunction`.
public struct StructureFunctionOutput<T: Sendable & Equatable>: Sendable {
    /// The output `squared`.
    public let squared: [T]
    /// The output `pairs`.
    public let pairs: [UInt64]
}

/// The outputs of `interpolatedCrossCorrelation`.
public struct InterpolatedCrossCorrelationOutput<T: Sendable & Equatable>: Sendable {
    /// The output `correlation`.
    public let correlation: [T]
    /// The output `pairs`.
    public let pairs: [Int]
}

/// The outputs of `discreteCorrelation`.
public struct DiscreteCorrelationOutput<T: Sendable & Equatable>: Sendable {
    /// The output `correlation`.
    public let correlation: [T]
    /// The output `std_err`.
    public let stdErr: [T]
    /// The output `pairs`.
    public let pairs: [UInt64]
}

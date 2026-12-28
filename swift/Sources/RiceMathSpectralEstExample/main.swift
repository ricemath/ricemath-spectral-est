import Foundation
import RiceMathSpectralEst

// A sine wave of 1 Hz, sampled at 8 Hz, with an amplitude of 2 volts.
let rate = 8.0
let samples = (0..<64).map { 2.0 * sin(2.0 * Double.pi * 1.0 * Double($0) / rate) }

do {
    let window = try cosineWindow(window: .hann, symmetry: .periodic, length: 16)
    let power = try welch(x: samples, rate: rate, window: window, overlap: 8)
    let peak = power.indices.max { power[$0] < power[$1] }!
    print("bins: \(power.count)")
    print(String(format: "peak at %.2f Hz: %.3f V^2/Hz", Double(peak) * rate / 16.0, power[peak]))

    // A result with a standard deviation: each sample is known to 0.1 V.
    let result = try welchU(x: samples, stdDev: [0.1], rate: rate, window: window, overlap: 8)
    print(String(format: "power %.3f, standard deviation %.4f, bias %.4f, degrees of freedom %.1f",
        result.power[peak], result.uncertaintyStdDev[peak], result.bias[peak], result.degreesOfFreedom[peak]))

    // An error: the window is empty.
    _ = try welch(x: samples, rate: rate, window: [])
} catch let error as SpectralEstError {
    print("error: kind \(error.kind), argument \(error.argument), reason \(error.reason)")
} catch {
    print("unexpected error: \(error)")
}

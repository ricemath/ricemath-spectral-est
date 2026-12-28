import CRiceMathSpectralEst

/// An array that C can read and write, freed at the end of the call.
final class Storage<T> {
    let pointer: UnsafeMutablePointer<T>?
    let count: Int

    init(_ values: [T]) {
        count = values.count
        if count == 0 {
            pointer = nil
        } else {
            let memory = UnsafeMutablePointer<T>.allocate(capacity: count)
            memory.initialize(from: values, count: count)
            pointer = memory
        }
    }

    init(count: Int, zero: T) {
        self.count = count
        if count == 0 {
            pointer = nil
        } else {
            let memory = UnsafeMutablePointer<T>.allocate(capacity: count)
            memory.initialize(repeating: zero, count: count)
            pointer = memory
        }
    }

    var constant: UnsafePointer<T>? { pointer.map { UnsafePointer($0) } }

    var array: [T] {
        guard let pointer else { return [] }
        return Array(UnsafeBufferPointer(start: pointer, count: count))
    }

    deinit {
        if let pointer {
            pointer.deinitialize(count: count)
            pointer.deallocate()
        }
    }
}

/// A size that is never negative.
func size(_ value: Int) -> Int { Swift.max(0, value) }

/// The number of frames of a short-time Fourier transform.
func stftFrames(_ samples: Int, _ width: Int, _ hop: Int) -> Int {
    width > 0 && hop > 0 && samples >= width ? 1 + (samples - width) / hop : 0
}

/// Throw the error of a status that is not zero.
func check(_ status: Int32, _ detail: rm_detail) throws {
    if status == 0 { return }
    var copy = detail
    let argument = withUnsafeBytes(of: &copy.argument) {
        String(decoding: $0.prefix(while: { $0 != 0 }), as: UTF8.self)
    }
    let reason = withUnsafeBytes(of: &copy.reason) {
        String(decoding: $0.prefix(while: { $0 != 0 }), as: UTF8.self)
    }
    throw SpectralEstError(
        kind: ErrorKind(rawValue: Int(status)) ?? .internalError, argument: argument, reason: reason)
}

import Foundation
import RiceMathSpectralEst
import XCTest

struct Failure: Error, CustomStringConvertible {
    let description: String
}

/// The replay lines of the C library: "operation, tab, output name, tab, numbers".
enum Oracle {
    static let table: Result<[String: [Double]], Failure> = load()

    static func load() -> Result<[String: [Double]], Failure> {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_ORACLE"] else {
            return .failure(Failure(description: "the variable RICEMATH_ORACLE is not set"))
        }
        guard let text = try? String(contentsOfFile: path, encoding: .utf8) else {
            return .failure(Failure(description: "the replay file \(path) cannot be read"))
        }
        var found: [String: [Double]] = [:]
        for line in text.split(separator: "\n") {
            let part = line.split(separator: "\t", omittingEmptySubsequences: false)
            if part.count < 3 { continue }
            found["\(part[0])/\(part[1])"] = part[2].split(separator: ",").compactMap { Double($0) }
        }
        return found.isEmpty ? .failure(Failure(description: "the replay file has no line")) : .success(found)
    }
}

/// Count the compared outputs of the replay.
final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() {
        lock.lock()
        count += 1
        lock.unlock()
    }
    var value: Int {
        lock.lock()
        defer { lock.unlock() }
        return count
    }
}

let compared = Counter()

/// Compare one output with the line of the C library, at the tolerance of the Java test.
func check(_ op: String, _ name: String, single: Bool, _ got: [Double], line: UInt = #line) throws {
    let key = op + (single ? "_f32" : "") + "/" + name
    let table = try Oracle.table.get()
    guard let want = table[key] else {
        throw Failure(description: "no expected line for \(key)")
    }
    XCTAssertFalse(want.isEmpty, key, line: line)
    XCTAssertGreaterThanOrEqual(got.count, want.count, "\(key): too few numbers", line: line)
    let rel = single ? 2e-4 : 1e-9
    for (index, expected) in want.enumerated() where index < got.count {
        let tolerance = rel * max(1.0, abs(expected))
        XCTAssertLessThanOrEqual(abs(expected - got[index]), tolerance, "\(key)[\(index)]", line: line)
    }
    compared.add()
}

func both(_ op: String, _ name: String, _ double: [Double], _ float: [Float], line: UInt = #line) throws {
    try check(op, name, single: false, double, line: line)
    try check(op, name, single: true, float.map { Double($0) }, line: line)
}

func both(_ op: String, _ name: String, _ double: [Double], floats: [Double], line: UInt = #line) throws {
    try check(op, name, single: false, double, line: line)
    try check(op, name, single: true, floats, line: line)
}

func sample(_ name: String, _ i: Int) -> Double {
    let x = Double(i)
    switch name {
    case "window": return 1
    case "std_dev", "std_dev_a", "std_dev_b": return 0.1
    case "lags": return 0.5 * x
    case "lag_edges": return 2.0 * x
    case "t_a", "t_b", "t": return x + 0.01 * sin(x)
    case "frequencies": return 0.1 + 0.1 * x
    default: return sin(0.7 * x) + 0.1 * x
    }
}

func fill(_ name: String, _ n: Int) -> [Double] { (0..<n).map { sample(name, $0) } }
func narrow(_ a: [Double]) -> [Float] { a.map { Float($0) } }

func flat<T: BinaryFloatingPoint>(_ a: [Complex<T>]) -> [Double] {
    a.flatMap { [Double($0.re), Double($0.im)] }
}

func flatVar<T: BinaryFloatingPoint>(_ a: [ComplexVariance<T>]) -> [Double] {
    a.flatMap { [Double($0.re), Double($0.im), Double($0.covariance)] }
}

func tone(_ n: Int) -> [Complex<Double>] {
    (0..<n).map { Complex(re: cos(2 * Double.pi * 0.2 * Double($0)), im: sin(2 * Double.pi * 0.2 * Double($0))) }
}

func narrow(_ a: [Complex<Double>]) -> [Complex<Float>] {
    a.map { Complex(re: Float($0.re), im: Float($0.im)) }
}

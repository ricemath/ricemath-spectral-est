import Foundation
import RiceMathSpectralEst
import XCTest

private func repoRoot(_ file: String = #filePath) -> URL {
    URL(fileURLWithPath: file).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()
}

/// The names of the C functions that have no wrapper call and no line in the list.
func uncovered(names: [String], sources: String, listed: Set<String>) -> [String] {
    names.filter { !sources.contains("rm_spectralest_\($0)(") && !listed.contains("rm_spectralest_\($0)") }
}

/// Read the function names of the C header.
func headerNames(_ text: String) -> [String] {
    var names: [String] = []
    var rest = Substring(text)
    while let range = rest.range(of: "int32_t rm_spectralest_") {
        rest = rest[range.upperBound...]
        names.append(String(rest.prefix { $0.isLetter || $0.isNumber || $0 == "_" }))
    }
    return names
}

final class CoverageTests: XCTestCase {
    func read(_ path: String) throws -> String {
        try String(contentsOf: repoRoot().appendingPathComponent(path), encoding: .utf8)
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = headerNames(try read("capi/include/ricemath_spectral_est.h"))
        XCTAssertFalse(names.isEmpty, "the header has no function")
        let dir = repoRoot().appendingPathComponent("swift/Sources/RiceMathSpectralEst")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "the wrapper has no source file")
        let sources = try files.map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
        var listed = Set<String>()
        for line in try read("swift/not-in-this-package.tsv").split(separator: "\n") where !line.hasPrefix("#") {
            let part = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(part.count, 2, "a line of the list needs a function and a reason: \(line)")
            listed.insert(String(part[0]))
            print("no replay data and no wrapper call: \(part[0]): \(part.last ?? "")")
        }
        let missing = uncovered(names: names, sources: sources, listed: listed)
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in the list for: \(missing.joined(separator: ", "))")
    }

    func testAMissingFunctionIsNamed() {
        let missing = uncovered(names: ["welch", "brand_new_call"], sources: "rm_spectralest_welch(", listed: [])
        XCTAssertEqual(missing, ["brand_new_call"])
        XCTAssertEqual(uncovered(names: ["a"], sources: "", listed: ["rm_spectralest_a"]), [])
    }

    func testHeaderNamesAreFound() throws {
        let names = headerNames(try read("capi/include/ricemath_spectral_est.h"))
        XCTAssertTrue(names.contains("welch"))
        XCTAssertTrue(names.contains("welch_f32"))
    }
}

final class ErrorTests: XCTestCase {
    func testEmptyWindowThrowsWithDetail() {
        XCTAssertThrowsError(try welch(x: [1, 2, 3, 4] as [Double], rate: 1, window: [])) { error in
            guard let e = error as? SpectralEstError else { return XCTFail("wrong error type \(error)") }
            XCTAssertFalse(e.argument.isEmpty)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testOverlapTooLargeIsInvalidInput() {
        XCTAssertThrowsError(try welch(x: [1, 2, 3, 4] as [Double], rate: 1, window: [1, 1, 1, 1], overlap: 9)) { error in
            XCTAssertEqual((error as? SpectralEstError)?.kind, .invalidInput)
        }
    }

    func testDifferentLengthsAreALengthError() {
        XCTAssertThrowsError(try crossSpectrum(x: [1, 2, 3, 4] as [Double], y: [1, 2], rate: 1, window: [1, 1])) { error in
            XCTAssertEqual((error as? SpectralEstError)?.kind, .length)
        }
    }

    func testNegativeSeedNamesTheArgumentAndFloatErrorsWork() {
        XCTAssertThrowsError(try correlationInterval(r: 1.5, pairs: 10)) { error in
            XCTAssertEqual((error as? SpectralEstError)?.argument, "r")
        }
        XCTAssertThrowsError(try correlationInterval(r: Float(1.5), pairs: 10))
    }

    func testAGoodCallWorksAfterAnError() throws {
        XCTAssertThrowsError(try kaiser(beta: Double(-1), length: -1))
        XCTAssertEqual(try kaiser(beta: Double(0), length: 3).count, 3)
    }

    func testEmptyOutputIsALengthError() {
        XCTAssertThrowsError(try kaiser(beta: Double(1), length: 0)) { error in
            XCTAssertEqual((error as? SpectralEstError)?.kind, .length)
        }
    }
}

final class ThreadTests: XCTestCase {
    final class Box: @unchecked Sendable {
        private let lock = NSLock()
        private var failures: [String] = []
        func add(_ text: String) {
            lock.lock()
            failures.append(text)
            lock.unlock()
        }
        var all: [String] {
            lock.lock()
            defer { lock.unlock() }
            return failures
        }
    }

    func testFourThreadsGetTheSameResult() throws {
        let x = fill("x", 16)
        let window = fill("window", 8)
        let want = try welch(x: x, rate: 2, window: window, overlap: 4, detrend: .constant)
        let box = Box()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                do {
                    let got = try welch(x: x, rate: 2, window: window, overlap: 4, detrend: .constant)
                    if got != want { box.add("a different result in a thread") }
                } catch {
                    box.add("\(error)")
                }
            }
        }
        XCTAssertEqual(box.all, [])
    }
}

final class ReplayCountTests: XCTestCase {
    func testTheReplayFileIsReadable() throws {
        let table = try Oracle.table.get()
        XCTAssertGreaterThan(table.count, 50)
    }
}

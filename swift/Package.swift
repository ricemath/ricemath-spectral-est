// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathSpectralEst",
    products: [
        .library(name: "RiceMathSpectralEst", targets: ["RiceMathSpectralEst"]),
        .executable(name: "RiceMathSpectralEstExample", targets: ["RiceMathSpectralEstExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSpectralEst", path: "Sources/CRiceMathSpectralEst"),
        .target(name: "RiceMathSpectralEst", dependencies: ["CRiceMathSpectralEst"]),
        .executableTarget(name: "RiceMathSpectralEstExample", dependencies: ["RiceMathSpectralEst"]),
        .testTarget(
            name: "RiceMathSpectralEstTests",
            dependencies: ["RiceMathSpectralEst"],
            path: "tests/RiceMathSpectralEstTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)

// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathArchGeom",
    products: [
        .library(name: "RiceMathArchGeom", targets: ["RiceMathArchGeom"]),
        .executable(name: "RiceMathArchGeomExample", targets: ["RiceMathArchGeomExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathArchGeom", path: "Sources/CRiceMathArchGeom"),
        .target(name: "RiceMathArchGeom", dependencies: ["CRiceMathArchGeom"]),
        .executableTarget(
            name: "RiceMathArchGeomExample", dependencies: ["RiceMathArchGeom"]),
        .testTarget(
            name: "RiceMathArchGeomTests", dependencies: ["RiceMathArchGeom"],
            path: "tests/RiceMathArchGeomTests"),
    ],
    swiftLanguageModes: [.v6]
)

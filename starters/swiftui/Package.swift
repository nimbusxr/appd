// swift-tools-version: 5.9
import PackageDescription

// A SwiftUI library that draws the screens of an application on appd (see Sources/AppdUI/Design.swift).
let package = Package(
    name: "AppdUI",
    platforms: [.iOS(.v17)],
    products: [.library(name: "AppdUI", targets: ["AppdUI"]),
        // The question before a device signs something, and the piece that holds up a text as a QR code: for an app that draws the rest itself.
        .library(name: "AppdPieces", targets: ["AppdPieces"])],
    dependencies: [.package(name: "Appd", path: "../../sdk/swift")],
    targets: [.target(name: "AppdPieces", dependencies: ["Appd", .product(name: "AppdBlocks", package: "Appd")]),
        .target(name: "AppdUI", dependencies: ["Appd", "AppdPieces", .product(name: "AppdBlocks", package: "Appd")])]
)

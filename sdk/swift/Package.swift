// swift-tools-version: 5.9
import PackageDescription

// The appd SDK for iOS. An app that goes on without a connection names `AppdNode` as well, and links appd's edge host
// (`-lappd_edge`, built from ../../framework/edge for the platform). All others need neither.
// It is built for a Mac too, for its tests only: they need no simulator (`xcrun swift test`).
let package = Package(
    name: "Appd",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [.library(name: "Appd", targets: ["Appd"]), .library(name: "AppdNode", targets: ["AppdNode"]), .library(name: "AppdBlocks", targets: ["AppdBlocks"]),
        // Pieces that need something of the device, each by itself: an app without a camera has no word about one.
        .library(name: "AppdCamera", targets: ["AppdCamera"]), .library(name: "AppdMap", targets: ["AppdMap"]), .library(name: "AppdScene", targets: ["AppdScene"]),
    ],
    targets: [.target(name: "Appd"), .target(name: "AppdNode", dependencies: ["Appd"]), .target(name: "AppdBlocks", dependencies: ["Appd"]),
        .target(name: "AppdCamera", dependencies: ["AppdBlocks"]), .target(name: "AppdMap", dependencies: ["AppdBlocks"]), .target(name: "AppdScene", dependencies: ["AppdBlocks"]),
        .testTarget(name: "AppdTests", dependencies: ["Appd", "AppdBlocks", "AppdScene"])]
)

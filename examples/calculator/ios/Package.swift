// swift-tools-version: 5.9
import Foundation
import PackageDescription

// The calculator's app: SwiftUI and the appd SDK, and none of appd's own UI library. build.sh says where appd's edge
// host was built (APPD_EDGE) and with which iOS SDK (IOS_SDK), and makes the program an app.
let said = ProcessInfo.processInfo.environment, edge = said["APPD_EDGE"] ?? "", sdk = said["IOS_SDK"] ?? ""
let entitlements = sdk.contains("Simulator") ? ["-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements", "-Xlinker", "\(Context.packageDirectory)/Simulator.entitlements"] : []
let package = Package(
    name: "Calculator",
    platforms: [.iOS(.v17)],
    dependencies: [.package(name: "Appd", path: "../../../sdk/swift")],
    targets: [
        .executableTarget(
            name: "Calculator", dependencies: ["Appd", .product(name: "AppdNode", package: "Appd")], path: "Sources",
            // (What each is for is in examples/omnichannel/ios/Package.swift.)
            linkerSettings: [.unsafeFlags([
                "-L\(edge)", "-lappd_edge", "-Xclang-linker", "-isysroot", "-Xclang-linker", sdk,
            ] + entitlements)]
        ),
    ]
)

// swift-tools-version: 5.9
import Foundation
import PackageDescription

// build.sh says where appd's edge host was built (APPD_EDGE) and with which iOS SDK (IOS_SDK), and makes the program an app.
let said = ProcessInfo.processInfo.environment, edge = said["APPD_EDGE"] ?? "", sdk = said["IOS_SDK"] ?? ""
// The Keychain, where a node's key is, asks an app who it is. In the simulator the answer is in the program itself, as Xcode puts it there; on a phone
// it is in the signature.
let entitlements = sdk.contains("Simulator") ? ["-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements", "-Xlinker", "\(Context.packageDirectory)/Simulator.entitlements"] : []
let package = Package(
    name: "Library",
    platforms: [.iOS(.v17)],
    dependencies: [.package(name: "Appd", path: "../../../sdk/swift"), .package(name: "AppdUI", path: "../../../starters/swiftui")],
    targets: [
        .executableTarget(
            name: "Library",
            dependencies: ["AppdUI"] + ["AppdCamera", "AppdMap", "AppdNode", "AppdScene"].map { .product(name: $0, package: "Appd") },
            path: "Sources",
            linkerSettings: [.unsafeFlags(["-L\(edge)", "-lappd_edge", "-Xclang-linker", "-isysroot", "-Xclang-linker", sdk] + entitlements)]
        ),
    ]
)

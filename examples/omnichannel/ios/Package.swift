// swift-tools-version: 5.9
import Foundation
import PackageDescription

// Hartwell's app. Its two dependencies are what an app of anybody's would have: the appd SDK, and
// a library that draws. build.sh says where appd's edge host was built (APPD_EDGE) and with which
// iOS SDK (IOS_SDK), and makes the program an app.
let said = ProcessInfo.processInfo.environment, edge = said["APPD_EDGE"] ?? "", sdk = said["IOS_SDK"] ?? ""
// The Keychain, where a node's key is, asks an app who it is. In the simulator the answer is in the program itself, as Xcode puts
// it there; on a phone it is in the signature.
let entitlements = sdk.contains("Simulator") ? ["-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements", "-Xlinker", "\(Context.packageDirectory)/Simulator.entitlements"] : []
let package = Package(
    name: "Hartwell",
    platforms: [.iOS(.v17)],
    dependencies: [.package(name: "Appd", path: "../../../sdk/swift"), .package(name: "AppdUI", path: "../../../starters/swiftui")],
    targets: [
        .executableTarget(
            name: "Hartwell", dependencies: ["Appd", .product(name: "AppdNode", package: "Appd"), .product(name: "AppdCamera", package: "Appd"), "AppdUI"], path: "Sources",
            linkerSettings: [.unsafeFlags([
                "-L\(edge)", "-lappd_edge",
                // The linker writes down which SDK a program was built with, and iOS goes by it: one
                // built with an old SDK is drawn as on an older phone, and enlarged. The package
                // builder does not say it here.
                "-Xclang-linker", "-isysroot", "-Xclang-linker", sdk,
            ] + entitlements)]
        ),
    ]
)

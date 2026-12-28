// swift-tools-version: 6.0
import Foundation
import PackageDescription

// The node for iPhone and iPad, joined to an app that names `@nimbusxr/appd-react-native-node` as `../Package.swift` is. A package from npm has the
// library for iPhones and simulators; build.sh makes one for the simulator of this Mac.
let whole = FileManager.default.fileExists(atPath: "\(Context.packageDirectory)/ios/native/AppdEdge.xcframework")
let library: [LinkerSetting] = whole ? [] : [.unsafeFlags(["-L\(Context.packageDirectory)/ios/native"]), .linkedLibrary("appd_edge")]
let package = Package(
    name: "AppdReactNativeNode",
    platforms: [.iOS(.v17)],
    products: [.library(name: "AppdReactNativeNode", targets: ["AppdReactNativeNode"])],
    dependencies: [.package(name: "ReactNative", path: "../../../../xcframeworks"), .package(name: "React-GeneratedCode", path: "../../../ios")],
    targets: [
        .target(
            name: "AppdReactNativeNode",
            dependencies: [
                .product(name: "ReactHeaders", package: "ReactNative"), .product(name: "ReactNativeHeaders", package: "ReactNative"),
                .product(name: "ReactNativeDependenciesHeaders", package: "ReactNative"), .product(name: "ReactAppHeaders", package: "React-GeneratedCode"),
            ] + (whole ? [.target(name: "AppdEdge")] : []),
            path: "ios", exclude: ["native"], publicHeadersPath: ".",
            linkerSettings: library + [.linkedFramework("Security"), .linkedFramework("SystemConfiguration")]
        ),
    ] + (whole ? [.binaryTarget(name: "AppdEdge", path: "ios/native/AppdEdge.xcframework")] : []),
    cxxLanguageStandard: .cxx20
)

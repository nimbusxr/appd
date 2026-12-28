// swift-tools-version: 6.0
import PackageDescription

// The node for iPhone and iPad, joined to an app that names `@nimbusxr/appd-react-native-node` as `../Package.swift` is. The library is built by build.sh.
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
            ],
            path: "ios", exclude: ["native"], publicHeadersPath: ".",
            linkerSettings: [.unsafeFlags(["-L\(Context.packageDirectory)/ios/native"]), .linkedLibrary("appd_edge"), .linkedFramework("Security"), .linkedFramework("SystemConfiguration")]
        ),
    ],
    cxxLanguageStandard: .cxx20
)

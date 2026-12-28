// swift-tools-version: 6.0
import PackageDescription

// The map for iPhone and iPad, joined to an app that names `@nimbusxr/appd-react-native-map` as `../Package.swift` is.
let react: [Target.Dependency] = [
    .product(name: "ReactHeaders", package: "ReactNative"), .product(name: "ReactNativeHeaders", package: "ReactNative"),
    .product(name: "ReactNativeDependenciesHeaders", package: "ReactNative"), .product(name: "ReactAppHeaders", package: "React-GeneratedCode"),
]
let package = Package(
    name: "AppdReactNativeMap",
    platforms: [.iOS(.v17)],
    products: [.library(name: "AppdReactNativeMap", targets: ["AppdReactNativeMap"])],
    dependencies: [.package(name: "ReactNative", path: "../../../../xcframeworks"), .package(name: "React-GeneratedCode", path: "../../../ios")],
    targets: [
        // The map itself is that of the SDK for the iPhone.
        .target(name: "AppdMapView", path: "ios/view"),
        .target(
            name: "AppdReactNativeMap", dependencies: [.target(name: "AppdMapView")] + react, path: "ios", exclude: ["view"], publicHeadersPath: ".",
            // (What React Native's own library has in it depends on this, and so do its headers.)
            cxxSettings: [.define("NDEBUG", .when(configuration: .release)), .define("DEBUG", .when(configuration: .debug))]
        ),
    ],
    swiftLanguageModes: [.v5],
    cxxLanguageStandard: .cxx20
)

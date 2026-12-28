// swift-tools-version: 6.0
import PackageDescription

// The view in three dimensions for iPhone and iPad, joined to an app that names `@nimbusxr/appd-react-native-scene` as `../Package.swift` is.
let react: [Target.Dependency] = [
    .product(name: "ReactHeaders", package: "ReactNative"), .product(name: "ReactNativeHeaders", package: "ReactNative"),
    .product(name: "ReactNativeDependenciesHeaders", package: "ReactNative"), .product(name: "ReactAppHeaders", package: "React-GeneratedCode"),
]
let package = Package(
    name: "AppdReactNativeScene",
    platforms: [.iOS(.v17)],
    products: [.library(name: "AppdReactNativeScene", targets: ["AppdReactNativeScene"])],
    dependencies: [.package(name: "ReactNative", path: "../../../../xcframeworks"), .package(name: "React-GeneratedCode", path: "../../../ios")],
    targets: [
        // The view itself is that of the SDK for the iPhone.
        .target(name: "AppdSceneView", path: "ios/view"),
        .target(
            name: "AppdReactNativeScene", dependencies: [.target(name: "AppdSceneView")] + react, path: "ios", exclude: ["view"], publicHeadersPath: ".",
            // (What React Native's own library has in it depends on this, and so do its headers.)
            cxxSettings: [.define("NDEBUG", .when(configuration: .release)), .define("DEBUG", .when(configuration: .debug))]
        ),
    ],
    swiftLanguageModes: [.v5],
    cxxLanguageStandard: .cxx20
)

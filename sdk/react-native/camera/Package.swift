// swift-tools-version: 6.0
import PackageDescription

// The camera for iPhone and iPad, joined to an app that names `@nimbusxr/appd-react-native-camera` as `../Package.swift` is.
let react: [Target.Dependency] = [
    .product(name: "ReactHeaders", package: "ReactNative"), .product(name: "ReactNativeHeaders", package: "ReactNative"),
    .product(name: "ReactNativeDependenciesHeaders", package: "ReactNative"), .product(name: "ReactAppHeaders", package: "React-GeneratedCode"),
]
let package = Package(
    name: "AppdReactNativeCamera",
    platforms: [.iOS(.v17)],
    products: [.library(name: "AppdReactNativeCamera", targets: ["AppdReactNativeCamera"])],
    dependencies: [.package(name: "ReactNative", path: "../../../../xcframeworks"), .package(name: "React-GeneratedCode", path: "../../../ios")],
    targets: [
        // The camera itself is that of the SDK for the iPhone.
        .target(name: "AppdCameraView", path: "ios/view"),
        .target(
            name: "AppdReactNativeCamera", dependencies: [.target(name: "AppdCameraView")] + react, path: "ios", exclude: ["view"], publicHeadersPath: ".",
            // (What React Native's own library has in it depends on this, and so do its headers.)
            cxxSettings: [.define("NDEBUG", .when(configuration: .release)), .define("DEBUG", .when(configuration: .debug))]
        ),
    ],
    swiftLanguageModes: [.v5],
    cxxLanguageStandard: .cxx20
)

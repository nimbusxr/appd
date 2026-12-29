// swift-tools-version: 6.0
import PackageDescription

// What of this is not JavaScript, for iPhone and iPad. React Native's own script joins it to an app that names `@nimbusxr/appd-react-native`
// (`react-native spm`): the two packages are in the app's folder then, seen from where that script puts this one.
let package = Package(
    name: "AppdReactNative",
    platforms: [.iOS(.v17)],
    products: [.library(name: "AppdReactNative", targets: ["AppdReactNative"])],
    dependencies: [.package(name: "ReactNative", path: "../../../../xcframeworks"), .package(name: "React-GeneratedCode", path: "../../../ios")],
    targets: [
        .target(
            name: "AppdReactNative",
            dependencies: [
                .product(name: "ReactHeaders", package: "ReactNative"), .product(name: "ReactNativeHeaders", package: "ReactNative"),
                .product(name: "ReactNativeDependenciesHeaders", package: "ReactNative"), .product(name: "ReactAppHeaders", package: "React-GeneratedCode"),
            ],
            path: "ios", publicHeadersPath: ".",
            linkerSettings: [.linkedFramework("AuthenticationServices"), .linkedFramework("LocalAuthentication"), .linkedFramework("Security")]
        ),
    ],
    cxxLanguageStandard: .cxx20
)

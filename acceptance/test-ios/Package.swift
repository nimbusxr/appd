// swift-tools-version: 5.9
import Foundation
import PackageDescription

// build.sh says which SDK to link with (IOS_SDK), and where appd's edge host was built (APPD_EDGE).
let said = ProcessInfo.processInfo.environment, sdk = said["IOS_SDK"] ?? "", edge = said["APPD_EDGE"] ?? ""
func app(_ name: String, _ products: [Target.Dependency], _ more: [String] = []) -> Target {
    .executableTarget(name: name, dependencies: products, linkerSettings: [.unsafeFlags(["-Xclang-linker", "-isysroot", "-Xclang-linker", sdk] + more)])
}
/// One that carries the application. (The Keychain, where a node's key is, asks an app who it is: in the simulator the answer is in the program itself.)
let node = ["-L\(edge)", "-lappd_edge", "-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements", "-Xlinker", "\(Context.packageDirectory)/Starter.entitlements"]

let package = Package(
    name: "Tests",
    platforms: [.iOS(.v17)],
    dependencies: [.package(name: "Appd", path: "../../sdk/swift"), .package(name: "AppdUI", path: "../../starters/swiftui")],
    targets: [
        app("Plain", ["Appd", .product(name: "AppdBlocks", package: "Appd"), .product(name: "AppdScene", package: "Appd")]),
        app("Starter", ["AppdUI", .product(name: "AppdCamera", package: "Appd"), .product(name: "AppdNode", package: "Appd"), .product(name: "AppdScene", package: "Appd")], node),
    ]
)

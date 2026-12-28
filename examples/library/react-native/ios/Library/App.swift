import React
import React_RCTAppDelegate
import ReactAppDependencyProvider
import UIKit

/// All that is written in Swift: a window with the screens of index.js in it.
@main
final class App: UIResponder, UIApplicationDelegate {
    /// (React Native asks here for the window. There is none before the scene has one.)
    var window: UIWindow?

    func application(_ application: UIApplication, configurationForConnecting session: UISceneSession, options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let configuration = UISceneConfiguration(name: nil, sessionRole: session.role)
        configuration.delegateClass = Scene.self
        return configuration
    }
}

final class Scene: RCTDefaultReactNativeFactoryDelegate, UIWindowSceneDelegate {
    var window: UIWindow?
    private var factory: RCTReactNativeFactory?

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        dependencyProvider = RCTAppDependencyProvider()
        let factory = RCTReactNativeFactory(delegate: self), window = UIWindow(windowScene: scene)
        (self.factory, self.window) = (factory, window)
        factory.startReactNative(withModuleName: "library", in: window, connectionOptions: options)
    }

    /// A link that comes while the app is open, with the app's own scheme or of a domain that says its pages are this app's. (The one it was opened with
    /// is in `options`, above.)
    func scene(_ scene: UIScene, openURLContexts links: Set<UIOpenURLContext>) { RCTLinkingManager.scene(scene, openURLContexts: links) }
    func scene(_ scene: UIScene, continue activity: NSUserActivity) { RCTLinkingManager.scene(scene, continue: activity) }

    /// The JavaScript is in the app, as it is in a released one.
    override func bundleURL() -> URL? { Bundle.main.url(forResource: "main", withExtension: "jsbundle") }
}

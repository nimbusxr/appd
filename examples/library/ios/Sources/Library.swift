import AppdCamera
import AppdMap
import AppdNode
import AppdScene
import AppdUI
import SwiftUI

/// The library's app. What is on its screens the library's components say; its own are the camera, the map and the reading room, and that it goes on
/// with no connection. Where the library is, somebody types when it is opened first, or whoever starts it says (`-at <address>`).
@main struct Library: App {
    var body: some Scene {
        WindowGroup {
            AppdScreens(pieces: ["scanner": CameraScanner.self, "map": AppleMap.self, "scene": SolidScene.self], node: .linked)
        }
    }
}

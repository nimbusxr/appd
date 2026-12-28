import AppdCamera
import AppdNode
import AppdScene
import AppdUI
import SwiftUI

// An app that is all `AppdScreens` and nothing besides, but for two pieces, and goes on with no connection: `test-web/guests` is the same in a browser.

@main struct Starter: App {
    var body: some Scene { WindowGroup { AppdScreens(pieces: ["scanner": CameraScanner.self, "scene": SolidScene.self], node: .linked) } }
}

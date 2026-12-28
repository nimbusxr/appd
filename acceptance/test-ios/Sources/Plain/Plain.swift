import Appd
import AppdBlocks
import AppdScene
import SwiftUI

// An app with a place for what components draw in building blocks, and a line for what became of a press. It has one piece of its own, `scene`:
// `test-web/plain` is the same in a browser.

@main struct Plain: App {
    @State private var app = AppdApp()
    @State private var first: Place?
    @State private var path: [Place] = []

    var body: some Scene {
        WindowGroup {
            NavigationStack(path: $path) {
                Group { if let first { Drawn(app: app, place: first).id(first) } }
                    .navigationDestination(for: Place.self) { Drawn(app: app, place: $0) }
            }
            .onOpenURL { link in
                app.onGo = { path.append($0) }
                (first, path) = (app.open(link: link), [])
            }
        }
    }
}

private struct Drawn: View {
    let app: AppdApp, screen: Screen
    init(app: AppdApp, place: Place) { (self.app, screen) = (app, app.screen(place)) }

    var body: some View {
        ScrollView {
            BlockScreen(screen, pieces: ["scene": SolidScene.self])
            if let said = app.notice?.said { Text(said) }
        }
        .task { await screen.show() }
    }
}

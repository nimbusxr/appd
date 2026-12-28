import Appd
import AppdNode
import SwiftUI

/// The calculator. Which keys it has, what each does, what comes of it and what is remembered is a component's to say. The app
/// fetches it when it is opened for the first time, from where its Info.plist says (`CalculatorAt`: build.sh), and newer versions of it
/// later. It runs here, with a connection and without. Here is how all that looks, sounds and feels, and the words.
@main
struct CalculatorApp: App {
    @State private var app = AppdApp(alone: Bundle.main.object(forInfoDictionaryKey: "CalculatorAt") as? String ?? "", node: .linked)

    var body: some Scene { WindowGroup { CalculatorView(screen: app.screen(app.home)) } }
}

import Appd
import AppdCamera
import AppdNode
import AppdUI
import SwiftUI

/// Hartwell's app: the shop on a phone, the handheld a store's staff carry, the register on a
/// tablet. Which of them a device is, a link says (appd-screen://open?at=…). What is on its
/// screens, and where, the appd components say; here is what a price and a store's floor look
/// like, which AppdUI knows nothing of.
@main
struct Hartwell: App {
    @State private var app = {
        let app = AppdApp(node: .linked)
        app.visits = .window()
        return app
    }()
    @State private var places: [Place] = []

    var body: some Scene { WindowGroup { Page(app: app, places: $places, design: Self.design) } }

    private static var design: Design {
        var words = Words()
        words.away = "The store cannot be reached"
        words.answerBack = "Read their receipt"
        words.slip = "Receipt code"
        words.read = "Receipt kept"
        return Design(
            components: [
                "price": { AnyView(Cost(price: $0.it)) },
                "cards": { AnyView(Cards($0) { $0["price"].isNull ? nil : AnyView(Price(price: $0["price"])) }) },
                "map": { AnyView(StoreFloor(plan: $0.it)) },
            ],
            pieces: ["scanner": CameraScanner.self],
            spread: ["map"],
            icons: ["bag": "bag", "store": "storefront", "tag": "tag", "receipt": "doc.plaintext", "return": "arrow.uturn.backward", "truck": "box.truck"],
            words: words
        )
    }
}

/// What something costs: what it cost before struck through, when it is less now.
struct Price: View {
    let price: JSON
    var size: CGFloat = 15

    var body: some View {
        let was = price["was"].text
        HStack(alignment: .firstTextBaseline, spacing: 6) {
            if !was.isEmpty { Text(was).strikethrough().foregroundStyle(Look.faint).font(.system(size: size * 0.82)) }
            Text(price["now"].text).font(.system(size: size, weight: .semibold)).foregroundStyle(was.isEmpty ? Look.ink : Look.signal)
        }
        .monospacedDigit()
    }
}

/// The same on its own, with a note.
struct Cost: View {
    let price: JSON

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            Price(price: price, size: 26)
            if !price["note"].text.isEmpty { Text(price["note"].text).font(.footnote).foregroundStyle(Look.soft) }
        }
    }
}

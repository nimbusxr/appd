import Appd
import Foundation

// The three pieces the component sends (../../components/calculator/src/lib.rs), as Swift types.

struct Part: Equatable {
    let number: String?
    /// The number goes on after what is shown of it.
    let more: Bool
    let sign: String

    init(_ said: JSON) {
        number = said.has("number") ? said["number"].text : nil
        more = said["more"].isTrue
        sign = said["sign"].text
    }
}

struct Shown: Equatable {
    var typed: [Part] = []
    /// What the last result came from, while it is what is shown.
    var of: [Part] = []
    /// What comes of what is typed so far.
    var result: String?
    var exact = true
    var wrong: String?

    init() {}
    init(_ said: JSON) {
        typed = said["typed"].list.map(Part.init)
        of = said["of"].list.map(Part.init)
        result = said["result"].isNull ? nil : said["result"].text
        exact = said["exact"].isTrue
        wrong = said["wrong"].isNull ? nil : said["wrong"].text
    }
}

struct Key: Equatable, Identifiable {
    enum Kind: String { case digit, sign, edit, equals, more }
    let id: String
    let kind: Kind
    let action: JSON

    init(_ said: JSON) {
        id = said["key"].text
        kind = Kind(rawValue: said["kind"].text) ?? .sign
        action = said["action"]
    }
}

struct Entry: Equatable, Identifiable {
    let id: String
    let at: Date
    let typed: [Part]
    let result: String
    let exact: Bool
    let use: JSON
    let forget: JSON

    init(_ said: JSON) {
        id = said["id"].text
        at = Date(timeIntervalSince1970: (said["at"].number ?? 0) / 1000)
        typed = said["typed"].list.map(Part.init)
        result = said["result"].text
        exact = said["exact"].isTrue
        use = said["use"]
        forget = said["forget"]
    }
}

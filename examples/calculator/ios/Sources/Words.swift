import Foundation

// How a number and a sum are written and said where this phone is from. The component sends a number as "1234.5" and a
// sign as "÷"; the rest is here.

enum Words {
    static let point = Locale.current.decimalSeparator ?? "."

    /// "1234567.80" as it is written here, "1,234,567.80": digit by digit as it was typed, however long it is.
    static func number(_ said: String) -> String {
        let (number, power) = split(said, "e"), (whole, part) = split(number, ".")
        let minus = whole.hasPrefix("-"), digits = Decimal(string: String(whole.drop { $0 == "-" }))
        var out = (minus ? "−" : "") + (digits?.formatted(.number.grouping(.automatic).precision(.fractionLength(0))) ?? "")
        if let part { out += point + part.map(digit).joined() }
        if let power { out += " × 10" + power.map { raised[$0] ?? "" }.joined() }
        return out
    }
    /// A digit as it is written here: Arabic has others.
    static func digit(_ said: Character) -> String { said.wholeNumberValue.map { $0.formatted(.number.grouping(.never)) } ?? String(said) }

    static func sum(_ parts: [Part]) -> String {
        var out = ""
        for part in parts {
            if let number = part.number { out += Words.number(number) + (part.more ? "…" : "") }
            else if ["+", "−", "×", "÷"].contains(part.sign) { out += " \(part.sign) " }
            else { out += part.sign == "-" ? "−" : part.sign }
        }
        return out
    }

    static func aloud(_ parts: [Part]) -> String {
        parts.map { $0.number.map(Words.number) ?? aloud($0.sign) }.joined(separator: " ")
    }
    static func aloud(_ key: String) -> String {
        switch key {
        case "+": String(localized: "plus")
        case "−", "-": String(localized: "minus")
        case "×": String(localized: "times")
        case "÷": String(localized: "divided by")
        case "=": String(localized: "equals")
        case "%": String(localized: "percent")
        case "±": String(localized: "plus or minus")
        case ".": String(localized: "point")
        case "(": String(localized: "open bracket")
        case ")": String(localized: "close bracket")
        case "²": String(localized: "squared")
        case "³": String(localized: "cubed")
        case "⁻¹": String(localized: "one divided by it")
        case "C": String(localized: "clear")
        case "⌫": String(localized: "delete")
        default: key
        }
    }
    static func wrong(_ what: String) -> String {
        what == "zero" ? String(localized: "Can’t divide by zero") : String(localized: "Too long a number")
    }

    private static let raised: [Character: String] = ["-": "⁻", "0": "⁰", "1": "¹", "2": "²", "3": "³", "4": "⁴", "5": "⁵", "6": "⁶", "7": "⁷", "8": "⁸", "9": "⁹"]
    private static func split(_ text: String, _ at: Character) -> (String, String?) {
        let halves = text.split(separator: at, maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
        return (halves[0], halves.count > 1 ? halves[1] : nil)
    }
}

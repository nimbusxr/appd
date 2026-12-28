import AppIntents
import Appd
import Foundation

// Siri, and Shortcuts, use the shop's tools through two actions built into the app once
// (ADR 61): list the tools, and use one. What the tools are is the shell's to say, when they are
// asked for: a team that adds a tool adds it to Siri too, with no release of this app.

struct Refusal: Error, CustomLocalizedStringResourceConvertible {
    let words: String
    init(_ words: String) { self.words = words }
    var localizedStringResource: LocalizedStringResource { "\(words)" }
}

/// Asks, and says in the shop's words why not.
private func asked<T>(_ ask: () async throws -> T) async throws -> T {
    do { return try await ask() }
    catch Tools.Refused.nothingOpen { throw Refusal("Open the shop in the app first.") }
    catch Tools.Refused.said(let why) { throw Refusal(why.isEmpty ? "The shop could not be asked." : why) }
}

struct ListTools: AppIntent {
    static let title: LocalizedStringResource = "List the shop's tools"
    static let description = IntentDescription("Everything the shop can do for you: each tool's name, what it does, whether it changes something, and the input it takes, as JSON. Use a tool with \"Use one of the shop's tools\".")
    static let openAppWhenRun = false

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        .result(value: try await asked { try await Tools.list() }.text)
    }
}

struct UseTool: AppIntent {
    static let title: LocalizedStringResource = "Use one of the shop's tools"
    static let description = IntentDescription("Use a tool from the shop's list, by its name, with its input as a JSON object. A tool that changes something is confirmed with you first.")
    static let openAppWhenRun = false

    @Parameter(title: "Tool", description: "The tool's name, from the shop's list")
    var tool: String

    @Parameter(title: "Input", description: "The tool's input, as a JSON object", default: "{}")
    var input: String

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        let (kind, listed, _) = try await asked { try await Tools.list() }
        guard let found = listed["tools"].list.first(where: { $0["name"].text == tool }) else { throw Refusal("The shop has no tool called \(tool).") }
        if found["acts"].isTrue {
            let asking = IntentDialog(stringLiteral: found["description"].text)
            if #available(iOS 18.0, *) { try await requestConfirmation(actionName: .go, dialog: asking) }
            else { try await requestConfirmation(output: .result(dialog: asking), confirmationActionName: .go) }
        }
        return .result(value: try await asked { try await Tools.use(tool, input: input, of: kind) })
    }
}

struct ShopShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(intent: ListTools(), phrases: ["What can \(.applicationName) do for me"], shortTitle: "The shop's tools", systemImageName: "wrench.and.screwdriver")
    }
}

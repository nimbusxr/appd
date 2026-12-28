import Foundation
import Testing
@testable import Appd

/// What of an app goes into a phone's backup, and what comes of it on another phone. (The Keychain itself is only on a phone.)
@Suite("What a backup has") @MainActor struct SafeTests {
    private let desk = "http://host/library/main/desk"
    /// As whom the app asks for its screen.
    private func asks(_ phone: Phone) async -> String? {
        let had = phone.host.reads.count
        await phone.shows()
        return phone.host.reads.dropFirst(had).last?.session
    }
    private func signedIn(_ phone: Phone) async {
        let home = await phone.shows().screen
        _ = await home.action(Host.enter).press(["pin": "1234"]).value
    }

    @Test("whoever signs in stays signed in when the app is closed, and nothing of the session is among its settings")
    func signsIn() async {
        let phone = Phone()
        await signedIn(phone)
        phone.again()
        #expect(await asks(phone) == "ada" && phone.safe.all.values.map { String(decoding: $0, as: UTF8.self) } == ["ada"])
        #expect(!phone.settings.isEmpty && !"\(phone.settings)".contains("ada"))
        // They leave: it is gone from the safe as well.
        _ = await phone.app.screen(phone.app.home).action(Host.leave).press().value
        phone.again()
        #expect(await asks(phone) != "ada" && phone.safe.all.isEmpty)
    }

    @Test("a session that an earlier version had among the settings is taken over once, and removed there")
    func takenOver() async {
        let phone = Phone(had: ["session:\(desk)": "ada", "session:http://host/library/north/desk": "ben", "address": desk, "session:of the app's own": "mine"])
        #expect(await asks(phone) == "ada")
        #expect(phone.safe.all.count == 2 && !"\(phone.settings)".contains("ada") && !"\(phone.settings)".contains("ben"))
        #expect(phone.settings["session:of the app's own"] as? String == "mine" && phone.settings["address"] as? String == desk)
        phone.again()
        #expect(await asks(phone) == "ada")
    }

    @Test("a phone that was not unlocked since it started does not lose it: it is taken over the next time")
    func locked() async {
        let safe = Pocket()
        safe.open = false
        let phone = Phone(had: ["session:\(desk)": "ada"], safe: safe)
        #expect(await asks(phone) == "ada" && phone.settings["session:\(desk)"] as? String == "ada")
        safe.open = true
        phone.again()
        #expect(await asks(phone) == "ada" && safe.all.count == 1 && !"\(phone.settings)".contains("ada"))
    }

    @Test("on another phone nobody is signed in, and neither is anybody where the app was deleted and is installed again")
    func elsewhere() async {
        let phone = Phone()
        await signedIn(phone)
        // The settings go along, and the safe doesn't.
        #expect(await asks(Phone(had: phone.settings)) != "ada")
        // The safe stays, and the settings don't.
        #expect(!phone.safe.all.isEmpty)
        #expect(await asks(Phone(safe: phone.safe)) != "ada")
        #expect(phone.safe.all.isEmpty)
    }

    @Test("what a node has is in no backup, except where it has the only copy")
    func folders() throws {
        let support = FileManager.default.temporaryDirectory.appendingPathComponent("appd-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: support) }
        for _ in 1...2 {
            let (edge, alone) = (Node.folder(in: support, alone: false), Node.folder(in: support, alone: true))
            let left = { (at: URL) in try URL(fileURLWithPath: at.path).resourceValues(forKeys: [.isExcludedFromBackupKey]).isExcludedFromBackup }
            #expect(try edge != alone && left(edge) == true && left(alone) == false)
        }
    }
}

@testable import Appd
@testable import AppdBlocks
import Foundation
import Testing

// A press that the device signs instead of sending it, and what one device hands another.
@MainActor @Suite(.timeLimit(.minutes(1))) struct SignedTests {
    static let signs: JSON = ["agrees": "Strike out Ada in the guest book", "holds": "10m", "records": ["main/line/1"], "into": "code", "came": "slip"]
    static let strike = Host.button("Strike out", "POST", "struck", ["line": ["$value": "line"]], ["sign": signs])

    /// A phone that carries the application, with somebody who says this to every question.
    private func phone(_ says: @escaping @MainActor () async -> Bool = { true }) async -> (phone: Phone, home: Screen, asked: Asked) {
        let phone = Phone(node: true), (home, _) = await phone.shows(), asked = Asked()
        phone.app.agree = { asked.sentences.append($0); return await says() }
        return (phone, home, asked)
    }
    final class Asked { var sentences: [String] = [] }

    @Test("nothing is signed without a yes, and nothing without a way to ask")
    func no() async {
        let (phone, home, asked) = await phone { false }
        #expect(await home.action(Self.strike).press(["line": "Ada"]).value == .refused(.init(why: "agrees", status: 0)))
        #expect(asked.sentences == ["Strike out Ada in the guest book"] && phone.host.signed.isEmpty)
        phone.app.agree = nil
        #expect(await home.action(Self.strike).press(["line": "Ada"]).value.isDone == false)
        #expect(phone.app.notice?.what == .unasked && phone.host.signed.isEmpty)
    }

    @Test("a yes has the device sign exactly this request, in the screen's own scope, and nothing is sent")
    func yes() async {
        let (phone, home, _) = await phone(), panel = home.panels[0]
        guard case .done(let done) = await home.action(Self.strike).press(["line": "Ada"]).value else { return #expect(Bool(false)) }
        #expect(phone.host.signed == [["for": ["scope": "main", "method": "POST", "path": "/struck", "body": ["line": "Ada"]], "agrees": "Strike out Ada in the guest book", "holds": "10m", "records": ["main/line/1"]]])
        #expect(panel.signed == ["code": "APPD1:1"] && done.answer["code"].isNull && !phone.host.asked.contains { $0.path == "struck" })
        #expect(!home.action(Self.strike).underway, "there is nothing to catch up with")
    }

    @Test("what was asked is what is signed, whatever is chosen while somebody reads the question")
    func meanwhile() async {
        let answer = Promise<Bool>(), (phone, home, asked) = await phone { await answer.value }, panel = home.panels[0]
        panel.put("line", "Ada")
        let pressed = home.action(Self.strike).press()
        await until { !asked.sentences.isEmpty }
        panel.put("line", "Grace")
        answer.keep(true)
        #expect(await pressed.value.isDone)
        #expect(phone.host.signed[0]["for"]["body"] == ["line": "Ada"])
    }

    @Test("a yes of somebody who is not here any more signs nothing")
    func gone() async {
        let answer = Promise<Bool>(), (phone, home, asked) = await phone { await answer.value }
        let pressed = home.action(Self.strike).press(["line": "Ada"])
        await until { !asked.sentences.isEmpty }
        _ = await home.action(Host.enter).press(["pin": "1"]).value
        answer.keep(true)
        #expect(await pressed.value.isDone == false)
        #expect(phone.host.signed.isEmpty)
    }

    @Test("a device that cannot sign says why, for the field of that name")
    func cannot() async {
        let (phone, home, _) = await phone()
        phone.host.cannot = "Only a device that carries the application can do this"
        let outcome = await home.action(Self.strike).press(["line": "Ada"]).value
        #expect(outcome.fields == ["code": "Only a device that carries the application can do this"] && home.panels[0].signed.isEmpty)
    }

    @Test("no request takes along what was signed, and nobody changes it")
    func alone() async {
        let (phone, home, _) = await phone(), panel = home.panels[0], stage = Stage()
        panel.put("code", "before")
        _ = await home.action(Self.strike).press(["line": "Ada"]).value
        let tells = Host.button("Tell", "POST", "letters", ["own": ["$value": "code"], "same": ["$value": "signing/code"], "letter": "A"])
        _ = await home.action(tells).press().value
        #expect(phone.host.changes.last { $0.path == "letters" }?.body == ["own": .null, "same": .null, "letter": "A"])
        // The same where blocks draw it: it is there to be shown, and is handed over with nothing.
        _ = stage.take([["input": ["name": "code", "value": "first"]]], panel, nil, [:])
        stage.entries.stand(panel.signed)
        #expect(stage.entries.value("code") == "APPD1:1" && stage.entries.known("code") == nil)
        stage.entries.put("code", "another", in: panel)
        #expect(stage.entries.value("code") == "APPD1:1")
        stage.entries.stand([:])
        #expect(stage.entries.value("code") == "another" && stage.entries.known("code") == "another")
    }

    @Test("it is gone when its time is over")
    func over() async {
        let (phone, home, _) = await phone(), panel = home.panels[0]
        phone.host.holds = 300
        _ = await home.action(Self.strike).press(["line": "Ada"]).value
        #expect(panel.signed == ["code": "APPD1:1"])
        await until { panel.signed.isEmpty }
        #expect(panel.signed.isEmpty)
    }

    @Test("what the other device said to it stands where the component wants it, and after the app was opened again")
    func answered() async {
        let (phone, home, _) = await phone(), panel = home.panels[0]
        _ = await home.action(Self.strike).press(["line": "Ada"]).value
        phone.host.answers("1", "Ada is struck out")
        #expect(panel.takes("APPD1:SLIP"))
        await until { phone.app.notice?.what == .read }
        #expect(panel.signed == ["slip": "Ada is struck out"] && phone.app.slips == 1)
        // (Signed once more, and not answered: what was said to the first still holds.)
        _ = await home.action(Self.strike).press(["line": "Ada"]).value
        phone.again()
        let (again, _) = await phone.shows(), next = again.panels[0]
        next.put("line", "Ada")
        _ = again.action(Self.strike)
        await until { !next.signed.isEmpty }
        #expect(next.signed == ["slip": "Ada is struck out"])
    }

    @Test("what another device handed over goes to this one, and never to a component")
    func read() async {
        let (phone, home, _) = await phone(), panel = home.panels[0]
        var went: [Place] = []
        phone.app.onGo = { went.append($0) }
        #expect(!panel.takes("30001000034427"))
        #expect(await home.action(Host.find).press(["word": "  APPD1:THEIRS"]).value.isDone)
        #expect(phone.host.looks.isEmpty && phone.host.asked.last?.body == ["code": "APPD1:THEIRS"] && went == [Place("shown/7")])
    }

    @Test("the sentence is asked of this device alone, and is there when it is known")
    func sentence() async {
        let (phone, home, _) = await phone(), panel = home.panels[0]
        #expect(panel.handed("7") == Handed())
        await until { panel.handed("7").agrees != nil }
        #expect(panel.handed("7") == Handed(agrees: "Strike out Ada in the guest book", slip: nil))
        phone.host.did = true
        await home.refresh()
        await until { panel.handed("7").slip != nil }
        #expect(panel.handed("7").slip == "APPD1:DONE")
    }
}

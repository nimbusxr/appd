@testable import Appd
import Foundation
import Testing

// A press that takes somebody to an address outside, and what they come back with.
@MainActor @Suite(.timeLimit(.minutes(1))) struct VisitTests {
    static let cases = JSON(data: try! Data(contentsOf: URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/visits.json")))
    static let paper = Host.button("Sign the paper", "POST", "papers", ["line": ["$value": "line"], "came": ["$value": "came"]], ["go": "line/{n}", "visit": ["to": "https://sign.example/start?return={back}", "came": "came"]])
    static let fee = Host.button("Pay the fee", "POST", "fees", ["came": ["$value": "came"]], ["done": "Paid", "visit": ["to": "{address}", "came": "came"]])
    static let pass = Host.button("Show a pass", "POST", "enter", ["came": ["$value": "came"]], ["session": "token", "visit": ["to": "https://pass.example/", "came": "came"]])

    /// Where somebody was led, and to which address they come back from there: none where they close it.
    final class Out { var went: [String] = [], comes: () async -> String? = { nil } }
    private func phone(node: Bool = false, _ comes: @escaping () async -> String? = { "library:/back?paid=yes" }) async -> (phone: Phone, home: Screen, out: Out) {
        let phone = Phone(node: node), (home, _) = await phone.shows(), out = Out()
        out.comes = comes
        phone.app.visits = Visits(back: "library:/back") { out.went.append($0.absoluteString); return await out.comes() }
        return (phone, home, out)
    }
    private let back: JSON = ["at": "library:/back", "said": ["paid": "yes"]]

    @Test("where it leads: the cases that all SDKs share")
    func leads() {
        #expect(Self.cases["leads"].list.count > 20)
        for one in Self.cases["leads"].list {
            let visit = Visit(["to": one["to"], "came": "came"])!, leads = visit.leads(back: one["back"].text, answer: one["answer"]), name = one["name"].text
            #expect(visit.asksFirst == one["asks"].isTrue, "\(name)")
            switch leads {
            // (Swift writes a "{" in an address as a browser sends it.)
            case .to(let url): #expect(url == URL(string: one["is"].text), "\(name)")
            case .nowhere: #expect(one["is"].isNull, "\(name)")
            case .no: #expect(one["is"] == "no", "\(name)")
            }
        }
    }

    @Test("what they came back with: the cases that all SDKs share")
    func brought() {
        for one in Self.cases["came"].list { #expect((Visit.brought(by: one["address"].text, back: one["back"].text) ?? .null) == one["is"], "\(one["name"].text)") }
    }

    @Test("the address is known: nobody is asked for anything before they leave, and it is sent once they are back")
    func known() async {
        let answer = Promise<String?>(), (phone, home, out) = await phone { await answer.value }, before = phone.host.asked.count
        var went: [Place] = []
        phone.app.onGo = { went.append($0) }
        let pressed = home.action(Self.paper).press(["line": "Ada"])
        await until { !out.went.isEmpty }
        #expect(out.went == ["https://sign.example/start?return=library%3A%2Fback"] && phone.host.asked.count == before && home.action(Self.paper).sending)
        // Pressed again meanwhile it is still that one.
        _ = home.action(Self.paper).press(["line": "Ada"])
        answer.keep("library:/back?paid=yes")
        #expect(await pressed.value.isDone)
        #expect(phone.host.changes.map(\.body) == [["line": "Ada", "came": back]] && went == [Place("line/7")] && out.went.count == 1)
    }

    @Test("only the answer has the address: one press asks for it, takes them there and is sent once more")
    func asked() async {
        let (phone, home, out) = await phone()
        phone.host.fee = "https://pay.example/c/7"
        guard case .done(let done) = await home.action(Self.fee).press().value else { return #expect(Bool(false)) }
        #expect(done.said == "Paid" && out.went == ["https://pay.example/c/7"])
        let sent = phone.host.changes
        #expect(sent.map(\.body) == [["came": ["at": "library:/back"]], ["came": back]] && sent[0].key != sent[1].key)
        #expect(sent[0].then == nil && sent[1].then != nil, "the screen comes with the last answer")
    }

    @Test("whoever is outside waits for nothing here: three seconds count until they leave, and anew once they are back")
    func patience() async {
        let answer = Promise<String?>(), (phone, home, out) = await phone { await answer.value }, waits = { phone.app.notice?.what == .waiting }
        (phone.host.fee, phone.host.held) = ("https://pay.example/c/7", ["fees"])
        let pressed = home.action(Self.fee).press()
        await until { phone.clock.asked == 1 }
        await phone.clock.passes(3.1)
        #expect(waits(), "nobody says where to yet")
        phone.host.held = []
        await until { !out.went.isEmpty }
        #expect(!waits())
        await phone.clock.passes(60)
        #expect(!waits())
        phone.host.held = ["fees"]
        answer.keep("library:/back?paid=yes")
        await until { phone.clock.asked == 2 && phone.host.changes.count == 2 }
        await phone.clock.passes(2.9)
        #expect(!waits())
        await phone.clock.passes(0.2)
        #expect(waits())
        phone.host.held = []
        #expect(await pressed.value.isDone && phone.app.notice?.what == .done)
    }

    @Test("an answer without an address: there was nothing to do outside, and it is done")
    func nowhere() async {
        let (phone, home, out) = await phone()
        #expect(await home.action(Self.fee).press().value.isDone)
        #expect(out.went.isEmpty && phone.host.changes.count == 1)
    }

    @Test("they closed it: nothing was pressed, nothing is said, and the button is as it was")
    func closed() async {
        let (phone, home, out) = await phone { nil }
        #expect(await home.action(Self.paper).press(["line": "Ada"]).value == .refused(.init(why: "visit", status: 0)))
        #expect(out.went.count == 1 && phone.host.changes.isEmpty && phone.app.notice == nil && !home.action(Self.paper).underway)
    }

    @Test("whoever is somebody else by the time they are back has pressed nothing")
    func gone() async {
        let answer = Promise<String?>(), (phone, home, out) = await phone { await answer.value }
        let pressed = home.action(Self.paper).press(["line": "Ada"])
        await until { !out.went.isEmpty }
        _ = await home.action(Host.enter).press(["pin": "1"]).value
        answer.keep("library:/back?paid=yes")
        #expect(await pressed.value.isDone == false)
        #expect(phone.host.changes.map(\.path) == ["enter"])
    }

    @Test("who they are from then on may be what they came back with")
    func session() async {
        let (phone, home, _) = await phone()
        #expect(await home.action(Self.pass).press().value.isDone)
        #expect(phone.host.changes.map(\.body) == [["came": back, "session": ""]] && home.state == .here && phone.app.who == 1)
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone && phone.host.changes.last!.session == "ada")
    }

    @Test("without a connection nobody is led away from what they have")
    func offline() async {
        let (phone, home, out) = await phone()
        phone.host.blind = .cut
        await home.refresh()
        await until { phone.app.away }
        #expect(await home.action(Self.paper).press(["line": "Ada"]).value == .unreachable(said: nil))
        #expect(out.went.isEmpty && phone.app.notice?.what == .unreachable)
    }

    @Test("an address that is no page is not opened, and without a way to open one nothing is sent")
    func odd() async {
        let (phone, home, out) = await phone()
        phone.host.fee = "tel:911"
        #expect(await home.action(Self.fee).press().value == .refused(.init(why: "visit", status: 0)))
        #expect(out.went.isEmpty && phone.app.notice?.what == .refused && phone.host.changes.count == 1)
        phone.app.visits = nil
        #expect(await home.action(Self.fee).press().value.why == "visit")
        #expect(phone.app.notice?.what == .unasked && phone.host.changes.count == 1)
    }

    @Test("what somebody types under that name is not what they came back with")
    func typed() async {
        let (phone, home, _) = await phone()
        home.panels[0].put("came", ["said": ["paid": "typed"]])
        _ = await home.action(Self.paper).press(["line": "Ada", "came": ["said": ["paid": "handed over"]]]).value
        #expect(phone.host.changes.map(\.body) == [["line": "Ada", "came": back]])
    }
}

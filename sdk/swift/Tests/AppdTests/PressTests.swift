@testable import Appd
@testable import AppdBlocks
import Foundation
import Testing

// What somebody hears of what they pressed, in each case there is.
@MainActor @Suite(.timeLimit(.minutes(1))) struct PressTests {
    @Test("a button is what the component said, and can be pressed")
    func button() async {
        let phone = Phone(), (home, _) = await phone.shows(), sign = home.action(Host.sign)
        #expect(sign.label == "Sign" && sign.name == nil && sign.asks == ["ink/colour", "name"])
        #expect(!sign.sending && !sign.underway && sign.outcome == nil)
        #expect(sign == home.action(Host.sign), "the same one, as long as nothing in it changes")
        #expect(await Action(label: "By hand", outcome: .refused(.init(said: "No"))).press().value == .unreachable(said: nil), "one for a preview does nothing")
    }

    @Test("done: the words, the answer and the new screen come in one update, in one request")
    func done() async {
        let phone = Phone(), (home, _) = await phone.shows(), before = phone.host.asked.count
        let pressed = home.action(Host.sign).press(["name": "Ada"])
        #expect(home.action(Host.sign).sending && home.action(Host.sign).underway)
        // What a view sees that is drawn again when the outcome is there.
        let seen = Seen { (home.action(Host.sign).outcome?.said, home.lines) }
        await seen.changed()
        #expect(seen.now().0 == "Thank you, Ada" && seen.now().1 == ["Ada"])
        guard case .done(let done) = await pressed.value else { return #expect(Bool(false)) }
        #expect(done.said == "Thank you, Ada" && done.answer["n"].number == 1 && done.go == nil && done.change == nil)
        #expect(!home.action(Host.sign).sending && !home.action(Host.sign).underway && phone.app.notice?.said == "Thank you, Ada")
        #expect(phone.host.asked.count == before + 1 && phone.host.changes[0].then?.hasPrefix("desk?have=") == true)
        #expect(phone.host.changes[0].key.wholeMatch(of: #/[0-9a-f]{32}/#) != nil)
    }

    @Test("done, and it leads somewhere: the app takes the person there")
    func leads() async {
        let phone = Phone(), (home, view) = await phone.shows()
        var went: [Place] = []
        phone.app.onGo = { went.append($0); view.cancel() }
        guard case .done(let done) = await home.action(Host.look).press(["name": "Ada"]).value else { return #expect(Bool(false)) }
        #expect(done.go == Place("line/1") && went == [Place("line/1")])
        #expect(home.lines == [], "the screen that is left does not change under whoever leaves it")
        #expect(phone.host.changes[0].then == nil)
    }

    @Test("what is done aside waits for its turn, and nobody waits for it")
    func aside() async {
        let phone = Phone(), (home, _) = await phone.shows(), long = Host.button("Write to all", "POST", "letters", ["letter": "A"], ["aside": true])
        phone.host.held = ["letters"]
        let first = home.action(Host.sign).press(["name": "Ada"]), all = home.action(long).press(), again = home.action(long).press()
        let next = home.action(Host.sign).press(["name": "Grace"])
        #expect(await first.value.isDone)
        #expect(await next.value.isDone, "it is sent while the long one is under way")
        #expect(home.lines == ["Ada", "Grace"] && home.action(long).sending && home.letters.isEmpty)
        let reads = phone.host.reads.count
        phone.host.held = ["desk"]
        let outcome = await all.value
        #expect(outcome.isDone)
        #expect(await again.value == outcome)
        #expect(!home.action(long).sending && home.action(long).underway, "it brings no screen: that could be older than what others brought")
        phone.host.held = []
        await until { !home.action(long).underway }
        #expect(home.letters == "A" && phone.host.reads.count == reads + 1)
        #expect(phone.host.changes.map(\.path) == ["lines", "letters", "lines"] && phone.host.changes[1].then == nil)
    }

    @Test("nobody answers what is done aside: nothing else ends with it")
    func asideAlone() async {
        let phone = Phone(), (home, _) = await phone.shows(), long = Host.button("Write to all", "POST", "letters", ["letter": "A"], ["aside": true])
        phone.host.faults = [.offline]
        phone.host.held = ["lines"]
        let all = home.action(long).press(), next = home.action(Host.sign).press(["name": "Grace"])
        #expect(await all.value == .unreachable(said: "This needs a connection"))
        #expect(home.action(Host.sign).sending)
        phone.host.held = []
        #expect(await next.value.isDone)
        await until { !home.action(Host.sign).underway }
        #expect(home.lines == ["Grace"])
    }

    @Test("refused: the reason, a word for it, and what is wrong with each input, by the input's name")
    func refused() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.lines = ["Grace"]
        let outcome = await home.action(Host.sign).press(["name": "A"]).value
        #expect(outcome == .refused(.init(said: "Nobody is called that", why: "short", fields: ["name": "At least two letters", "place": "Not here"], status: 422)))
        #expect(home.action(Host.sign).outcome == outcome && !home.action(Host.sign).underway && phone.app.notice?.what == .refused)
        #expect(home.lines == ["Grace"], "the screen as it is now came with it: somebody else was quicker")
        home.action(Host.sign).press(["name": "Ada"])
        #expect(home.action(Host.sign).outcome == nil, "pressed again, what was said of the last time is gone")
        await until { home.lines.contains("Ada") }
        #expect(phone.host.changes[0].key != phone.host.changes[1].key)
    }

    @Test("what went wrong is not said any longer once something went well, also where that has no words of its own")
    func goneWell() async {
        let phone = Phone(patience: 0.5), (home, _) = await phone.shows()
        #expect(await home.action(Host.sign).press(["name": "A"]).value.said == "Nobody is called that")
        #expect(await home.action(Host.letter("A"), in: "letters").press().value == .done(.init(answer: ["letters": "A"])))
        #expect(phone.app.notice == nil)
        phone.host.faults = [.offline]
        _ = await home.action(Host.sign).press(["name": "Ada"]).value
        #expect(phone.app.notice?.what == .unreachable)
        #expect(await home.action(Host.letter("B"), in: "letters").press().value.isDone)
        #expect(phone.app.notice == nil)
    }

    @Test("what takes longer than three seconds says so, until it is answered; what does not, says nothing")
    func slow() async {
        let phone = Phone(), (home, _) = await phone.shows(), waits = { phone.app.notice?.what == .waiting }
        phone.host.held = ["lines"]
        let first = home.action(Host.sign).press(["name": "Ada"])
        #expect(home.action(Host.sign).sending)
        await until { phone.clock.asked == 1 }
        await phone.clock.passes(2.9)
        #expect(!waits() && home.action(Host.sign).sending)
        phone.host.held = []
        #expect(await first.value.isDone)
        await phone.clock.passes(5)
        #expect(!waits())
        phone.host.held = ["lines"]
        let second = home.action(Host.sign).press(["name": "Grace"])
        await until { phone.clock.asked == 2 }
        await phone.clock.passes(2.9)
        #expect(!waits())
        await phone.clock.passes(0.2)
        #expect(waits())
        phone.host.held = []
        #expect(await second.value.isDone)
        #expect(!waits(), "it goes with the answer")
    }

    @Test("the three seconds begin with the press, also where it waits for one before it; and where several take longer, it is said until the last is answered")
    func lateBehind() async {
        let phone = Phone(), (home, _) = await phone.shows(), waits = { phone.app.notice?.what == .waiting }
        phone.host.held = ["lines", "letters"]
        let first = home.action(Host.sign).press(["name": "Ada"])
        await until { phone.host.changes.count == 1 && phone.clock.asked == 1 }
        await phone.clock.passes(2)
        let second = home.action(Host.letter("A"), in: "letters").press()
        await until { phone.clock.asked == 2 }
        await phone.clock.passes(1.1)
        #expect(waits())
        phone.host.held = ["letters"]
        #expect(await first.value.isDone)
        await phone.clock.passes(1.8)
        #expect(!waits() && phone.host.changes.count == 2, "it was sent 1.8 seconds ago, and pressed 2.9 seconds ago")
        await phone.clock.passes(0.2)
        #expect(waits())
        phone.host.held = []
        #expect(await second.value.isDone)
        #expect(!waits())
    }

    @Test("it is never said of what nobody waits for")
    func lateAside() async {
        let phone = Phone(), (home, _) = await phone.shows(), long = Host.button("Write to all", "POST", "letters", ["letter": "A"], ["aside": true])
        phone.host.held = ["letters"]
        let all = home.action(long).press()
        await until { phone.host.changes.count == 1 }
        await phone.clock.passes(4)
        #expect(phone.clock.asked == 0 && phone.app.notice == nil)
        phone.host.held = []
        #expect(await all.value.isDone)
    }

    @Test("where the device knows that there is no connection it says that, and not that it takes a moment longer")
    func lateAndCut() async {
        let phone = Phone(node: true), (home, _) = await phone.shows(), waits = { phone.app.notice?.what == .waiting }
        phone.host.held = ["lines", "letters"]
        let first = home.action(Host.sign).press(["name": "Ada"])
        await until { phone.host.changes.count == 1 && phone.clock.asked == 1 }
        await phone.clock.passes(1)
        let second = home.action(Host.letter("A"), in: "letters").press()
        await until { phone.clock.asked == 2 }
        await phone.clock.passes(2.1)
        #expect(waits())
        (phone.host.node, phone.host.alone) = (true, true)
        home.load()
        await until { phone.app.link.down }
        #expect(phone.app.link.down && !waits())
        await phone.clock.passes(5)
        #expect(!waits(), "neither of the one nor of the other")
        phone.host.held = []
        guard case .kept = await first.value else { return #expect(Bool(false)) }
        #expect(phone.app.notice?.what == .kept)
        _ = await second.value
    }

    @Test("whatever did it died over it, and nobody knows how far it got: that is said, and no refusal; it is not sent again by itself, and pressed again it is that change")
    func unknown() async throws {
        let phone = Phone(), (home, _) = await phone.shows(), said = "How far it got is not known"
        phone.host.faults = [.unknown]
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value == .unreachable(said: said))
        #expect(home.action(Host.sign).outcome == .unreachable(said: said) && !home.action(Host.sign).underway)
        #expect(phone.app.notice?.what == .unreachable && phone.app.notice?.said == said)
        try await Task.sleep(for: .milliseconds(100))
        #expect(phone.host.changes.count == 1)
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone)
        #expect(phone.host.changes.count == 2 && phone.host.changes[0].key == phone.host.changes[1].key)
    }

    @Test("a component that breaks down has answered: pressed again, it is another change")
    func broken() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.faults = [.broken]
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value == .refused(.init(said: "It broke down", status: 502)))
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone)
        #expect(phone.host.changes[0].key != phone.host.changes[1].key)
    }

    @Test("kept: whoever pressed hears so at once, and later what the origin decided", arguments: ["Ada", "A"])
    func kept(name: String) async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        phone.host.node = true
        guard case .kept(let change) = await home.action(Host.sign).press(["name": name]).value else { return #expect(Bool(false)) }
        #expect(change.id == phone.host.changes[0].key && !home.action(Host.sign).sending && home.action(Host.sign).underway && phone.app.notice?.what == .kept)
        await until { phone.app.link.waiting == 1 }
        #expect(phone.app.link.down && phone.app.link.waiting == 1)
        phone.host.back()
        let settled = await change.settled
        #expect(settled.isDone == (name == "Ada") && settled.fields["name"] == (name == "Ada" ? nil : "At least two letters"))
        await until { !home.action(Host.sign).underway }
        #expect(home.action(Host.sign).outcome == settled && home.lines == (name == "Ada" ? ["Ada"] : []))
    }

    @Test("done on this device alone: what the origin makes of it is asked for when somebody wants to know")
    func alone() async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        phone.host.node = true
        guard case .done(let done) = await home.action(Host.letter("A"), in: "letters").press().value, let change = done.change else { return #expect(Bool(false)) }
        #expect(home.letters == "A")
        phone.host.back()
        #expect(await change.settled.isDone)
        phone.host.later = 2
        #expect(await change.settled.isDone, "the node could not say it yet, and was asked again")
        phone.host.listing = 404
        #expect(await change.settled == .unreachable(said: nil), "the node says nothing of that")
        (phone.host.listing, phone.host.outbox) = (200, [])
        #expect(await change.settled == .unreachable(said: nil), "nothing is known of it any more")
    }

    @Test("what became of a change is told to whoever made it, and to nobody who comes after them")
    func theirs() async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        phone.host.node = true
        guard let change = await home.action(Host.letter("A"), in: "letters").press().value.change else { return #expect(Bool(false)) }
        phone.host.back()
        #expect(await change.settled.isDone && phone.host.asked.last { $0.path == "_changes" }?.session == "ada")
        phone.app.tell(.done, "For Ada")
        #expect(await home.action(Host.leave).press().value.isDone)
        #expect(await change.settled == .unreachable(said: nil) && phone.app.notice == nil)
    }

    @Test("nobody answers: nobody knows whether it was done, and pressed again it is still that one change")
    func silent() async {
        let phone = Phone(patience: 0.5), (home, _) = await phone.shows()
        phone.host.faults = [.silentOnceDone] + Array(repeating: .silent, count: 100)
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value == .unreachable(said: nil))
        #expect(phone.host.changes.count > 1 && Set(phone.host.changes.map(\.key)).count == 1, "it was asked for again, as the same change")
        #expect(home.action(Host.sign).outcome == .unreachable(said: nil) && !home.action(Host.sign).underway && phone.app.notice?.what == .unreachable)
        phone.host.faults = []
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone)
        #expect(phone.host.lines == ["Ada"] && Set(phone.host.changes.map(\.key)).count == 1)
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone)
        #expect(phone.host.lines == ["Ada", "Ada"], "it was answered: from now on it is another")
    }

    @Test("this device knows that it has no connection, or cannot do it alone: that is said at once", arguments: [Host.Fault.cut, .offline])
    func cut(fault: Host.Fault) async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.faults = [fault]
        phone.host.held = ["lines"]
        let first = home.action(Host.sign).press(["name": "Ada"])
        await until { phone.host.changes.count == 1 }
        let behind = home.action(Host.letter("A"), in: "letters").press()
        phone.host.held = []
        let outcome = await first.value
        if case .offline = fault { #expect(outcome == .unreachable(said: "This needs a connection")) } else { #expect(outcome == .unreachable(said: nil)) }
        #expect(await behind.value == .unreachable(said: nil))
        #expect(phone.host.changes.count == 1, "what waited behind it was never sent")
        _ = await home.action(Host.sign).press(["name": "Ada"]).value
        #expect(phone.host.changes[0].key == phone.host.changes[1].key)
    }

    @Test("somebody else answers in its place: as if nobody had", arguments: [200, 403, 503])
    func stranger(status: Int) async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.faults = [.stranger(status), .stranger(status)]
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone, "it was asked for again")
        #expect(phone.host.changes.count == 3 && Set(phone.host.changes.map(\.key)).count == 1 && phone.host.lines == ["Ada"])
    }

    @Test("somebody else answers all the time: nobody knows whether it was done, and what was there stays", arguments: [200, 403, 503])
    func strangers(status: Int) async {
        let phone = Phone(patience: 0.5)
        phone.host.lines = ["Ada"]
        let (home, _) = await phone.shows()
        phone.host.faults = Array(repeating: .stranger(status), count: 200)
        phone.host.blind = .stranger(status)
        #expect(await home.action(Host.sign).press(["name": "Grace"]).value == .unreachable(said: nil))
        #expect(home.lines == ["Ada"] && home.state == .here, "what was there stays")
        let key = phone.host.changes.last!.key
        (phone.host.faults, phone.host.blind) = ([], nil)
        #expect(await home.action(Host.sign).press(["name": "Grace"]).value.isDone)
        #expect(phone.host.changes.last!.key == key)
    }

    @Test("whoever has to do it is not there yet: it is asked for again, and the person is told that it takes a moment")
    func again() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.faults = [.again]
        #expect(await home.action(Host.letter("A"), in: "letters").press().value.isDone)
        #expect(phone.host.letters == "A" && phone.host.changes.count == 2 && phone.app.notice == nil)
    }

    @Test("pressed again before there is an outcome it is one change; with other values it is another, and comes after it")
    func twice() async {
        let phone = Phone(), (home, _) = await phone.shows(), sign = home.action(Host.sign)
        let all = [sign.press(["name": "Ada"]), sign.press(["name": "Ada"]), home.action(Host.sign).press(["name": "Grace"])]
        let names = [await all[0].value, await all[1].value, await all[2].value].map { if case .done(let done) = $0 { done.answer["name"].text } else { "" } }
        #expect(names == ["Ada", "Ada", "Grace"] && phone.host.lines == ["Ada", "Grace"] && phone.host.changes.count == 2)
        #expect(phone.host.lists.count == 1 && phone.host.lists[0].then != nil && home.lines == ["Ada", "Grace"])
    }

    @Test("whoever changes their mind and back has what they pressed last, also with no connection")
    func back() async {
        let phone = Phone(node: true), (home, _) = await phone.shows(), names = ["Ada", "Grace", "Ada"]
        for one in names.map({ home.action(Host.sign).press(["name": $0]) }) { #expect(await one.value.isDone) }
        #expect(phone.host.lines == names && home.lines == names)
        for one in [Host.sign, Host.look, Host.sign].map({ home.action($0).press(["name": "Emmy"]) }) { #expect(await one.value.isDone) }
        #expect(phone.host.lines == names + ["Emmy", "Emmy", "Emmy"], "another button at the same address is something else too")
        (phone.host.node, phone.host.lines) = (true, [])
        for name in names { #expect(await home.action(Host.sign).press(["name": name]).value.change != nil) }
        #expect(Set(phone.host.changes.suffix(3).map(\.key)).count == 3 && home.action(Host.sign).underway)
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.change?.id == phone.host.outbox[2]["id"]?.text, "that one waits already")
        phone.host.back()
        await until { !home.action(Host.sign).underway }
        #expect(phone.host.lines == names && home.lines == names && home.action(Host.sign).outcome?.said == "Thank you, Ada")
        phone.host.node = true
        _ = await home.action(Host.sign).press(["name": "Ada"]).value
        #expect(phone.host.outbox.count == 4, "it was decided: from now on it is another")
    }

    @Test("a button says what came of its last press, though one before it is answered later")
    func last() async {
        let phone = Phone(node: true), (home, _) = await phone.shows(), long = Host.button("Write to all", "POST", "letters", ["letter": ["$value": "letter"]], ["aside": true])
        phone.host.waits = { $0.body["letter"] == "A" }
        let first = home.action(long).press(["letter": "A"]), last = home.action(long).press(["letter": "B"])
        let outcome = await last.value
        #expect(outcome.isDone && home.action(long).outcome == outcome && home.action(long).sending)
        phone.host.waits = { _ in false }
        #expect(await first.value != outcome, "whoever made that one hears what came of that one")
        #expect(home.action(long).outcome == outcome && !home.action(long).sending)
        // The same where this device keeps one, and the next is done before the origin has heard of it.
        phone.host.node = true
        guard case .kept(let change) = await home.action(Host.sign).press(["name": "A"]).value else { return #expect(Bool(false)) }
        phone.host.node = false
        let signed = await home.action(Host.sign).press(["name": "Grace"]).value
        #expect(signed.isDone && home.action(Host.sign).outcome == signed && home.action(Host.sign).underway)
        phone.host.back()
        #expect(await change.settled.why == "short")
        await until { !home.action(Host.sign).underway }
        #expect(!home.action(Host.sign).underway && home.action(Host.sign).outcome == signed)
    }

    @Test("what only looks: what is handed over goes into its address, and it waits for nobody and changes nothing")
    func looks() async {
        let phone = Phone(), (home, _) = await phone.shows(), reads = phone.host.reads.count
        phone.host.lines = ["Ada", "Grace"]
        phone.host.held = ["lines"]
        phone.host.waits = { $0.path.contains("a%20b") }
        let signed = home.action(Host.sign).press(["name": "Emmy"]), asks: Values = ["word": "a b&c+ü", "in": ["x", "y"], "n": 7]
        let first = home.action(Host.find).press(asks), same = home.action(Host.find).press(asks), last = home.action(Host.find).press(["word": "Ad"])
        let outcome = await last.value
        guard case .done(let done) = outcome else { return #expect(Bool(false)) }
        #expect(done.answer["lines"] == ["Ada"] && done.said == "1 found" && phone.app.notice?.said == "1 found")
        #expect(phone.host.looks.map(\.path) == ["found?from=1&in=%5B%22x%22%2C%22y%22%5D&n=7&word=a%20b%26c%2B%C3%BC", "found?from=1&word=Ad"])
        #expect(phone.host.looks.allSatisfy { $0.body == .null && $0.key.isEmpty && $0.then == nil && $0.watch == nil })
        #expect(home.action(Host.find).sending && home.action(Host.sign).sending, "one of the two is still looking, and nobody waited for the change")
        phone.host.waits = { _ in false }
        #expect(await first.value.said == "0 found")
        #expect(await same.value == first.value)
        #expect(home.action(Host.find).outcome == outcome && !home.action(Host.find).underway, "it was answered first, and pressed last")
        #expect(await home.action(Host.find).press(["word": ""]).value.fields == ["word": "At least one letter"])
        try? await Task.sleep(for: .milliseconds(20))
        #expect(phone.host.reads.count == reads, "no screen is asked for again")
        phone.host.held = []
        #expect(await signed.value.isDone)
        #expect(home.lines == ["Ada", "Grace", "Emmy"] && phone.host.reads.count == reads)
    }

    @Test("what only looks with a body has what is handed over in that, and nothing of it in its address")
    func queries() async {
        let phone = Phone(), (home, _) = await phone.shows(), reads = phone.host.reads.count
        phone.host.lines = ["Ada", "Grace"]
        phone.host.held = ["lines"]
        let signed = home.action(Host.sign).press(["name": "Emmy"]), long = String(repeating: "a", count: 200_000)
        #expect(await home.action(Host.search).press(["word": "Ad"]).value.said == "1 found")
        #expect(await home.action(Host.search).press(["word": long]).value.said == "0 found")
        #expect(await home.action(Host.search).press(["word": ""]).value.fields == ["word": "At least one letter"])
        #expect(phone.host.looks.map(\.body) == [["word": "Ad"], ["word": .string(long)], ["word": ""]])
        #expect(home.action(Host.search).looks && !home.action(Host.sign).looks)
        #expect(phone.host.looks.allSatisfy { $0.method == "QUERY" && $0.path == "found?from=1" && $0.key.isEmpty && $0.then == nil && $0.watch == nil })
        #expect(home.action(Host.sign).sending && phone.host.reads.count == reads, "nobody waited for the change, and no screen is asked for again")
        phone.host.held = []
        #expect(await signed.value.isDone)
    }

    @Test("what only looks is given up when the person leaves the screen, and when somebody else is there")
    func givenUp() async {
        let phone = Phone(), (home, view) = await phone.shows()
        phone.host.held = ["found"]
        let left = home.action(Host.find).press(["word": "A"])
        await until { phone.host.looks.count == 1 }
        view.cancel()
        let turned = Task { await home.show() }
        try? await Task.sleep(for: .milliseconds(30))
        #expect(home.action(Host.find).sending && phone.host.given.isEmpty, "whoever turns the phone still wants to know")
        turned.cancel()
        #expect(await left.value == .unreachable(said: nil))
        await until { !phone.host.given.isEmpty }
        #expect(phone.host.given.map(\.path) == ["found?from=1&word=A"] && phone.app.notice == nil)
        await phone.shows()
        #expect(!home.action(Host.find).underway && home.action(Host.find).outcome == nil)
        let hers = home.action(Host.find).press(["word": "A"])
        await until { phone.host.looks.count == 2 }
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        #expect(await hers.value == .unreachable(said: nil))
        await until { phone.host.given.count { $0.path.hasPrefix("found") } == 2 }
        #expect(phone.host.given.count { $0.path.hasPrefix("found") } == 2 && home.action(Host.find).outcome == nil)
    }

    @Test("ten quick presses happen in their order: the first goes out at once, and the others together, with the screen")
    func quick() async {
        let phone = Phone(), (home, _) = await phone.shows(), before = phone.host.asked.count, press = { (letter: Character) in home.action(Host.letter(String(letter)), in: "letters").press() }
        phone.host.held = ["letters"]
        var all = [press("A")]
        await until { phone.host.changes.count == 1 }
        all += "BCABCABCA".map(press)
        phone.host.held = []
        for one in all { #expect(await one.value.isDone) }
        #expect(phone.host.letters == "ABCABCABCA" && home.letters == "ABCABCABCA")
        #expect(phone.host.lists.count == 1 && phone.host.lists[0].all.count == 9 && phone.host.lists[0].then != nil)
        #expect(Set(phone.host.changes.map(\.key)).count == 10 && phone.host.asked.count == before + 10, "and nothing else was asked for")
        #expect(!home.action(Host.letter("A"), in: "letters").underway)
    }

    @Test("one of several is refused: whoever pressed that hears so, and the others are done")
    func oneRefused() async {
        let phone = Phone(), (home, _) = await phone.shows(), sign = home.action(Host.sign)
        let all = [sign.press(["name": "Ada"]), sign.press(["name": "A"]), sign.press(["name": "Grace"])]
        #expect(await all[0].value.isDone)
        #expect(await all[1].value.fields["name"] == "At least two letters")
        #expect(await all[2].value.said == "Thank you, Grace")
        #expect(phone.host.lists.count == 1 && phone.host.lines == ["Ada", "Grace"] && home.lines == ["Ada", "Grace"] && !home.action(Host.sign).underway)
    }

    @Test("what was not begun goes out in the next request, under the key it had")
    func short() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.most = 2
        for one in "ABCDE".map({ home.action(Host.letter(String($0)), in: "letters").press() }) { #expect(await one.value.isDone) }
        #expect(phone.host.letters == "ABCDE" && home.letters == "ABCDE" && phone.host.lists.map(\.all.count) == [5, 3])
        #expect(phone.host.lists[1].all.map(\.key) == phone.host.lists[0].all.dropFirst(2).map(\.key) && Set(phone.host.changes.map(\.key)).count == 5)
    }

    @Test("an older host gets the same ones one by one, under the same keys, and never several again")
    func older() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.older = true
        for _ in 0..<2 { for one in "ABC".map({ home.action(Host.letter(String($0)), in: "letters").press() }) { #expect(await one.value.isDone) } }
        #expect(phone.host.letters == "ABCABC" && home.letters == "ABCABC" && phone.host.lists.count == 1)
        #expect(phone.host.changes.prefix(3).map(\.key) == phone.host.lists[0].all.map(\.key) && phone.host.changes.map { $0.then != nil } == [false, false, true, false, false, true])
    }

    @Test("nobody answers several, though they were done: each pressed again is still that change")
    func severalLost() async {
        let phone = Phone(), (home, _) = await phone.shows(), names = ["Ada", "Grace"], sign = { home.action(Host.sign).press(["name": $0]) }
        // The first time it is only the answer that is lost, and it is asked for again by itself.
        phone.host.faults = [.silentOnceDone]
        for one in names.map(sign) { #expect(await one.value.isDone) }
        #expect(phone.host.lines == names && phone.host.lists.count == 2 && phone.host.lists[0].all.map(\.key) == phone.host.lists[1].all.map(\.key))
        phone.host.faults = [.again, .cut]
        for one in names.map(sign) { #expect(await one.value == .unreachable(said: nil)) }
        phone.again()
        let (after, _) = await phone.shows()
        for one in names.map({ after.action(Host.sign).press(["name": $0]) }) { #expect(await one.value.isDone) }
        #expect(phone.host.lines == names + names && phone.host.lists.last!.all.map(\.key) == phone.host.lists[2].all.map(\.key))
        for one in names.map({ after.action(Host.sign).press(["name": $0]) }) { #expect(await one.value.isDone) }
        #expect(phone.host.lines.count == 6, "they were answered: from now on they are others")
    }

    @Test("something cannot be done with no connection: what was pressed after it is not sent any more")
    func severalCut() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.faults = [.offline]
        let all = "ABC".map { home.action(Host.letter(String($0)), in: "letters").press() }
        #expect(await all[0].value.isDone)
        #expect(await all[1].value == .unreachable(said: "This needs a connection"))
        #expect(await all[2].value == .unreachable(said: nil))
        #expect(phone.host.letters == "A")
        await until { home.letters == "A" }
        #expect(home.letters == "A")
    }

    @Test("what is being removed is under way until a screen without it is there")
    func removed() async {
        let phone = Phone()
        phone.host.lines = ["Ada", "Grace"]
        let (home, _) = await phone.shows()
        phone.host.waits = { $0.method == "GET" }
        // (Something waits behind it, so no screen comes with its answer.)
        let gone = home.action(Host.strike("Ada"), in: "lines").press()
        home.action(Host.button("Write to all", "POST", "letters", ["letter": "A"], ["aside": true])).press()
        #expect(await gone.value.isDone)
        let now = home.action(Host.strike("Ada"), in: "lines")
        #expect(!now.sending && now.underway && home.lines == ["Ada", "Grace"])
        phone.host.waits = { _ in false }
        await until { home.lines == ["Grace"] }
        #expect(!home.action(Host.strike("Ada"), in: "lines").underway && home.lines == ["Grace"])
    }

    @Test("the person goes on meanwhile: whoever waits hears it, nobody is led anywhere, and the new screen stays")
    func leaves() async {
        let phone = Phone(), (home, view) = await phone.shows()
        var went: [Place] = []
        phone.app.onGo = { went.append($0) }
        phone.host.held = ["lines"]
        let first = home.action(Host.look).press(["name": "Ada"]), second = home.action(Host.sign).press(["name": "Grace"])
        let (line, _) = await phone.shows(Place("line/7"))
        view.cancel()
        await until { !home.shown }
        phone.host.held = []
        #expect(await first.value.isDone)
        #expect(await second.value.said == "Thank you, Grace")
        #expect(went.isEmpty && line.title == "Line 7" && home.title == "Guest book")
        #expect(home.action(Host.look).outcome == nil && home.action(Host.sign).outcome == nil, "and it is gone from the button")
        await phone.shows()
        await until { home.lines == ["Ada", "Grace"] }
        #expect(home.lines == ["Ada", "Grace"], "going back, it is the same screen, and as it is by then")
    }

    @Test("the app is killed before the answer: the same press is the same change, whose key was written down first")
    func killed() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.held = ["lines"]
        home.action(Host.sign).press(["name": "Ada"])
        await until { phone.host.changes.count == 1 }
        phone.again()
        phone.host.held = []
        await until { phone.host.lines == ["Ada"] }
        let (after, _) = await phone.shows()
        #expect(await after.action(Host.sign).press(["name": "Ada"]).value.isDone)
        #expect(phone.host.lines == ["Ada"] && Set(phone.host.changes.map(\.key)).count == 1)
    }

    @Test("the app is killed after it was kept: it is sent all the same, and pressed again it is still that one")
    func killedLater() async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        phone.host.node = true
        _ = await home.action(Host.sign).press(["name": "Ada"]).value
        phone.again()
        let (after, _) = await phone.shows()
        guard case .kept = await after.action(Host.sign).press(["name": "Ada"]).value else { return #expect(Bool(false)) }
        await until { phone.app.link.waiting == 1 }
        #expect(phone.app.link.waiting == 1)
        phone.host.back()
        #expect(phone.host.lines == ["Ada"])
    }

    @Test("of a key, and of what signs somebody in, nothing is written down")
    func unwritten() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.faults = [.cut, .cut]
        _ = await home.action(Host.letter("A"), in: "letters").press().value
        _ = await home.action(Host.enter).press(["pin": "1234"]).value
        phone.again()
        let (after, _) = await phone.shows()
        _ = await after.action(Host.letter("A"), in: "letters").press().value
        _ = await after.action(Host.enter).press(["pin": "1234"]).value
        #expect(Set(phone.host.changes.map(\.key)).count == 4)
    }

    @Test("somebody signs in or out: what waits is not sent, and what was shown and pressed before is gone")
    func signs() async {
        let phone = Phone(), (home, _) = await phone.shows()
        #expect(phone.app.who == 0)
        let enter = home.action(Host.enter).press(["pin": "1234"]), late = home.action(Host.sign).press(["name": "Ada"])
        #expect(await enter.value.isDone)
        #expect(await late.value == .unreachable(said: nil))
        #expect(phone.host.lines == [] && phone.host.changes.count == 1 && phone.app.who == 1)
        #expect(phone.host.changes[0].body == ["pin": "1234", "session": ""])
        await until { home.state == .here }
        #expect(phone.host.asked.last!.session == "ada" && home.action(Host.sign).outcome == nil)
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone, "whoever is here now can press it")
    }

    @Test("whoever signs in has their screen with the answer that let them in: nothing more is asked for it", arguments: [false, true])
    func signsInAtOnce(node: Bool) async {
        let phone = Phone(node: node), (home, _) = await phone.shows(), before = phone.host.asked.count
        phone.host.lines = ["Grace"]
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        #expect(home.state == .here && home.lines == ["Grace"] && phone.app.who == 1, "it is there as soon as they are")
        #expect(phone.host.asked[before].then == nil && phone.host.asked[before].theirs?.hasPrefix("token desk") == true)
        #expect(phone.host.asked[before].theirs?.contains("main/") == false, "of what the one before had, nothing is said to be here")
        // A machine that carries the application is asked once more, so that it knows who is there.
        if node { await until { phone.host.asked.count == before + 2 } } else { try? await Task.sleep(for: .milliseconds(30)) }
        #expect(phone.host.asked.count == before + (node ? 2 : 1) && phone.host.asked.last!.session == (node ? "ada" : nil))
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone && phone.host.changes.last!.session == "ada")
        await until { home.lines == ["Grace", "Ada"] }
    }

    @Test("an older host says only who somebody is, and then their screen is asked for; one that refuses lets nobody in")
    func signsInAsBefore() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.letsIn = false
        phone.host.held = ["desk"]
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        #expect(home.state == .opening && phone.app.who == 1)
        phone.host.held = []
        await until { home.state == .here }
        #expect(phone.host.reads.last!.session == "ada")
        phone.host.letsIn = true
        #expect(await !home.action(Host.button("Come in", "POST", "nowhere", nil, ["session": "token"])).press().value.isDone)
        #expect(phone.app.who == 1 && home.state == .here)
        #expect(await home.action(Host.button("Come in", "POST", "enter", nil, ["session": "clé"])).press().value.isDone)
        #expect(phone.host.changes.last!.theirs == nil, "no header takes that name")
    }

    @Test("somebody else is here before what another pressed is answered: they are told nothing of it, nor to wait")
    func late() async {
        let phone = Phone(node: true), (home, _) = await phone.shows(), all = { Host.button("Write to all", "POST", "letters", ["letter": .string($0)], ["aside": true, "done": "Ada wrote", "go": "line/7"]) }
        var went: [Place] = []
        phone.app.onGo = { went.append($0) }
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        await until { home.state == .here }
        phone.host.held = ["letters", "desk"]
        let first = home.action(all("A")).press(), second = home.action(all("B")).press()
        await until { phone.host.changes.count == 3 }
        #expect(await home.action(Host.leave).press().value.isDone)
        #expect(home.state == .opening && home.title == "" && phone.app.ways.map(\.name) == ["Guest book", "Lines"], "nor how many lines there are for Ada")
        phone.host.held = ["letters"]
        await until { home.state == .here }
        // The first of them is to be asked for again, in more than a moment, and the second is done.
        (phone.host.moment, phone.host.faults) = (2, [.again])
        phone.host.held = []
        await until { !phone.host.letters.isEmpty }
        try? await Task.sleep(for: .milliseconds(30))
        #expect(phone.host.letters.count == 1 && phone.app.notice == nil && went.isEmpty)
        #expect(await first.value == .unreachable(said: nil))
        #expect(await second.value == .unreachable(said: nil))
        #expect(home.action(all("A")).outcome == nil && !home.action(all("B")).underway)
    }

    @Test("a button that was drawn for somebody else does nothing any more, nor does what is put on the screen from there")
    func drawnBefore() async throws {
        let phone = Phone(), (home, _) = await phone.shows()
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        await until { home.state == .here }
        let theirs = home.action(Host.sign), ink = try #require(home.panels.first { $0.name == "ink" })
        #expect(await home.action(Host.leave).press().value.isDone)
        await until { home.state == .here }
        ink.put("colour", "red")
        let before = phone.host.changes.count
        #expect(await theirs.press(["name": "Ada"]).value == .unreachable(said: nil) && phone.host.changes.count == before && home.action(Host.sign).outcome == nil)
        #expect(await home.action(Host.sign).press(["name": "Grace"]).value.isDone && phone.host.ink == [""])
    }

    @Test("the device's owner says yes once somebody else is here: that is no yes for them")
    func yesTooLate() async {
        let phone = Phone(), (home, _) = await phone.shows()
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        phone.app.owner = { _ in .yes }
        #expect(await phone.app.isOwner("To lend it"))
        phone.app.owner = { _ in await home.action(Host.leave).press().value.isDone ? .yes : .no }
        #expect(await phone.app.isOwner("To lend it") == false && phone.app.who == 2 && phone.app.notice == nil)
    }

    @Test("an iPhone with Face ID is asked only where Info.plist says why, and whoever builds the app hears what it lacks")
    func whatItLacksToAsk() {
        #expect(Owner.lacks(face: true, words: nil)?.contains("NSFaceIDUsageDescription") == true)
        #expect(Owner.lacks(face: true, words: " ") != nil)
        #expect(Owner.lacks(face: true, words: "To know that it is you who lends") == nil && Owner.lacks(face: false, words: nil) == nil)
    }

    @Test("nobody says yes for the device's owner: nothing is sent, and there is a notice of why")
    func noOwner() async throws {
        let phone = Phone(), (home, _) = await phone.shows(), stage = Stage()
        let signing = try #require(home.panels.first { $0.name == "signing" })
        _ = stage.take(.null, signing, nil, [:])
        guard case .object(var said) = Host.sign else { Issue.record("no button"); return }
        said["owner"] = "To sign it"
        stage.entries.put("name", "Grace", in: signing)
        #expect(await stage.press(.object(said)).value == false && phone.app.notice?.what == .unasked)
        phone.app.owner = { _ in .none }
        #expect(await stage.press(.object(said)).value == false && phone.app.notice?.what == .unasked)
        phone.app.owner = { _ in .noLock }
        #expect(await stage.press(.object(said)).value == false && phone.app.notice?.what == .unlocked)
        phone.app.owner = { _ in .no }
        #expect(await stage.press(.object(said)).value == false && phone.app.notice?.what == .notOwner)
        #expect(phone.host.changes.isEmpty)
        phone.app.owner = { reason in reason == "To sign it" ? .yes : .no }
        #expect(await stage.press(.object(said)).value && phone.app.notice?.said == "Thank you, Grace" && phone.host.changes.count == 1)
    }

    @Test("a session is over and the shell hands out another: nothing of whoever's it was is there any more")
    func handed() async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        await until { home.state == .here }
        let (line, view) = await phone.shows(Place("line/7"))
        view.cancel()
        await until { !line.shown }
        home.panels.first { $0.name == "ink" }?.put("colour", "red")
        phone.app.tell(.done, "For Ada")
        (phone.host.over, phone.host.hands) = ("ada", "guest")
        await home.refresh()
        await until { phone.host.reads.last?.session == "guest" && home.state == .here }
        #expect(phone.app.who == 2 && phone.app.notice == nil && line.state == .opening && line.panels.isEmpty && phone.host.left == 1)
        #expect(await home.action(Host.sign).press(["name": "Grace"]).value.isDone && phone.host.ink == [""], "what was chosen before is not sent in another's name")
    }

    @Test("a device that is cut off, and does not know whose session it is, puts nobody new in their place")
    func handedAlone() async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone)
        await until { home.state == .here }
        let who = phone.app.who
        (phone.host.over, phone.host.hands, phone.host.alone) = ("ada", "guest", true)
        await home.refresh()
        await home.refresh()
        #expect(phone.host.reads.last?.session == "ada" && phone.app.who == who && phone.host.left == 0)
        phone.host.alone = false
        await home.refresh()
        await until { phone.host.reads.last?.session == "guest" && home.state == .here }
        #expect(phone.app.who == who + 1 && phone.host.left == 1, "the origin says that it is over")
    }

    @Test("what this device keeps is not a button's any more once somebody else is here", arguments: [true, false])
    func keptBefore(signs: Bool) async {
        let phone = Phone(node: true), (home, _) = await phone.shows()
        phone.host.node = true
        guard case .kept(let change) = await home.action(Host.sign).press(["name": "Ada"]).value else { return #expect(Bool(false)) }
        phone.host.node = false
        if signs { #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone) } else {
            phone.host.hands = "guest"
            await home.refresh()
        }
        #expect(await change.settled.isDone == false)
        await until { home.state == .here }
        #expect(phone.host.asked.last!.session == (signs ? "ada" : "guest") && !home.action(Host.sign).underway && home.action(Host.sign).outcome == nil)
    }

    @Test("another application is opened: what waits for the one before is not sent, and not in the way")
    func opens() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.held = ["lines"]
        let first = home.action(Host.sign).press(["name": "Ada"])
        await until { phone.host.changes.count == 1 }
        let second = home.action(Host.letter("A"), in: "letters").press()
        phone.app.begin(Phone.site(false, kind: "kiosk"))
        #expect(await first.value == .unreachable(said: nil))
        #expect(await second.value == .unreachable(said: nil))
        let (other, _) = await phone.shows()
        #expect(other !== home && home.panels.isEmpty)
        #expect(await other.action(Host.letter("B"), in: "letters").press().value.isDone)
        #expect(phone.host.letters == "B")
    }
}

/// Something that a view reads, and whether it is drawn again.
@MainActor final class Seen<Value> {
    let now: @MainActor () -> Value
    private(set) var changes = 0
    init(_ now: @escaping @MainActor () -> Value) {
        self.now = now
        watch()
    }
    private func watch() {
        withObservationTracking { _ = now() } onChange: { Task { @MainActor in self.changes += 1; self.watch() } }
    }
    func changed() async {
        let before = changes
        await until { changes > before }
    }
}

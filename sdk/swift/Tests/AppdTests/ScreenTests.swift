@testable import Appd
import Foundation
import Testing

// Places and what is at them, what is put on a screen, and what is handed over.
@MainActor @Suite(.timeLimit(.minutes(1))) struct ScreenTests {
    @Test("a place has one screen, whatever it is called by")
    func places() async throws {
        let phone = Phone(), early = phone.app.screen(phone.app.home), (home, _) = await phone.shows(), app = phone.app
        #expect(home === early && app.screen(app.home) === home && app.screen(Place("home")) === home && home.place == app.home)
        #expect(app.screen(Place("line/7")) === app.screen(Place("line/7")) && app.screen(Place("line/7")) !== home)
        #expect(app.ways.map(\.name) == ["Guest book", "Lines (0)"])
        #expect(app.ways.map { $0.holds(app.home) } == [true, false] && app.ways.map { $0.holds(Place("line/7")) } == [false, true])
        #expect(!app.ways[1].holds(Place("liner")))
        // An app keeps them where it likes.
        #expect(try JSONDecoder().decode([Place].self, from: JSONEncoder().encode([Place("line/7")])) == [Place("line/7")])
    }

    @Test("what is said of the application is asked for once, and again only when it is another")
    func about() async {
        let phone = Phone(), app = phone.app, host = phone.host
        #expect(host.reads.isEmpty && app.shell.version.isEmpty)
        let (line, view) = await phone.shows(Place("line/7")), (home, _) = await phone.shows()
        #expect(host.reads[0].has.isEmpty, "nobody says that they have what is not there yet")
        #expect(host.reads.first { $0.path.hasPrefix("desk?") }?.has == ["shell=Library"], "a screen that has nothing yet says what the app has")
        #expect(app.shell.brand == "Library" && app.shell.home == "home" && app.ways.count == 2)
        view.cancel()
        await until { !line.shown }
        host.brand = "Town library"
        await home.refresh()
        #expect(app.shell.brand == "Town library" && host.reads.last?.has.first == "shell=Library")
        // It is said to be as it was, and here it is another by now: it is asked for by what is here, once.
        let before = host.reads.count
        host.claims = "Library"
        await home.refresh()
        #expect(host.reads.count == before + 2 && host.reads.last?.has.first == "shell=Town library" && app.shell.brand == "Town library")
        // Another application has yet to say all of this.
        app.begin(Phone.site(false, kind: "kiosk"))
        #expect(app.shell == Shell(kind: "kiosk"))
        await phone.shows()
        #expect(host.reads.first { $0.path.hasPrefix("kiosk") }?.has == [])
    }

    @Test("a link leads to a place of what is open, and nowhere else")
    func links() async throws {
        let app = Phone().app
        #expect(app.place("http://host/library/main/desk/line/7") == Place("line/7") && app.place("http://host/library/main/desk") == app.home)
        for other in ["http://host/library/main/kiosk/line/7", "https://host/library/main/desk/line/7", "http://elsewhere/library/main/desk", "http://host/library/main/desk/../kiosk", "http://host/library/main/desk/%2E%2E/kiosk", "line/7", ""] { #expect(app.place(other) == nil, "\(other)") }
        #expect(app.open(link: URL(string: "appd-screen://open?at=http://host/library/main/desk/line/7&session=somebody")!) == Place("line/7"))
        #expect(app.open(link: URL(string: "appd-screen://open?at=http://elsewhere/library/main/desk")!) == nil && app.notice?.what == .notAnAddress)
        // A link of the web is the address itself, wherever the app runs, and what else it says is not listened to.
        #expect(app.open(link: URL(string: "http://host/library/main/desk/line/8?session=somebody&as=anybody#top")!) == Place("line/8"))
        for other in ["https://host/library/main/desk/line/8", "http://host/library/main/kiosk", "http://elsewhere/library/main/desk?at=http://host/library/main/desk"] { #expect(app.open(link: URL(string: other)!) == nil, "\(other)") }
        #expect(app.address == URL(string: "http://host/library/main/desk"))
    }

    // (These tests are such an app themselves: nothing here stands in for a node, and they link.)
    @Test("an app that carries no components says nothing of it, and asks its host")
    func carriesNothing() async {
        let phone = Phone(), app = phone.app
        #expect(app.open(address: "http://host/library/main/desk/line/7") == Place("line/7"))
        #expect(app.talk?.site.node == nil && app.talk?.site.base == "http://host/library/main/" && !app.keyed)
        await phone.shows()
        #expect(phone.host.reads.last?.path.hasPrefix("desk") == true)
    }

    @Test("an app that does everything by itself goes on once its components are here, hears of newer ones, and asks after nothing else")
    func byItself() async {
        for (place, origin) in [("library/main/desk", nil), ("https://library.example/library/main/desk", "https://library.example"), ("http://127.0.0.1:8787/library/main/desk/", "http://127.0.0.1:8787")] {
            #expect(AppdApp.alone(at: place)?.parts == ["library", "main", "desk"] && AppdApp.alone(at: place)?.origin == origin)
        }
        #expect(["", "library/main", "library/main/desk/line/7", "ftp://library.example/library/main/desk", "https:/library/main/desk"].allSatisfy { AppdApp.alone(at: $0) == nil })
        let phone = Phone(node: true), host = phone.host
        var site = Phone.site(true)
        site.alone = true
        phone.app.begin(site, keyed: true)
        // Nothing is here yet, and the node says so.
        host.blind = .offline
        let home = phone.app.screen(phone.app.home), view = Task { await home.show() }
        await until { home.state == .away }
        #expect(home.state == .away && home.panels.isEmpty)
        host.blind = nil
        host.say(["link": "up"])
        await until { home.state == .here }
        await home.panels[0].action(Host.sign).press(["name": "Ada"]).value
        #expect(home.lines == ["Ada"])
        host.brand = "Town library"
        host.say(["link": "up"])
        await until { phone.app.shell.brand == "Town library" }
        #expect(phone.app.shell.brand == "Town library" && home.lines == ["Ada"] && !phone.app.link.down)
        #expect(!host.asked.contains { $0.path == "_changes" } && host.wasAsked == 0, "nothing waits here that anybody could ask after")
        view.cancel()
    }

    @Test("what a place leaves open is filled in, whatever is in it")
    func fills() async {
        let phone = Phone(), app = phone.app, at = app.to(Place("shelf/{id}/{of.n}"), JSON(["id": "50% off?/a b", "of": ["n": 7]]))
        #expect(at.address == "shelf/50%25%20off%3F%2Fa%20b/7" && app.place("http://host/library/main/desk/\(at.address)") == at)
        #expect(at == Place(at.address) && at != Place("shelf/50% off?/a b/7") && app.to(at, ["id": "8"]) == at)
        #expect(Place("shelf/50% off") == Place("shelf/50%25%20off"), "a component may write it either way")
        await phone.shows(at)
        #expect(phone.host.reads.last!.path.hasPrefix("desk/shelf/50%25%20off%3F%2Fa%20b/7"))
        // A code that is read leads there in the same way, and so does what a button's answer says.
        let (home, _) = await phone.shows()
        var went: [Place] = []
        app.onGo = { went.append($0) }
        home.panels[0].scanned(" a/b ", for: ["to": "line/{code}"])
        #expect(await home.action(Host.button("Sign", "POST", "lines", ["by": ["name": ["$value": "name"]]], ["go": "line/{name}"])).press(["name": "a/b"]).value.isDone)
        #expect(went == [Place("line/a%2Fb"), Place("line/a%2Fb")] && went[0] != Place("line/a/b"))
    }

    @Test("a name with anything in it has its screen, opened from a panel, from a link, or from what was kept")
    func names() async throws {
        let phone = Phone(), app = phone.app, at = "line/50%25%20off%2Fspring%20caf%C3%A9", asked = "desk/\(at)"
        let kept = { (text: String) in try JSONDecoder().decode([Place].self, from: Data("[\"\(text)\"]".utf8))[0] }
        let link = try #require(app.open(link: URL(string: "appd-screen://open?at=" + "http://host/library/main/\(asked)".inAddress)!))
        for place in [JSON.string(at).place, link, app.place("http://host/library/main/\(asked)"), try kept(at)] { #expect(place.map(app.screen) === app.screen(Place(at))) }
        await phone.shows(link)
        #expect(phone.host.reads.last!.path.split(separator: "?")[0] == asked)
        // Kept by an app from before, when names were written plainly.
        #expect(try kept("line/50% off") == Place("line/50%25%20off") && app.ways[1].holds(link))
    }

    @Test("what somebody was shown is not there for whoever comes after them, with no connection neither")
    func others() async {
        let phone = Phone()
        phone.host.lines = ["Ada"]
        let (home, view) = await phone.shows(), (line, _) = await phone.shows(Place("line/7"))
        view.cancel()
        await until { !home.shown }
        #expect(home.lines == ["Ada"] && line.state == .here)
        (phone.host.blind, phone.host.letsIn) = (.cut, false)
        #expect(await line.action(Host.enter, in: "line").press(["pin": "1234"]).value.isDone)
        await until { line.state == .away }
        #expect(line.state == .away && line.panels.isEmpty)
        #expect(home.state == .opening && home.panels.isEmpty, "nor where the app kept the screen")
    }

    @Test("a place that is no screen's, and one that cannot be read without a connection")
    func missing() async {
        let phone = Phone(), (nowhere, _) = await phone.shows(Place("nowhere"))
        #expect(nowhere.state == .missing && nowhere.panels.isEmpty)
        phone.host.blind = .cut
        let (line, _) = await phone.shows(Place("line/7"))
        #expect(line.state == .away && phone.app.away)
        phone.host.blind = nil
        await line.refresh()
        #expect(line.state == .here && line.title == "Line 7" && !phone.app.away)
        phone.host.blind = .cut
        await line.refresh()
        #expect(line.state == .here && line.title == "Line 7" && phone.app.away, "what was there stays")
    }

    @Test("whose a screen is says how much room there is around its panels, and a panel whether it goes to the edge")
    func room() async {
        let phone = Phone(), (line, _) = await phone.shows(Place("line/7")), (home, _) = await phone.shows()
        #expect(line.gap == 24 && line.padding == 0 && line.panels[0].edge)
        #expect(home.gap == nil && home.padding == nil && home.panels.allSatisfy { !$0.edge })
    }

    @Test("a screen hears of what changes while it is shown, and shows what it had when it is shown again")
    func hears() async {
        let phone = Phone(), (home, view) = await phone.shows(), watch = phone.host.reads.last!.watch!
        #expect(watch.hasPrefix("w1/s1;n="))
        phone.host.lines = ["Ada"]
        phone.host.say(["changed": ["s1"]])
        await until { home.lines == ["Ada"] }
        #expect(home.lines == ["Ada"])
        let reads = phone.host.reads.count
        phone.host.say(["changed": ["s2"]])
        try? await Task.sleep(for: .milliseconds(30))
        #expect(phone.host.reads.count == reads, "that was another screen")
        view.cancel()
        await until { !home.shown }
        phone.host.lines = ["Ada", "Grace"]
        phone.host.say(["changed": ["s1"]])
        try? await Task.sleep(for: .milliseconds(30))
        #expect(phone.host.reads.count == reads && home.lines == ["Ada"], "nobody looks at it")
        phone.host.held = ["desk"]
        let again = Task { await home.show() }
        await until { phone.host.reads.count > reads }
        #expect(home.state == .here && home.lines == ["Ada"])
        phone.host.held = []
        await until { home.lines == ["Ada", "Grace"] }
        #expect(home.lines == ["Ada", "Grace"])
        again.cancel()
    }

    @Test("two that are shown at once have a watch each, and one that takes the place of another takes its name")
    func several() async {
        let phone = Phone(), (home, view) = await phone.shows(), (line, _) = await phone.shows(Place("line/7"))
        #expect([home.name, line.name] == ["s1", "s2"])
        view.cancel()
        await until { !home.shown }
        #expect((await phone.shows(Place("line/8"))).screen.name == "s1")
    }

    @Test("whoever turns the phone has not left the screen")
    func turned() async {
        let phone = Phone(), (home, view) = await phone.shows()
        phone.host.faults = [.broken]
        _ = await home.action(Host.sign).press(["name": "Ada"]).value
        view.cancel()
        let turned = Task { await home.show() }
        try? await Task.sleep(for: .milliseconds(30))
        #expect(home.shown && home.action(Host.sign).outcome != nil)
        turned.cancel()
        await until { !home.shown }
        #expect(home.action(Host.sign).outcome == nil)
    }

    @Test("an answer that comes late does not take the place of a later one")
    func late() async {
        let phone = Phone(), (home, _) = await phone.shows()
        phone.host.held = ["desk"]
        let slow = Task { await home.refresh() }
        await until { phone.host.reads.count == 4 }
        #expect(await home.action(Host.sign).press(["name": "Ada"]).value.isDone)
        #expect(home.lines == ["Ada"])
        let seen = Seen { home.lines }
        phone.host.held = []
        await slow.value
        #expect(home.lines == ["Ada"] && seen.changes == 0)
    }

    @Test("what is chosen in one panel is there for a button in another, and draws nothing again")
    func puts() async {
        let phone = Phone(), (home, _) = await phone.shows(), ink = home.panels.first { $0.name == "ink" }!
        let seen = Seen { (home.panels, home.action(Host.sign)) }
        ink.put("colour", "blue")
        try? await Task.sleep(for: .milliseconds(20))
        #expect(seen.changes == 0)
        _ = await home.action(Host.sign).press(["name": "Ada"]).value
        _ = await home.action(Host.sign).press(["name": "Grace", "ink/colour": "black"]).value
        ink.put("colour", nil)
        _ = await home.action(Host.sign).press(["name": "Emmy", "copies": 2, "desk": "two"]).value
        #expect(phone.host.changes.map(\.body) == [
            ["by": ["name": "Ada"], "ink": "blue", "desk": "one"], ["by": ["name": "Grace"], "ink": "black", "desk": "one"],
            ["by": ["name": "Emmy"], "ink": .null, "desk": "one", "copies": .number(2)],
        ])
    }

    @Test("only what shows a button is drawn again for it")
    func draws() async {
        // A view has its panel. The list of panels is another one as soon as there is a line more.
        let phone = Phone(), (home, _) = await phone.shows(), signing = home.panels.first { $0.name == "signing" }!
        phone.host.held = ["lines"]
        let sign = Seen { signing.action(Host.sign) }, look = Seen { signing.action(Host.look) }, letters = Seen { home.letters }
        signing.action(Host.sign).press(["name": "Ada"])
        await until { sign.changes > 0 }
        #expect(sign.now().sending && look.changes == 0 && letters.changes == 0)
        phone.host.held = []
        await until { sign.now().outcome != nil }
        #expect(look.changes == 0)
    }

    @Test("what is handed over can be a text, a number, a date or a type of one's own, and be bound to a text field")
    func values() throws {
        struct Copy: Encodable { let shelf: String, count: Int }
        var typed: Values = ["due": Date(timeIntervalSince1970: 0), "copies": 2, "late": true, "tags": ["a", "b"], "copy": Copy(shelf: "A3", count: 1), "none": nil as String?]
        #expect(JSON(encoding: typed) == ["due": "1970-01-01T00:00:00Z", "copies": .number(2), "late": true, "tags": ["a", "b"], "copy": ["shelf": "A3", "count": .number(1)], "none": .null])
        #expect(typed.reader == "")
        typed.reader = "Ada"
        typed["due"] = "1 May"
        #expect(typed["reader"] == "Ada" && typed.due == "1 May" && typed != [:])
        #expect(try JSONDecoder().decode(JSON.self, from: JSONEncoder().encode(typed)) == JSON(encoding: typed))
    }

    @Test("a piece can be read into a type of one's own, and its buttons be pressed all the same")
    func types() async throws {
        struct Button: Codable { let label, method, path: String, body: [String: String] }
        struct Desk: Decodable { let bell: Button, to: String, due: Date }
        struct Letter: Encodable { var letter: String; var after: Int? = nil }
        let phone = Phone(), (home, _) = await phone.shows(), panel = home.panels[0]
        let piece: JSON = ["bell": Host.button("Ring", "POST", "letters", ["by": "desk"]), "to": "line/7", "due": "2026-05-01T00:00:00Z"]
        let desk = try #require(panel.read(Desk.self, piece))
        #expect(Place(desk.to) == piece["to"].place && desk.due.timeIntervalSince1970 == 1_777_593_600)
        let outcome = await panel.action(desk.bell).press(Letter(letter: "R")).value
        #expect(phone.host.changes[0].body == ["by": "desk", "letter": "R"])
        guard case .done(let done) = outcome else { return #expect(Bool(false)) }
        #expect(try done.answer.read([String: String].self) == ["letters": "R"])
        // A component that is newer than the app: one field more is passed over, one that is gone costs this piece only.
        #expect(panel.read(Desk.self, ["bell": piece["bell"], "to": "line/8", "due": "2026-05-01T00:00:00Z", "rings": "3"])?.to == "line/8")
        #expect(panel.read(Desk.self, ["to": "line/7"]) == nil)
    }

    @Test("a part of a request is called by the input that filled it, and else by what it is")
    func parts() {
        let body: JSON = ["due": ["$value": "dueBack"], "reader": ["email": ["$value": "mail"], "card": "7"], "copies": [["$value": "first"], "x"]]
        #expect(["due", "due.year", "reader.email", "reader.card", "copies.0", "copies.1", "copies.9", "other"].map(body.input) == ["dueBack", "dueBack.year", "mail", "reader.card", "first", "copies.1", "copies.9", "other"])
        #expect(body.asks == ["dueBack", "first", "mail"])
    }
}

/// An app that says whose certificates it believes: nothing on the device but its node can ask at the application's address then.
@Suite struct AuthorityTests {
    @Test func whatIsAtTheApplicationsAddressIsAskedThroughItsNode() {
        Node.asks("https://books.example:8443", "library", at: "http://127.0.0.1:4711/@library/")
        let cover = URL(string: "https://books.example:8443/library/covers/emma-640.webp")!, through = Node.request(for: cover, with: "/app/authority.pem")
        #expect(through.url?.absoluteString == "http://127.0.0.1:4711/@library/library/covers/emma-640.webp")
        #expect(through.value(forHTTPHeaderField: "x-appd-word") == Node.word)
        // Somebody else's address is asked as it is, and is not told the word.
        for other in ["https://books.example:8443/other/covers/emma.webp", "https://books.example/library/covers/emma.webp", "https://pictures.example/library/covers/emma.webp"] {
            let request = Node.request(for: URL(string: other)!, with: "/app/authority.pem")
            #expect(request.url?.absoluteString == other); #expect(request.value(forHTTPHeaderField: "x-appd-word") == nil)
        }
        // And so is everything where the app says no authority.
        #expect(Node.request(for: cover, with: nil).url == cover)
    }
    @Test func theAuthorityIsAFileOfTheApp() {
        let app = URL(fileURLWithPath: "/apps/Library.app")
        #expect(Node.authority(said: "authority.pem", in: app) == "/apps/Library.app/authority.pem")
        #expect(Node.authority(said: nil, in: app) == nil)
    }
    @Test func whereAnApplicationKeepsItsPicturesMayBeSaidWithoutItsHost() {
        let site = Site(base: "http://127.0.0.1:4711/@library/library/main/", home: "https://books.example:8443/library/main/", kind: "desk", node: nil)
        #expect(site.whole("/library/covers") == "https://books.example:8443/library/covers")
        #expect(site.whole("https://pictures.example/covers") == "https://pictures.example/covers"); #expect(site.whole("") == "")
    }
}

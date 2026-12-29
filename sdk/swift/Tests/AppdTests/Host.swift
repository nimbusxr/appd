@testable import Appd
import Foundation

/// What stands in for a host: a guest book, and all that can go wrong on the
/// way to it. Like a host it does each change once, by its key.
@MainActor final class Host: Wire {
    struct Asked {
        let method: String, path: String, body: JSON, key: String, then: String?, watch: String?, session: String?
        /// The screen that is to be of whoever the answer lets in, after the property that has their session.
        var theirs: String?
        /// What whoever asks says that they have.
        var has: [String] { URLComponents(string: path)?.queryItems?.first { $0.name == "have" }?.value?.split(separator: "|").map(String.init) ?? [] }
    }
    enum Fault { case silent, silentOnceDone, cut, stranger(Int), again, offline, broken, unknown }
    /// What was asked for together, each time: what each of these was, as if it had come by itself, and what came with all of them. An
    /// older host knows nothing of it. And how many of them are done before it says how far it is.
    private(set) var lists: [(all: [Asked], then: String?)] = []
    var older = false, most = 32
    /// An older host knows nothing of a screen for whoever its answer lets in.
    var letsIn = true

    // What is in the book, and what was asked for.
    var lines: [String] = [], letters = "", ink: [String] = []
    /// What the application is called; and which one it says once that whoever asks has, though they never said so.
    var brand = "Library", claims: String?
    private(set) var asked: [Asked] = []
    var changes: [Asked] { asked.filter { $0.method != "GET" } }
    /// The screens that were asked for, and what only looks.
    var reads: [Asked] { asked.filter { $0.method == "GET" && !$0.path.hasPrefix("found") && !$0.path.hasPrefix("_present") && !$0.path.hasPrefix("_shown") } }
    var looks: [Asked] { asked.filter { $0.path.hasPrefix("found") } }
    private var done: [String: (Int, JSON)] = [:]

    /// What goes wrong with changes, one after another; and with reads, for as long as it is there.
    var faults: [Fault] = [], blind: Fault?
    /// What is asked for at these addresses waits here until it is let through; and what this says is to wait.
    var held: Set<String> = [], waits: (Asked) -> Bool = { _ in false }
    /// What waited here when whoever had asked for it did not want to know any more.
    private(set) var given: [Asked] = []
    /// The session that the shell gives to whoever comes with none.
    var hands: String?
    /// Where a fee is paid.
    var fee = ""
    /// A node that is cut off says it.
    var alone = false
    /// One that it does not know any more; and how often the node was told that whoever used it has left.
    var over: String?
    private(set) var left = 0
    /// How often the node was asked how it is doing.
    private(set) var wasAsked = 0
    /// In how many seconds whoever is to come again may do so.
    var moment = 1
    /// A node with no connection: a line is kept, a letter is done by itself, and a list says what became of each.
    var node = false, outbox: [[String: JSON]] = []
    /// What the node answers when it is asked for that list: 503 as often as this says, and then this.
    var later = 0, listing = 200

    /// What the node was to sign, or why it cannot, and for how many milliseconds what it signs is good; what it says that it signed; and
    /// whether something was done for what another device handed over.
    var signed: [JSON] = [], cannot: String?, holds = 600_000.0, presented: [JSON] = [], did = false
    func answers(_ id: String, _ says: String) {
        presented = presented.map { $0["id"].text == id ? $0.with("slip", ["says": .string(says), "by": "the desk"]) : $0 }
        slip = ["consent": .string(id), "says": .string(says)]
    }
    private var slip = JSON.null
    private func hands(_ asks: Asked) -> (Int, JSON)? {
        switch (asks.method, asks.path) {
        case ("GET", "_present"): return (200, ["presentations": .array(presented)])
        case ("POST", "_present"):
            if let cannot { return (404, ["error": ["code": "NO_NODE", "message": .string(cannot)]]) }
            signed.append(asks.body)
            let id = JSON.string("\(signed.count)"), now = (Date.now.timeIntervalSince1970 * 1000).rounded()
            presented.insert(["id": id, "for": asks.body["for"], "slip": .null], at: 0)
            return (201, ["id": id, "for": asks.body["for"], "agrees": asks.body["agrees"], "made": .number(now), "expires": .number(now + holds), "code": .string("APPD1:\(signed.count)")])
        case ("POST", "_read"): return (201, asks.body["code"] == "APPD1:SLIP" ? ["slip": slip] : ["shown": ["id": "7"]])
        case ("GET", "_shown/7"): return (200, ["agrees": "Strike out Ada in the guest book", "slip": did ? ["code": "APPD1:DONE"] : .null])
        default: return nil
        }
    }

    // ---- how a request comes in ---------------------------------------------------------------

    nonisolated func ask(_ request: URLRequest) async throws -> (JSON, HTTPURLResponse) { try await answer(request) }

    private func answer(_ request: URLRequest) async throws -> (JSON, HTTPURLResponse) {
        let url = request.url!.absoluteString, header = { (name: String) in request.value(forHTTPHeaderField: name) }
        if url.hasSuffix("/here/leave") { left += 1 }
        if url == "http://host/_edge/nodes/here" { wasAsked += 1 }
        if url.hasPrefix("http://host/_edge/nodes/here") { return reply(200, told(String(url.dropFirst("http://host/_edge/nodes/here".count))), [:], request) }
        if url == "http://host/library/_together" { return try await several(JSON(data: request.httpBody ?? Data()), request) }
        let path = String(url.dropFirst("http://host/library/main/".count)), at = String(path.split(separator: "?")[0])
        let asks = Asked(method: request.httpMethod!, path: path, body: request.httpBody.map(JSON.init(data:)) ?? .null, key: header("idempotency-key") ?? "", then: header("x-then"), watch: header("x-watch"), session: header("authorization").map { String($0.dropFirst(7)) }, theirs: header("x-then-as"))
        asked.append(asks)
        // Everybody's own: of what somebody else did, nothing is said.
        if path == "_changes" {
            if later > 0 { later -= 1; return reply(503, ["error": ["code": "ASK_AGAIN"]], [:], request) }
            return reply(listing, ["changes": .array(outbox.filter { $0["session"]?.text ?? "" == asks.session ?? "" }.map { JSON.object($0.filter { !["session", "body"].contains($0.key) }) })], [:], request)
        }
        if let (status, said) = hands(asks) { return reply(status, said, [:], request) }
        // A read says how it was when it was asked for, however long that takes to arrive.
        let seen = asks.method != "GET" ? .null : (asks.session == nil || asks.session == over) && hands != nil ? view(path, asks.has).with("session", ["token": .string(hands!)]) : view(path, asks.has)
        while held.contains(at) || waits(asks) { do { try await Task.sleep(for: .milliseconds(1)) } catch { given.append(asks); throw error } }
        if at == "found" { let (status, said) = find(asks.method == "GET" ? URLComponents(string: url)!.queryItems!.last { $0.name == "word" }?.value ?? "" : asks.body["word"].text); return reply(status, said, [:], request) }
        if asks.method == "GET" { return try wrong(blind, request) ?? reply(200, seen, alone ? ["x-appd-offline": "true"] : [:], request) }

        let fault = faults.isEmpty ? nil : faults.removeFirst()
        if case .silentOnceDone? = fault { _ = change(asks); throw URLError(.networkConnectionLost) }
        if let answer = try wrong(fault, request) { return answer }
        if node { return keep(asks, request) }
        let (status, said) = change(asks)
        return joined(status, said, [:], request)
    }

    private func several(_ said: JSON, _ request: URLRequest) async throws -> (JSON, HTTPURLResponse) {
        let header = { (name: String) in request.value(forHTTPHeaderField: name) }
        let all = said["asks"].list.map { Asked(method: $0["method"].text, path: String($0["path"].text.dropFirst()), body: JSON(data: Data($0["body"].text.utf8)), key: $0["key"].text, then: nil, watch: header("x-watch"), session: header("authorization")) }
        lists.append((all, header("x-then")))
        if older { return reply(404, ["error": ["code": "NO_ROUTE"]], [:], request) }
        while all.contains(where: { held.contains($0.path) || waits($0) }) { try await Task.sleep(for: .milliseconds(1)) }
        let fault = faults.isEmpty ? nil : faults.removeFirst()
        if case .silentOnceDone? = fault { for one in all { _ = change(one) }; throw URLError(.networkConnectionLost) }
        if case .offline? = fault {} else if let answer = try wrong(fault, request) { return answer }
        var answers: [JSON] = []
        for one in all.prefix(most) {
            asked.append(one)
            let (body, http): (JSON, HTTPURLResponse)
            if case .offline? = fault, answers.count == 1 { (body, http) = try wrong(fault, request)! } else if node { (body, http) = keep(one, URLRequest(url: request.url!)) } else {
                let (status, said) = change(one)
                (body, http) = reply(status, said, [:], request)
            }
            var headers: [String: JSON] = [:]
            for name in ["x-appd-pending", "x-appd-offline"] { headers[name] = http.value(forHTTPHeaderField: name).map(JSON.string) }
            answers.append(["status": .number(Double(http.statusCode)), "headers": .object(headers), "answer": body])
            if http.statusCode == 503 { break }
        }
        return reply(200, ["answers": .array(answers), "then": header("x-then").map { view($0) } ?? .null], node ? ["x-appd-offline": "true"] : [:], request)
    }

    private func wrong(_ fault: Fault?, _ request: URLRequest) throws -> (JSON, HTTPURLResponse)? {
        switch fault {
        case .silent: throw URLError(.timedOut)
        case .cut: throw URLError(.notConnectedToInternet)
        case .stranger(let status): return ("<h1>Back soon</h1>", HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil, headerFields: ["retry-after": "1"])!)
        case .again: return reply(503, ["error": ["code": "ASK_AGAIN", "message": "In a moment"]], ["retry-after": "\(moment)"], request)
        case .offline: return reply(503, ["error": ["code": "OFFLINE", "message": "This needs a connection"]], [:], request)
        case .unknown: return reply(409, ["error": ["code": "HALF_DONE", "message": "How far it got is not known"]], [:], request)
        case .broken: return reply(502, ["error": ["code": "COMPONENT_ERROR", "message": "It broke down"]], [:], request)
        case .silentOnceDone, nil: return nil
        }
    }
    private func reply(_ status: Int, _ body: JSON, _ headers: [String: String], _ request: URLRequest) -> (JSON, HTTPURLResponse) {
        (body, HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil, headerFields: headers.merging(["x-appd": "1"]) { $1 })!)
    }
    /// With the screen beside it, where that was asked for.
    private func joined(_ status: Int, _ said: JSON, _ headers: [String: String], _ request: URLRequest) -> (JSON, HTTPURLResponse) {
        let theirs = request.value(forHTTPHeaderField: "x-then-as").map { $0.split(separator: " ").map(String.init) }, lets = letsIn && !node && theirs.map { !said[$0[0]].isNull } == true
        guard let then = lets ? theirs?.last : request.value(forHTTPHeaderField: "x-then") else { return reply(status, said, headers, request) }
        return reply(status, ["status": .number(Double(status)), "answer": said, "then": view(then)], headers, request)
    }

    // ---- the guest book -----------------------------------------------------------------------

    private func change(_ asks: Asked) -> (Int, JSON) {
        if let before = done[asks.key] { return before }
        let answer = act(asks)
        done[asks.key] = answer
        return answer
    }
    private func act(_ asks: Asked) -> (Int, JSON) {
        switch (asks.method, asks.path) {
        case ("POST", "lines"):
            let name = asks.body["by"]["name"].text
            guard name.count > 1 else { return (422, ["error": ["code": "REFUSED", "message": "Nobody is called that", "why": "short", "fields": ["by.name": "At least two letters", "place": "Not here"]]]) }
            lines.append(name)
            ink.append(asks.body["ink"].text)
            return (201, ["n": .number(Double(lines.count)), "name": .string(name)])
        case ("POST", "letters"):
            letters += asks.body["letter"].text
            return (200, ["letters": .string(letters)])
        case ("POST", "enter"): return (200, ["token": "ada"])
        case ("POST", "papers"): return (201, ["n": .number(7)])
        // What it costs is paid at an address outside, if it says one. Whoever was there has paid.
        case ("POST", "fees"): return (200, fee.isEmpty || asks.body["came"].has("said") ? ["paid": true] : ["address": .string(fee)])
        case ("DELETE", _):
            let name = String(asks.path.dropFirst("lines/".count))
            guard let at = lines.firstIndex(of: name) else { return (404, ["error": ["message": "that line is struck out already"]]) }
            lines.remove(at: at)
            return (200, [:])
        default: return (404, ["error": ["message": "no such thing"]])
        }
    }

    /// Looks for the lines that have a word in them.
    private func find(_ word: String) -> (Int, JSON) {
        let found = lines.filter { $0.contains(word) }
        if word.isEmpty { return (422, ["error": ["message": "What for?", "fields": ["word": "At least one letter"]]]) }
        return (200, ["n": .number(Double(found.count)), "lines": .array(found.map(JSON.string))])
    }

    static func button(_ label: String, _ method: String, _ path: String, _ body: JSON? = nil, _ more: [String: JSON] = [:]) -> JSON {
        var it: [String: JSON] = ["label": .string(label), "method": .string(method), "path": .string(path)]
        it["body"] = body
        return .object(it.merging(more) { $1 })
    }
    static let sign = button("Sign", "POST", "lines", ["by": ["name": ["$value": "name"]], "ink": ["$value": "ink/colour"], "desk": "one"], ["done": "Thank you, {name}"])
    static let look = button("Sign and read it", "POST", "lines", ["by": ["name": ["$value": "name"]]], ["go": "line/{n}"])
    static func letter(_ letter: String) -> JSON { button(letter, "POST", "letters", ["letter": .string(letter)], ["each": true]) }
    static let enter = button("Come in", "POST", "enter", ["pin": ["$value": "pin"]], ["session": "token"])
    static let leave = button("Go", "POST", "enter", nil, ["session": "nobody"])
    static let find = button("Find", "GET", "found?from=1", ["word": ["$value": "word"], "none": .null], ["done": "{n} found"])
    static let search = button("Search", "QUERY", "found?from=1", ["word": ["$value": "word"]], ["done": "{n} found"])
    static func strike(_ name: String) -> JSON { button("Strike out", "DELETE", "lines/\(name)") }

    private func view(_ path: String, _ has: [String] = []) -> JSON {
        let at = path.split(separator: "?")[0].split(separator: "/").dropFirst().joined(separator: "/")
        func panel(_ id: String, _ blocks: [JSON]) -> JSON { ["from": "main/guestbook", "id": .string(id), "slot": "main", "version": .string("\(id) \(lines) \(letters)"), "blocks": .array(blocks)] }
        let same = claims ?? (has.contains("shell=\(brand)") ? brand : nil)
        claims = nil
        let shell: JSON = same.map { ["same": true, "version": .string($0)] } ?? ["kind": "desk", "brand": .string(brand), "home": "home", "shown": "shown", "version": .string(brand)]
        let nav: JSON = [["from": "main/guestbook", "id": "book", "label": "Guest book", "to": "home"], ["from": "main/guestbook", "id": "line", "label": "Lines", "to": "line", "badge": .string("\(lines.count)")]]
        if at == "nowhere" { return ["shell": shell, "nav": nav, "screen": ["name": .null, "title": .null], "panels": []] }
        if at.hasPrefix("line/") { return ["shell": shell, "nav": nav, "screen": ["name": "line", "title": .string("Line \(at.dropFirst(5))"), "gap": .number(24), "padding": .number(0)], "panels": [panel("line", [["text": "a line"]]).with("edge", .bool(true))]] }
        return ["shell": shell, "nav": nav, "screen": ["name": "home", "title": "Guest book"], "panels": [
            panel("signing", [["action": Self.sign], ["action": Self.look]]), panel("ink", [["choice": ["name": "colour"]]]),
            panel("letters", [["text": .string(letters)]]), panel("lines", [["items": .array(lines.map { ["title": .string($0), "remove": Self.strike($0)] })]]),
        ]]
    }

    // ---- a node that is cut off ----------------------------------------------------------------

    private func keep(_ asks: Asked, _ request: URLRequest) -> (JSON, HTTPURLResponse) {
        if asks.method == "DELETE" { return reply(503, ["error": ["code": "OFFLINE", "message": "This needs a connection"]], [:], request) }
        let (status, said) = asks.path == "lines" ? (202, ["pending": true, "id": .string(asks.key)]) : change(asks)
        if !outbox.contains(where: { $0["id"]?.text == asks.key }) { outbox.append(["id": .string(asks.key), "path": .string(asks.path), "body": asks.body, "session": .string(asks.session ?? ""), "state": "pending"]) }
        return joined(status, said, ["x-appd-pending": asks.key, "x-appd-offline": "true"], request)
    }
    /// There is a connection again: everything that waited is sent.
    func back() {
        node = false
        for (at, one) in outbox.enumerated() where one["state"] == "pending" {
            let (status, answer) = change(Asked(method: "POST", path: one["path"]!.text, body: one["body"]!, key: one["id"]!.text, then: nil, watch: nil, session: nil))
            outbox[at].merge(["state": status < 300 ? "applied" : "refused", "status": .number(Double(status)), "answer": answer]) { $1 }
        }
    }
    private func told(_ about: String) -> JSON {
        let count = { (state: String) in JSON.number(Double(self.outbox.filter { $0["state"]?.text == state }.count)) }
        return ["link": .string(node ? "down" : "up"), "components": ["main/desk 1.0.0"], "outbox": ["pending": count("pending"), "applied": count("applied"), "refused": count("refused")]]
    }

    // ---- what is said on the socket -------------------------------------------------------------

    private var socket: AsyncStream<JSON>.Continuation?
    nonisolated func hear(_ request: URLRequest) -> AsyncStream<JSON> {
        AsyncStream { heard in Task { @MainActor in socket = heard; heard.yield(["watch": "w1"]) } }
    }
    func say(_ what: JSON) { socket?.yield(what) }
}

private extension JSON {
    func with(_ name: String, _ value: JSON) -> JSON { if case .object(let all) = self { .object(all.merging([name: value]) { $1 }) } else { self } }
}
extension JSON: ExpressibleByStringLiteral, ExpressibleByArrayLiteral, ExpressibleByDictionaryLiteral, ExpressibleByBooleanLiteral {
    public init(stringLiteral value: String) { self = .string(value) }
    public init(arrayLiteral elements: JSON...) { self = .array(elements) }
    public init(dictionaryLiteral elements: (String, JSON)...) { self = .object(Dictionary(uniqueKeysWithValues: elements)) }
    public init(booleanLiteral value: Bool) { self = .bool(value) }
}

/// A phone that has the guest book open. What its app keeps outlives the app: `again` is the app killed and opened again.
/// The time that whoever waits for an answer has, which goes by when a test says so.
@MainActor final class Clock {
    private(set) var now = 0.0, asked = 0
    func goesBy(_ seconds: Double) async throws {
        let until = now + seconds
        asked += 1
        while now < until - 1e-6 { try await Task.sleep(for: .milliseconds(1)) }
    }
    /// And then whoever has something to say has said it.
    func passes(_ seconds: Double) async {
        now += seconds
        try? await Task.sleep(for: .milliseconds(20))
    }
}

@MainActor final class Phone {
    let host = Host(), clock = Clock()
    private(set) var app: AppdApp
    /// `patience`: for how many seconds it is asked again while nobody answers. Long, unless a test is about giving up: a
    /// computer that has much to do stands still for a moment now and then.
    private let node: Bool, patience: Double, name = "appd-tests-\(UUID().uuidString)"
    /// Its settings, which go into a backup, and its safe, which doesn't.
    let defaults: UserDefaults, safe: Pocket
    private var shows: [Task<Void, Never>] = []

    /// `had`: what is among its settings already. `safe`: the one of a phone that was there before.
    init(node: Bool = false, patience: Double = 20, had: [String: Any] = [:], safe: Pocket = Pocket()) {
        (self.node, self.patience, self.safe) = (node, patience, safe)
        defaults = UserDefaults(suiteName: name)!
        for (name, value) in had { defaults.set(value, forKey: name) }
        app = Self.app(host, defaults, safe, node, patience, clock)
    }
    func again() {
        for task in shows { task.cancel() }
        app = Self.app(host, defaults, safe, node, patience, clock)
    }
    /// What a backup of the app has of its settings.
    var settings: [String: Any] { defaults.persistentDomain(forName: name) ?? [:] }
    deinit { UserDefaults.standard.removePersistentDomain(forName: name) }

    private static func app(_ host: Host, _ defaults: UserDefaults, _ safe: Pocket, _ node: Bool, _ patience: Double, _ clock: Clock) -> AppdApp {
        let app = AppdApp(by: host, pace: Pace(patience: patience, goesBy: { try await clock.goesBy($0) }, wait: 0.01, look: 0.01, poll: 60, together: 0.005, stayed: 0.03), defaults: defaults, safe: safe)
        app.begin(site(node), keyed: node)
        return app
    }
    static func site(_ node: Bool, kind: String = "desk") -> Site {
        let home = "http://host/library/main/"
        return Site(base: home, home: home, kind: kind, node: node ? Node(base: home, status: URL(string: "http://host/_edge/nodes/here")!) : nil)
    }

    /// Shows a screen, as `.task { await screen.show() }` of a view does while the view is there.
    @discardableResult
    func shows(_ place: Place? = nil) async -> (screen: Screen, view: Task<Void, Never>) {
        let screen = app.screen(place ?? app.home), view = Task { await screen.show() }
        shows.append(view)
        // Until it is there, and is read once more because by now this device hears of changes.
        await until { screen.shown && host.reads.contains { $0.watch != nil } }
        await screen.refresh()
        return (screen, view)
    }
}

extension Screen {
    func action(_ said: JSON, in panel: String = "signing") -> Action { panels.first { $0.name == panel }!.action(said) }
    var lines: [String] { panels.first { $0.name == "lines" }?.pieces[0]["items"].list.map { $0["title"].text } ?? [] }
    var letters: String { panels.first { $0.name == "letters" }?.pieces[0]["text"].text ?? "" }
}

/// Waits until something is so, for a moment that is long for a computer.
@MainActor func until(_ what: () -> Bool) async {
    let end = Date.now.addingTimeInterval(5)
    while !what(), Date.now < end { try? await Task.sleep(for: .milliseconds(1)) }
}

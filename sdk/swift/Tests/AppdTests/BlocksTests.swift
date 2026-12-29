import Appd
@testable import AppdBlocks
import SwiftUI
import Testing

@MainActor @Suite(.serialized) struct BlocksTests {
    // ---- what is named to whoever hears the screen ---------------------------------------------

    /// What VoiceOver is told of one of these. (SwiftUI's own have no type to ask by.)
    private func told(_ one: Any, _ what: String) -> Any? { (one as? NSObject).flatMap { $0.responds(to: Selector(what)) ? $0.value(forKey: what) : nil } }
    /// All there is to come to in it, and what each is called.
    private func heard(in one: Any) -> [(name: String, one: Any)] {
        let name = ["accessibilityLabel", "accessibilityTitle", "accessibilityValue"].compactMap { told(one, $0) as? String }.first { !$0.isEmpty }
        return (name.map { [($0, one)] } ?? []) + (told(one, "accessibilityChildren") as? [Any] ?? []).flatMap(heard)
    }
    private func shown(_ blocks: String, wide: Double = 200, tall: Double = 200) throws -> NSWindow {
        let said = JSON(data: Data("[\(blocks)]".utf8))
        try #require(!said.list.isEmpty, "that is no JSON")
        let view = NSHostingView(rootView: Blocks(preview: said).frame(width: wide, height: tall, alignment: .topLeading))
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: wide, height: tall), styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        // (SwiftUI names nothing until somebody says, as VoiceOver does, that they listen.)
        NSApplication.shared.perform(NSSelectorFromString("accessibilitySetValue:forAttribute:"), with: true, with: "AXEnhancedUserInterface")
        return window
    }
    private func hears(_ names: [String], in window: NSWindow) async {
        var now: [String] = []
        await until { window.contentView!.layoutSubtreeIfNeeded(); now = heard(in: window.contentView!).map(\.name); return now == names }
        #expect(now == names, "\(now)")
    }
    private func press(_ name: String, in window: NSWindow) { _ = (heard(in: window.contentView!).first { $0.name == name }?.one as? NSObject)?.perform(NSSelectorFromString("accessibilityPerformPress")) }
    private static let beside = #"{ "text": { "value": "Beside" }, "press": { "put": { "out": true } }, "style": { "width": 50 } }"#

    @Test func whatIsCutOffIsNotNamed() async throws {
        let here = #"{ "column": { "children": [{ "text": { "value": "Here" } }, { "row": { "children": [{ "text": { "value": "Not for the ear" } }] }, "role": "none" }] }, "style": { "width": 100 } }"#, half = #"{ "text": { "value": "Half" }, "style": { "width": 120 } }"#
        let window = try shown(#"{ "row": { "children": [\#(here), \#(half), \#(Self.beside)] }, "style": { "width": 200, "overflow": "hidden" } }"#)
        await hears(["Here", "Half"], in: window)
    }
    @Test func whatCanBeScrolledToIsNamed() async throws {
        let rows = (0..<12).map { #"{ "text": { "value": "Row \#($0)" }, "style": { "height": 50 } }"# }.joined(separator: ", ")
        let window = try shown(#"{ "column": { "children": [{ "scroll": { "children": [\#(rows)] }, "style": { "height": 200 } }] }, "style": { "overflow": "hidden" } }"#)
        await hears((0..<12).map { "Row \($0)" }, in: window)
    }
    @Test func whatComesInIsNamedAgain() async throws {
        let come = #"{ "text": { "value": "Come" }, "press": { "put": { "in": true } }, "style": { "width": 100 } }"#
        let row = #"{ "row": { "children": [\#(come), \#(Self.beside)] }, "style": { "width": 300, "marginLeft": 0 }, "states": [{ "$value": "in", "equals": true, "style": { "marginLeft": -50 } }] }"#
        let window = try shown(#"{ "column": { "children": [\#(row)] }, "style": { "width": 100, "overflow": "hidden" } }"#)
        await hears(["Come"], in: window)
        press("Come", in: window)
        await hears(["Come", "Beside"], in: window)
    }

    @Test func oneOfSeveralIsHeardInItsGroupAndWhichIsChosen() async throws {
        let shelves = ["Top", "Middle"].map { #"{ "text": { "value": "\#($0)" }, "press": { "put": { "shelf": "\#($0)" } }, "role": "radio" }"# }.joined(separator: ", ")
        let window = try shown(#"{ "column": { "children": [\#(shelves)] }, "label": "Which shelf?", "values": { "shelf": "Middle" } }"#)
        let chosen = { self.heard(in: window.contentView!).filter { self.told($0.one, "isAccessibilitySelected") as? Bool == true }.map(\.name) }
        await hears(["Which shelf?", "Top", "Middle"], in: window)
        await until { chosen() == ["Middle"] }
        #expect(chosen() == ["Middle"])
        press("Top", in: window)
        await until { chosen() == ["Top"] }
        #expect(chosen() == ["Top"])
    }
    @Test func aNamedGroupKeepsWhatCanBeDoneInIt() async throws {
        let ways = #"{ "row": { "children": [{ "text": { "value": "Or" } }, \#(Self.beside), { "column": { "children": [{ "label": "Number", "input": { "name": "number" } }] } }] }, "label": "Ways to find a book" }"#
        await hears(["Ways to find a book", "Or", "Beside", "Number"], in: try shown(ways))
        let count = #"{ "row": { "children": [{ "text": { "value": "3" } }, { "text": { "value": "/ 5" } }] }, "label": "Three of five copies are here" }"#
        await hears(["Three of five copies are here"], in: try shown(count))
    }

    @Test func whatCanBePressedInAButtonIsReachable() async throws {
        let save = #"{ "text": { "value": "Save" }, "press": { "put": { "saved": true } } }"#, saved = #"{ "text": { "value": "It is saved" }, "show": { "$value": "saved", "equals": true } }"#, opened = #"{ "text": { "value": "It is open" }, "show": { "$value": "open", "equals": true } }"#
        for label in ["", #", "label": "Emma, on a shelf""#] {
            let window = try shown(#"{ "column": { "children": [{ "column": { "children": [{ "text": { "value": "Emma" } }, { "row": { "children": [{ "text": { "value": "Jane Austen" } }, \#(save)] } }] }, "press": { "put": { "open": true } }\#(label) }, \#(opened), \#(saved)] } }"#)
            let name = label.isEmpty ? "Emma, Jane Austen" : "Emma, on a shelf"
            await hears([name, "Save"], in: window)
            press("Save", in: window); await hears([name, "Save", "It is saved"], in: window)
            press(name, in: window); await hears([name, "Save", "It is open", "It is saved"], in: window)
        }
    }

    @Test func aHeadingStaysAboveManyRows() async throws {
        let rows = (0..<200).map { #"{ "text": { "value": "Row \#($0)" }, "style": { "height": 40 } }"# }.joined(separator: ", ")
        let said = JSON(data: Data(#"[{ "column": { "children": [{ "text": { "value": "Books" }, "sticky": true, "style": { "height": 40 } }, \#(rows)] } }]"#.utf8))
        let view = NSHostingView(rootView: ScrollView { Blocks(preview: said) }.frame(width: 200, height: 200))
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 200, height: 200), styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        NSApplication.shared.perform(NSSelectorFromString("accessibilitySetValue:forAttribute:"), with: true, with: "AXEnhancedUserInterface")
        func inside(_ one: NSView) -> [NSView] { [one] + one.subviews.flatMap(inside) }
        var now: [String] = []
        let hears = { (name: String) in await until { view.layoutSubtreeIfNeeded(); now = heard(in: view).map(\.name); return now.contains(name) } }
        await hears("Row 1")
        #expect(now.contains("Books") && !now.contains("Row 150"), "\(now)")
        let page = try #require(inside(view).lazy.compactMap { $0 as? NSScrollView }.first)
        page.contentView.scroll(to: CGPoint(x: 0, y: 6000)); page.reflectScrolledClipView(page.contentView)
        await hears("Row 150")
        #expect(now.contains("Books") && !now.contains("Row 1"), "\(now)")
    }

    @Test func somebodyReadsTheFirstThatBeginsInViewOrTheInnermostThatGoesOnThere() {
        func at(_ top: CGFloat, _ bottom: CGFloat, _ left: CGFloat = 0, _ right: CGFloat = 300) -> CGRect { CGRect(x: left, y: top, width: right - left, height: bottom - top) }
        // A list in which the second row has two in it, and under it two beside each other.
        let all = [at(0, 200), at(0, 50), at(50, 110), at(60, 70), at(70, 110), at(110, 160), at(200, 250, 150), at(200, 250, 0, 150)]
        #expect([0, 10, 50, 65, 75, 150, 170, 200, 250].map { Standing.first(of: all, from: $0) } == [0, 1, 2, 3, 4, 5, 0, 7, nil])
        #expect(Standing.first(of: [at(10, 10), at(10, 20)], from: 5) == 1, "rows of no height are passed over")
    }
    /// What a page hears of where all that is in it stands.
    @MainActor private final class Heard { var now: [Standing.One] = [] }
    /// `few`: all of them are drawn. Of many only those near are, and there SwiftUI itself keeps in place what somebody reads: a page that heard of them would do it twice.
    @Test(arguments: [true, false], [false, true]) func aPageHearsByHowMuchThatWentFurtherDownWhichSomebodyReads(few: Bool, heading: Bool) async throws {
        let heard = Heard()
        func page(_ rows: [Int], above: CGFloat = 0) -> some View {
            let said = rows.map { #"{ "key": "row-\#($0)", "text": { "value": "Row \#($0)" }, "style": { "height": 40 } }"# }, first = #"{ "key": "all", "text": { "value": "Books" }, "sticky": \#(heading), "style": { "height": 40 } }"#
            return ScrollView {
                VStack(spacing: 0) { Color.red.frame(height: above); Blocks(preview: JSON(data: Data("[{ \"column\": { \"children\": [\(([first] + said).joined(separator: ", "))] } }]".utf8))).stands(as: "list", in: "page") }
                    .coordinateSpace(.named("page")).onPreferenceChange(Standing.self) { now in MainActor.assumeIsolated { heard.now = now } }
            }.frame(width: 200, height: 200)
        }
        let rows = Array(100..<(few ? 131 : 300)), view = NSHostingView(rootView: page(rows)), window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 200, height: 200), styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        func inside(_ one: NSView) -> [NSView] { [one] + one.subviews.flatMap(inside) }
        func settles(_ so: () -> Bool) async { await until { view.layoutSubtreeIfNeeded(); return so() } }
        await settles { few ? heard.now.count > 5 : !heard.now.isEmpty }
        let way = try #require(inside(view).lazy.compactMap { $0 as? NSScrollView }.first)
        way.contentView.scroll(to: CGPoint(x: 0, y: 810)); way.reflectScrolledClipView(way.contentView)
        // (The twentieth row is the first in view, and goes on above that.)
        await settles { !few || heard.now.contains { $0.frame.minY == 800 } }
        func moves(_ next: [Int], above: CGFloat = 0) async -> CGFloat {
            let was = heard.now; view.rootView = page(next, above: above); await settles { heard.now != was }
            return Standing.moved(in: "list", from: was, to: heard.now, edge: 810)
        }
        #expect(await moves([99] + rows) == (few ? 40 : 0))
        #expect(await moves(rows) == (few ? -40 : 0))
        #expect(await moves(Array(92..<100) + rows) == (few ? 320 : 0), "more than there is room for, all at once")
        #expect(await moves(rows) == (few ? -320 : 0))
        #expect(few || heard.now.count == 1, "of many none is heard of")
        #expect(await moves(rows, above: 30) == 0, "a panel that went further down took all that is in it along")
        #expect(Standing.panels(heard.now)["list"]?.minY == 30)
        #expect(await moves(rows.dropLast(), above: 30) == 0, "what goes at the end moves nothing")
        #expect(!heard.now.contains { $0.frame.minY == 30 && $0.frame.height == 40 } || !heading, "a heading that stays at the edge is not heard of")
    }

    // ---- whose it is --------------------------------------------------------------------------

    /// The piece "note": what was typed under "word", and what types there.
    private struct Note: PieceView {
        static var says = "", piece: Piece?
        let piece: Piece
        init(_ piece: Piece) { self.piece = piece }
        var body: some View { let word = piece.value("word").text, _ = (Self.says, Self.piece) = (word, piece); Text(verbatim: word) }
    }
    @Test func whatWasTypedIsNotThereForWhoeverSignsInNext() async throws {
        let phone = Phone(), (home, _) = await phone.shows(), panel = try #require(home.panels.first)
        let view = NSHostingView(rootView: Blocks(JSON(data: Data(#"[{ "piece": { "name": "note" } }]"#.utf8)), in: panel, pieces: ["note": Note.self]))
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 300), styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        let drawn = { (word: String) in await until { view.layoutSubtreeIfNeeded(); return Note.says == word } }
        await until { view.layoutSubtreeIfNeeded(); return Note.piece != nil }
        Note.piece?.put("word", "of Ada")
        await drawn("of Ada")
        #expect(await home.action(Host.enter).press(["pin": "1234"]).value.isDone && phone.app.who == 1)
        await drawn("")
        #expect(Note.says == "")
    }

    // ---- where things are ---------------------------------------------------------------------

    private final class Seen { var frames: [String: String] = [:] }
    /// Where the pieces called "a", "b" … are when these blocks are drawn so wide: "x y width height", in whole points.
    private func frames(_ blocks: String, width: Double = 300) async throws -> [String: String] {
        let said = JSON(data: Data("[\(blocks)]".utf8))
        try #require(!said.list.isEmpty, "that is no JSON")
        return try await frames(width: width) { Blocks(preview: said, pieces: $0) }
    }
    /// The piece "at": a place of the size it is told, which says where it is.
    private struct At: PieceView {
        static var seen = Seen()
        let piece: Piece
        init(_ piece: Piece) { self.piece = piece }
        var body: some View {
            let said = piece.says, seen = Self.seen
            Color.clear.frame(width: said["wide"].number.map { CGFloat($0) }, height: said["tall"].number.map { CGFloat($0) }).onGeometryChange(for: CGRect.self) { $0.frame(in: .named("all")) } action: {
                seen.frames[said["name"].text] = [$0.minX, $0.minY, $0.width, $0.height].map { "\(Int($0.rounded()))" }.joined(separator: " ")
            }
        }
    }
    /// Pieces that draw a block inside themselves: over all of their room, or as large as it is by itself.
    private struct Over: PieceView {
        let piece: Piece
        init(_ piece: Piece) { self.piece = piece }
        var body: some View { Color.clear.frame(width: 200, height: 100).overlay { piece.draw(piece.says) } }
    }
    private struct Pin: PieceView {
        let piece: Piece
        init(_ piece: Piece) { self.piece = piece }
        var body: some View { Color.clear.frame(width: 200, height: 100).overlay(alignment: .topLeading) { piece.draw(piece.says).fixedSize() } }
    }
    private func frames(width: Double, @ViewBuilder _ drawn: ([String: any PieceView.Type]) -> some View) async throws -> [String: String] {
        let seen = Seen()
        At.seen = seen
        let view = NSHostingView(rootView: drawn(["at": At.self, "over": Over.self, "pin": Pin.self]).frame(width: width, alignment: .topLeading).fixedSize(horizontal: false, vertical: true).coordinateSpace(name: "all"))
        view.frame = CGRect(x: 0, y: 0, width: width, height: 2000)
        let window = NSWindow(contentRect: view.frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        for _ in 0..<10 { view.layoutSubtreeIfNeeded(); try await Task.sleep(for: .milliseconds(5)) }
        return seen.frames
    }
    /// A block of that size, with the style given, whose place is looked at.
    private func at(_ name: String, _ wide: Double, _ tall: Double, _ style: String = "") -> String {
        #"{ "piece": { "name": "at", "says": { "name": "\#(name)", "wide": \#(wide), "tall": \#(tall) } }, "style": { \#(style) } }"#
    }

    @Test func lettersAreInTheMiddleOfTheirLine() async throws {
        // What stands on the same line as the letters, 10 tall, says where that line is.
        func beside(_ height: Double) -> String { #"{ "row": { "children": [{ "text": { "value": "7" }, "style": { "fontSize": 20, "lineHeight": \#(height) } }, \#(at("a", 10, 10))] }, "style": { "alignItems": "baseline", "height": 60 } }"# }
        func top(_ height: Double) async throws -> String? { try await frames(beside(height))["a"].map { String($0.split(separator: " ")[1]) } }
        #expect(try await top(2) == "17", "10 more above them than with half of that")
        #expect(try await top(1) == "7", "and in a line that is tighter than they are, as much above them as below")
    }
    @Test func aRowSharesWhatIsLeft() async throws {
        let row = #"{ "row": { "children": [\#(at("a", 40, 20)), { "column": { "children": [\#(at("b", 10, 30))] }, "style": { "flex": 1 } }, \#(at("c", 60, 10))] }, "style": { "gap": 10, "padding": 5, "alignItems": "center" } }"#
        #expect(try await frames(row) == ["a": "5 10 40 20", "b": "55 5 10 30", "c": "235 15 60 10"])
    }
    @Test func spaceBetweenAndAtTheEnd() async throws {
        let apart = { (how: String) in #"{ "row": { "children": [\#(self.at("a", 40, 20)), \#(self.at("b", 40, 20)), \#(self.at("c", 40, 20))] }, "style": { "justifyContent": "\#(how)" } }"# }
        #expect(try await frames(apart("space-between")) == ["a": "0 0 40 20", "b": "130 0 40 20", "c": "260 0 40 20"])
        #expect(try await frames(apart("end")) == ["a": "180 0 40 20", "b": "220 0 40 20", "c": "260 0 40 20"])
        #expect(try await frames(apart("space-evenly")) == ["a": "45 0 40 20", "b": "130 0 40 20", "c": "215 0 40 20"])
    }
    @Test func aWidthCanBeAShareAsInABrowser() async throws {
        let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/widths.json"), cases = JSON(data: try Data(contentsOf: file))["cases"].list
        #expect(cases.count > 10)
        for one in cases {
            guard case .object(let at) = one["at"] else { continue }
            #expect(try await frames(width: one["panel"].number ?? 300) { Blocks(preview: one["blocks"], pieces: $0) } == at.mapValues(\.text), "\(one["name"].text)")
        }
    }
    @Test func whatAConditionSaysOfAValue() throws {
        let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/conditions.json"), cases = JSON(data: try Data(contentsOf: file))["cases"].list
        #expect(cases.count > 10)
        for one in cases {
            let condition = Condition(one["condition"])
            for so in [true, false] { for it in one[so ? "holds" : "not"].list { #expect(condition.value.holds(it) == so, "\(one["name"].text): \(it)") } }
        }
    }
    @Test func howFaintABlockIsWhileItIsSent() throws {
        let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/conditions.json"), all = JSON(data: try Data(contentsOf: file))["sending"].list
        #expect(all.count > 5)
        for one in all {
            let it = Block.of(one["block"], id: "it", was: nil), says = [one["block"]["style"]] + it.states.filter { $0.holds.state == .sending }.map(\.style)
            #expect(says.compactMap { $0["opacity"].number }.last == one["opacity"].number, "\(one["name"].text)")
        }
    }
    @Test func whoseValueANameWithAPanelsIs() async throws {
        let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/conditions.json"), cases = JSON(data: try Data(contentsOf: file))["across"].list
        #expect(cases.count > 10)
        for one in cases {
            let (home, view) = await Phone().shows(), stages = ["loan": Stage(), "desk": Stage()], names = ["loan": "signing", "desk": "ink"]
            defer { view.cancel() }
            let here = { (name: String) in name.replacing("loan/", with: "signing/").replacing("desk/", with: "ink/") }
            let sees = one["sees"].list.map(\.list), entries = { (panel: JSON) in stages[panel.text]!.entries }
            func draws(_ name: String) throws {
                let panel = try #require(home.panels.first { $0.name == names[name] }), begins = one["begins"][name]
                _ = stages[name]!.take([["column": ["children": []], "values": begins.isNull ? .object([:]) : begins]], panel, Theme(), [:])
                // (Whoever draws it has asked for what it goes by before anything is put there.)
                for it in sees where it[0].text == name && one["late"].text != name { _ = entries(it[0]).value(here(it[1].text)) }
            }
            for name in ["loan", "desk"] where one["late"].text != name { try draws(name) }
            for it in one["put"].list.map(\.list) { entries(it[0]).put(here(it[1].text), it[2], in: stages[it[0].text]!.panel) }
            if !one["late"].isNull { try draws(one["late"].text) }
            for it in sees {
                #expect(entries(it[0]).value(here(it[1].text)) == it[2], "\(one["name"].text): \(it[1].text) in \(it[0].text)")
                if !it[2].isNull { #expect(entries(it[0]).holds(here(it[1].text), Condition.Value(equals: it[2])), "\(one["name"].text)") }
            }
        }
    }
    @Test func whatAnInputHasAfterSomebodyTyped() throws {
        let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/typed.json"), cases = JSON(data: try Data(contentsOf: file))["cases"].list
        #expect(cases.count > 10)
        for one in cases { #expect(one["typed"].list.reduce(.null) { Typed.read($1.text, one["kind"].text, was: $0) } == one["is"], "\(one["name"].text)") }
    }
    @Test func aDayHasItsYearOnlyWhereThatIsNotThisOne() throws {
        let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../schemas/days.json"), cases = JSON(data: try Data(contentsOf: file))["cases"].list
        #expect(cases.count > 10)
        for one in cases {
            let now = try Date(one["now"].text, strategy: .iso8601), zone = try #require(TimeZone(identifier: one["zone"].text))
            let is_ = one["date"].isNull ? Words.briefly(try Date(one["time"].text, strategy: .iso8601), in: zone, now: now, at: zone) : Words.day(one["date"].text, briefly: true, now: now, at: zone)
            #expect(is_ == one["is"].text, "\(one["name"].text)")
        }
    }
    @Test func aFieldThatAPressEmptiedIsAsIfNobodyTouchedIt() async throws {
        let view = NSHostingView(rootView: Blocks(preview: JSON(data: Data(#"[{ "input": { "name": "word", "kind": "number" } }, { "piece": { "name": "note" } }]"#.utf8)), pieces: ["note": Note.self]))
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 300), styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        let has = { (it: JSON) in await until { view.layoutSubtreeIfNeeded(); return Note.piece?.value("word") == it }; #expect(Note.piece?.value("word") == it) }
        await has(.null)
        let field = try #require(Self.field(in: view))
        window.makeFirstResponder(field)
        let editor = try #require(field.currentEditor())
        editor.insertText("12"); await has(.number(12))
        editor.selectAll(nil); editor.delete(nil); await has(.string(""))
        editor.insertText("7"); await has(.number(7))
        Note.piece?.put("word", .null)
        await until { view.layoutSubtreeIfNeeded(); return field.stringValue.isEmpty }
        #expect(field.stringValue.isEmpty)
        await has(.null)
    }
    private static func field(in view: NSView) -> NSTextField? { view as? NSTextField ?? view.subviews.lazy.compactMap(field).first }
    @Test func aShareInARowThatStopsAtEach() async throws {
        let last = #"{ "column": { "children": [\#(at("b", 10, 10, #""alignSelf": "end""#))] }, "style": { "width": "100%" } }"#
        for stops in ["", #", "snap": true"#] {
            #expect(try await frames(#"{ "scroll": { "direction": "row", "children": [\#(at("a", 100, 20)), \#(last)]\#(stops) } }"#)["b"] == "390 0 10 10", "\(stops)")
        }
    }
    @Test func aShareInALongList() async throws {
        let end = { (name: String) in #"{ "key": "\#(name)", "column": { "children": [\#(self.at(name, 10, 10, #""alignSelf": "end""#))] }, "style": { "width": "50%" } }"# }
        let many = { (one: String) in ([one] + (0..<45).map { #"{ "key": "\#($0)", "text": { "value": "" }, "style": { "width": 20, "height": 10 } }"# }).joined(separator: ", ") }
        #expect(try await frames(#"{ "column": { "children": [\#(many(end("a")))] }, "style": { "padding": 20 } }"#)["a"] == "140 20 10 10")
        #expect(try await frames(#"{ "scroll": { "children": [\#(many(end("a")))] }, "style": { "padding": 20, "height": 100 } }"#)["a"] == "140 20 10 10")
        #expect(try await frames(#"{ "scroll": { "direction": "row", "children": [\#(many(end("a")))] }, "style": { "paddingX": 20 } }"#)["a"] == "140 0 10 10")
        #expect(try await frames(#"{ "grid": { "columns": 2, "children": [\#(many(end("a")))] } }"#)["a"] == "65 0 10 10")
        // (Both of its numbers: two where there is room for one, three where there is room for three. So as a short one, of which `widths.json` has the cases.)
        let both = #"{ "grid": { "columns": 2, "minColumn": 260, "children": [\#(many(end("a")))] } }"#
        for (width, x) in [(300.0, "65"), (776, "184"), (780, "120")] { #expect(try await frames(both, width: width)["a"] == "\(x) 0 10 10", "\(width)") }
    }
    @Test func aRowThatWraps() async throws {
        let row = #"{ "row": { "children": [\#(at("a", 140, 20)), \#(at("b", 140, 30)), \#(at("c", 140, 20))] }, "style": { "gap": 10, "flexWrap": "wrap" } }"#
        #expect(try await frames(row) == ["a": "0 0 140 20", "b": "150 0 140 30", "c": "0 40 140 20"])
    }
    @Test func layersArePlacedByTheirEdges() async throws {
        let layers = #"{ "layers": { "children": [\#(at("a", 20, 20)), \#(at("b", 20, 20, #""right": 10, "bottom": 5"#)), \#(at("c", 20, 20, #""alignSelf": "center", "justifySelf": "center""#))] }, "style": { "height": 100, "padding": 8 } }"#
        // By an edge: that of the box, not of its padding.
        #expect(try await frames(layers) == ["a": "8 8 20 20", "b": "270 75 20 20", "c": "140 40 20 20"])
    }
    @Test func whatSaysNothingOfItsPlaceIsAsLargeAsTheLayers() async throws {
        let corner = { (name: String, style: String) in #"{ "layers": { "children": [\#(self.at(name, 10, 10, #""right": 0, "bottom": 0"#))] }, "style": { \#(style) } }"# }
        let layers = #"{ "layers": { "children": [\#(corner("a", "")), \#(corner("b", #""width": 50"#)), \#(corner("c", #""alignSelf": "end", "height": 20, "justifySelf": "center", "width": 40"#))] }, "style": { "height": 100 } }"#
        #expect(try await frames(layers) == ["a": "290 90 10 10", "b": "40 90 10 10", "c": "160 90 10 10"])
    }
    @Test func whoMayNotHaveSoLittleTakesItFromTheOthers() async throws {
        #expect(Arrange.shared(300, [(1, 0...1000), (2, 0...1000)]) == [100, 200])
        #expect(Arrange.shared(300, [(1, 200...1000), (1, 0...1000), (1, 0...1000)]) == [200, 50, 50])
        #expect(Arrange.shared(300, [(1, 0...40), (1, 0...1000)]) == [40, 260])
        #expect(Arrange.shared(100, [(1, 80...1000), (1, 80...1000)]) == [80, 80], "more than there is")
        // Three of at least 120 do not fit beside each other in 300: the third begins a line of its own.
        let one = { (name: String) in #"{ "layers": { "children": [\#(self.at(name, 10, 10, #""left": 0, "top": 0"#))] }, "style": { "flex": 1, "minWidth": 120, "height": 20 } }"# }
        #expect(try await frames(#"{ "row": { "children": [\#(one("a")), \#(one("b")), \#(one("c"))] }, "style": { "flexWrap": "wrap" } }"#) == ["a": "0 0 10 10", "b": "150 0 10 10", "c": "0 20 10 10"])
    }
    @Test func aGridHasAsManyColumnsAsFit() async throws {
        let grid = #"{ "grid": { "children": [\#(at("a", 10, 10)), \#(at("b", 10, 30)), \#(at("c", 10, 10))], "minColumn": 140 }, "style": { "gap": 10 } }"#
        #expect(try await frames(grid) == ["a": "0 0 10 10", "b": "155 0 10 30", "c": "0 40 10 10"])
        #expect(try await frames(grid, width: 250) == ["a": "0 0 10 10", "b": "0 20 10 30", "c": "0 60 10 10"])
    }
    @Test func whatScrollsHasItsPaddingInside() async throws {
        let children = "\(at("a", 40, 20)), \(at("b", 40, 20))"
        #expect(try await frames(#"{ "scroll": { "direction": "row", "children": [\#(children)] }, "style": { "gap": 10, "paddingX": 16, "paddingY": 4 } }"#) == ["a": "16 4 40 20", "b": "66 4 40 20"])
        #expect(try await frames(#"{ "scroll": { "children": [\#(children)] }, "style": { "gap": 10, "padding": 16, "height": 60 } }"#) == ["a": "16 16 40 20", "b": "16 46 40 20"])
        #expect(try await frames(#"{ "scroll": { "children": [\#(children)] }, "style": { "gap": 10, "padding": 16 } }"#) == ["a": "16 16 40 20", "b": "16 46 40 20"])
    }
    @Test func aPanelThatShowsNothingTakesNoRoom() async throws {
        let shown = { (name: String) in JSON(data: Data("[\(self.at(name, 40, 20))]".utf8)) }, hidden = JSON(data: Data(#"[{ "text": { "value": "Not now" }, "show": { "name": "never" } }, { "hologram": {} }]"#.utf8))
        func page(_ panels: [(blocks: JSON, edge: Bool)]) async throws -> [String: String] {
            try await frames(width: 300) { pieces in
                Room(gap: 10, padding: 16) { ForEach(panels.indices, id: \.self) { Blocks(preview: panels[$0].blocks, pieces: pieces).layoutValue(key: Room.Edge.self, value: panels[$0].edge) } }
            }
        }
        #expect(try await page([(shown("a"), false), (hidden, false), (shown("b"), false)]) == ["a": "16 16 40 20", "b": "16 46 40 20"])
        #expect(try await page([(hidden, false), (shown("a"), true), (shown("b"), false)]) == ["a": "0 0 40 20", "b": "16 30 40 20"], "the first that is seen goes to the top")
    }
    @Test func aDayIsTheSameDayEverywhere() {
        #expect(["2026-12-31", "2026-03-15"].allSatisfy { Words.day($0).contains($0.suffix(2)) })
        #expect(["2027-01-07T00:00:00Z", "7.1.2027", ""].allSatisfy { Words.day($0).isEmpty })
    }

    /// Rows r1, r2… as a component says them, and one of them with a word of its own.
    private func rows(_ numbers: ClosedRange<Int>, marked: Int = 0) -> [JSON] { numbers.map { JSON(data: Data(#"{ "key": "r\#($0)", "text": { "value": "\#($0 == marked ? "Marked" : "Row")" } }"#.utf8)) } }
    private func keys(_ parts: Parts) -> [String] { parts.rows.map { $0["key"].text } }
    private func after(_ row: Int) -> JSON { .object(["after": .number(Double(row))]) }
    private func answer(_ blocks: [JSON], _ more: JSON = .null) -> [JSON] { [.object(["blocks": .array(blocks), "more": more])] }

    @Test func whatSomebodySeesOfAListIsAskedForAgainWhenSomethingChanged() throws {
        var list = Parts()
        list.begin(rows(1...3), more: after(3))
        for (from, more) in [(4, after(6)), (7, after(9))] { list.came(answer(rows(from...from + 2), more), to: try #require(list.wanted(seen: [], atEnd: true))) }
        #expect(keys(list) == (1...9).map { "r\($0)" })
        #expect(list.wanted(seen: ["r5", "r6"], atEnd: false) == nil, "nothing changed, nothing is asked")

        list.changed()
        let second = try #require(list.wanted(seen: ["r5", "r6"], atEnd: false))
        #expect(second.ask == after(3), "one part is in sight")
        list.came(answer(rows(4...6, marked: 5), after(6)), to: second)
        #expect(list.rows == rows(1...9, marked: 5))
        #expect(list.wanted(seen: ["r5"], atEnd: false) == nil, "what is out of sight waits")
        let third = try #require(list.wanted(seen: ["r8"], atEnd: false))
        list.came(answer([rows(7...9)[0], rows(7...9)[2]]), to: third)
        #expect(keys(list) == ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r9"], "one that is gone is gone")
        #expect(list.more.isNull)
    }
    @Test func aListLeavesNothingOutWhenARowComesIn() throws {
        var list = Parts()
        list.begin(rows(2...4), more: after(4))
        list.came(answer(rows(5...7), after(7)), to: try #require(list.wanted(seen: [], atEnd: true)))
        list.begin(rows(1...3), more: after(3))
        #expect(keys(list) == (1...7).map { "r\($0)" }, "the one that was the last of the first is the first of the next")
        #expect(try #require(list.wanted(seen: ["r6"], atEnd: false)).ask == after(3), "and that is asked for from where it begins now")
        list.begin(rows(1...2), more: .null)
        #expect(keys(list) == ["r1", "r2"], "nothing follows any more")
        list.begin(rows(20...22), more: after(22))
        #expect(keys(list) == ["r20", "r21", "r22"], "another list")
    }
    @Test func aTableIsAsHighAtOnceAsItWillBe() {
        let columns = Columns(said: [.null, .null], known: Columns.Known(), gap: 10, measures: Measures())
        #expect(columns.widths(ofOneAlone: [50, 30], in: 100) == [60, 40])
        #expect(columns.widths(ofOneAlone: [150, 30], in: 100) == [70, 30])
    }
    @Test func theCellsOfATableStandInColumns() async throws {
        let row = { (name: String, a: Double, b: Double) in #"{ "row": { "children": [\#(self.at(name + "1", a, 10)), \#(self.at(name + "2", b, 10))] }, "style": { "gap": 20 } }"# }
        let table = #"{ "table": { "columns": [{}, { "align": "end" }], "rows": [\#(row("a", 50, 30)), \#(row("b", 100, 60))] } }"#
        // 180 are needed, 120 more are there: each column has 60 of them.
        #expect(try await frames(table) == ["a1": "0 0 50 10", "a2": "270 0 30 10", "b1": "0 10 100 10", "b2": "240 10 60 10"])
    }
    @Test func whatIsDrawnInAPieceHasItsRoomOrItsOwnSize() async throws {
        let inside = { (name: String, block: String) in #"{ "piece": { "name": "\#(name)", "says": \#(block) }, "style": { "alignSelf": "start" } }"# }
        let middle = #"{ "layers": { "children": [\#(at("a", 20, 20, #""alignSelf": "center", "justifySelf": "center""#))] } }"#
        #expect(try await frames(inside("over", middle)) == ["a": "90 40 20 20"])
        let end = #"{ "row": { "children": [\#(at("a", 20, 20)), \#(at("b", 30, 10))] }, "style": { "justifyContent": "end", "alignItems": "end" } }"#
        #expect(try await frames(inside("over", end)) == ["a": "150 80 20 20", "b": "170 90 30 10"])
        #expect(try await frames(inside("pin", end)) == ["a": "0 0 20 20", "b": "20 10 30 10"])
    }
    @Test func whatLiesOverTheScreenTakesNoRoomAndMakesNoGap() async throws {
        let over = #"{ "over": { "children": [\#(at("x", 50, 50))] }, "show": { "$value": "open", "equals": true } }"#
        #expect(try await frames(#"{ "column": { "children": [\#(at("a", 10, 10)), \#(over), \#(at("b", 10, 10))] }, "style": { "gap": 8 } }"#) == ["a": "0 0 10 10", "b": "0 18 10 10"])
        #expect(try await frames(#"{ "row": { "children": [\#(over), \#(at("a", 10, 10)), \#(at("b", 10, 10))] }, "style": { "gap": 8, "justifyContent": "space-between" } }"#) == ["a": "0 0 10 10", "b": "290 0 10 10"])
    }
    @Test func theRoomOfThePanelCounts() async throws {
        let block = #"{ "column": { "children": [\#(at("a", 10, 10))] }, "style": { "padding": 4 }, "states": [{ "minWidth": 200, "style": { "paddingLeft": 30 } }] }"#
        #expect(try await frames(block, width: 199) == ["a": "4 4 10 10"])
        #expect(try await frames(block, width: 200) == ["a": "30 4 10 10"])
    }
    @Test func whatNobodyKnowsIsLeftOut() async throws {
        let some = #"{ "hologram": {}, "style": { "height": 50 } }, { "hologram": {}, "fallback": \#(at("a", 10, 10)) }, { "piece": { "name": "map" }, "fallback": \#(at("b", 10, 10, #""sparkle": 3, "marginTop": 5"#)) }, \#(at("c", 10, 10))"#
        #expect(try await frames(some) == ["a": "0 0 10 10", "b": "0 15 10 10", "c": "0 25 10 10"])
    }

    // ---- what is said -------------------------------------------------------------------------

    private func block(_ json: String, was: Block? = nil) -> Block { Block.all([JSON(data: Data(json.utf8))], was: was.map { [$0] } ?? [])[0] }

    @Test func whatIsAsItWasStaysTheSameObject() {
        let row = { (second: String) in #"{ "row": { "children": [{ "text": { "value": "one" } }, { "text": { "value": "\#(second)" } }] } }"# }
        let before = block(row("two")), same = block(row("two"), was: before), after = block(row("three"), was: before)
        #expect(same === before && after !== before)
        #expect(after.children[0] === before.children[0] && after.children[1] !== before.children[1])
    }
    @Test func theNarrowerWordCountsMoreAndTheLaterStyle() {
        let it = block(#"{ "text": {}, "style": { "paddingLeft": 1, "padding": 5, "paddingX": 3 }, "states": [{ "state": "pressed", "equals": null, "style": { "padding": 9, "color": "accent" } }, { "state": "glowing", "style": { "padding": 7 } }] }"#)
        var known: [JSON: Style] = [:]
        #expect(it.style(0, &known).padding == EdgeInsets(top: 5, leading: 1, bottom: 5, trailing: 3))
        #expect(it.style(1, &known).padding == EdgeInsets(top: 9, leading: 1, bottom: 9, trailing: 3))
        #expect(it.states[0].holds.unknown == false && it.states[1].holds.unknown)
    }
    @Test func aPressThatLeadsNowhereIsNone() {
        #expect(block(#"{ "text": {}, "press": {} }"#).press.isNull)
        #expect(block(#"{ "text": {}, "press": { "to": null, "body": null } }"#).press.isNull)
        #expect(!block(#"{ "text": {}, "press": { "put": { "stars": 1 } } }"#).press.isNull)
    }
    @Test func lettersOnTheAccentCanBeRead() {
        let on = { (accent: String) in Theme(.object(["accent": .string(accent)])).color("onAccent", dark: false) }
        #expect(on("#1d4ed8") == Shade(all: 0xffffffff).color && on("#7ea2ff") == Shade(all: 0x000000ff).color)
        #expect(Theme(JSON(data: Data(##"{ "accent": "#000000", "onAccent": "#ff0000" }"##.utf8))).color("onAccent", dark: true) == Shade(all: 0xff0000ff).color)
    }

    #if canImport(AppKit)
    /// It says the same as before, and is drawn in the new color all the same.
    @Test func whatIsDrawnAlreadyTakesAnotherLook() throws {
        let said = try JSONDecoder().decode(JSON.self, from: Data(#"[{ "column": { "children": [] }, "style": { "width": 40, "height": 40, "background": "accent" } }]"#.utf8))
        let look = { (accent: String) in Blocks(preview: said, theme: Theme(.object(["accent": .string(accent)]))) }
        let view = NSHostingView(rootView: look("#ff0000"))
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 40, height: 40), styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = view
        /// Which of red, green and blue there is most of. (Each screen has colors of its own.)
        func middle() throws -> Int {
            view.layoutSubtreeIfNeeded(); RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.05))
            let picture = try #require(view.bitmapImageRepForCachingDisplay(in: view.bounds)); view.cacheDisplay(in: view.bounds, to: picture)
            let color = try #require(picture.colorAt(x: picture.pixelsWide / 2, y: picture.pixelsHigh / 2)?.usingColorSpace(.sRGB))
            let all = [color.redComponent, color.greenComponent, color.blueComponent]
            return try #require(all.firstIndex(of: all.max()!))
        }
        let before = try middle()
        view.rootView = look("#0000ff")
        let after = try middle()
        #expect(before == 0 && after == 2, "\(before), then \(after)")
    }
    #endif

    // ---- paths --------------------------------------------------------------------------------

    /// What it takes up, in tenths.
    private func box(_ d: String) -> CGRect {
        let box = Drawing(.object(["d": .string(d)])).path.cgPath.boundingBoxOfPath, tenth = { (at: CGFloat) in (at * 10).rounded() / 10 }
        return CGRect(x: tenth(box.minX), y: tenth(box.minY), width: tenth(box.width), height: tenth(box.height))
    }

    @Test func pathsAreReadAsSVGWritesThem() {
        #expect(box("M10 10h20v30H10z") == CGRect(x: 10, y: 10, width: 20, height: 30))
        #expect(box("M1.5.5-3 4l10-2.5") == CGRect(x: -3, y: 0.5, width: 10, height: 3.5), "numbers may stand without anything between them")
        #expect(box("M0 0 10 0 10 10") == box("M0 0L10 0L10 10"), "more points after the first are lines")
        #expect(box("m5 5 1e1 0") == CGRect(x: 5, y: 5, width: 10, height: 0))
        #expect(box("M0 0C0 10 20 10 20 0S40-10 40 0") == CGRect(x: 0, y: -7.5, width: 40, height: 15))
        #expect(box("M0 0Q10 20 20 0T40 0") == CGRect(x: 0, y: -10, width: 40, height: 20))
    }
    @Test func arcsGoTheWayTheyAreTold() {
        #expect(box("M 32 4 A 28 28 0 1 1 31.99 4") == CGRect(x: 4, y: 4, width: 56, height: 56))
        #expect(box("M0 0A10 10 0 0 1 20 0") == CGRect(x: 0, y: -10, width: 20, height: 10))
        #expect(box("M0 0a10 10 0 0020 0") == CGRect(x: 0, y: 0, width: 20, height: 10), "the two flags may stand together with what follows")
        #expect(box("M0 0A1 1 0 0 1 20 0") == CGRect(x: 0, y: -10, width: 20, height: 10), "one that is too small grows until it reaches")
    }
    @Test func aPathThatIsWrongIsDrawnAsFarAsItGoes() { #expect(box("M0 0L10 10L20 oops 30") == CGRect(x: 0, y: 0, width: 10, height: 10)) }
    @Test func aPathFitsItsPlaceInThreeWays() {
        let square = Drawing(JSON(data: Data(#"{ "d": "M0 0h10v10H0z", "viewBox": [0, 0, 10, 10] }"#.utf8))), room = CGRect(x: 0, y: 0, width: 100, height: 50)
        #expect(square.fitted("", in: room).path.boundingRect == CGRect(x: 25, y: 0, width: 50, height: 50))
        #expect(square.fitted("cover", in: room).path.boundingRect == CGRect(x: 0, y: -25, width: 100, height: 100))
        #expect(square.fitted("fill", in: room).path.boundingRect == room)
    }
}

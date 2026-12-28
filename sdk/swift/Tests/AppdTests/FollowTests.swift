@testable import Appd
@testable import AppdBlocks
import SwiftUI
import Testing

// What goes along with a finger. The finger and the time are the test's: nothing here waits.
@MainActor @Suite struct FollowTests {
    private func said(_ json: String) throws -> JSON {
        let said = JSON(data: Data(json.utf8))
        try #require(!said.isNull, "that is no JSON")
        return said
    }
    /// A stage with these blocks, whose dragged ones are there and so many points wide.
    private func stage(_ json: String, size: Double = 100, there: Bool = true, in panel: Panel? = nil) throws -> Stage {
        let stage = Stage()
        _ = stage.take(try said("[\(json)]"), panel, Theme(), [:])
        if there { for one in stage.drags.values { stage.motion.begins(one) { one.ofSize ? size : 1 } } }
        return stage
    }
    private func at(_ name: String, _ stage: Stage) -> Double { stage.entries.quietly(name).number ?? .nan }
    /// Lets the time go by that a block takes to its place, in frames, and says where it was on each.
    @discardableResult private func ends(_ name: String, _ stage: Stage) -> [Double] {
        var seen: [Double] = [], now = 8.0
        while stage.motion.step(now), now < 5000 { seen.append(at(name, stage)); now += 8 }
        return seen
    }
    /// A loan that is given back once it was pulled by its whole width.
    private func loan(_ press: String = #"{ "put": { "given": "emma" } }"#) -> String {
        #"{ "column": {}, "drag": { "x": { "name": "emma", "ofSize": true, "stops": [{ "at": 0 }, { "at": -1, "label": "Give it back", "press": \#(press) }] } } }"#
    }

    // ---- what is said ----------------------------------------------------------------------------

    @Test func anInputHasWhatItsComponentSaidForItUntilSomebodyTypes() throws {
        let field = #""input": { "name": "title" }"#
        for says in [#"{ \#(field), "values": { "title": "Emma" } }"#, #"{ "column": { "children": [{ \#(field) }] }, "values": { "title": "Emma" } }"#, #"{ "input": { "name": "title", "value": "Emma" } }"#] {
            let stage = Stage(), title = { stage.entries.quietly("title").text }
            func takes(_ says: String) throws { _ = stage.take(try said("[\(says)]"), nil, Theme(), [:]) }
            try takes(says)
            #expect(title() == "Emma", "\(says)")
            stage.entries.put("title", "Emma, or", typed: true, in: nil)
            try takes(#"{ "column": { "children": [\#(says), { "text": { "value": "Something else is new" } }] } }"#)
            #expect(title() == "Emma, or", "what was typed stays: \(says)")
            try takes(says.replacingOccurrences(of: "Emma", with: "Persuasion"))
            #expect(title() == "Persuasion", "its component says something else: \(says)")
            try takes("{ \(field) }")
            #expect(title().isEmpty, "its component says nothing any more: \(says)")
        }
    }
    @Test func straightFromPointToPointAndHeldAtTheEnds() throws {
        let line = try #require(Follower.all(try said(#"{ "opacity": { "$value": "n", "from": [-1, 0, 2], "to": [0, 1, 0.5] } }"#)).first)
        #expect([-5, -1, -0.5, 0, 1, 2, 9].map(line.along) == [0, 0, 0.5, 1, 0.75, 0.5, 0.5])
        let itself = try #require(Follower.all(try said(#"{ "translateX": { "$value": "n", "ofSize": true } }"#)).first)
        #expect(itself.along(-0.3) == -0.3 && itself.share)
        // At a point that is there twice it jumps.
        let jumps = try #require(Follower.all(try said(#"{ "scale": { "$value": "n", "from": [0, 1, 1, 2], "to": [1, 1, 2, 2] } }"#)).first)
        #expect(jumps.along(0.99) == 1 && jumps.along(1) == 2)
    }
    @Test func whatCannotBeFollowedIsLeftOut() throws {
        for wrong in [#"{ "width": { "$value": "n" } }"#, #"{ "scale": 2 }"#, #"{ "scale": { "$value": "n", "from": [0, 1], "to": [0] } }"#,
                      #"{ "scale": { "$value": "n", "from": [1, 0], "to": [0, 1] } }"#, #"{ "scale": { "$value": "n", "from": [0], "to": [0] } }"#, #"{ "scale": { "$value": "n", "from": [0, 1] } }"#] {
            #expect(Follower.all(try said(wrong)).isEmpty, "\(wrong)")
        }
    }
    @Test func aDragGoesAsFarAsItsStopsOrAsItIsTold() throws {
        let all = Dragged.all(try said(#"{ "x": { "name": "a", "stops": [{ "at": 1 }, { "at": -1 }] }, "y": { "name": "b", "min": 0 } }"#))
        #expect(all.map(\.name) == ["a", "b"] && all.map(\.across) == [true, false])
        #expect(all[0].within(-7) == -1 && all[0].within(0.5) == 0.5 && all[0].within(7) == 1)
        #expect(all[1].within(-7) == 0 && all[1].within(700) == 700 && all[1].nearest(3) == nil)
        #expect(Dragged.all(try said(#"{ "x": { "stops": [] } }"#)).isEmpty, "without a name nobody could go by it")
    }

    // ---- let go ----------------------------------------------------------------------------------

    @Test func pulledALittleItGoesBackAndNothingIsDone() throws {
        let stage = try stage(loan()), says = try #require(stage.drags["emma"])
        #expect(at("emma", stage) == 0)
        #expect(stage.motion.takes("emma") == 0)
        stage.motion.moves(says, to: -0.3)
        #expect(at("emma", stage) == -0.3)
        stage.motion.rests(says)
        let way = ends("emma", stage)
        #expect(way.count > 10 && way.count < 60, "it takes a moment, and less than half a second")
        #expect(zip(way, way.dropFirst()).allSatisfy(<=) && at("emma", stage) == 0)
        #expect(stage.entries.quietly("given").isNull)
    }
    @Test func pulledFartherOrThrownItIsDone() async throws {
        for (pulled, speed) in [(-0.6, 0.0), (-0.2, -0.004)] {
            let stage = try stage(loan()), says = try #require(stage.drags["emma"])
            _ = stage.motion.takes("emma")
            stage.motion.moves(says, to: pulled)
            stage.motion.rests(says, speed: speed)
            #expect(stage.entries.quietly("given").isNull, "not before it is there")
            let way = ends("emma", stage)
            #expect(way.allSatisfy { $0 >= -1 }, "it does not go beyond where it is to be")
            await until { !stage.entries.quietly("given").isNull }
            #expect(at("emma", stage) == -1 && stage.entries.quietly("given").text == "emma")
        }
    }
    @Test func whoDoesNotDragChoosesAStopByItsName() async throws {
        let stage = Stage(), block = try #require(stage.take(try said("[\(loan())]"), nil, Theme(), [:]).first)
        #expect(block.offers.map(\.stop.label) == ["Give it back"], "one without a label is nothing to choose")
        let (says, stop) = try #require(block.offers.first)
        stage.motion.begins(says) { 100 }
        stage.motion.goes(says, to: stop)
        #expect(stage.entries.quietly("given").isNull, "not before it is there")
        ends("emma", stage)
        await until { !stage.entries.quietly("given").isNull }
        #expect(at("emma", stage) == -1 && stage.entries.quietly("given").text == "emma")
    }
    @Test func whereItIsRefusedItComesBack() async throws {
        let phone = Phone(), (home, view) = await phone.shows(), panel = try #require(home.panels.first)
        defer { view.cancel() }
        let stage = try stage(loan(#"{ "method": "DELETE", "path": "lines/nobody" }"#), in: panel), says = try #require(stage.drags["emma"])
        phone.host.faults = [.offline]
        _ = stage.motion.takes("emma")
        stage.motion.moves(says, to: -0.7)
        stage.motion.rests(says)
        ends("emma", stage)
        #expect(at("emma", stage) == -1)
        await until { stage.motion.step(0) }
        ends("emma", stage)
        #expect(at("emma", stage) == 0 && stage.motion.rests.at["emma"] == 0)
    }
    @Test func aFingerCatchesWhatIsOnItsWay() throws {
        let stage = try stage(loan()), says = try #require(stage.drags["emma"])
        stage.motion.moves(says, to: -0.4)
        stage.motion.rests(says)
        _ = stage.motion.step(60)
        let caught = at("emma", stage)
        #expect(caught > -0.4 && caught < 0)
        #expect(stage.motion.stops("emma") && !stage.motion.step(500) && at("emma", stage) == caught)
        #expect(!stage.motion.stops("emma"))
    }
    @Test func whoWantsLessToMoveSeesItThereAtOnce() throws {
        let stage = try stage(loan()), says = try #require(stage.drags["emma"])
        stage.motion.still = true
        stage.motion.moves(says, to: -0.4)
        stage.motion.rests(says)
        #expect(at("emma", stage) == 0 && !stage.motion.step(8))
    }
    @Test func itIsNotThereAnyMoreAndNeitherIsItsNumber() throws {
        let stage = try stage(loan()), says = try #require(stage.drags["emma"])
        stage.motion.moves(says, to: -1)
        stage.motion.ends("emma")
        #expect(stage.entries.quietly("emma").isNull)
        stage.motion.begins(says) { 100 }
        #expect(at("emma", stage) == 0)
    }

    // ---- put -------------------------------------------------------------------------------------

    private let sheet = #"{ "column": {}, "drag": { "y": { "name": "sheet", "ofSize": true, "stops": [{ "at": 0 }, { "at": 1 }] } }, "show": { "$value": "sheet", "below": 1 } }"#

    @Test func aSheetComesUpAndGoesDownWhenItIsPut() throws {
        let stage = try stage(#"{ "column": { "children": [\#(sheet)] }, "values": { "sheet": 1 } }"#, there: false), says = try #require(stage.drags["sheet"])
        let condition = Condition(try said(#"{ "$value": "sheet", "below": 1 }"#))
        #expect(!stage.entries.holds("sheet", condition.value))
        stage.press(try said(#"{ "put": { "sheet": 0 } }"#))
        // It is to be seen from now on, and is still all but where it was.
        #expect(stage.entries.holds("sheet", condition.value) && at("sheet", stage) == 0.999)
        stage.motion.begins(says) { 400 }
        let way = ends("sheet", stage)
        #expect(way.count > 10 && zip(way, way.dropFirst()).allSatisfy(>=) && at("sheet", stage) == 0)
        stage.press(try said(#"{ "put": { "sheet": 1 } }"#))
        #expect(at("sheet", stage) == 0, "it runs there")
        ends("sheet", stage)
        #expect(at("sheet", stage) == 1 && !stage.entries.holds("sheet", condition.value))
    }
    @Test func itIsJustThereForWhoWantsLessToMove() throws {
        let stage = try stage(#"{ "column": { "children": [\#(sheet)] }, "values": { "sheet": 1 } }"#, there: false)
        stage.motion.still = true
        stage.press(try said(#"{ "put": { "sheet": 0 } }"#))
        #expect(at("sheet", stage) == 0)
    }

    @Test func whatWasChosenInAPieceStaysWhenSomethingWasDoneWithIt() throws {
        let stage = Stage(), block = try #require(stage.take(try said(#"[{ "piece": { "name": "scene", "says": {} } }]"#), nil, Theme(), [:]).first)
        Piece(name: "scene", block: block, letters: Letters(), within: Within(), around: Around(stage: stage, theme: stage.theme, dark: false, still: false, grow: Grow())).happened("pressed", ["box": "left"])
        stage.entries.finish("box", with: "left", in: nil)
        #expect(stage.entries.value("box") == "left")
        // (And what was typed is gone, as ever.)
        stage.entries.put("note", "left", typed: true, in: nil)
        stage.entries.finish("note", with: "left", in: nil)
        #expect(stage.entries.value("note").isNull)
    }

    @Test func whatIsHeldOrFoundByAPieceDoesNothingOnceItIsGone() throws {
        let row = { (says: String) in #"{ "column": { "children": [{ "key": "row", "row": {}, "label": "\#(says)", "hold": { "put": { "held": "\#(says)" } } }] } }"# }
        let piece = { (says: String) in #"{ "text": {}, "fallback": { "piece": { "name": "scene", "says": { "of": "\#(says)" } } } }"# }
        for leaves in [false, true] {
            let stage = Stage(), all = stage.take(try said("[\(row("one")), \(piece("one"))]"), nil, Theme(), [:])
            let held = try #require(all[0].children.first), over = try #require(all[1].fallback)
            let found = Piece(name: "scene", block: over, letters: Letters(), within: Within(), around: Around(stage: stage, theme: stage.theme, dark: false, still: false, grow: Grow()))
            let now = { ["held", "code"].map { stage.entries.value($0).text } }
            // It is the same one while its component says something else of it.
            _ = stage.take(try said("[\(row("two")), \(piece("two"))]"), nil, Theme(), [:])
            stage.hold(held); found.happened("found", ["code": "first"])
            #expect(now() == ["one", "first"])
            stage.entries.put("held", "", in: nil)
            if leaves { stage.drawn = false } else { _ = stage.take(try said("[]"), nil, Theme(), [:]) }
            stage.hold(held); found.happened("found", ["code": "second"])
            #expect(now() == ["", "first"])
        }
    }

    // ---- how much is in sight ---------------------------------------------------------------------

    @Test func howMuchOfItIsInSight() {
        // One of 200 that begins at 1000, where 500 are in sight: it comes in from 500 on, all of it is there from 700 to 1000, and at 1200 it is gone.
        #expect([0.0, 500, 600, 700, 850, 1000, 1050, 1200, 5000].map { inSight(past: $0 - 1000, long: 200, room: 500) } == [1, 1, 0.5, 0, 0, 0, -0.25, -1, -1])
        // One that is larger than its place is all there while it fills it.
        #expect([600.0, 750, 1000, 1500, 1750, 2000].map { inSight(past: $0 - 1000, long: 1000, room: 500) } == [0.8, 0.5, 0, 0, -0.5, -1])
        #expect(inSight(past: 0, long: 200, room: 0) == 0 && inSight(past: 0, long: 0, room: 500) == 0, "nothing was laid out yet")
    }
    @Test func outsideOfAScrollAllOfItIs() throws {
        let stage = try stage(#"{ "column": {} }"#), line = try #require(Follower.all(try said(#"{ "scale": { "$value": "block/sight", "from": [0, 1], "to": [1, 0.92] } }"#)).first)
        #expect(stage.motion.now(line) == 1)
        stage.motion.still = true
        #expect(stage.motion.now(line) == 1)
    }
    @Test func whereNothingIsToScrollThereIsNoNumber() throws {
        let stage = try stage(#"{ "column": {} }"#), dots = Condition(try said(#"{ "$value": "new", "atLeast": 0 }"#))
        #expect(!stage.entries.holds("new", dots.value))
        stage.motion.scrolled("new", 0)
        #expect(stage.entries.holds("new", dots.value))
        stage.motion.scrolled("new", nil)
        #expect(!stage.entries.holds("new", dots.value) && stage.entries.value("new").isNull)
    }
    @Test func itStopsAtOneThatBeginsOrAtTheEnd() {
        let begins = [0.0, 222, 444, 666, 888]
        #expect([0.0, 100, 120, 480].map { Begins.nearest(begins, to: $0, last: 500) } == [0, 0, 222, 500])
        #expect(Begins.nearest(begins, to: 460, last: 500) == 444)
        // Of many, those further on are not known yet: they begin as far from each other.
        #expect(Begins.nearest(begins, to: 2000, last: 9000) == 1998 && Begins.nearest(begins, to: 2000, last: 2005) == 1998 && Begins.nearest([], to: 5, last: 9) == nil)
    }

    // ---- who is told ------------------------------------------------------------------------------

    @Test func onlyWhoSeesSomethingElseIsDrawnAnew() throws {
        let entries = Entries(), months = (0..<24).map { Condition.Value(atLeast: Double($0) / 24, below: Double($0 + 1) / 24) }
        final class Told: @unchecked Sendable { var months: [Int] = [] }
        let told = Told()
        entries.put("month", .number(0.01), in: nil)
        for (n, month) in months.enumerated() { withObservationTracking { _ = entries.holds("month", month) } onChange: { told.months.append(n) } }
        for at in stride(from: 0.011, to: 0.041, by: 0.001) { entries.put("month", .number(at), in: nil) }
        #expect(told.months.isEmpty)
        entries.put("month", .number(0.05), in: nil)
        #expect(told.months.sorted() == [0, 1])
        #expect(!entries.holds("month", months[0]) && entries.holds("month", months[1]))
    }
}

@testable import AppdScene
import Appd
import simd
import XCTest

/// Is an outline cut into triangles right, is a thing where it was said to be, and is what is pressed what one sees?
final class SolidsTests: XCTestCase {
    private let corner = [Flat(-6, -4), Flat(6, -4), Flat(6, 4), Flat(0, 4), Flat(0, 1), Flat(-6, 1)]
    private func made(_ said: String) -> [Solid]? { Solid.made(Said(JSON(data: Data(said.utf8)).any), ink: SIMD4(0, 0, 0, 1)) }
    private func near(_ a: At, _ b: At, line: UInt = #line) { XCTAssertLessThan(simd_length(a - b), 1e-6, "\(a) is not \(b)", line: line) }
    private func covered(_ cuts: [Flat]) -> Double { stride(from: 0, to: cuts.count, by: 3).reduce(0) { $0 + abs(Mesh.area(Array(cuts[$1..<$1 + 3]))) } }

    func testAnOutlineIsCoveredOnce() {
        XCTAssertEqual(covered(Mesh.cut(corner)), 78)
        XCTAssertEqual(covered(Mesh.cut(corner.reversed())), 78)
        for n in 3..<40 {
            let star = (0..<n).map { i in let far = 0.2 + Double(i * 7919 % 13) / 13, at = Double(i) / Double(n) * 2 * .pi; return Flat(cos(at), sin(at)) * far }
            XCTAssertEqual(covered(Mesh.cut(star)), abs(Mesh.area(star)), accuracy: 1e-9)
        }
        _ = Mesh.cut([Flat(0, 0), Flat(1, 1), Flat(1, 0), Flat(0, 1)])
    }
    func testWhatIsTurned() {
        // A number: around the upright axis, against the clock as seen from above. Three: z first, then x, and the upright axis last.
        near(made(#"{ "box": { "size": [2, 1, 1] }, "rotate": 90 }"#)![0].sides.0, At(0, 0, -2))
        near(made(#"{ "cylinder": { "radius": 1, "height": 3 }, "rotate": [0, 90, 90] }"#)![0].sides.1, At(0, 0, 3))
    }
    func testALineGoesFromPointToPoint() {
        let whole = made(#"{ "line": { "points": [[0, 0, 0], [3, 0, 0], [3, 4, 0]], "width": 0.1 } }"#)!, dashes = made(#"{ "line": { "points": [[0, 0, 0], [3, 0, 0], [3, 4, 0]], "width": 0.1, "dash": 1 } }"#)!
        near(whole[0].sides.1, At(3, 0, 0)); near(whole[2].at, At(3, 2, 0))
        XCTAssertEqual(dashes.count, 5); near(dashes[1].at, At(2, 0, 0))
    }
    func testWhatIsPressedIsTheOutlineItself() {
        let floor = made(#"{ "shape": { "points": [[-6, -4], [6, -4], [6, 4], [0, 4], [0, 1], [-6, 1]], "height": 0.2 }, "at": [10, 0, 0] }"#)![0]
        func down(_ x: Double, _ z: Double) -> Double? { floor.met(from: At(x, 5, z), along: At(0, -1, 0), floor.mesh.corners()) }
        XCTAssertEqual(down(13, 3)!, 4.9, accuracy: 1e-6); XCTAssertNil(down(7, 3)); XCTAssertNil(down(17, 0))
    }
    func testWhatNobodyKnowsIsNothing() {
        XCTAssertNil(made(#"{ "model": { "source": "chair.glb" } }"#))
        XCTAssertEqual(made(#"{ "shape": {} }"#)!.count, 0); XCTAssertEqual(made(#"{ "line": {} }"#)!.count, 0)
        XCTAssertEqual(made(#"{ "box": {}, "at": ["here"] }"#)![0].at, .zero)
    }
}

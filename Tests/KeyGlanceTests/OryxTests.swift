import Foundation
import Testing

@testable import KeyGlance

struct OryxTests {
    private let board = KeyboardLayout(
        name: "test", driver: "zsa", width: 3, height: 1,
        keys: [0, 1, 2].map { Key(row: 0, col: $0, x: Double($0), y: 0, w: 1, h: 1, angle: 0) },
        layers: []
    )

    @Test func labelsTheBoardKeysInOryxOrder() throws {
        let response = """
            {"data": {"layout": {"revision": {"layers": [{"keys": [
              {"tap": {"code": "KC_ESCAPE"}, "hold": {"code": "MO", "layer": 1}},
              {"tap": {"code": "KC_A"}, "customLabel": "Alpha"},
              {"tap": {"code": "KC_TRANSPARENT"}}
            ]}]}}}}
            """
        let layout = try Oryx.layout(from: Data(response.utf8), board: board)
        #expect(layout.keys == board.keys)
        #expect(
            layout.layers == [["0,0": KeyLabel(tap: "Esc", hold: "MO 1"), "0,1": KeyLabel(tap: "Alpha", hold: "")]])
    }

    @Test func rejectsALayoutForAnotherBoard() {
        let response = #"{"data": {"layout": {"revision": {"layers": [{"keys": [{"tap": {"code": "KC_A"}}]}]}}}}"#
        #expect(throws: Oryx.Failure.self) { try Oryx.layout(from: Data(response.utf8), board: board) }
    }
}

import Testing

@testable import KeyGlance

struct ZSAProtocolTests {
    private func report(_ bytes: [UInt8]) -> [UInt8] {
        bytes + [UInt8](repeating: 0, count: ZSAProtocol.reportSize - bytes.count)
    }

    @Test func decodesKeyPressWithColumnBeforeRow() {
        #expect(ZSAProtocol.decode(report([0x06, 3, 1, 0xFE])) == .key(row: 1, col: 3, pressed: true))
    }

    @Test func decodesKeyRelease() {
        #expect(ZSAProtocol.decode(report([0x07, 0, 11, 0xFE])) == .key(row: 11, col: 0, pressed: false))
    }

    @Test func decodesLayerChange() {
        #expect(ZSAProtocol.decode(report([0x05, 2, 0xFE])) == .layerChange(2))
    }

    @Test func stopsParamsAtTheStopBit() {
        let message = ZSAProtocol.decode(report([0x00] + Array("abc/def".utf8) + [0xFE, 0x41]))
        #expect(message == .firmwareVersion(layout: "abc", revision: "def"))
    }

    @Test func ignoresFirmwareNotBuiltByOryx() {
        #expect(ZSAProtocol.decode(report([0x00] + Array("1.0.0".utf8) + [0xFE])) == nil)
    }

    @Test func ignoresProtocolVersionAnnouncement() {
        #expect(ZSAProtocol.decode(report([0xFE, 4])) == nil)
    }

    @Test func ignoresUnknownOpcodeAndShortKeyEvent() {
        #expect(ZSAProtocol.decode(report([0x42, 1, 2, 0xFE])) == nil)
        #expect(ZSAProtocol.decode(report([0x06, 3, 0xFE])) == nil)
    }

    @Test func firmwareVersionStartsPairing() {
        let replies = ZSAProtocol.replies(to: .firmwareVersion(layout: "abc", revision: "def"))
        #expect(replies.map(\.opcode) == [0x01, 0xFE])
        #expect(replies[0].params == [UInt8](repeating: 0, count: 6))
    }

    @Test func pairingInitEchoesTheKey() {
        let key: [UInt8] = [1, 2, 3, 4, 5, 6]
        #expect(ZSAProtocol.replies(to: .pairingInit(key: key)) == [ZSACommand(opcode: 0x02, params: key)])
    }

    @Test func encodePadsToTheReportSize() {
        let encoded = ZSAProtocol.encode(ZSACommand(opcode: 0x02, params: [9, 8]))
        #expect(encoded.count == ZSAProtocol.reportSize)
        #expect(Array(encoded.prefix(3)) == [0x02, 9, 8])
    }
}

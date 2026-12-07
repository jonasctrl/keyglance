// The ZSA raw HID protocol, as documented in zapp-hid-proto of github.com/zsa/zapp.
enum ZSAMessage: Equatable {
    case firmwareVersion(layout: String, revision: String)
    case pairingInit(key: [UInt8])
    case layerChange(Int)
    case key(row: Int, col: Int, pressed: Bool)
}

struct ZSACommand: Equatable {
    let opcode: UInt8
    let params: [UInt8]
}

enum ZSAProtocol {
    static let reportSize = 32

    private static let stopBit: UInt8 = 0xFE

    private enum Event: UInt8 {
        case firmwareVersion = 0x00
        case pairingInit = 0x01
        case layerChange = 0x05
        case keyPressed = 0x06
        case keyReleased = 0x07
    }

    private enum Command: UInt8 {
        case getFirmwareVersion = 0x00
        case initPairing = 0x01
        case validatePairing = 0x02
        case getProtocolVersion = 0xFE
    }

    static let getFirmwareVersion = ZSACommand(opcode: Command.getFirmwareVersion.rawValue, params: [])

    static func decode(_ report: [UInt8]) -> ZSAMessage? {
        guard let opcode = report.first, let event = Event(rawValue: opcode) else { return nil }
        let end = report.dropFirst().firstIndex(of: stopBit) ?? report.count
        let params = Array(report[1..<end])

        switch event {
        case .firmwareVersion:
            // Only firmware from Oryx reports "layout/revision", and only it sends key events.
            let parts = String(decoding: params, as: UTF8.self).split(separator: "/").map(String.init)
            return parts.count == 2 ? .firmwareVersion(layout: parts[0], revision: parts[1]) : nil
        case .pairingInit:
            return params.count >= 6 ? .pairingInit(key: Array(params[0..<6])) : nil
        case .layerChange:
            return params.first.map { .layerChange(Int($0)) }
        case .keyPressed, .keyReleased:
            // The keyboard sends the column first and then the row.
            return params.count >= 2
                ? .key(row: Int(params[1]), col: Int(params[0]), pressed: event == .keyPressed) : nil
        }
    }

    // The host pairs with a zero key, and the keyboard sends key events only once pairing has finished.
    static func replies(to message: ZSAMessage) -> [ZSACommand] {
        switch message {
        case .firmwareVersion:
            return [
                ZSACommand(opcode: Command.initPairing.rawValue, params: [UInt8](repeating: 0, count: 6)),
                ZSACommand(opcode: Command.getProtocolVersion.rawValue, params: []),
            ]
        case .pairingInit(let key):
            return [ZSACommand(opcode: Command.validatePairing.rawValue, params: key)]
        default:
            return []
        }
    }

    static func encode(_ command: ZSACommand) -> [UInt8] {
        var report = [UInt8](repeating: 0, count: reportSize)
        report[0] = command.opcode
        for (i, byte) in command.params.prefix(reportSize - 1).enumerated() {
            report[1 + i] = byte
        }
        return report
    }
}

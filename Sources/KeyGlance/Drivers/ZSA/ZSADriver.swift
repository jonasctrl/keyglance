import Foundation
import IOKit.hid
import os

@MainActor
final class ZSADriver: KeyboardDriver {
    private static let log = Logger(category: "zsa")
    private static let vendorID = 0x3297
    private static let usagePage = 0xFF60
    // The Oryx geometry of each USB product ID, as zsa/zapp lists them.
    private static let geometries = [0x1969: "moonlander", 0x1972: "moonlander", 0x1977: "voyager", 0x1978: "voyager"]

    var onKey: ((_ row: Int, _ col: Int, _ pressed: Bool) -> Void)?
    var onLayer: ((_ layer: Int) -> Void)?
    var onStatus: ((KeyboardStatus) -> Void)?
    var onLayout: ((KeyboardLayout) -> Void)?

    private let manager = IOHIDManagerCreate(kCFAllocatorDefault, IOOptionBits(kIOHIDOptionsTypeNone))
    // The system writes the input reports of each keyboard into its buffer until the keyboard is removed.
    private var buffers: [IOHIDDevice: UnsafeMutablePointer<UInt8>] = [:]

    func start() {
        if !IOHIDRequestAccess(kIOHIDRequestTypeListenEvent) {
            Self.log.error("Input Monitoring is not granted. Allow this app in System Settings > Privacy & Security.")
            onStatus?(.needsPermission)
        }

        let match: [String: Int] = [
            kIOHIDVendorIDKey: Self.vendorID,
            kIOHIDPrimaryUsagePageKey: Self.usagePage,
        ]
        IOHIDManagerSetDeviceMatching(manager, match as CFDictionary)

        let context = Unmanaged.passUnretained(self).toOpaque()
        IOHIDManagerRegisterDeviceMatchingCallback(
            manager,
            { context, _, _, device in
                guard let context else { return }
                Unmanaged<ZSADriver>.fromOpaque(context).takeUnretainedValue().attach(device)
            }, context)
        IOHIDManagerRegisterDeviceRemovalCallback(
            manager,
            { context, _, _, device in
                guard let context else { return }
                Unmanaged<ZSADriver>.fromOpaque(context).takeUnretainedValue().detach(device)
            }, context)
        IOHIDManagerScheduleWithRunLoop(manager, CFRunLoopGetMain(), CFRunLoopMode.defaultMode.rawValue)

        let result = IOHIDManagerOpen(manager, IOOptionBits(kIOHIDOptionsTypeNone))
        if result != kIOReturnSuccess {
            Self.log.error("Opening the HID manager failed with code \(result).")
        }
    }

    private func attach(_ device: IOHIDDevice) {
        Self.log.info("Keyboard found, starting the handshake")
        let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: ZSAProtocol.reportSize)
        buffers[device] = buffer

        let context = Unmanaged.passUnretained(self).toOpaque()
        IOHIDDeviceRegisterInputReportCallback(
            device, buffer, ZSAProtocol.reportSize,
            { context, _, sender, _, _, report, length in
                guard let context, let sender else { return }
                let link = Unmanaged<ZSADriver>.fromOpaque(context).takeUnretainedValue()
                let device = Unmanaged<IOHIDDevice>.fromOpaque(sender).takeUnretainedValue()
                link.handle(Array(UnsafeBufferPointer(start: report, count: length)), from: device)
            }, context)

        send(ZSAProtocol.getFirmwareVersion, to: device)
    }

    private func detach(_ device: IOHIDDevice) {
        Self.log.info("Keyboard removed")
        buffers.removeValue(forKey: device)?.deallocate()
        onStatus?(.disconnected)
    }

    private func handle(_ report: [UInt8], from device: IOHIDDevice) {
        guard let message = ZSAProtocol.decode(report) else { return }
        for reply in ZSAProtocol.replies(to: message) { send(reply, to: device) }
        switch message {
        case .firmwareVersion(let layout, let revision):
            connect(device, layout: layout, revision: revision)
        case .layerChange(let layer):
            onLayer?(layer)
        case .key(let row, let col, let pressed):
            onKey?(row, col, pressed)
        case .pairingInit:
            break
        }
    }

    private func connect(_ device: IOHIDDevice, layout: String, revision: String) {
        let name = IOHIDDeviceGetProperty(device, kIOHIDProductKey as CFString) as? String ?? "Keyboard"
        onStatus?(.connected(name: name))

        let productID = IOHIDDeviceGetProperty(device, kIOHIDProductIDKey as CFString) as? Int ?? 0
        guard let geometry = Self.geometries[productID], let board = LayoutStore.bundled(named: geometry) else {
            Self.log.info("No bundled layout for product \(productID), so the labels stay as they are")
            return
        }
        Task {
            do {
                onLayout?(try await Oryx.layout(id: layout, revision: revision, geometry: geometry, board: board))
            } catch {
                Self.log.error("Reading the layout from Oryx failed: \(error.localizedDescription, privacy: .public)")
            }
        }
    }

    private func send(_ command: ZSACommand, to device: IOHIDDevice) {
        let report = ZSAProtocol.encode(command)
        let result = IOHIDDeviceSetReport(device, kIOHIDReportTypeOutput, 0, report, report.count)
        if result != kIOReturnSuccess {
            Self.log.error("Sending command \(command.opcode) failed with code \(result).")
        }
    }
}

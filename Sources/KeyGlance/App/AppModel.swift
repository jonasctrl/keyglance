import Foundation
import KeyboardShortcuts
import os

@MainActor
final class AppModel {
    private static let log = Logger(category: "app")
    private static let isRunningTests = ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] != nil

    let preferences = Preferences()
    let state = KeyboardState()
    private let panel: OverlayPanel
    private var driver: (any KeyboardDriver)?

    init() {
        panel = OverlayPanel(state: state, preferences: preferences)
        // The tests run inside the app, so they leave the keyboard to the installed copy.
        guard !Self.isRunningTests else { return }

        driver = Drivers.make(named: state.layout.driver)
        if driver == nil {
            Self.log.error("Unknown driver \(self.state.layout.driver, privacy: .public) in the layout")
        }
        driver?.onKey = { [state] row, col, pressed in
            let position = KeyPosition(row: row, col: col)
            if pressed { state.pressed.insert(position) } else { state.pressed.remove(position) }
        }
        driver?.onLayer = { [state] in state.layer = $0 }
        driver?.onStatus = { [state] status in
            state.status = status
            state.pressed.removeAll()
            state.layer = 0
        }
        driver?.onLayout = { [state] layout in
            LayoutStore.saveKeyboardLayout(layout)
            state.layout = LayoutStore.load()
        }
        driver?.start()

        KeyboardShortcuts.onKeyDown(for: .toggleOverlay) { [weak self] in
            MainActor.assumeIsolated { self?.toggleOverlay() }
        }
    }

    func toggleOverlay() {
        panel.toggle()
    }
}

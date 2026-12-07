import AppKit
import KeyboardShortcuts
import SwiftUI

struct MenuContent: View {
    private static let inputMonitoringSettings = URL(
        string: "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")!

    let model: AppModel
    @Environment(\.openSettings) private var openSettings

    var body: some View {
        switch model.state.status {
        case .needsPermission:
            Button("Allow Input Monitoring…") { NSWorkspace.shared.open(Self.inputMonitoringSettings) }
        case .disconnected:
            Text("No keyboard found")
        case .connected(let name):
            Text("\(name) connected")
        }
        Divider()
        Button("Show or Hide Keyboard", action: model.toggleOverlay)
            .globalKeyboardShortcut(.toggleOverlay)
        Button("Settings…") {
            // The app has no Dock icon, so it must activate itself for the window to come to the front.
            NSApp.activate()
            openSettings()
        }
        .keyboardShortcut(",")
        Divider()
        Button("Quit KeyGlance") { NSApp.terminate(nil) }
            .keyboardShortcut("q")
    }
}

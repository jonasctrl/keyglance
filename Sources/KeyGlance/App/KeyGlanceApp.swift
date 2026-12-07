import SwiftUI

@main
struct KeyGlanceApp: App {
    @State private var model: AppModel

    init() {
        if let flag = CommandLine.arguments.firstIndex(of: "--snapshot"), flag + 1 < CommandLine.arguments.count {
            do {
                try writeSnapshot(to: CommandLine.arguments[flag + 1])
                exit(0)
            } catch {
                FileHandle.standardError.write(
                    Data("Writing the snapshot failed: \(error.localizedDescription)\n".utf8))
                exit(1)
            }
        }
        _model = State(initialValue: AppModel())
    }

    var body: some Scene {
        MenuBarExtra {
            MenuContent(model: model)
        } label: {
            Image(nsImage: MenuBarIcon.image).accessibilityLabel("KeyGlance")
        }
        Settings {
            SettingsView(preferences: model.preferences, onPreview: model.toggleOverlay)
        }
    }
}

import KeyboardShortcuts
import SwiftUI

struct SettingsView: View {
    @Bindable var preferences: Preferences
    let onPreview: () -> Void
    @State private var opensAtLogin = LaunchAtLogin.isEnabled
    @Environment(\.self) private var environment

    var body: some View {
        Form {
            Section {
                Picker("Position", selection: corner) {
                    ForEach(Corner.allCases) { Text($0.title).tag(Optional($0)) }
                    if corner.wrappedValue == nil {
                        Text("Custom").tag(Corner?.none)
                    }
                }
                LabeledContent("Size") {
                    HStack {
                        Slider(value: $preferences.scale, in: Preferences.scaleRange, step: 0.1)
                        Text(String(format: "%.1fx", preferences.scale)).monospacedDigit().frame(width: 36)
                    }
                }
                Picker("Theme", selection: $preferences.theme) {
                    ForEach(Theme.allCases) { Text($0.title).tag($0) }
                }
                .pickerStyle(.segmented)
                ColorPicker("Highlight", selection: highlight, supportsOpacity: false)
            } header: {
                Text("Keyboard")
            } footer: {
                Text("Hold ⌥ and drag the keyboard to move it anywhere.")
            }
            Section("General") {
                KeyboardShortcuts.Recorder("Shortcut", name: .toggleOverlay)
                Toggle("Open at login", isOn: $opensAtLogin)
                    .onChange(of: opensAtLogin) { LaunchAtLogin.set(opensAtLogin) }
            }
            Section {
                HStack {
                    Button("Show or Hide Keyboard", action: onPreview)
                    Spacer()
                    Button("Reset to Defaults") {
                        preferences.reset()
                        KeyboardShortcuts.reset(.toggleOverlay)
                    }
                }
            }
        }
        .formStyle(.grouped)
        .frame(width: 400)
        .fixedSize()
    }

    private var corner: Binding<Corner?> {
        Binding(
            get: { Corner.allCases.first { $0.position == preferences.position } },
            set: { if let corner = $0 { preferences.position = corner.position } }
        )
    }

    private var highlight: Binding<Color> {
        Binding(
            get: { Color(preferences.highlight) },
            set: { preferences.highlight = $0.resolve(in: environment) }
        )
    }
}

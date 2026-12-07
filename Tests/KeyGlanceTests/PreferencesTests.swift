import Foundation
import SwiftUI
import Testing

@testable import KeyGlance

@MainActor
struct PreferencesTests {
    private func withDefaults(_ body: (UserDefaults) -> Void) {
        let suite = "KeyGlanceTests-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suite)!
        body(defaults)
        defaults.removePersistentDomain(forName: suite)
    }

    @Test func savesChangesForTheNextLaunch() {
        withDefaults { defaults in
            let preferences = Preferences(defaults: defaults)
            preferences.corner = .topLeft
            preferences.theme = .dark
            preferences.scale = 1.5
            preferences.highlight = Color.Resolved(red: 0.2, green: 0.4, blue: 0.6)

            let reloaded = Preferences(defaults: defaults)
            #expect(reloaded.corner == .topLeft)
            #expect(reloaded.theme == .dark)
            #expect(reloaded.scale == 1.5)
            let highlight = reloaded.highlight
            #expect([highlight.red, highlight.green, highlight.blue].map { ($0 * 255).rounded() } == [51, 102, 153])
        }
    }

    @Test func ignoresAScaleOutsideTheRange() {
        withDefaults { defaults in
            defaults.set(9.0, forKey: "scale")
            #expect(Preferences(defaults: defaults).scale == 1.0)
        }
    }
}

import Foundation
import SwiftUI
import Testing

@testable import KeyGlance

@MainActor
struct PreferencesTests {
    private let area = CGRect(x: 0, y: 0, width: 1000, height: 600)
    private let size = CGSize(width: 400, height: 200)

    private func withDefaults(_ body: (UserDefaults) -> Void) {
        let suite = "KeyGlanceTests"
        let defaults = UserDefaults(suiteName: suite)!
        defaults.removePersistentDomain(forName: suite)
        body(defaults)
    }

    @Test func savesChangesForTheNextLaunch() {
        withDefaults { defaults in
            let preferences = Preferences(defaults: defaults)
            preferences.position = OverlayPosition(x: 0.25, y: 0.5)
            preferences.theme = .dark
            preferences.scale = 1.5
            preferences.highlight = Color.Resolved(red: 0.2, green: 0.4, blue: 0.6)

            let reloaded = Preferences(defaults: defaults)
            #expect(reloaded.position == OverlayPosition(x: 0.25, y: 0.5))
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

    @Test func resetsToTheDefaults() {
        withDefaults { defaults in
            let preferences = Preferences(defaults: defaults)
            preferences.position = Corner.topLeft.position
            preferences.theme = .light
            preferences.scale = 2
            preferences.highlight = Color.Resolved(red: 0, green: 0, blue: 1)
            preferences.reset()

            let reloaded = Preferences(defaults: defaults)
            #expect(reloaded.position == Preferences.defaultPosition)
            #expect(reloaded.theme == Preferences.defaultTheme)
            #expect(reloaded.scale == Preferences.defaultScale)
            let highlight = reloaded.highlight
            #expect([highlight.red, highlight.green, highlight.blue].map { ($0 * 255).rounded() } == [255, 149, 0])
        }
    }

    @Test func placesTheCornersAtTheEdgesOfTheArea() {
        #expect(Corner.topLeft.position.origin(size: size, in: area) == CGPoint(x: 0, y: 400))
        #expect(Corner.bottomRight.position.origin(size: size, in: area) == CGPoint(x: 600, y: 0))
    }

    @Test func keepsADraggedPosition() {
        let position = OverlayPosition(origin: CGPoint(x: 300, y: 100), size: size, in: area)
        #expect(position == OverlayPosition(x: 0.5, y: 0.25))
        #expect(position.origin(size: size, in: area) == CGPoint(x: 300, y: 100))
    }

    @Test func snapsToAnEdgeNearOrPastIt() {
        #expect(OverlayPosition(origin: CGPoint(x: 10, y: 395), size: size, in: area) == Corner.topLeft.position)
        #expect(OverlayPosition(origin: CGPoint(x: 900, y: -50), size: size, in: area) == Corner.bottomRight.position)
    }
}

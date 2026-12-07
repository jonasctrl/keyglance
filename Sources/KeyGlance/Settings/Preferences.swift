import AppKit
import Observation
import SwiftUI

enum Corner: String, CaseIterable, Identifiable {
    case topLeft, topRight, bottomLeft, bottomRight

    var id: String { rawValue }

    var title: String {
        switch self {
        case .topLeft: "Top left"
        case .topRight: "Top right"
        case .bottomLeft: "Bottom left"
        case .bottomRight: "Bottom right"
        }
    }
}

enum Theme: String, CaseIterable, Identifiable {
    case system, dark, light

    var id: String { rawValue }

    var title: String {
        switch self {
        case .system: "System"
        case .dark: "Dark"
        case .light: "Light"
        }
    }

    var colorScheme: ColorScheme? {
        switch self {
        case .system: nil
        case .dark: .dark
        case .light: .light
        }
    }
}

@MainActor
@Observable
final class Preferences {
    static let scaleRange = 0.6...2.0
    static let defaultHighlight = Color.Resolved(red: 1, green: 0.584, blue: 0)

    var corner: Corner {
        didSet { defaults.set(corner.rawValue, forKey: "corner") }
    }

    var theme: Theme {
        didSet { defaults.set(theme.rawValue, forKey: "theme") }
    }

    var scale: Double {
        didSet { defaults.set(scale, forKey: "scale") }
    }

    var highlight: Color.Resolved {
        didSet { defaults.set(try? JSONEncoder().encode(highlight), forKey: "highlight") }
    }

    @ObservationIgnored private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        corner = defaults.string(forKey: "corner").flatMap(Corner.init) ?? .bottomRight
        theme = defaults.string(forKey: "theme").flatMap(Theme.init) ?? .system
        let storedScale = defaults.double(forKey: "scale")
        scale = Self.scaleRange.contains(storedScale) ? storedScale : 1.0
        highlight =
            defaults.data(forKey: "highlight").flatMap { try? JSONDecoder().decode(Color.Resolved.self, from: $0) }
            ?? Self.defaultHighlight
    }
}

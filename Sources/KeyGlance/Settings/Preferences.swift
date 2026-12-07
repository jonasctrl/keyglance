import AppKit
import Observation
import SwiftUI

// x and y run from 0 to 1 across the space the overlay can move in, from the bottom left.
struct OverlayPosition: Codable, Equatable {
    private static let snapDistance = 20.0

    let x: Double
    let y: Double

    init(x: Double, y: Double) {
        self.x = min(max(x, 0), 1)
        self.y = min(max(y, 0), 1)
    }

    init(origin: CGPoint, size: CGSize, in area: CGRect) {
        self.init(
            x: Self.fraction(origin.x - area.minX, of: area.width - size.width),
            y: Self.fraction(origin.y - area.minY, of: area.height - size.height)
        )
    }

    func origin(size: CGSize, in area: CGRect) -> CGPoint {
        CGPoint(x: area.minX + x * (area.width - size.width), y: area.minY + y * (area.height - size.height))
    }

    private static func fraction(_ offset: Double, of space: Double) -> Double {
        if offset < snapDistance { return 0 }
        if offset > space - snapDistance { return 1 }
        return offset / space
    }
}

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

    var position: OverlayPosition {
        switch self {
        case .topLeft: OverlayPosition(x: 0, y: 1)
        case .topRight: OverlayPosition(x: 1, y: 1)
        case .bottomLeft: OverlayPosition(x: 0, y: 0)
        case .bottomRight: OverlayPosition(x: 1, y: 0)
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
    static let defaultPosition = Corner.bottomRight.position
    static let defaultTheme = Theme.system
    static let defaultScale = 1.0
    static let defaultHighlight = Color.Resolved(red: 1, green: 0.584, blue: 0)

    var position: OverlayPosition {
        didSet { defaults.set(try? JSONEncoder().encode(position), forKey: "position") }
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
        position =
            defaults.data(forKey: "position").flatMap { try? JSONDecoder().decode(OverlayPosition.self, from: $0) }
            ?? Self.defaultPosition
        theme = defaults.string(forKey: "theme").flatMap(Theme.init) ?? Self.defaultTheme
        let storedScale = defaults.double(forKey: "scale")
        scale = Self.scaleRange.contains(storedScale) ? storedScale : Self.defaultScale
        highlight =
            defaults.data(forKey: "highlight").flatMap { try? JSONDecoder().decode(Color.Resolved.self, from: $0) }
            ?? Self.defaultHighlight
    }

    func reset() {
        position = Self.defaultPosition
        theme = Self.defaultTheme
        scale = Self.defaultScale
        highlight = Self.defaultHighlight
    }
}

import SwiftUI

struct KeyboardView: View {
    private static let baseUnit: CGFloat = 36
    private static let baseInset: CGFloat = 10

    let layout: KeyboardLayout
    var scale = 1.0
    var layer = 0
    var pressed: Set<KeyPosition> = []
    var highlight = Preferences.defaultHighlight

    var body: some View {
        let u = Self.baseUnit * scale
        ZStack(alignment: .topLeading) {
            ForEach(layout.keys) { key in
                KeyCap(
                    label: layout.label(layer: layer, key: key),
                    isPressed: pressed.contains(key.id),
                    highlight: highlight,
                    scale: scale
                )
                .frame(width: key.w * u - 4 * scale, height: key.h * u - 4 * scale)
                .rotationEffect(.degrees(key.angle))
                .offset(x: key.x * u + 2 * scale, y: key.y * u + 2 * scale)
            }
        }
        .frame(width: layout.width * u, height: layout.height * u, alignment: .topLeading)
        .padding(Self.baseInset * scale)
    }

    static func size(of layout: KeyboardLayout, scale: Double) -> CGSize {
        CGSize(
            width: layout.width * baseUnit * scale + 2 * baseInset * scale,
            height: layout.height * baseUnit * scale + 2 * baseInset * scale
        )
    }
}

private struct KeyCap: View {
    let label: KeyLabel?
    let isPressed: Bool
    let highlight: Color.Resolved
    let scale: Double
    @Environment(\.colorScheme) private var colorScheme

    private var isDark: Bool { colorScheme == .dark }

    private var textColor: Color {
        guard isPressed else { return isDark ? .white : .black }
        let luminance = 0.2126 * highlight.linearRed + 0.7152 * highlight.linearGreen + 0.0722 * highlight.linearBlue
        return luminance > 0.18 ? .black : .white
    }

    private var title: String {
        guard let label else { return "" }
        return label.tap.isEmpty ? label.hold : label.tap
    }

    private var subtitle: String {
        guard let label, !label.tap.isEmpty else { return "" }
        return label.hold
    }

    private var spokenLabel: String {
        guard let label else { return "" }
        if label.hold.isEmpty { return label.tap }
        return label.tap.isEmpty ? "hold \(label.hold)" : "\(label.tap), hold \(label.hold)"
    }

    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 6 * scale)
                .fill(isPressed ? Color(highlight) : Color(white: isDark ? 0.12 : 0.95, opacity: 0.9))
                .overlay(
                    RoundedRectangle(cornerRadius: 6 * scale)
                        .stroke(isDark ? Color.white.opacity(0.3) : Color.black.opacity(0.25), lineWidth: 0.75)
                )
            VStack(spacing: 0) {
                Text(title)
                    .font(.system(size: 13 * scale, weight: .semibold, design: .rounded))
                if !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.system(size: 9.5 * scale, design: .rounded))
                        .opacity(0.7)
                }
            }
            .foregroundStyle(textColor)
            .minimumScaleFactor(0.5)
            .lineLimit(1)
            .padding(.horizontal, 2)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(spokenLabel)
    }
}

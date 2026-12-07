import AppKit
import SwiftUI

final class OverlayPanel: NSPanel {
    private static let margin: CGFloat = 16

    private let state: KeyboardState
    private let preferences: Preferences

    init(state: KeyboardState, preferences: Preferences) {
        self.state = state
        self.preferences = preferences
        super.init(
            contentRect: NSRect(origin: .zero, size: KeyboardView.size(of: state.layout, scale: preferences.scale)),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        ignoresMouseEvents = true
        level = .floating
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary]
        contentView = NSHostingView(
            rootView: OverlayView(state: state, preferences: preferences) { [weak self] in self?.applyPreferences() }
        )
    }

    func toggle() {
        if isVisible {
            orderOut(nil)
        } else {
            state.layout = LayoutStore.load()
            applyPreferences()
            orderFrontRegardless()
        }
    }

    func applyPreferences() {
        setContentSize(KeyboardView.size(of: state.layout, scale: preferences.scale))
        guard let area = screenUnderMouse()?.visibleFrame else { return }
        let left = area.minX + Self.margin
        let right = area.maxX - frame.width - Self.margin
        let bottom = area.minY + Self.margin
        let top = area.maxY - frame.height - Self.margin
        switch preferences.corner {
        case .topLeft: setFrameOrigin(NSPoint(x: left, y: top))
        case .topRight: setFrameOrigin(NSPoint(x: right, y: top))
        case .bottomLeft: setFrameOrigin(NSPoint(x: left, y: bottom))
        case .bottomRight: setFrameOrigin(NSPoint(x: right, y: bottom))
        }
    }

    private func screenUnderMouse() -> NSScreen? {
        let mouse = NSEvent.mouseLocation
        return NSScreen.screens.first { $0.frame.contains(mouse) } ?? NSScreen.main
    }
}

private struct OverlayView: View {
    let state: KeyboardState
    let preferences: Preferences
    let onPlacementChange: () -> Void
    @Environment(\.colorScheme) private var systemScheme

    var body: some View {
        KeyboardView(
            layout: state.layout, scale: preferences.scale, layer: state.layer, pressed: state.pressed,
            highlight: preferences.highlight
        )
        .environment(\.colorScheme, preferences.theme.colorScheme ?? systemScheme)
        .onChange(of: preferences.scale) { onPlacementChange() }
        .onChange(of: preferences.corner) { onPlacementChange() }
        .onChange(of: state.layout) { onPlacementChange() }
    }
}

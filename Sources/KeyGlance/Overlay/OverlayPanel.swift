import AppKit
import SwiftUI

final class OverlayPanel: NSPanel {
    private static let margin: CGFloat = 16

    private let state: KeyboardState
    private let preferences: Preferences
    private var optionKeyTimer: Timer?
    private var dragStart: (mouse: NSPoint, origin: NSPoint)?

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
            optionKeyTimer?.invalidate()
        } else {
            state.layout = LayoutStore.load()
            applyPreferences()
            orderFrontRegardless()
            // Reading the modifier keys needs no permission, unlike watching key events in other apps.
            optionKeyTimer = Timer.scheduledTimer(withTimeInterval: 0.1, repeats: true) { [weak self] _ in
                MainActor.assumeIsolated { self?.followOptionKey() }
            }
        }
    }

    func applyPreferences() {
        setContentSize(KeyboardView.size(of: state.layout, scale: preferences.scale))
        guard let area = placementArea() else { return }
        setFrameOrigin(preferences.position.origin(size: frame.size, in: area))
    }

    override func sendEvent(_ event: NSEvent) {
        switch event.type {
        case .leftMouseDown:
            dragStart = (NSEvent.mouseLocation, frame.origin)
        case .leftMouseDragged:
            guard let dragStart else { return }
            let mouse = NSEvent.mouseLocation
            setFrameOrigin(
                NSPoint(
                    x: dragStart.origin.x + mouse.x - dragStart.mouse.x,
                    y: dragStart.origin.y + mouse.y - dragStart.mouse.y)
            )
        case .leftMouseUp:
            dragStart = nil
            guard let area = placementArea() else { return }
            preferences.position = OverlayPosition(origin: frame.origin, size: frame.size, in: area)
            applyPreferences()
        default:
            super.sendEvent(event)
        }
    }

    private func followOptionKey() {
        let isMovable = NSEvent.modifierFlags.contains(.option)
        if dragStart == nil, ignoresMouseEvents == isMovable {
            ignoresMouseEvents = !isMovable
        }
    }

    private func placementArea() -> NSRect? {
        let mouse = NSEvent.mouseLocation
        let screen = NSScreen.screens.first { $0.frame.contains(mouse) } ?? NSScreen.main
        return screen?.visibleFrame.insetBy(dx: Self.margin, dy: Self.margin)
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
        .onChange(of: preferences.position) { onPlacementChange() }
        .onChange(of: state.layout) { onPlacementChange() }
    }
}

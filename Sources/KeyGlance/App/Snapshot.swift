import AppKit
import SwiftUI

@MainActor
func writeSnapshot(to path: String) throws {
    _ = NSApplication.shared
    let layout = LayoutStore.bundled()
    let pressed: Set<KeyPosition> = [KeyPosition(row: 2, col: 3)]
    let view = NSHostingView(
        rootView: KeyboardView(layout: layout, pressed: pressed).environment(\.colorScheme, .dark)
    )
    view.frame = NSRect(origin: .zero, size: KeyboardView.size(of: layout, scale: 1))
    view.layoutSubtreeIfNeeded()
    guard let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { throw CocoaError(.fileWriteUnknown) }
    view.cacheDisplay(in: view.bounds, to: rep)
    guard let png = rep.representation(using: .png, properties: [:]) else { throw CocoaError(.fileWriteUnknown) }
    try png.write(to: URL(filePath: path))
}

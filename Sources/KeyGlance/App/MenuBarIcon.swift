import AppKit

@MainActor
enum MenuBarIcon {
    private static let pixels = [
        ".....######.....",
        "...##########...",
        "..############..",
        ".##############.",
        ".##############.",
        ".###..###.##.##.",
        ".###..####..###.",
        ".##############.",
        ".######..######.",
        ".##############.",
        ".##..##..##..##.",
        ".##..##..##..##.",
        "##..##....##..##",
        "#..##......##..#",
    ]

    static let image: NSImage = {
        let image = NSImage(size: NSSize(width: pixels[0].count, height: pixels.count), flipped: true) { _ in
            NSColor.black.setFill()
            for (y, row) in pixels.enumerated() {
                for (x, pixel) in row.enumerated() where pixel == "#" {
                    NSRect(x: x, y: y, width: 1, height: 1).fill()
                }
            }
            return true
        }
        image.isTemplate = true
        return image
    }()
}

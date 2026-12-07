import Foundation
import os

enum LayoutStore {
    private static let log = Logger(category: "layout")
    private static let folder = URL.applicationSupportDirectory.appending(path: "KeyGlance")
    private static let userFile = folder.appending(path: "layout.json")
    private static let keyboardFile = folder.appending(path: "keyboard.json")

    static func load() -> KeyboardLayout {
        read(userFile) ?? read(keyboardFile) ?? bundled()
    }

    static func saveKeyboardLayout(_ layout: KeyboardLayout) {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        do {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            try encoder.encode(layout).write(to: keyboardFile)
        } catch {
            log.error("Saving \(keyboardFile.path, privacy: .public) failed: \(error.localizedDescription)")
        }
    }

    static func bundled() -> KeyboardLayout {
        bundled(named: "moonlander")!
    }

    static func bundled(named name: String) -> KeyboardLayout? {
        Bundle.main.url(forResource: name, withExtension: "json", subdirectory: "Layouts").flatMap(read)
    }

    private static func read(_ url: URL) -> KeyboardLayout? {
        guard let data = try? Data(contentsOf: url) else { return nil }
        do {
            return try JSONDecoder().decode(KeyboardLayout.self, from: data)
        } catch {
            log.error("Ignoring \(url.path, privacy: .public) because \(error.localizedDescription)")
            return nil
        }
    }
}

struct KeyLabel: Codable, Equatable {
    let tap: String
    let hold: String
}

struct KeyPosition: Hashable {
    let row: Int
    let col: Int
}

struct Key: Codable, Equatable, Identifiable {
    let row: Int
    let col: Int
    let x: Double
    let y: Double
    let w: Double
    let h: Double
    let angle: Double

    var id: KeyPosition { KeyPosition(row: row, col: col) }
}

struct KeyboardLayout: Codable, Equatable {
    let name: String
    let driver: String
    let width: Double
    let height: Double
    let keys: [Key]
    let layers: [[String: KeyLabel]]

    func label(layer: Int, key: Key) -> KeyLabel? {
        guard !layers.isEmpty else { return nil }
        return layers[min(layer, layers.count - 1)]["\(key.row),\(key.col)"]
    }
}

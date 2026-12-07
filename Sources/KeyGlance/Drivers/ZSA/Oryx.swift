import Foundation

// The board's bundled layout lists its keys in the order Oryx does, so labels pair with keys by index.
enum Oryx {
    struct Key: Decodable {
        struct Action: Decodable {
            let code: String?
            let layer: Int?
        }

        let tap: Action?
        let hold: Action?
        let customLabel: String?
    }

    struct Failure: LocalizedError {
        let errorDescription: String?
    }

    private static let endpoint = URL(string: "https://oryx.zsa.io/graphql")!
    private static let query = """
        query getLayout($hashId: String!, $revisionId: String!, $geometry: String) {
          layout(hashId: $hashId, geometry: $geometry, revisionId: $revisionId) {
            revision { layers { keys } }
          }
        }
        """
    private static let layerCodes: Set = ["MO", "OSL", "TG", "TO", "TT"]
    private static let names = [
        "ESCAPE": "Esc", "LEFT": "←", "RIGHT": "→", "UP": "↑", "DOWN": "↓", "TAB": "Tab", "BSPC": "⌫",
        "SPACE": "Space", "ENTER": "⏎", "LEFT_CTRL": "⌃", "RIGHT_CTRL": "⌃", "LEFT_SHIFT": "⇧",
        "RIGHT_SHIFT": "⇧", "LEFT_ALT": "⌥", "RIGHT_ALT": "⌥", "LEFT_GUI": "⌘", "RIGHT_GUI": "⌘",
        "GRAVE": "`", "EQUAL": "=", "MINUS": "-", "BSLS": "\\", "SCLN": ";", "QUOTE": "'", "COMMA": ",",
        "DOT": ".", "SLASH": "/", "LBRC": "[", "RBRC": "]", "EXLM": "!", "AT": "@", "LCBR": "{",
        "RCBR": "}", "PIPE": "|", "HASH": "#", "DLR": "$", "LPRN": "(", "RPRN": ")", "CIRC": "^",
        "TILD": "~", "ASTR": "*", "KP_PLUS": "+", "AMPR": "&", "HOME": "Home", "END": "End",
        "PGDN": "PgDn", "PAGE_UP": "PgUp", "MEDIA_PLAY_PAUSE": "⏯", "MEDIA_PREV_TRACK": "⏮",
        "MEDIA_NEXT_TRACK": "⏭", "AUDIO_VOL_UP": "Vol+", "AUDIO_VOL_DOWN": "Vol-", "AUDIO_MUTE": "Mute",
        "WWW_BACK": "Back", "DELETE": "Del", "CAPS_LOCK": "Caps",
        "ALL_T": "Hyper", "MEH_T": "Meh", "APPLICATION": "Menu", "CW_TOGG": "CW", "QK_BOOT": "Boot",
        "PERC": "%", "PLUS": "+", "MEDIA_STOP": "⏹", "MS_UP": "Ms↑", "MS_DOWN": "Ms↓", "MS_LEFT": "Ms←",
        "MS_RIGHT": "Ms→", "MS_BTN1": "Btn1", "MS_BTN2": "Btn2", "RGB_TOG": "RGB", "RGB_VAI": "Bri+",
        "RGB_VAD": "Bri-", "RGB_HUI": "Hue+", "RGB_HUD": "Hue-", "RGB_MODE_FORWARD": "Mode",
        "RGB_SLD": "Solid", "TOGGLE_LAYER_COLOR": "Colors",
    ]

    static func layout(id: String, revision: String, geometry: String, board: KeyboardLayout) async throws
        -> KeyboardLayout
    {
        var request = URLRequest(url: endpoint)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try JSONSerialization.data(withJSONObject: [
            "query": query,
            "variables": ["hashId": id, "revisionId": revision, "geometry": geometry],
        ])
        let (data, _) = try await URLSession.shared.data(for: request)
        return try layout(from: data, board: board)
    }

    static func layout(from response: Data, board: KeyboardLayout) throws -> KeyboardLayout {
        let decoded = try JSONDecoder().decode(Response.self, from: response)
        guard let layers = decoded.data?.layout?.revision.layers else {
            throw Failure(errorDescription: decoded.errors?.first?.message ?? "Oryx sent no layout")
        }
        guard layers.allSatisfy({ $0.keys.count == board.keys.count }) else {
            throw Failure(errorDescription: "The Oryx layout does not have the keys of the \(board.name)")
        }
        return KeyboardLayout(
            name: board.name, driver: board.driver, width: board.width, height: board.height, keys: board.keys,
            layers: layers.map { layer in
                var labels: [String: KeyLabel] = [:]
                for (key, oryxKey) in zip(board.keys, layer.keys) {
                    let label = label(oryxKey)
                    if !label.tap.isEmpty || !label.hold.isEmpty {
                        labels["\(key.row),\(key.col)"] = label
                    }
                }
                return labels
            }
        )
    }

    private static func label(_ key: Key) -> KeyLabel {
        let custom = key.customLabel ?? ""
        return KeyLabel(tap: custom.isEmpty ? label(key.tap) : custom, hold: label(key.hold))
    }

    private static func label(_ action: Key.Action?) -> String {
        guard let code = action?.code, code != "KC_TRANSPARENT" else { return "" }
        if let layer = action?.layer, layerCodes.contains(code) { return "\(code) \(layer)" }
        let name = code.hasPrefix("KC_") ? String(code.dropFirst(3)) : code
        return names[name] ?? name
    }

    private struct Response: Decodable {
        struct Payload: Decodable { let layout: Layout? }
        struct Layout: Decodable { let revision: Revision }
        struct Revision: Decodable { let layers: [Layer] }
        struct Layer: Decodable { let keys: [Key] }
        struct Message: Decodable { let message: String }

        let data: Payload?
        let errors: [Message]?
    }
}

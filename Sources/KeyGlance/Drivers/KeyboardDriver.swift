@MainActor
protocol KeyboardDriver: AnyObject {
    var onKey: ((_ row: Int, _ col: Int, _ pressed: Bool) -> Void)? { get set }
    var onLayer: ((_ layer: Int) -> Void)? { get set }
    var onStatus: ((KeyboardStatus) -> Void)? { get set }
    var onLayout: ((KeyboardLayout) -> Void)? { get set }

    func start()
}

@MainActor
enum Drivers {
    static let all: [String: () -> any KeyboardDriver] = [
        "zsa": { ZSADriver() }
    ]

    static func make(named name: String) -> (any KeyboardDriver)? {
        all[name]?()
    }
}

import Observation

enum KeyboardStatus: Equatable {
    case needsPermission
    case disconnected
    case connected(name: String)
}

@MainActor
@Observable
final class KeyboardState {
    var layout = LayoutStore.load()
    var layer = 0
    var pressed: Set<KeyPosition> = []
    var status = KeyboardStatus.disconnected
}

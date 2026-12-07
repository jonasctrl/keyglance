import ServiceManagement
import os

enum LaunchAtLogin {
    private static let log = Logger(category: "login")

    static var isEnabled: Bool {
        SMAppService.mainApp.status == .enabled
    }

    static func set(_ enabled: Bool) {
        do {
            if enabled { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch {
            log.error("Changing launch at login failed: \(error.localizedDescription)")
        }
    }
}

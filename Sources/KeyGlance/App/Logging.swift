import os

extension Logger {
    init(category: String) {
        self.init(subsystem: "com.jonasctrl.KeyGlance", category: category)
    }
}

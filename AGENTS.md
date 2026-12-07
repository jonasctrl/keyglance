# KeyGlance

KeyGlance is a macOS menu bar app that shows a keyboard layout in a transparent overlay and highlights the keys you press. One Xcode project builds the app. Layout files name a driver, and a driver reports key presses for one keyboard family. The layout format and the steps for adding a driver are in `docs/extending.md`.

## Gotchas

- The keyboard sends live key events to one app at a time. Quit Keymapp before you test highlighting.
- A key event carries the matrix column first and then the row. Oryx lists keys in its own order, which differs from QMK's. A layout is only correct once every key lights up under the right label.
- `scripts/build-layout.py` produced the bundled layouts in `Resources/Layouts` from ZSA's default Oryx layouts. Their keys are in Oryx's order, because KeyGlance places the labels it reads from Oryx by that order. Regenerate them with the script rather than editing the JSON.
- Key labels are named in both `scripts/build-layout.py` and `Drivers/ZSA/Oryx.swift`, so change both together.
- XcodeGen generates `KeyGlance.xcodeproj` and `Sources/KeyGlance/Info.plist` from `project.yml`. Edit `project.yml` and run `xcodegen generate` after adding or removing files.
- Run the tests with `xcodebuild -project KeyGlance.xcodeproj -scheme KeyGlance test`. Full Xcode must be the active developer directory, because dependencies such as KeyboardShortcuts use SwiftUI macros that the Command Line Tools lack.
- Install a new build with `scripts/build-app.sh --install`. The ad hoc signature changes on every build, so macOS may ask for Input Monitoring again.

## Conventions

- The project uses Swift 6 language mode. UI and HID types are `@MainActor`.
- Names follow the Apple API Design Guidelines. `swift format` with the repo's `.swift-format` is the formatter.
- Add a protocol once it has a second implementation. `KeyboardDriver` is the one deliberate exception, because it is the extension point for other keyboards.
- Tests cover logic only, such as protocol decoding, layout data and settings validation.

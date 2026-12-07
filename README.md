<p align="center">
  <img src="Resources/AppIcon.png" width="128" height="128" alt="KeyGlance app icon">
</p>

<h1 align="center">KeyGlance</h1>

<p align="center">
  See your keyboard layout at a glance.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-14%2B-111111?logo=apple&logoColor=white" alt="macOS 14 or later">
  <img src="https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white" alt="Swift 6">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

KeyGlance is a small macOS menu bar app for ZSA keyboards such as the Moonlander and Voyager. Press a shortcut and your keymap appears in a transparent overlay in the corner of the screen. Keys light up as you press them, and the labels follow you from layer to layer. Press the shortcut again and the overlay is gone.

<p align="center">
  <img src="docs/demo.png" width="632" alt="The KeyGlance overlay on a Moonlander layout, with keys lighting up as the word GLANCE is typed">
</p>

## Features

- One shortcut shows and hides the overlay over any app. It is ⌥⌘K by default, and you can change it in Settings.
- Clicks pass through the overlay, so it never gets in the way. It opens on the screen under your mouse, in every Space and over full screen apps.
- Pick a corner in Settings, or hold ⌥ and drag the overlay anywhere.
- Your own layout appears without setup. KeyGlance downloads it from Oryx when the keyboard connects.
- Choose the highlight color and a light or dark theme, or let the theme follow the system.

## Requirements

- macOS 14 Sonoma or later.
- A ZSA Moonlander or Voyager with firmware from Oryx, connected by USB. Other keyboards need a driver. See [docs/extending.md](docs/extending.md).

## Installation

Download `KeyGlance.zip` from the [latest release](https://github.com/jonasctrl/keyglance/releases/latest), unzip it and move KeyGlance to Applications. Apple has not notarized KeyGlance, so macOS blocks it the first time you open it. Choose Open Anyway under Privacy & Security in System Settings, then open it again.

To build it yourself instead, you need Xcode 16 or later and [XcodeGen](https://github.com/yonaskolb/XcodeGen) (`brew install xcodegen`).

```sh
git clone https://github.com/jonasctrl/keyglance.git
cd keyglance
scripts/build-app.sh --install
```

Allow Input Monitoring when macOS asks. Quit Keymapp while you use KeyGlance, because the keyboard sends key presses to one app at a time.

## Your layout

When the keyboard connects, KeyGlance downloads its layout from Oryx and shows your own labels. It keeps them for offline use and updates them when you flash a new revision. Until the keyboard first connects, it shows ZSA's default Moonlander layout. The KeyGlance menu shows whether the keyboard is connected.

To change a label, copy `~/Library/Application Support/KeyGlance/keyboard.json` to `layout.json` in the same folder and edit it. While `layout.json` exists, KeyGlance shows it instead of the layout from Oryx. The file format and the steps for other keyboards are in [docs/extending.md](docs/extending.md).

## Development

```sh
xcodegen generate
xcodebuild -project KeyGlance.xcodeproj -scheme KeyGlance test
build.noindex/KeyGlance.app/Contents/MacOS/KeyGlance --snapshot snapshot.png
```

## Contributing

Bug reports, docs and drivers for new keyboards are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

KeyGlance is released under the [MIT License](LICENSE).

<p align="center">
  <img src="docs/AppIcon.png" width="128" height="128" alt="KeyGlance app icon">
</p>

<h1 align="center">KeyGlance</h1>

<p align="center">
  See your keyboard layout at a glance.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux-111111" alt="macOS, Windows and Linux">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-B7410E?logo=rust&logoColor=white" alt="Rust with Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

KeyGlance is a small menu bar and tray app for macOS, Windows and Linux, made for ZSA keyboards such as the Moonlander and Voyager. Press a shortcut and your keymap appears in a transparent overlay in the corner of the screen. Keys light up as you press them, and the labels follow you from layer to layer. Press the shortcut again and the overlay is gone.

<p align="center">
  <img src="docs/demo.png" width="632" alt="The KeyGlance overlay on a Moonlander layout, with keys lighting up as the word GLANCE is typed">
</p>

## Features

- One shortcut shows and hides the overlay over any app. It is ⌥⌘K on macOS and Ctrl+Alt+K elsewhere by default, and you can change it in Settings.
- Clicks pass through the overlay, so it never gets in the way. It opens on the screen under your mouse, in every Space and over full screen apps.
- Pick a corner in Settings, or hold ⌥ (Alt) and drag the overlay anywhere.
- Your own layout appears without setup. KeyGlance downloads it from Oryx when the keyboard connects.
- Choose the highlight color and a light or dark theme, or let the theme follow the system.

## Requirements

- macOS 14 or later, Windows 10 or later, or Linux with X11 or XWayland.
- A ZSA Moonlander or Voyager with firmware from Oryx, connected by USB. Other keyboards need a driver. See [docs/extending.md](docs/extending.md).

## Installation

Download the installer for your system from the [latest release](https://github.com/jonasctrl/keyglance/releases/latest). KeyGlance is not signed, so macOS asks you to choose Open Anyway under Privacy & Security, and Windows asks you to choose More info and then Run anyway.

To build it yourself instead, you need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the Tauri CLI (`cargo install tauri-cli --locked`).

```sh
git clone https://github.com/jonasctrl/keyglance.git
cd keyglance
npm ci --prefix ui
cargo tauri build
```

Allow Input Monitoring if macOS asks. Quit Keymapp while you use KeyGlance, because the keyboard sends key presses to one app at a time. On Linux, reading the keyboard needs the udev rule from [ZSA's Linux guide](https://github.com/zsa/wally/wiki/Linux-install). On Wayland, bind `keyglance --toggle` to a shortcut in your desktop's settings, because apps can't register global shortcuts there.

## Your layout

When the keyboard connects, KeyGlance downloads its layout from Oryx and shows your own labels. It keeps them for offline use and updates them when you flash a new revision. Until the keyboard first connects, it shows ZSA's default Moonlander layout. The KeyGlance menu shows whether the keyboard is connected.

To change a label, copy `keyboard.json` in KeyGlance's folder to `layout.json` and edit it. The folder is `~/Library/Application Support/KeyGlance` on macOS, `%APPDATA%\KeyGlance` on Windows and `~/.config/KeyGlance` on Linux. While `layout.json` exists, KeyGlance shows it instead of the layout from Oryx. The file format and the steps for other keyboards are in [docs/extending.md](docs/extending.md).

## Development

```sh
cargo test --workspace
cargo tauri dev
```

## Contributing

Bug reports, docs and drivers for new keyboards are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

KeyGlance is released under the [MIT License](LICENSE).

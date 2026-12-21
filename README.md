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

- One shortcut shows and hides the overlay over any app. It is `⌥ ⌘ K` on macOS and `Ctrl Alt K` elsewhere by default
- Clicks pass through the overlay, so it never gets in the way. It opens on the screen under mouse
- Pick a corner in Settings, or hold `⌥` (`Alt`) and drag the overlay anywhere
- Your own layout appears without setup. KeyGlance downloads it from Oryx when the keyboard connects

## Contributing

Bug reports, docs and drivers for new keyboards are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

KeyGlance is released under the [MIT License](LICENSE).

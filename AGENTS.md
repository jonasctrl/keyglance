# KeyGlance

KeyGlance is a tray app for macOS, Windows and Linux that shows a keyboard layout in a transparent overlay and highlights the keys you press. Layout files name a driver, and a driver reports key presses for one keyboard family. The layout format and the steps for adding a driver are in `docs/extending.md`.

The Cargo workspace has three crates, and dependencies point one way between them. `app` is the Tauri app, `crates/drivers` reads keyboards, and `crates/core` holds the logic that needs no I/O, so its tests run anywhere. `ui` holds the pages of the two windows, written in Svelte and TypeScript and built with Vite, with a folder for each window.

## Gotchas

- The keyboard sends live key events to one app at a time. Quit Keymapp before you test highlighting.
- A key event carries the matrix column first and then the row. Oryx lists keys in its own order, which differs from QMK's. A layout is only correct once every key lights up under the right label.
- `scripts/build-layout.py` produced the bundled layouts in `layouts/` from ZSA's default Oryx layouts. Their keys are in Oryx's order, because KeyGlance places the labels it reads from Oryx by that order. Regenerate them with the script rather than editing the JSON.
- Key labels are named in both `scripts/build-layout.py` and `crates/core/src/oryx.rs`. A test fails when the two differ.
- The global shortcut doesn't work on Wayland, and Wayland doesn't let apps place windows, so the app runs on XWayland and `keyglance --toggle` reaches the running app.
- `ui/src/ipc.ts` types the commands and events by hand. Change it together with the Rust structs it mirrors.
- On Linux, building needs the packages from Tauri's prerequisites and `libudev-dev` for hidapi.

## Conventions

- The crates use Rust edition 2024. Format with `cargo fmt --all` and check with `cargo clippy --workspace --all-targets -- -D warnings`.
- Check the pages with `npm run check` in `ui`.
- Run the tests with `cargo test --workspace`, and the app with `cargo tauri dev`.
- Add a trait once it has a second implementation. `KeyboardDriver` is the one deliberate exception, because it is the extension point for other keyboards.
- Tests cover logic only, such as protocol decoding, layout data and settings validation. Logic that needs a test belongs in `crates/core`.

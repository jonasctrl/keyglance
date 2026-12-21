# Extending KeyGlance

KeyGlance has two parts that change independently. A layout file says what the keyboard looks like and names a driver. A driver reports which keys are down, which layer is active and whether the keyboard is connected.

| To support | Change |
| --- | --- |
| Your own labels on a Moonlander or Voyager | Write a `layout.json`. |
| Another ZSA board | Bundle a layout for it and map its USB product ID. |
| A keyboard from another maker | Write a layout file and add a driver. |

## Layout file

A layout is a JSON file. KeyGlance loads the first of these that exists. The folder is `~/Library/Application Support/KeyGlance` on macOS, `%APPDATA%\KeyGlance` on Windows and `~/.config/KeyGlance` on Linux.

1. `layout.json` in that folder, which you write.
2. `keyboard.json` in that folder, which KeyGlance saves after reading the layout from a ZSA keyboard. Copy it to `layout.json` to start from your own labels.
3. The Moonlander layout bundled in `layouts/`.

```json
{
  "name": "moonlander",
  "driver": "zsa",
  "width": 17.0,
  "height": 7.674,
  "keys": [{ "row": 0, "col": 0, "x": 0, "y": 0.375, "w": 1, "h": 1, "angle": 0 }],
  "layers": [{ "0,0": { "tap": "Esc", "hold": "" } }]
}
```

- The `driver` is the name of a driver in `DRIVERS` in `crates/drivers/src/lib.rs`. The driver is chosen when KeyGlance starts, so restart it after you change the driver of a layout.
- Positions and sizes are in key units, measured from the top left corner of the layout. The `angle` turns the key and its label around its centre, in degrees.
- The `row` and `col` are the position in the firmware's key matrix. A driver reports key presses with the same pair.
- Each entry in `layers` maps `"row,col"` to the key's labels. A key left out of a layer is drawn blank, and a layer index past the last layer uses the last layer.

## Add a ZSA board

Firmware from Oryx reports the Oryx layout and revision it was built from. The ZSA driver reads that layout from Oryx and places its labels on the board's bundled layout, key by key in the order Oryx lists them. To add a board, follow these steps.

1. Add the board's key order to `PROFILES` in `scripts/build-layout.py`. Oryx's source download for a layout calls QMK's `LAYOUT` with the keys in matrix order, which shows where each Oryx key goes.
2. Bundle ZSA's default layout for the board with `scripts/build-layout.py https://configure.zsa.io/<board>/layouts/default/latest/0 layouts/<board>.json`, and add it to `BUNDLED` in `crates/core/src/layout.rs`.
3. Add the board's USB product IDs to `geometry` in `crates/drivers/src/zsa.rs`.
4. Check that every key lights up under the right label.

The generator reads the key geometry and matrix positions from `keyboards/zsa/<board>/keyboard.json` in qmk/qmk_firmware.

## Add a keyboard driver

A driver is a type that implements the `KeyboardDriver` trait in `crates/drivers/src/lib.rs`. KeyGlance calls its `run` method on a thread of its own. `run` reads the keyboard and sends an `Event` for each key press and release with its matrix position, for each layer change and for each status change, such as the keyboard connecting or going away. A driver that can read the keyboard's keymap also sends the layout. `run` returns when sending fails, because that means the app has quit.

1. Create `crates/drivers/src/<name>.rs` with a type that implements `KeyboardDriver`, and declare the module in `lib.rs`.
2. Add one entry to `DRIVERS` with the name a layout file will use.
3. Write a layout file with that name in its `driver` field.
4. Save the layout file as `layout.json` in KeyGlance's folder, run the app with `cargo tauri dev`, and check that every key lights up under the right label.

Keep protocol rules that need no I/O, such as decoding reports, in `crates/core`, so they can be tested on any system. The ZSA driver is the one driver today. `crates/core/src/zsa.rs` holds ZSA's raw HID protocol, which zsa/zapp documents in `zapp-hid-proto`, and `crates/drivers/src/zsa.rs` reads the keyboard over hidapi.

Most other keyboards send live key events over HID only when their firmware is built to do it, so check that first for any new board. QMK boards can do it with raw HID, and the ZSA driver is a starting point for one.

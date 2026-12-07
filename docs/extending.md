# Extending KeyGlance

KeyGlance has two parts that change independently. A layout file says what the keyboard looks like and names a driver. A driver reports which keys are down, which layer is active and whether the keyboard is connected.

| To support | Change |
| --- | --- |
| Your own labels on a Moonlander or Voyager | Write a `layout.json`. |
| Another ZSA board | Bundle a layout for it and map its USB product ID. |
| A keyboard from another maker | Write a layout file and add a driver. |

## Layout file

A layout is a JSON file. KeyGlance loads the first of these that exists.

1. `~/Library/Application Support/KeyGlance/layout.json`, which you write.
2. `~/Library/Application Support/KeyGlance/keyboard.json`, which KeyGlance saves after reading the layout from a ZSA keyboard. Copy it to `layout.json` to start from your own labels.
3. The Moonlander layout bundled in `Resources/Layouts/`.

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

- The `driver` is the name of a driver in `Drivers.all`. The driver is chosen when KeyGlance starts, so restart it after you change the driver of a layout.
- Positions and sizes are in key units, measured from the top left corner of the layout. The `angle` turns the key and its label around its centre, in degrees.
- The `row` and `col` are the position in the firmware's key matrix. A driver reports key presses with the same pair.
- Each entry in `layers` maps `"row,col"` to the key's labels. A key left out of a layer is drawn blank, and a layer index past the last layer uses the last layer.

## Add a ZSA board

Firmware from Oryx reports the Oryx layout and revision it was built from. The ZSA driver reads that layout from Oryx and places its labels on the board's bundled layout, key by key in the order Oryx lists them. To add a board, follow these steps.

1. Add the board's key order to `PROFILES` in `scripts/build-layout.py`. Oryx's source download for a layout calls QMK's `LAYOUT` with the keys in matrix order, which shows where each Oryx key goes.
2. Bundle ZSA's default layout for the board with `scripts/build-layout.py https://configure.zsa.io/<board>/layouts/default/latest/0 Resources/Layouts/<board>.json`.
3. Add the board's USB product IDs to `geometries` in `Sources/KeyGlance/Drivers/ZSA/ZSADriver.swift`.
4. Check that every key lights up under the right label.

The generator reads the key geometry and matrix positions from `keyboards/zsa/<board>/keyboard.json` in qmk/qmk_firmware.

## Add a keyboard driver

A driver is a type that conforms to `KeyboardDriver` in `Sources/KeyGlance/Drivers/KeyboardDriver.swift`. Once `start()` runs, it calls `onKey` with the matrix position of each press and release, `onLayer` with the active layer index and `onStatus` when the keyboard connects or goes away. A driver that can read the keyboard's keymap also calls `onLayout`.

1. Create `Sources/KeyGlance/Drivers/<Name>/<Name>Driver.swift` with a type that conforms to `KeyboardDriver`.
2. Add one entry to `Drivers.all` with the name a layout file will use.
3. Write a layout file with that name in its `driver` field.

`Drivers/ZSA` is the one driver today. It speaks ZSA's raw HID protocol, which zsa/zapp documents in `zapp-hid-proto`.

Most other keyboards send live key events over HID only when their firmware is built to do it, so check that first for any new board. QMK boards can do it with raw HID, and the ZSA driver is a starting point for one.

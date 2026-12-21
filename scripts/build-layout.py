#!/usr/bin/env python3
"""Build a KeyGlance layout file from an Oryx layout and the QMK key geometry.

Usage: scripts/build-layout.py <oryx-url> [out.json]

The Oryx URL is the address of the layout in the Oryx configurator, such as
https://configure.zsa.io/moonlander/layouts/AbCdE/latest/0. Without an output path the
layout goes to layout.json in KeyGlance's folder, which KeyGlance loads the next time the
overlay opens.

The keys are written in the order Oryx lists them. KeyGlance relies on that order to place
the labels it reads from Oryx on the layouts bundled in layouts/.
"""
import json
import math
import os
import sys
import urllib.parse
import urllib.request

QMK_URL = "https://raw.githubusercontent.com/qmk/qmk_firmware/master/keyboards/zsa/{}/keyboard.json"

ORYX_QUERY = """query getLayout($hashId: String!, $revisionId: String!, $geometry: String) {
  layout(hashId: $hashId, geometry: $geometry, revisionId: $revisionId) {
    revision { layers { title position keys } }
  }
}"""

NAMES = {
    "ESCAPE": "Esc", "LEFT": "←", "RIGHT": "→", "UP": "↑", "DOWN": "↓", "TAB": "Tab", "BSPC": "⌫",
    "SPACE": "Space", "ENTER": "⏎", "LEFT_CTRL": "⌃", "RIGHT_CTRL": "⌃", "LEFT_SHIFT": "⇧",
    "RIGHT_SHIFT": "⇧", "LEFT_ALT": "⌥", "RIGHT_ALT": "⌥", "LEFT_GUI": "⌘", "RIGHT_GUI": "⌘",
    "GRAVE": "`", "EQUAL": "=", "MINUS": "-", "BSLS": "\\", "SCLN": ";", "QUOTE": "'", "COMMA": ",",
    "DOT": ".", "SLASH": "/", "LBRC": "[", "RBRC": "]", "EXLM": "!", "AT": "@", "LCBR": "{",
    "RCBR": "}", "PIPE": "|", "HASH": "#", "DLR": "$", "LPRN": "(", "RPRN": ")", "CIRC": "^",
    "TILD": "~", "ASTR": "*", "KP_PLUS": "+", "AMPR": "&", "HOME": "Home", "END": "End",
    "PGDN": "PgDn", "PAGE_UP": "PgUp", "MEDIA_PLAY_PAUSE": "⏯", "MEDIA_PREV_TRACK": "⏮",
    "MEDIA_NEXT_TRACK": "⏭", "AUDIO_VOL_UP": "Vol+", "AUDIO_VOL_DOWN": "Vol-", "AUDIO_MUTE": "Mute",
    "WWW_BACK": "Back", "DELETE": "Del", "CAPS_LOCK": "Caps",
    "ALL_T": "Hyper", "MEH_T": "Meh", "APPLICATION": "Menu", "CW_TOGG": "CW", "QK_BOOT": "Boot", "PERC": "%",
    "PLUS": "+", "MEDIA_STOP": "⏹", "MS_UP": "Ms↑", "MS_DOWN": "Ms↓", "MS_LEFT": "Ms←", "MS_RIGHT": "Ms→",
    "MS_BTN1": "Btn1", "MS_BTN2": "Btn2", "RGB_TOG": "RGB", "RGB_VAI": "Bri+", "RGB_VAD": "Bri-",
    "RGB_HUI": "Hue+", "RGB_HUD": "Hue-", "RGB_MODE_FORWARD": "Mode", "RGB_SLD": "Solid",
    "TOGGLE_LAYER_COLOR": "Colors",
}


def moonlander_order():
    # Oryx lists the left half and then the right half. Rows are read from left to right on screen.
    # Each thumb cluster starts with the wide key and continues with the three tall keys.
    return (
        [(0, c) for c in range(7)] + [(1, c) for c in range(7)] + [(2, c) for c in range(7)]
        + [(3, c) for c in range(6)] + [(4, c) for c in range(5)] + [(5, 3), (5, 0), (5, 1), (5, 2)]
        + [(6, c) for c in range(7)] + [(7, c) for c in range(7)] + [(8, c) for c in range(7)]
        + [(9, c) for c in range(1, 7)] + [(10, c) for c in range(2, 7)]
        + [(11, 3), (11, 4), (11, 5), (11, 6)]
    )


def voyager_order():
    left = [(r, c) for r in range(3) for c in range(1, 7)] + [(3, 1), (3, 2), (3, 3), (3, 4), (3, 5), (4, 4)]
    right = [(r, c) for r in range(6, 9) for c in range(6)] + [(10, 2), (9, 1), (9, 2), (9, 3), (9, 4), (9, 5)]
    return left + [(5, 0), (5, 1)] + right + [(11, 5), (11, 6)]


# The thumb islands are tilted on the real Moonlander but QMK lists them flat.
# Each transform is (matrix rows, pivot x, pivot y, degrees).
PROFILES = {
    "moonlander": {
        "order": moonlander_order,
        "transforms": [({5}, 6.5, 5.75, 60.0), ({11}, 10.5, 5.75, -60.0)],
    },
    "voyager": {"order": voyager_order, "transforms": []},
}


def config_dir():
    if sys.platform == "darwin":
        return os.path.expanduser("~/Library/Application Support")
    if sys.platform == "win32":
        return os.environ["APPDATA"]
    return os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config")


def fetch_json(url, body=None):
    headers = {"Content-Type": "application/json"} if body else {}
    request = urllib.request.Request(url, json.dumps(body).encode() if body else None, headers)
    return json.load(urllib.request.urlopen(request))


def code_label(code):
    if code is None or code == "KC_TRANSPARENT":
        return ""
    name = code[3:] if code.startswith("KC_") else code
    return NAMES.get(name, name)


def action_label(action):
    action = action or {}
    code = action.get("code")
    if code in ("TG", "MO", "TO", "TT", "OSL") and action.get("layer") is not None:
        return f"{code} {action['layer']}"
    return code_label(code)


def tap_label(key):
    return key["customLabel"] if key.get("customLabel") else action_label(key.get("tap"))


def rotate(key, pivot_x, pivot_y, degrees):
    radians = math.radians(degrees)
    dx = key["x"] + key["w"] / 2 - pivot_x
    dy = key["y"] + key["h"] / 2 - pivot_y
    key["x"] = pivot_x + dx * math.cos(radians) - dy * math.sin(radians) - key["w"] / 2
    key["y"] = pivot_y + dx * math.sin(radians) + dy * math.cos(radians) - key["h"] / 2
    key["angle"] = degrees


def bounds(keys):
    xs, ys = [], []
    for key in keys:
        radians = math.radians(key["angle"])
        half_w = (abs(math.cos(radians)) * key["w"] + abs(math.sin(radians)) * key["h"]) / 2
        half_h = (abs(math.sin(radians)) * key["w"] + abs(math.cos(radians)) * key["h"]) / 2
        cx, cy = key["x"] + key["w"] / 2, key["y"] + key["h"] / 2
        xs += [cx - half_w, cx + half_w]
        ys += [cy - half_h, cy + half_h]
    return min(xs), min(ys), max(xs), max(ys)


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    path = urllib.parse.urlparse(sys.argv[1]).path.strip("/").split("/")
    if len(path) < 3 or path[1] != "layouts":
        sys.exit(f"{sys.argv[1]} is not the URL of an Oryx layout.\n{__doc__}")
    geometry, hash_id = path[0], path[2]
    revision_id = path[3] if len(path) > 3 else "latest"
    out = sys.argv[2] if len(sys.argv) == 3 else os.path.join(config_dir(), "KeyGlance", "layout.json")

    qmk = fetch_json(QMK_URL.format(geometry))
    qmk_keys = next(iter(qmk["layouts"].values()))["layout"]
    keys = {
        tuple(k["matrix"]): {
            "row": k["matrix"][0], "col": k["matrix"][1], "x": k["x"], "y": k["y"],
            "w": k.get("w", 1), "h": k.get("h", 1), "angle": 0.0,
        }
        for k in qmk_keys
    }

    profile = PROFILES.get(geometry)
    if profile:
        order = profile["order"]()
    else:
        order = [tuple(k["matrix"]) for k in qmk_keys]
        print(f"No verified key order for {geometry}. Using the QMK order, so check the labels on the board.")

    layers = fetch_json("https://oryx.zsa.io/graphql", {
        "query": ORYX_QUERY,
        "variables": {"hashId": hash_id, "revisionId": revision_id, "geometry": geometry},
    })["data"]["layout"]["revision"]["layers"]
    if len(order) != len(layers[0]["keys"]) or len(order) != len(keys):
        sys.exit(f"The layout has {len(layers[0]['keys'])} keys but the geometry has {len(keys)}.")

    for rows, pivot_x, pivot_y, degrees in (profile or {}).get("transforms", []):
        for (row, _), key in keys.items():
            if row in rows:
                rotate(key, pivot_x, pivot_y, degrees)

    min_x, min_y, max_x, max_y = bounds(list(keys.values()))
    for key in keys.values():
        key["x"] = round(key["x"] - min_x, 4)
        key["y"] = round(key["y"] - min_y, 4)

    layout = {
        "name": geometry,
        "driver": "zsa",
        "width": round(max_x - min_x, 4),
        "height": round(max_y - min_y, 4),
        "keys": [keys[position] for position in order],
        "layers": [
            {
                f"{row},{col}": {"tap": tap_label(key), "hold": action_label(key.get("hold"))}
                for (row, col), key in zip(order, layer["keys"])
                if tap_label(key) or action_label(key.get("hold"))
            }
            for layer in layers
        ],
    }
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        json.dump(layout, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"Wrote {out}")


if __name__ == "__main__":
    main()

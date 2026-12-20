const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const fields = document.forms.settings.elements;
const custom = new Option("Custom", "");
const error = document.getElementById("error");

await listen("settings-state", (event) => render(event.payload));
render(await invoke("settings_state"));

fields.corner.addEventListener("change", () => update({ corner: fields.corner.value }));
fields.scale.addEventListener("input", () => update({ scale: Number(fields.scale.value) }));
for (const radio of fields.theme) {
  radio.addEventListener("change", () => update({ theme: radio.value }));
}
fields.highlight.addEventListener("input", () => update({ highlight: fields.highlight.value }));
fields.openAtLogin.addEventListener("change", () => update({ openAtLogin: fields.openAtLogin.checked }));
fields.toggle.addEventListener("click", () => invoke("toggle_overlay"));
fields.reset.addEventListener("click", async () => {
  error.textContent = "";
  render(await invoke("reset_settings"));
});

// The recorder records while it has focus, and the CSS shows its prompt then. WebKit doesn't focus a
// clicked button, so the click focuses it.
fields.shortcut.addEventListener("click", () => fields.shortcut.focus());
fields.shortcut.addEventListener("keydown", (event) => {
  if (event.code === "Escape") {
    fields.shortcut.blur();
    return;
  }
  // Shift alone doesn't count, because Shift and a letter would take over typing that capital.
  const modifier = /^(Shift|Control|Alt|Meta)(Left|Right)$/.test(event.code);
  if (modifier || !(event.ctrlKey || event.altKey || event.metaKey)) return;
  event.preventDefault();
  fields.shortcut.blur();
  const shortcut = [
    event.ctrlKey && "Control",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
    event.metaKey && "Super",
    event.code,
  ]
    .filter(Boolean)
    .join("+");
  update({ shortcut });
});

async function update(change) {
  try {
    render(await invoke("update_settings", { change }));
    error.textContent = "";
  } catch (message) {
    render(await invoke("settings_state"));
    error.textContent = message;
  }
}

function render(state) {
  if (state.corner) custom.remove();
  else fields.corner.add(custom);
  fields.corner.value = state.corner ?? "";
  fields.scale.value = state.scale;
  document.getElementById("scale-text").textContent = `${state.scale.toFixed(1)}x`;
  fields.theme.value = state.theme;
  fields.highlight.value = state.highlight;
  fields.openAtLogin.checked = state.openAtLogin;
  document.getElementById("shortcut-text").textContent = formatShortcut(state.shortcut, state.platform);
  document.getElementById("drag-key").textContent = state.platform === "macos" ? "⌥" : "Alt";
}

function formatShortcut(shortcut, platform) {
  const mac = platform === "macos";
  // global-hotkey reads modifiers in any case and in these spellings. Any other modifier it accepts is a
  // spelling of CommandOrControl.
  const spellings = {
    control: "control", ctrl: "control", alt: "alt", option: "alt", shift: "shift",
    super: "super", command: "super", cmd: "super",
  };
  const tokens = shortcut.split("+");
  const key = tokens.pop();
  const held = new Set();
  for (const token of tokens) {
    held.add(spellings[token.toLowerCase()] ?? (mac ? "super" : "control"));
  }

  const names = mac
    ? { control: "⌃", alt: "⌥", shift: "⇧", super: "⌘" }
    : { control: "Ctrl", alt: "Alt", shift: "Shift", super: platform === "windows" ? "Win" : "Super" };
  const parts = [];
  for (const [modifier, name] of Object.entries(names)) {
    if (held.has(modifier)) parts.push(name);
  }

  const keyNames = {
    Backquote: "`", Backslash: "\\", BracketLeft: "[", BracketRight: "]", Comma: ",", Equal: "=",
    Minus: "-", Period: ".", Quote: "'", Semicolon: ";", Slash: "/",
    ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→",
  };
  const macKeyNames = { Enter: "↩", Backspace: "⌫", Delete: "⌦", Tab: "⇥" };
  parts.push((mac && macKeyNames[key]) || keyNames[key] || key.replace(/^(Key|Digit)(?=.$)/, ""));
  return parts.join(mac ? "" : "+");
}

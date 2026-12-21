<script lang="ts">
  import type { Platform } from "../ipc";

  let {
    shortcut,
    platform,
    onchange,
  }: { shortcut: string; platform: Platform; onchange: (shortcut: string) => void } = $props();

  let button: HTMLButtonElement;
  const mac = $derived(platform === "macos");

  // The recorder records while it has focus, and the CSS shows its prompt then.
  function keydown(event: KeyboardEvent) {
    if (event.code === "Escape") {
      button.blur();
      return;
    }
    // Shift alone doesn't count, because Shift and a letter would take over typing that capital.
    const modifier = /^(Shift|Control|Alt|Meta)(Left|Right)$/.test(event.code);
    if (modifier || !(event.ctrlKey || event.altKey || event.metaKey)) return;
    event.preventDefault();
    button.blur();
    const held = [event.ctrlKey && "Control", event.altKey && "Alt", event.shiftKey && "Shift", event.metaKey && "Super"];
    onchange([...held, key(event)].filter(Boolean).join("+"));
  }

  // macOS registers a shortcut by where its key sits, and Windows and X11 by the letter or digit that the keyboard
  // layout puts on the key. So elsewhere a letter or a digit is saved as the key shows it.
  function key(event: KeyboardEvent) {
    if (mac || !/^[a-z0-9]$/i.test(event.key)) return event.code;
    return /\d/.test(event.key) ? `Digit${event.key}` : `Key${event.key.toUpperCase()}`;
  }

  // global-hotkey reads modifiers in any case and in these spellings. Any other modifier it accepts is a spelling of
  // CommandOrControl.
  const spellings: Record<string, string> = {
    control: "control",
    ctrl: "control",
    alt: "alt",
    option: "alt",
    shift: "shift",
    super: "super",
    command: "super",
    cmd: "super",
  };
  const keyNames: Record<string, string> = {
    Backquote: "`",
    Backslash: "\\",
    BracketLeft: "[",
    BracketRight: "]",
    Comma: ",",
    Equal: "=",
    Minus: "-",
    Period: ".",
    Quote: "'",
    Semicolon: ";",
    Slash: "/",
    ArrowUp: "↑",
    ArrowDown: "↓",
    ArrowLeft: "←",
    ArrowRight: "→",
  };
  const macKeyNames: Record<string, string> = { Enter: "↩", Backspace: "⌫", Delete: "⌦", Tab: "⇥" };

  const text = $derived.by(() => {
    const tokens = shortcut.split("+").map((token) => token.trim());
    const key = tokens.pop() ?? "";
    const held = new Set(tokens.map((token) => spellings[token.toLowerCase()] ?? (mac ? "super" : "control")));
    const names = mac
      ? { control: "⌃", alt: "⌥", shift: "⇧", super: "⌘" }
      : { control: "Ctrl", alt: "Alt", shift: "Shift", super: platform === "windows" ? "Win" : "Super" };
    const parts = Object.entries(names)
      .filter(([modifier]) => held.has(modifier))
      .map(([, name]) => name);
    parts.push((mac && macKeyNames[key]) || keyNames[key] || key.replace(/^(Key|Digit)(?=.$)/, ""));
    return parts.join(mac ? "" : "+");
  });
</script>

<!-- WebKit doesn't focus a clicked button, so the click focuses it. -->
<button type="button" bind:this={button} onclick={() => button.focus()} onkeydown={keydown}>
  <span class="shortcut">{text}</span>
  <span class="prompt">Press a shortcut…</span>
</button>

<style>
  button {
    min-width: 140px;
    padding: 3px 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--field);
    color: inherit;
    font: inherit;
    text-align: center;
  }

  button:focus {
    outline: 3px solid color-mix(in srgb, var(--accent) 50%, transparent);
  }

  button:focus .shortcut,
  button:not(:focus) .prompt {
    display: none;
  }

  .prompt {
    color: var(--secondary);
  }
</style>

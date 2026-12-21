<script lang="ts">
  import { onMount } from "svelte";
  import {
    onSettingsState,
    resetSettings,
    settingsState,
    toggleOverlay,
    updateSettings,
    type Change,
    type Corner,
    type SettingsState,
    type Theme,
  } from "../ipc";
  import Shortcut from "./Shortcut.svelte";

  const corners: [Corner, string][] = [
    ["topLeft", "Top left"],
    ["topRight", "Top right"],
    ["bottomLeft", "Bottom left"],
    ["bottomRight", "Bottom right"],
  ];
  const themes: [Theme, string][] = [
    ["system", "System"],
    ["dark", "Dark"],
    ["light", "Light"],
  ];

  let settings = $state<SettingsState>();
  let error = $state("");

  onMount(async () => {
    await onSettingsState((state) => (settings = state));
    settings = await settingsState();
  });

  // The controls show the state the app sends back, so a change the app refuses snaps back.
  async function update(change: Change) {
    try {
      settings = await updateSettings(change);
      error = "";
    } catch (message) {
      settings = await settingsState();
      error = String(message);
    }
  }

  async function reset() {
    try {
      settings = await resetSettings();
      error = "";
    } catch (message) {
      error = String(message);
    }
  }
</script>

<!-- The snippet takes the settings once they have loaded, so the form never sees them missing. -->
{#if settings}
  {@render form(settings)}
{/if}

{#snippet form(settings: SettingsState)}
  <form>
    <section>
      <h2>Keyboard</h2>
      <div class="group">
        <label class="row">
          <span>Position</span>
          <select bind:value={() => settings.corner, (corner) => corner && update({ corner })}>
            {#if !settings.corner}
              <option value={null}>Custom</option>
            {/if}
            {#each corners as [corner, name] (corner)}
              <option value={corner}>{name}</option>
            {/each}
          </select>
        </label>
        <label class="row">
          <span>Size</span>
          <span class="slider">
            <input
              type="range"
              min="0.6"
              max="2"
              step="0.1"
              bind:value={() => settings.scale, (scale) => update({ scale })}
            />
            <output>{settings.scale.toFixed(1)}x</output>
          </span>
        </label>
        <div class="row" role="radiogroup" aria-labelledby="theme">
          <span id="theme">Theme</span>
          <span class="segmented">
            {#each themes as [theme, name] (theme)}
              <label>
                <input
                  type="radio"
                  name="theme"
                  value={theme}
                  checked={settings.theme === theme}
                  onchange={() => update({ theme })}
                />
                <span>{name}</span>
              </label>
            {/each}
          </span>
        </div>
        <label class="row">
          <span>Highlight</span>
          <input type="color" bind:value={() => settings.highlight, (highlight) => update({ highlight })} />
        </label>
      </div>
      <p class="footer">
        Hold {settings.platform === "macos" ? "⌥" : "Alt"} and drag the keyboard to move it anywhere.
      </p>
    </section>
    <section>
      <h2>General</h2>
      <div class="group">
        <label class="row">
          <span>Shortcut</span>
          <Shortcut
            shortcut={settings.shortcut}
            platform={settings.platform}
            onchange={(shortcut) => update({ shortcut })}
          />
        </label>
        <label class="row">
          <span>Open at login</span>
          <input
            type="checkbox"
            role="switch"
            bind:checked={() => settings.openAtLogin, (openAtLogin) => update({ openAtLogin })}
          />
        </label>
      </div>
      <p class="footer error" role="alert">{error}</p>
    </section>
    <section>
      <div class="group">
        <div class="row">
          <button type="button" onclick={toggleOverlay}>Show or Hide Keyboard</button>
          <button type="button" onclick={reset}>Reset to Defaults</button>
        </div>
      </div>
    </section>
  </form>
{/snippet}

<style>
  :global(:root) {
    color-scheme: light dark;
    --background: #ececec;
    --group: rgb(0 0 0 / 0.03);
    --line: rgb(0 0 0 / 0.08);
    --secondary: rgb(0 0 0 / 0.5);
    --field: white;
    --track: rgb(0 0 0 / 0.06);
    --selected: white;
    --switch: rgb(0 0 0 / 0.1);
    --accent: #007aff;
    --error: #ff3b30;
  }

  @media (prefers-color-scheme: dark) {
    :global(:root) {
      --background: #1e1e1e;
      --group: rgb(255 255 255 / 0.04);
      --line: rgb(255 255 255 / 0.08);
      --secondary: rgb(255 255 255 / 0.55);
      --field: rgb(255 255 255 / 0.05);
      --track: rgb(255 255 255 / 0.08);
      --selected: rgb(255 255 255 / 0.25);
      --switch: rgb(255 255 255 / 0.15);
      --accent: #0a84ff;
      --error: #ff453a;
    }
  }

  :global(body) {
    margin: 0;
    padding: 20px;
    background: var(--background);
    font: 13px system-ui, sans-serif;
    cursor: default;
    -webkit-user-select: none;
    user-select: none;
  }

  section + section {
    margin-top: 20px;
  }

  h2 {
    margin: 0 10px 6px;
    font-size: 13px;
    font-weight: 600;
  }

  .group {
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--group);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 24px;
    padding: 6px 0;
  }

  .row + .row {
    border-top: 1px solid var(--line);
  }

  .footer {
    margin: 6px 10px 0;
    color: var(--secondary);
    font-size: 11px;
  }

  /* The error keeps its line while empty, so the fixed-size window never needs to grow. */
  .error {
    min-height: 1lh;
    color: var(--error);
  }

  select,
  button {
    font: inherit;
  }

  .slider {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
  }

  .slider input {
    flex: 1;
    max-width: 200px;
    margin: 0;
    accent-color: var(--accent);
  }

  .slider output {
    width: 36px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  .segmented {
    display: flex;
    padding: 2px;
    border-radius: 7px;
    background: var(--track);
  }

  .segmented label {
    position: relative;
  }

  .segmented input {
    position: absolute;
    opacity: 0;
  }

  .segmented span {
    display: block;
    padding: 2px 12px;
    border-radius: 5px;
  }

  .segmented input:checked + span {
    background: var(--selected);
    box-shadow: 0 0.5px 1.5px rgb(0 0 0 / 0.25);
  }

  .segmented input:focus-visible + span {
    outline: 2px solid var(--accent);
  }

  input[type="color"] {
    width: 44px;
    height: 24px;
    margin: 0;
  }

  input[role="switch"] {
    appearance: none;
    position: relative;
    width: 32px;
    height: 18px;
    margin: 0;
    border-radius: 9px;
    background: var(--switch);
  }

  input[role="switch"]::before {
    content: "";
    position: absolute;
    top: 1px;
    left: 1px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: white;
    box-shadow: 0 0.5px 1.5px rgb(0 0 0 / 0.3);
  }

  input[role="switch"]:checked {
    background: var(--accent);
  }

  input[role="switch"]:checked::before {
    transform: translateX(14px);
  }

  input[role="switch"]:focus-visible {
    outline: 2px solid var(--accent);
  }
</style>

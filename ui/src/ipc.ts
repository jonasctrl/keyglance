// The commands and events of app/src/overlay.rs and app/src/settings.rs. The types they carry come from the Rust
// structs, which `cargo test` writes to bindings.ts.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Change, KeyPress, OverlayState, SettingsState } from "./bindings";

export type * from "./bindings";
export type Platform = SettingsState["platform"];

export const overlayState = () => invoke<OverlayState>("overlay_state");
export const toggleOverlay = () => invoke<void>("toggle_overlay");
export const dragStart = () => invoke<void>("drag_start");
export const dragMove = () => invoke<void>("drag_move");
export const dragEnd = () => invoke<void>("drag_end");
export const settingsState = () => invoke<SettingsState>("settings_state");
/** Rejects with a message for the user when the app can't apply the change. */
export const updateSettings = (change: Change) => invoke<SettingsState>("update_settings", { change });
export const resetSettings = () => invoke<SettingsState>("reset_settings");

export const onOverlayState = (handler: (state: OverlayState) => void) =>
  listen<OverlayState>("overlay-state", (event) => handler(event.payload));
export const onOverlayKey = (handler: (press: KeyPress) => void) =>
  listen<KeyPress>("overlay-key", (event) => handler(event.payload));
export const onSettingsState = (handler: (state: SettingsState) => void) =>
  listen<SettingsState>("settings-state", (event) => handler(event.payload));

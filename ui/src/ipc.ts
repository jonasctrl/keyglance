// The commands and events of app/src/overlay.rs and app/src/settings.rs. The types mirror the Rust structs that
// cross between the two sides as JSON.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Theme = "system" | "dark" | "light";
export type Corner = "topLeft" | "topRight" | "bottomLeft" | "bottomRight";
export type Platform = "macos" | "windows" | "linux";

export interface OverlayState {
  width: number;
  height: number;
  unit: number;
  inset: number;
  scale: number;
  theme: Theme;
  highlight: string;
  keys: OverlayKey[];
}

/** A key of the layout with its label on the current layer. */
export interface OverlayKey {
  row: number;
  col: number;
  x: number;
  y: number;
  w: number;
  h: number;
  angle: number;
  tap: string;
  hold: string;
  pressed: boolean;
}

export interface KeyPress {
  row: number;
  col: number;
  pressed: boolean;
}

export interface SettingsState {
  /** No corner means the user dragged the overlay somewhere else. */
  corner: Corner | null;
  scale: number;
  theme: Theme;
  highlight: string;
  shortcut: string;
  openAtLogin: boolean;
  platform: Platform;
}

export type Change =
  | { corner: Corner }
  | { scale: number }
  | { theme: Theme }
  | { highlight: string }
  | { shortcut: string }
  | { openAtLogin: boolean };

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

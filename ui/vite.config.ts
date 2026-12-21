import { resolve } from "node:path";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

const root = resolve(import.meta.dirname, "src");

// Each window of the app is a page of its own.
export default defineConfig({
  root,
  input: {
    overlay: resolve(root, "overlay/index.html"),
    settings: resolve(root, "settings/index.html"),
  },
  plugins: [svelte()],
  // `cargo tauri dev` prints its output beside Vite's, and loads the pages from this port.
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { outDir: resolve(import.meta.dirname, "dist"), emptyOutDir: true },
});

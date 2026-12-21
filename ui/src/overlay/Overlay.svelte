<script lang="ts">
  import { onMount } from "svelte";
  import { dragEnd, dragMove, dragStart, onOverlayKey, onOverlayState, overlayState, type OverlayState } from "../ipc";
  import Key from "./Key.svelte";

  let overlay = $state<OverlayState>();
  let dragging = false;

  onMount(async () => {
    await onOverlayState((state) => (overlay = state));
    await onOverlayKey((press) => {
      const key = overlay?.keys.find((key) => key.row === press.row && key.col === press.col);
      if (key) key.pressed = press.pressed;
    });
    overlay = await overlayState();
  });

  // The overlay takes the mouse only while ⌥ is held, so a press always starts a drag. The app moves the window to
  // follow the cursor.
  function pointerdown(event: PointerEvent) {
    if (event.button !== 0) return;
    document.documentElement.setPointerCapture(event.pointerId);
    dragging = true;
    dragStart();
  }

  function pointermove() {
    if (dragging) dragMove();
  }

  function pointerup() {
    if (!dragging) return;
    dragging = false;
    dragEnd();
  }

  /** Black or white, whichever reads better on the highlight. */
  function textColor(highlight: string) {
    const [r, g, b] = [1, 3, 5].map((start) => {
      const c = parseInt(highlight.slice(start, start + 2), 16) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.18 ? "black" : "white";
  }
</script>

<svelte:document
  onpointerdown={pointerdown}
  onpointermove={pointermove}
  onpointerup={pointerup}
  onpointercancel={pointerup}
  oncontextmenu={(event) => event.preventDefault()}
/>

{#if overlay}
  <!-- Each new state draws the keys afresh, so their labels fit the keys again. -->
  {#key overlay}
    <div
      class="keyboard"
      data-theme={overlay.theme}
      style:width="{overlay.width}px"
      style:height="{overlay.height}px"
      style:--scale={overlay.scale}
      style:--highlight={overlay.highlight}
      style:--highlight-text={textColor(overlay.highlight)}
    >
      {#each overlay.keys as key (`${key.row},${key.col}`)}
        <Key {key} {overlay} />
      {/each}
    </div>
  {/key}
{/if}

<style>
  :global(html),
  :global(body) {
    margin: 0;
    overflow: hidden;
    background: transparent;
    cursor: default;
    -webkit-user-select: none;
    user-select: none;
  }

  .keyboard {
    --fill: color(srgb 0.95 0.95 0.95 / 0.9);
    --stroke: rgb(0 0 0 / 0.25);
    --text: black;
    position: relative;
    font-family: ui-rounded, system-ui, sans-serif;
  }

  .keyboard[data-theme="dark"] {
    --fill: color(srgb 0.12 0.12 0.12 / 0.9);
    --stroke: rgb(255 255 255 / 0.3);
    --text: white;
  }

  @media (prefers-color-scheme: dark) {
    .keyboard[data-theme="system"] {
      --fill: color(srgb 0.12 0.12 0.12 / 0.9);
      --stroke: rgb(255 255 255 / 0.3);
      --text: white;
    }
  }
</style>

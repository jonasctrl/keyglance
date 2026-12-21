<script lang="ts">
  import type { OverlayKey, OverlayState } from "../ipc";

  let { key, overlay }: { key: OverlayKey; overlay: OverlayState } = $props();

  const label = $derived.by(() => {
    if (!key.hold) return key.tap;
    return key.tap ? `${key.tap}, hold ${key.hold}` : `hold ${key.hold}`;
  });

  // A label shrinks to fit its key down to half its size, and only then ends in an ellipsis. System fonts track wider
  // at small sizes, so it can take a few steps. The ellipsis isn't in the CSS, because it would also show for the
  // fraction of a pixel that scrollWidth rounds away.
  function fit(line: HTMLElement) {
    const min = parseFloat(getComputedStyle(line).fontSize) / 2;
    let size = 2 * min;
    while (line.scrollWidth > line.clientWidth && size > min) {
      size = Math.max((size * line.clientWidth) / line.scrollWidth, min);
      line.style.fontSize = `${size}px`;
    }
    if (line.scrollWidth > line.clientWidth) line.style.textOverflow = "ellipsis";
  }
</script>

<div
  class={["cap", { pressed: key.pressed }]}
  role="img"
  aria-label={label}
  style:left="{overlay.inset + key.x * overlay.unit + 2 * overlay.scale}px"
  style:top="{overlay.inset + key.y * overlay.unit + 2 * overlay.scale}px"
  style:width="{key.w * overlay.unit - 4 * overlay.scale}px"
  style:height="{key.h * overlay.unit - 4 * overlay.scale}px"
  style:transform="rotate({key.angle}deg)"
>
  <div class="title" {@attach fit}>{key.tap || key.hold}</div>
  {#if key.tap && key.hold}
    <div class="subtitle" {@attach fit}>{key.hold}</div>
  {/if}
</div>

<style>
  .cap {
    position: absolute;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 0 2px;
    border-radius: calc(6px * var(--scale));
    /* The stroke straddles the edge, half inside the key and half outside. */
    outline: 0.75px solid var(--stroke);
    outline-offset: -0.375px;
    background: var(--fill);
    color: var(--text);
    text-align: center;
  }

  .pressed {
    background: var(--highlight);
    color: var(--highlight-text);
  }

  .title,
  .subtitle {
    overflow: hidden;
    white-space: nowrap;
  }

  .title {
    font-size: calc(13px * var(--scale));
    font-weight: 600;
  }

  .subtitle {
    font-size: calc(9.5px * var(--scale));
    opacity: 0.7;
  }
</style>

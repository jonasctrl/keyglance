const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const keyboard = document.getElementById("keyboard");
let dragStart = null;

await listen("overlay-state", (event) => render(event.payload));
await listen("overlay-key", ({ payload: key }) => {
  keyboard.querySelector(`[data-key="${key.row},${key.col}"]`)?.classList.toggle("pressed", key.pressed);
});
render(await invoke("overlay_state"));

function render(state) {
  keyboard.dataset.theme = state.theme;
  keyboard.style.width = `${state.width}px`;
  keyboard.style.height = `${state.height}px`;
  keyboard.style.setProperty("--scale", state.scale);
  keyboard.style.setProperty("--highlight", state.highlight);
  keyboard.style.setProperty("--highlight-text", textColor(state.highlight));
  keyboard.replaceChildren();
  for (const key of state.keys) {
    keyboard.append(drawKey(key, state));
  }

  // Like SwiftUI's minimumScaleFactor(0.5), a label shrinks to fit its key down to half its size, and only
  // then ends in an ellipsis. System fonts track wider at small sizes, so it can take a few steps. The
  // ellipsis isn't in the CSS, because it would also show for the fraction of a pixel that scrollWidth
  // rounds away.
  for (const line of keyboard.querySelectorAll(".title, .subtitle")) {
    const min = parseFloat(getComputedStyle(line).fontSize) / 2;
    let size = 2 * min;
    while (line.scrollWidth > line.clientWidth && size > min) {
      size = Math.max((size * line.clientWidth) / line.scrollWidth, min);
      line.style.fontSize = `${size}px`;
    }
    if (line.scrollWidth > line.clientWidth) line.style.textOverflow = "ellipsis";
  }
}

function drawKey(key, state) {
  const cap = document.createElement("div");
  cap.className = key.pressed ? "cap pressed" : "cap";
  cap.dataset.key = `${key.row},${key.col}`;
  cap.style.left = `${state.inset + key.x * state.unit + 2 * state.scale}px`;
  cap.style.top = `${state.inset + key.y * state.unit + 2 * state.scale}px`;
  cap.style.width = `${key.w * state.unit - 4 * state.scale}px`;
  cap.style.height = `${key.h * state.unit - 4 * state.scale}px`;
  cap.style.transform = `rotate(${key.angle}deg)`;

  let label = key.tap;
  if (key.hold) label = key.tap ? `${key.tap}, hold ${key.hold}` : `hold ${key.hold}`;
  cap.setAttribute("role", "img");
  cap.setAttribute("aria-label", label);

  const title = document.createElement("div");
  title.className = "title";
  title.textContent = key.tap || key.hold;
  cap.append(title);
  if (key.tap && key.hold) {
    const subtitle = document.createElement("div");
    subtitle.className = "subtitle";
    subtitle.textContent = key.hold;
    cap.append(subtitle);
  }
  return cap;
}

function textColor(highlight) {
  const [r, g, b] = [1, 3, 5].map((start) => {
    const c = parseInt(highlight.slice(start, start + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.18 ? "black" : "white";
}

document.addEventListener("pointerdown", (event) => {
  if (event.button !== 0) return;
  document.documentElement.setPointerCapture(event.pointerId);
  dragStart = { x: event.screenX, y: event.screenY };
  invoke("drag_start");
});

document.addEventListener("pointermove", (event) => {
  if (!dragStart) return;
  invoke("drag_move", { dx: event.screenX - dragStart.x, dy: event.screenY - dragStart.y });
});

for (const type of ["pointerup", "pointercancel"]) {
  document.addEventListener(type, () => {
    if (!dragStart) return;
    dragStart = null;
    invoke("drag_end");
  });
}

document.addEventListener("contextmenu", (event) => event.preventDefault());

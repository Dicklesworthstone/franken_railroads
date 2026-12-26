/** Small helpers shared by every live figure. */
export const el = <K extends keyof SVGElementTagNameMap>(name: K, attrs: Record<string, string | number> = {}, parent?: Element) => {
  const node = document.createElementNS("http://www.w3.org/2000/svg", name);
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, String(v));
  parent?.append(node);
  return node;
};

/** Calls `draw` with the element's width now and whenever it changes. */
export function onWidth(node: Element, draw: (width: number) => void) {
  let last = 0;
  new ResizeObserver(([entry]) => {
    const width = Math.round(entry!.contentRect.width);
    // Drawing sets the figure's height, so it waits a frame; Safari reports a loop otherwise.
    if (width && width !== last) requestAnimationFrame(() => draw((last = width)));
  }).observe(node);
}

/** A clock that runs a figure from `from` to `to`, stops when it is off screen, and tells its button. */
export class Player {
  playing = false;
  private frame = 0;
  private last = 0;
  private seen = true;
  constructor(
    root: Element,
    private button: HTMLButtonElement,
    private step: (seconds: number) => boolean,
  ) {
    button.addEventListener("click", () => this.toggle());
    new IntersectionObserver((changes) => {
      this.seen = changes.at(-1)!.isIntersecting;
      this.wake();
    }).observe(root);
    document.addEventListener("visibilitychange", () => this.wake());
  }
  toggle(on = !this.playing) {
    this.playing = on;
    this.button.setAttribute("aria-label", on ? "Pause" : "Play");
    this.button.dataset.on = String(on);
    this.wake();
  }
  private wake() {
    cancelAnimationFrame(this.frame);
    this.last = 0;
    if (this.playing && this.seen && !document.hidden) this.frame = requestAnimationFrame(this.tick);
  }
  private tick = (now: number) => {
    const seconds = this.last ? Math.min(0.1, (now - this.last) / 1000) : 0;
    this.last = now;
    if (this.step(seconds)) this.frame = requestAnimationFrame(this.tick);
    else this.toggle(false);
  };
}

export const setRange = (input: HTMLInputElement, value: number) => {
  input.value = String(value);
  const { min, max } = input;
  input.style.setProperty("--p", `${((value - +min) / (+max - +min)) * 100}%`);
};
export function segment(root: Element, name: string, pick: (value: string) => void) {
  const group = root.querySelector(`[data-seg="${name}"]`)!;
  const set = (value: string) => {
    for (const b of group.querySelectorAll<HTMLButtonElement>("button")) b.setAttribute("aria-pressed", String(b.dataset.v === value));
  };
  group.addEventListener("click", (e) => {
    const button = (e.target as Element).closest<HTMLButtonElement>("button[data-v]");
    if (!button) return;
    set(button.dataset.v!);
    pick(button.dataset.v!);
  });
  return set;
}

/** Data the build put inside a figure. */
export const embedded = <T>(root: Element): T => JSON.parse(root.querySelector('script[type="application/json"]')!.textContent!);

/**
 * Dragging along a chart. A finger has to move sideways or tap, so a scroll that starts on the
 * chart leaves it alone; the charts set `touch-action: pan-y`, which hands sideways moves to us.
 */
export function scrub(node: SVGElement | HTMLElement, move: (x: number, y: number) => void) {
  let from: { x: number; live: boolean } | null = null;
  const at = (e: PointerEvent) => {
    const box = node.getBoundingClientRect();
    move(e.clientX - box.left, e.clientY - box.top);
  };
  const on = (type: string, run: (e: PointerEvent) => void) => node.addEventListener(type, run as EventListener);
  on("pointerdown", (e) => {
    const touch = e.pointerType === "touch";
    from = { x: e.clientX, live: !touch };
    if (touch) return;
    node.setPointerCapture(e.pointerId);
    at(e);
  });
  on("pointermove", (e) => {
    if (!from) return;
    from.live ||= Math.abs(e.clientX - from.x) > 6;
    if (from.live) at(e);
  });
  on("pointerup", (e) => {
    if (from) at(e);
    from = null;
  });
  on("pointercancel", () => (from = null));
}
/** Rounds to a fixed number of places with a real minus sign and thousands separators. */
export const fixed = (n: number, places = 0) => n.toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places }).replace("-", "\u2212");

/** Run once on visibility or direct keyboard focus, including focus during import. */
export function whenSeen(node: Element, run: () => void) {
  if (node.contains(document.activeElement)) return run();
  let started = false;
  function start() {
    if (started) return;
    started = true;
    watch.disconnect();
    node.removeEventListener("focusin", start);
    run();
  }
  const watch = new IntersectionObserver(
    (changes) => {
      if (changes.some((e) => e.isIntersecting)) start();
    },
    { rootMargin: "0px 0px -12% 0px" },
  );
  node.addEventListener("focusin", start);
  watch.observe(node);
}
export async function sha(input: string | Uint8Array) {
  const payload = typeof input === "string" ? new TextEncoder().encode(input) : new Uint8Array(input);
  const bytes = await crypto.subtle.digest("SHA-256", payload);
  return [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

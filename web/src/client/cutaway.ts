/**
 * Chapter 2: six clips of the 3D simulator, with the solver's reading for the frame on screen. The
 * readings were saved with each frame when the clip was taken (web/scripts/cutaway_readings.py).
 */
import recorded from "../../data/recorded/cutaway.json";
import { fixed } from "./util";

const { fps, scenes } = recorded as unknown as { fps: number; scenes: Record<string, number[][]> };
/** Places and full scale for each reading after the time; the same order as in chapter/physics.ts. */
const DIALS: Record<string, [digits: number, max: number][]> = {
  geared: [[0, 12_000]],
  slide: [[2, 7], [2, 7]],
  separation: [[1, 600], [1, 600], [2, 8]],
  crosslevel: [[1, 260], [1, 260]],
  suspension: [[1, 360]],
  brakes: [[1, 40], [0, 100]],
};

export default function mount(root: HTMLElement) {
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches || (navigator as any).connection?.saveData === true;
  const cuts = new Map(
    [...root.querySelectorAll<HTMLElement>("[data-cut]")].map((node) => {
      const id = node.dataset.cut!, video = node.querySelector("video")!, button = node.querySelector<HTMLButtonElement>("[data-cut-play]")!;
      const rows = scenes[id]!, clock = node.querySelector("[data-t]")!;
      const dials = [...node.querySelectorAll<HTMLElement>("[data-dial]")].map((d) => ({ text: d.querySelector("b span")!, bar: d.querySelector<HTMLElement>(".meter i")! }));
      let shown = -1;
      const show = (at: number) => {
        const i = Math.min(rows.length - 1, Math.max(0, Math.floor(at * fps + 0.01)));
        if (i === shown) return;
        shown = i;
        const [t, ...values] = rows[i]!;
        clock.textContent = `${t!.toFixed(3)} s`;
        dials.forEach(({ text, bar }, k) => {
          const [digits, max] = DIALS[id]![k]!;
          text.textContent = fixed(values[k]!, digits);
          bar.style.transform = `scaleX(${Math.min(1, Math.abs(values[k]!) / max).toFixed(3)})`;
        });
      };
      const cut = { node, video, button, show, wanted: !calm };
      button.addEventListener("click", () => {
        cut.wanted = !cut.wanted;
        sync();
      });
      // One loop reads the picture's own time, so the numbers can't drift from it.
      const follow = () => {
        if (video.paused) return;
        show(video.currentTime);
        requestAnimationFrame(follow);
      };
      video.loop = true;
      video.addEventListener("playing", () => {
        video.classList.add("on");
        follow();
      });
      show(0);
      return [id, cut] as const;
    }),
  );
  let current = root.querySelector<HTMLElement>("[role=tabpanel]:not([hidden]) [data-cut]")!.dataset.cut!;
  let seen = false;
  function sync() {
    for (const [id, cut] of cuts) {
      const run = cut.wanted && seen && id === current && !document.hidden;
      cut.button.dataset.on = String(cut.wanted);
      cut.button.setAttribute("aria-label", cut.wanted ? "Pause the clip" : "Play the clip");
      if (run) {
        if (!cut.video.src) cut.video.src = cut.video.dataset.src!;
        cut.video.play().catch(() => {});
      } else cut.video.pause();
    }
  }
  root.querySelector("[data-tabs]")!.addEventListener("pick", (e) => {
    current = (e as CustomEvent<string>).detail;
    sync();
  });
  new IntersectionObserver(([e]) => {
    seen = e!.isIntersecting;
    sync();
  }).observe(root);
  document.addEventListener("visibilitychange", sync);
}

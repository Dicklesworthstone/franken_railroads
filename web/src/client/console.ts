/** The panel under the headline: three levers on a real run, and what they did to it. */
import { count, EngineLoadError, newest, strip } from "./engine";
import { asPlanned, gauges, levers } from "./lab";
import { PLAN, trial, type Levers } from "./plan";
import { Track, clock, describe, ms, shortClock, viewAt } from "./run";
import { Player, onWidth, setRange } from "./util";

/** Where each callout points, in the film's 960 by 540 frame. The locomotive is still; the track moves. */
const SPOTS: Record<string, [number, number]> = { cab: [629, 118], truck: [641, 302], track: [868, 380] };

export default function mount(root: HTMLElement) {
  const hero = root.closest<HTMLElement>("[data-hero]")!;
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;

  /* Callouts: tied to the film where there is room for them, a plain list where there isn't. */
  const film = hero.querySelector<HTMLElement>(".hero-film")!;
  const holder = hero.querySelector<HTMLElement>(".spots")!;
  onWidth(hero, () => {
    const free = getComputedStyle(holder).position !== "absolute";
    const frame = film.getBoundingClientRect(), base = holder.getBoundingClientRect();
    const scale = Math.max(frame.width / 960, frame.height / 540);
    const [ax, ay] = getComputedStyle(film.querySelector("img")!).objectPosition.split(" ").map((v) => parseFloat(v) / 100) as [number, number];
    const left = frame.left - base.left + (frame.width - 960 * scale) * ax, top = frame.top - base.top + (frame.height - 540 * scale) * ay;
    for (const spot of holder.querySelectorAll<HTMLElement>(".spot")) {
      const [x, y] = SPOTS[spot.dataset.spot!]!;
      spot.style.translate = free ? "" : `${(left + x * scale).toFixed(1)}px ${(top + y * scale).toFixed(1)}px`;
    }
  });

  const track = new Track($<SVGSVGElement>("svg.track"));
  const slider = $<HTMLInputElement>(".console-bar input");
  const out = { clock: $("[data-clock]"), event: $("[data-event]"), no: $<HTMLElement>("[data-refused]") };
  const bar = strip(root);
  const state: Levers = { ...PLAN };
  let run = asPlanned.run;
  let end = 0, width = 0, shown = -1;
  let t = 620_000;
  const setRun = () => {
    end = ms(run.model.events.findLast((e: any) => e.action.kind === "rear_clear").t);
    slider.max = String(end);
    t = Math.min(t, end);
    shown = -1;
    if (width) track.layout(width, run, true);
    draw();
  };
  function draw() {
    const view = viewAt(run, t);
    if (width) track.draw(run, view);
    setRange(slider, t);
    slider.setAttribute("aria-valuetext", clock(t));
    out.clock.textContent = shortClock(t);
    const index = view.frame.index;
    if (index === shown) return;
    shown = index;
    const e = run.events[index - 1];
    out.event.textContent = e ? describe(run, e) : "";
  }
  slider.min = "0";
  onWidth($("svg.track"), (w) => {
    width = w;
    track.layout(w, run, true);
    draw();
  });
  const player = new Player(root, $<HTMLButtonElement>("[data-play]"), (seconds) => {
    t += seconds * 110_000;
    if (t >= end) t = 0;
    draw();
    return true;
  });
  slider.addEventListener("input", () => {
    player.toggle(false);
    t = +slider.value;
    draw();
  });

  let cancelRecovery: (() => void) | undefined;
  let started = false;
  const ask = newest(async (l: Levers) => {
    started = true;
    cancelRecovery?.();
    cancelRecovery = undefined;
    bar.busy();
    try {
      const { answer, outcome, refusal } = await trial(l);
      gauges(hero, outcome ?? null);
      root.classList.toggle("refused", !!refusal);
      out.no.hidden = !refusal;
      if (refusal) out.no.innerHTML = `<b>${refusal.short}</b>${refusal.say}`;
      if (outcome) {
        run = outcome.run;
        setRun();
      }
      bar.done(refusal ? ["Refused before departure"] : [count(run.events.length, "event"), `trace ${answer.json().trace.slice(0, 8)}`], answer.ms);
    } catch (error) {
      if (!(error instanceof EngineLoadError)) return bar.failed(error);
      gauges(hero, null);
      root.classList.add("refused");
      out.no.hidden = false;
      out.no.textContent = "The track still shows the previous run. Move a lever to retry.";
      bar.failed(error, error.message);
      cancelRecovery = error.onRecovery(wake);
    }
  });
  const wake = () => void ask({ ...state });
  levers(root, state, wake);
  setRun();
  gauges(hero, asPlanned);
  // A lever can dispatch before the idle callback. Never use that callback
  // as a second attempt after the user's own run has failed.
  const initial = () => { if (!started) wake(); };
  if ("requestIdleCallback" in window) requestIdleCallback(initial, { timeout: 2500 });
  else setTimeout(initial, 900);
  if (!matchMedia("(prefers-reduced-motion: reduce)").matches) player.toggle(true);
}

/** Levers and gauges for the live meet: the hero's panel and chapter 2 both use them. */
import { PLAN, outcome, type Levers, type Outcome } from "./plan";
import { clock, dollars, runs, shortClock } from "./run";
import { setRange } from "./util";
import normalSheet from "../../data/normal-crew.json";

const SHOWN: Record<keyof Omit<Levers, "seed">, (v: number) => string> = {
  work: (v) => (v ? `${v} min` : "None"),
  leave: (v) => (v ? `+${v} min` : "Together"),
  limit: (v) => `${v} mph`,
  grade: (v) => (v ? `${(v / 10).toFixed(1)}%` : "Level"),
  notch: (v) => `Notch ${v}`,
};
/** Wires every range named after a lever. Returns a way to set them all. */
export function levers(root: Element, state: Levers, changed: () => void) {
  const inputs = [...root.querySelectorAll<HTMLElement>("[data-range]")].filter((n) => n.dataset.range! in SHOWN);
  const show = () => {
    for (const node of inputs) {
      const name = node.dataset.range as keyof typeof SHOWN;
      const words = SHOWN[name](state[name]);
      const input = node.querySelector("input")!;
      setRange(input, state[name]);
      input.setAttribute("aria-valuetext", words);
      node.querySelector("output")!.textContent = words;
      node.classList.toggle("moved", state[name] !== PLAN[name]);
    }
  };
  for (const node of inputs)
    node.querySelector("input")!.addEventListener("input", (e) => {
      state[node.dataset.range as keyof typeof SHOWN] = +(e.target as HTMLInputElement).value;
      show();
      changed();
    });
  show();
  return (next: Partial<Levers>) => {
    Object.assign(state, next);
    show();
    changed();
  };
}

/** The scenario file as written, which every change is compared with. */
export const asPlanned: Outcome = { ...outcome(JSON.stringify(normalSheet)), run: runs.plain };

const signed = (n: number, f: (n: number) => string) => (n ? `${n > 0 ? "+" : "−"}${f(Math.abs(n))}` : "");
const liters = (ml: number) => `${(ml / 1000).toLocaleString("en-US", { minimumFractionDigits: 1, maximumFractionDigits: 1 })} L`;
const time = (t: number) => clock(t).replace(/^00:/, "");
export const GAUGES: Record<string, { of: (o: Outcome) => number; show: (n: number) => string; change: (n: number) => string }> = {
  clear: { of: (o) => o.clear, show: (n) => shortClock(n).replace(/^00:/, ""), change: (n) => signed(n, (v) => shortClock(v).replace(/^00:/, "")) },
  wait: { of: (o) => Math.max(...o.waits), show: (n) => (n ? time(n) : "None"), change: (n) => signed(n, time) },
  pay: { of: (o) => o.pay, show: dollars, change: (n) => signed(n, dollars) },
  fuel: { of: (o) => o.fuel, show: liters, change: (n) => signed(n, liters) },
};
export function gauges(root: ParentNode, now: Outcome | null, base = asPlanned) {
  for (const node of root.querySelectorAll<HTMLElement>("[data-gauge]")) {
    const g = GAUGES[node.dataset.gauge!]!;
    const value = node.querySelector("[data-value]")!, change = node.querySelector<HTMLElement>("[data-change]")!;
    const by = now ? g.of(now) - g.of(base) : 0;
    value.textContent = now ? g.show(g.of(now)) : "Not run";
    change.textContent = now ? g.change(by) || "No change" : "";
    node.dataset.way = !now ? "off" : by > 0 ? "up" : by < 0 ? "down" : "same";
  }
}

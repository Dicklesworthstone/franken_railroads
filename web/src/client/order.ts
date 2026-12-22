/** Chapter 6: real events from the recorded meet, shuffled, then put back by their keys alone. */
import { describe, runs, type Event } from "./run";

const PHASES = ["Exogenous", "InfraChange", "Release", "Movement", "Grant", "Yard", "Crew", "Decision", "Observe"];

/** The kernel's order: tick, round, phase, target, origin, origin sequence. */
export function compare(a: Event, b: Event) {
  const order = <T>(x: T, y: T) => (x < y ? -1 : x > y ? 1 : 0);
  return (
    order(BigInt(a.key.t), BigInt(b.key.t)) ||
    order(a.key.round, b.key.round) ||
    order(a.key.phase, b.key.phase) ||
    order(a.key.target, b.key.target) ||
    order(a.key.origin, b.key.origin) ||
    order(BigInt(a.key.oseq), BigInt(b.key.oseq))
  );
}

export default function mount(root: HTMLElement) {
  const list = root.querySelector("ol")!;
  const verdict = root.querySelector("[data-verdict]")!;
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const run = runs.work;
  const from = run.events.findIndex((e) => e.action.stage === "released");
  const chosen = run.events.slice(from, from + 8);
  const rows = chosen.map((e) => {
    const li = document.createElement("li");
    const time = document.createElement("span");
    time.className = "num";
    time.textContent = (Number(e.t) / 1000).toFixed(3);
    const phase = document.createElement("span");
    phase.className = `phase p${e.key.phase}`;
    phase.textContent = `${e.key.phase} ${PHASES[e.key.phase]}`;
    const text = document.createElement("b");
    text.textContent = describe(run, e);
    li.append(time, phase, text);
    return { e, li };
  });
  let order = [...rows];

  function place(next: typeof rows) {
    const before = new Map(rows.map(({ li }) => [li, li.isConnected ? li.getBoundingClientRect().top : null]));
    order = next;
    list.append(...order.map((r) => r.li));
    if (!calm)
      for (const { li } of rows) {
        const was = before.get(li);
        if (was == null) continue;
        const dy = was - li.getBoundingClientRect().top;
        if (dy) li.animate([{ transform: `translateY(${dy}px)` }, { transform: "none" }], { duration: 520, easing: "cubic-bezier(.19,1,.22,1)" });
      }
    const wrong = order.filter((r, i) => r.e !== chosen[i]).length;
    for (const [i, r] of order.entries()) r.li.classList.toggle("off", r.e !== chosen[i]);
    const first = order.findIndex((r) => r.e.action.kind === "enter"), free = order.findIndex((r) => r.e.action.stage === "released");
    verdict.textContent = !wrong
      ? "Same order as the recorded run. The track is released before any train enters it."
      : first < free
        ? `${wrong} of 8 out of place. As listed, a train would enter track that maintenance still holds.`
        : `${wrong} of 8 out of place.`;
  }
  const shuffle = () => {
    const next = [...order];
    do {
      for (let i = next.length - 1; i > 0; i--) {
        const j = Math.floor(Math.random() * (i + 1));
        [next[i], next[j]] = [next[j]!, next[i]!];
      }
      // Start from an arrangement that breaks the rule, so the sort has something to fix.
    } while (next.findIndex((r) => r.e.action.kind === "enter") > next.findIndex((r) => r.e.action.stage === "released"));
    place(next);
  };
  root.querySelector("[data-shuffle]")!.addEventListener("click", shuffle);
  root.querySelector("[data-sort]")!.addEventListener("click", () => place([...order].sort((a, b) => compare(a.e, b.e))));
  place(rows);
}

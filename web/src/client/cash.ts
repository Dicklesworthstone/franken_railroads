/**
 * Chapter 3: one day under two plans. `compare-freight` runs both; this file edits three numbers in
 * the plan and draws the balances from the payment times the report gives back.
 */
import plan from "../../data/plans/cash-floor.json";
import { command, newest, strip } from "./engine";
import { hour } from "./clock";
import { el, onWidth, setRange } from "./util";

const FLOOR = 20;
const FROM = 30_600_000;
const TO = 47_000_000;
const BILL_AT = 33_000_000;
const NAMES = { baseline: "One yard crew", candidate: "Two yard crews" } as const;
type Side = keyof typeof NAMES;
interface Result {
  points: [t: number, cash: number][];
  low: number;
  short: number;
  paid: number | null;
}
const money = (n: number) => `${n < 0 ? "−" : ""}$${Math.abs(Math.round(n)).toLocaleString("en-US")}`;
const ARGS = ["compare-freight", "--baseline", "plan.json", "--add-server-at-yard", "2", "--until-ms", "100000000"];

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const svg = $<SVGSVGElement>("svg.cash");
  const bar = strip(root);
  const ask = { opening: 100, bill: 600, yard: 900 };
  let got: Record<Side, Result> | null = null;
  let width = 0;

  const words = { opening: money, bill: money, yard: (s: number) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}` };
  const run = newest(async (a: typeof ask) => {
    bar.busy();
    const s = structuredClone(plan) as any;
    const m = s.commercial.management;
    m.opening_cash_cents = a.opening * 100;
    m.settlements.find((x: any) => x.transfer === "supplier").cents = -a.bill * 100;
    for (const job of s.physical.jobs) job.duration_ms = a.yard * 1000;
    try {
      const answer = await command(ARGS, { "plan.json": JSON.stringify(s) });
      if (answer.code) throw Error(answer.err);
      const o = answer.json().commercial;
      const read = (side: Side): Result => {
        const c = o[side], pays = c.liquidity.payments_first;
        const moves: [number, number][] = [
          ...c.collections.filter((x: any) => x.received_ms !== null).map((x: any): [number, number] => [x.received_ms, x.instructed_cents / 100]),
          ...m.settlements.filter((x: any) => x.kind === "cash_moved").map((x: any): [number, number] => [x.at_ms, x.cents / 100]),
        ].sort((p, q) => p[0] - q[0]);
        let cash = a.opening;
        const points: [number, number][] = [[FROM, cash]];
        for (const [t, by] of moves) if (t <= TO) points.push([t, (cash += by)]);
        return { points, low: Number(pays.minimum.cash_cents) / 100, short: Number(pays.extra_opening_cents) / 100, paid: c.collections[0]?.received_ms ?? null };
      };
      got = { baseline: read("baseline"), candidate: read("candidate") };
      draw();
      tell(a);
      bar.done(["2 whole days", `${answer.json().released_cars} cars`], answer.ms, ARGS);
    } catch (error) {
      bar.failed(error);
    }
  });
  function tell(a: typeof ask) {
    for (const side of ["baseline", "candidate"] as const) {
      const box = $<HTMLElement>(`[data-read="${side}"]`), r = got![side];
      box.querySelector("b")!.textContent = money(r.low);
      box.querySelector("span")!.textContent = r.short ? `${money(r.short)} short of the reserve` : "The reserve holds";
      box.classList.toggle("bad", r.short > 0);
    }
    const { baseline: one, candidate: two } = got!;
    const say =
      one.short && !two.short
        ? one.paid
          ? `One crew gets the money at ${hour(one.paid)}, after the 09:10 bill. Two crews get it at ${hour(two.paid!)}.`
          : `At ${words.yard(a.yard)} a car, one crew misses the train and nobody pays today. Two crews make it and get the money at ${hour(two.paid!)}.`
        : !one.short && !two.short
          ? one.paid! <= BILL_AT
            ? `At ${words.yard(a.yard)} a car, one crew is quick enough. The money is in by ${hour(one.paid!)} either way.`
            : `There’s enough in the bank to cover the bill before the customer pays.`
          : `Both plans run short. Even with the money in at ${hour(two.paid!)}, the bill is ${money(two.short)} too big.`;
    $("[data-say]").textContent = say;
  }
  function draw() {
    if (!got || !width) return;
    const small = width < 520, height = small ? 300 : 350, left = 58, right = 8, top = 18, bottom = 30;
    svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
    svg.setAttribute("height", String(height));
    svg.replaceChildren();
    const all = [...got.baseline.points, ...got.candidate.points].map((p) => p[1]);
    const lo = Math.min(-200, Math.floor(Math.min(...all) / 250) * 250), hi = Math.max(1000, Math.ceil(Math.max(...all) / 250) * 250);
    const x = (t: number) => left + ((t - FROM) / (TO - FROM)) * (width - left - right);
    const y = (n: number) => top + ((hi - n) / (hi - lo)) * (height - top - bottom);
    const grid = el("g", { class: "grid" }, svg);
    const step = hi - lo > 2000 ? 1000 : 500;
    for (let n = Math.ceil(lo / step) * step; n <= hi; n += step) {
      el("line", { x1: left, x2: width - right, y1: y(n), y2: y(n) }, grid);
      el("text", { x: left - 8, y: y(n) + 4, "text-anchor": "end" }, grid).textContent = money(n);
    }
    for (let h = 9; h <= 13; h++) el("text", { x: x(h * 3_600_000), y: height - 8, "text-anchor": h === 13 && small ? "end" : "middle" }, grid).textContent = `${String(h).padStart(2, "0")}:00`;
    el("rect", { x: left, y: y(0), width: width - left - right, height: Math.max(0, y(lo) - y(0)), class: "under" }, svg);
    el("line", { x1: left, x2: width - right, y1: y(FLOOR), y2: y(FLOOR), class: "reserve" }, svg);
    el("line", { x1: x(BILL_AT), x2: x(BILL_AT), y1: top - 4, y2: height - bottom, class: "due" }, svg);
    el("text", { x: x(BILL_AT) + 7, y: top + 6, class: "due" }, svg).textContent = `${money(ask.bill)} due 09:10`;
    for (const side of ["candidate", "baseline"] as const) {
      const pts = got[side].points;
      // Where the two plans hold the same balance the lines sit side by side.
      const off = side === "baseline" ? 1.5 : -1.5;
      const d = pts.map(([t, n], i) => (i ? `H${x(t).toFixed(1)}V${(y(n) + off).toFixed(1)}` : `M${x(t)} ${y(n) + off}`)).join("") + `H${width - right}`;
      el("path", { d, class: `plan ${side}` }, svg);
      const paid = got[side].paid;
      if (paid) {
        const at = pts.find(([t]) => t === paid)!;
        el("circle", { cx: x(paid), cy: y(at[1]) + off, r: 5, class: `paid ${side}` }, svg);
        if (!small) el("text", { x: x(paid) + 9, y: y(at[1]) + (side === "baseline" ? 20 : -9), class: `paid ${side}` }, svg).textContent = `paid ${hour(paid)}`;
      }
    }
  }
  for (const name of ["opening", "bill", "yard"] as const) {
    const node = $<HTMLElement>(`[data-range="${name}"]`), input = node.querySelector("input")!;
    input.addEventListener("input", () => {
      ask[name] = +input.value;
      setRange(input, ask[name]);
      node.querySelector("output")!.textContent = words[name](ask[name]);
      input.setAttribute("aria-valuetext", words[name](ask[name]));
      void run({ ...ask });
    });
  }
  onWidth(svg, (w) => {
    width = w;
    draw();
  });
  void run({ ...ask });
}

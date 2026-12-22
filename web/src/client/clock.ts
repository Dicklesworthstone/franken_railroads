/**
 * One freight day on one clock. Each position of the levers is a run of `run-freight`; this file only
 * edits three numbers in the scenario and draws the report that comes back.
 */
import base from "../../../fixtures/shortline/possession-journey.json";
import { command, newest, strip } from "./engine";
import { el, fixed, onWidth, segment, setRange } from "./util";

interface Ask {
  work: number;
  yard: number;
  servers: number;
}
interface Ride {
  train: string;
  asked: number;
  leaves: number;
  arrives: number;
  duty: { from: number; to: number; kind: string }[];
  cars: string[];
}
interface Day {
  work: { from: number; to: number };
  rides: Ride[];
  yard: { car: string; from: number; to: number }[];
  /** Car, the train that takes it out, and when it is delivered. */
  cars: { id: string; arrived: number; ready: number; train: string | null; delivered: number | null }[];
  steps: { t: number; cents: number }[];
  earned: number;
  crews: number;
  trace: string;
  events: number;
}
const PLAN: Ask = { work: 600_000, yard: 900_000, servers: 1 };
const FROM = 6.75 * 3_600_000, TO = 13.4 * 3_600_000;
const NAMES: Record<string, string> = { "1": "Mill local", "2": "Westbound", "3": "Express", "4": "Second train" };
const CUT = { express: 30_000_000, list: 30_600_000 };

export const hour = (ms: number) => `${String(Math.floor(ms / 3_600_000)).padStart(2, "0")}:${String(Math.floor(ms / 60_000) % 60).padStart(2, "0")}`;
const exact = (ms: number) => `${hour(ms)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")}.${String(ms % 1000).padStart(3, "0")}`;
const span = (ms: number, digits = false) => `${Math.floor(ms / 60_000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")}${digits ? `.${String(ms % 1000).padStart(3, "0")}` : ""}`;
const usd = (cents: number, places = 2) => `${cents < 0 ? "−" : ""}$${(Math.abs(cents) / 100).toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places })}`;

const ARGS = ["run-freight", "--scenario", "day.json", "--until-ms", "100000000"];
async function runDay(a: Ask, first = true): Promise<{ day: Day; ms: number }> {
  const s = structuredClone(base) as any;
  s.physical.possessions[0].work_ms = a.work;
  for (const job of s.physical.jobs) job.duration_ms = a.yard;
  s.physical.yards[1].servers = a.servers;
  const answer = await command(ARGS, { "day.json": JSON.stringify(s) }, first);
  if (answer.code) throw Error(answer.err);
  return { day: read(answer.json()), ms: answer.ms };
}
function read(o: any): Day {
  const work = o.physical.maintenance.events.at(-1);
  const left = new Map<string, string>(o.onward.car_departures.map((d: any) => [d.car, d.train]));
  const done = new Map<string, number>(o.onward.destination_arrivals.map((d: any) => [d.car, d.arrived_ms]));
  const rides = o.onward.crews.coverage.map((c: any): Ride => ({
    train: c.train,
    asked: c.requested_departure_ms,
    leaves: c.departure_event?.t ?? c.operate_from_ms,
    arrives: c.clearance_event?.t ?? c.operate_until_ms,
    duty: (o.onward.crews.actual_duties.find((d: any) => d.assignment[0] === c.assignment)?.closed ?? []).map((d: any) => ({ from: d.record.from, to: d.record.to, kind: d.record.activity })),
    cars: [...left].filter(([, train]) => train === c.train).map(([car]) => car),
  }));
  const yard = o.physical.terminal_completions.map((c: any) => ({ car: c.car, from: c.started_by.t, to: c.finished_by.t }));
  const steps = [
    ...o.commercial.charges.map((c: any) => ({ t: c.earned_ms, cents: Number(c.line.amount_cents) })),
    ...o.commercial.crew_pay.charges.map((c: any) => ({ t: c.earned_at, cents: -Number(c.cents) })),
  ].sort((a, b) => a.t - b.t);
  return {
    work: { from: work.grant_at_ms, to: work.release_at_ms },
    rides,
    yard,
    cars: yard.map((y: any) => ({ id: y.car, arrived: rides[0].arrives, ready: y.to, train: left.get(y.car) ?? null, delivered: done.get(y.car) ?? null })),
    steps,
    earned: Number(o.commercial.recognized_cents),
    crews: Number(o.commercial.recognized_crew_cost_cents),
    trace: o.onward.movement_trace,
    events: o.events,
  };
}

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const svg = $<SVGSVGElement>("svg.day"), told = $("[data-told]"), tips = $<HTMLElement>("[data-tips]");
  const finder = $<HTMLButtonElement>("[data-find-tip]");
  const bar = strip(root);
  const ask: Ask = { ...PLAN };
  let day: Day | null = null, plan: Day | null = null;
  let width = 0;
  let found = "";

  const levers = { work: $<HTMLElement>('[data-range="work"]'), yard: $<HTMLElement>('[data-range="yard"]') };
  const show = () => {
    for (const name of ["work", "yard"] as const) {
      const input = levers[name].querySelector("input")!;
      setRange(input, ask[name]);
      const words = span(ask[name], ask[name] % 1000 !== 0);
      levers[name].querySelector("output")!.textContent = words;
      input.setAttribute("aria-valuetext", `${words} minutes`);
    }
  };

  function draw() {
    if (!day || !width) return;
    const small = width < 700;
    const left = small ? 0 : 118, right = 6, lane = small ? 50 : 54, top = 26;
    const x = (t: number) => left + ((t - FROM) / (TO - FROM)) * (width - left - right);
    const LANES = ["Track", "2", "1", "Yard", "3", "4"];
    const money = top + LANES.length * lane + 22, tall = small ? 92 : 104, height = money + tall + 8;
    svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
    svg.setAttribute("height", String(height));
    svg.replaceChildren();
    const grid = el("g", { class: "grid" }, svg);
    for (let h = 7; h <= 13; h += small ? 2 : 1) {
      el("line", { x1: x(h * 3_600_000), x2: x(h * 3_600_000), y1: top - 6, y2: height - 6 }, grid);
      const px = x(h * 3_600_000);
      el("text", { x: px < 20 ? 0 : px, y: 13, "text-anchor": px < 20 ? "start" : "middle" }, grid).textContent = hour(h * 3_600_000);
    }
    const y = (name: string) => top + LANES.indexOf(name) * lane;
    const text = (px: number, py: number, words: string, cls = "", anchor = "start") => (el("text", { x: px, y: py, class: cls, "text-anchor": anchor }, svg).textContent = words);
    const box = (a: number, b: number, py: number, h: number, cls: string, words = "", tip = "") => {
      const px = x(a), w = Math.max(2, x(b) - px);
      const r = el("rect", { x: px, y: py, width: w, height: h, rx: Math.min(5, h / 2), class: cls }, svg);
      if (tip) el("title", {}, r).textContent = tip;
      if (words && w > words.length * 6.4 + 12) text(px + 8, py + h / 2 + 4, words, `in ${cls}`);
      return px + w;
    };
    for (const name of LANES) {
      const py = y(name);
      el("line", { x1: 0, x2: width - right, y1: py + lane - 5, y2: py + lane - 5, class: "rule" }, svg);
      const ride = day.rides.find((r) => r.train === name);
      text(0, small ? py + 11 : py + lane / 2 - (ride ? 7 : 1), NAMES[name] ?? name, "row");
      if (ride && !small) text(0, py + lane / 2 + 10, `${hour(ride.leaves)} to ${hour(ride.arrives)}`, "row faint");
    }
    const inset = small ? 16 : 7, thick = small ? 18 : 24;
    box(day.work.from, day.work.to, y("Track") + inset, thick, "work", "Closed for track work", `Track closed ${exact(day.work.from)} to ${exact(day.work.to)}`);
    for (const r of day.rides) {
      const py = y(r.train);
      if (r.leaves > r.asked) box(r.asked, r.leaves, py + inset + thick / 2 - 3, 6, "late", "", `${NAMES[r.train]} waits ${span(r.leaves - r.asked)}`);
      box(r.leaves, r.arrives, py + inset, thick, `ride t${r.train}`, "", `${NAMES[r.train]}: ${exact(r.leaves)} to ${exact(r.arrives)}`);
      for (const d of r.duty) box(d.from, d.to, py + inset + thick + 3, 4, `duty ${d.kind}`, "", `Crew: ${d.kind.replaceAll("_", " ")}, ${hour(d.from)} to ${hour(d.to)}`);
    }
    for (const job of day.yard) {
      const row = ask.servers > 1 && job.car === "2" ? 1 : 0;
      const h = ask.servers > 1 ? thick / 2 - 1 : thick;
      box(job.from, job.to, y("Yard") + inset + row * (h + 2), h, `yard c${job.car}`, h > 14 ? `Car ${job.car}` : "", `Car ${job.car} in the yard, ${exact(job.from)} to ${exact(job.to)}`);
    }
    // The two times a car has to beat.
    const names: (() => void)[] = [];
    for (const [t, words, up] of [[CUT.express, "The express closes at 08:20", 24], [CUT.list, "The second train’s list closes at 08:30", 7]] as const) {
      el("line", { x1: x(t), x2: x(t), y1: y("Yard") - (small ? 4 : up + 6), y2: y("Yard") + lane - 8, class: "cut" }, svg);
      if (!small) names.push(() => text(x(t) + 7, y("Yard") - up + 4, words, "cutname"));
    }

    /* The money line: what the day has earned, less what crews have been paid. */
    const ends = day.steps.reduce((n, s) => n + s.cents, 0);
    const range = [-90_000, 280_000] as const;
    const m = (cents: number) => money + tall - ((cents - range[0]) / (range[1] - range[0])) * tall;
    el("line", { x1: left, x2: width - right, y1: m(0), y2: m(0), class: "zero" }, svg);
    text(0, small ? money + 4 : m(0) + 4, small ? "Earned, less crew pay" : "Money", "row");
    if (!small) text(0, m(0) + 19, "less crew pay", "row faint");
    let cents = 0;
    let d = `M${x(FROM)} ${m(0)}`;
    for (const s of day.steps) d += `H${x(s.t).toFixed(1)}V${m((cents += s.cents)).toFixed(1)}`;
    d += `H${width - right}`;
    el("path", { d: `${d}V${m(0)}H${x(FROM)}Z`, class: `cash-area ${ends < 0 ? "red" : ""}` }, svg);
    el("path", { d, class: `cash ${ends < 0 ? "red" : ""}` }, svg);
    const peak = Math.max(0, ...day.steps.map((_, i) => day!.steps.slice(0, i + 1).reduce((n, s) => n + s.cents, 0)));
    text(width - right, ends < 0 ? m(0) - 10 : m(peak) - 9, usd(ends), `sum ${ends < 0 ? "red" : ""}`, "end");

    /* Each car's way through the day. */
    for (const car of day.cars) {
      const n = Number(car.id);
      const mid = (name: string) => y(name) + inset + thick / 2;
      const yardY = ask.servers > 1 ? y("Yard") + inset + (n - 1) * (thick / 2 + 1) + thick / 4 : mid("Yard");
      const start = day.rides[0]!;
      const job = day.yard.find((q) => q.car === car.id)!;
      let p = `M${x(start.leaves)} ${mid("1") + (n - 1.5) * 8}H${x(start.arrives) - 3}C${x(start.arrives) + 10} ${mid("1") + (n - 1.5) * 8} ${x(job.from) - 6} ${yardY} ${x(job.from) + 4} ${yardY}H${x(car.ready)}`;
      if (car.train) {
        const ride = day.rides.find((q) => q.train === car.train)!;
        const gap = Math.max(14, (x(ride.leaves) - x(car.ready)) / 2);
        p += `C${x(car.ready) + gap} ${yardY} ${x(ride.leaves) - gap} ${mid(car.train)} ${x(ride.leaves)} ${mid(car.train)}H${x(ride.arrives)}`;
      }
      el("path", { d: p, class: `way c${n} ${car.train ? "" : "lost"}` }, svg);
      if (car.delivered) {
        const px = x(car.delivered), py = mid(car.train!);
        el("circle", { cx: px, cy: py, r: 8, class: `won c${n}` }, svg);
        el("path", { d: `M${px - 3.4} ${py}l2.4 2.6 4.4 -5`, class: "tick" }, svg);
      } else {
        // Both can miss, so the two crosses share a column past the last job.
        const px = x(Math.max(CUT.list, ...day.cars.map((c) => c.ready))) + 18, py = mid("Yard") + (day.cars.every((c) => !c.train) ? (n - 1.5) * 19 : 0);
        el("circle", { cx: px, cy: py, r: 8, class: "missed" }, svg);
        el("path", { d: `M${px - 3} ${py - 3}l6 6M${px + 3} ${py - 3}l-6 6`, class: "tick" }, svg);
        if (!small) names.push(() => text(px + 14, py + 4, `Car ${n} misses its train`, "lostname"));
      }
    }
    // Words go on last, over the lines.
    for (const write of names) write();
  }

  const gauge = (name: string, value: string, by: number, words: string) => {
    const node = $<HTMLElement>(`[data-gauge="${name}"]`);
    node.querySelector("[data-value]")!.textContent = value;
    node.querySelector("[data-change]")!.textContent = by ? words : "As planned";
    node.dataset.way = !by ? "same" : by < 0 ? "down" : "up";
  };
  function tell() {
    const d = day!, p = plan ?? d;
    const got = d.cars.filter((c) => c.delivered).length, planned = p.cars.filter((c) => c.delivered).length;
    gauge("cars", `${got} of ${d.cars.length}`, got - planned, `${planned - got} left in the yard`);
    gauge("earned", usd(d.earned), d.earned - p.earned, `${usd(d.earned - p.earned)}`);
    gauge("crews", usd(d.crews), p.crews - d.crews, `${d.crews > p.crews ? "+" : ""}${usd(d.crews - p.crews)}`);
    const net = d.earned - d.crews, was = p.earned - p.crews;
    gauge("left", usd(net), net - was, `${net > was ? "+" : ""}${usd(net - was)}`);
    const lost = d.cars.filter((c) => !c.delivered);
    const local = d.rides[0]!;
    told.innerHTML =
      found ||
      (lost.length
        ? `The local leaves ${span(local.leaves - local.asked)} late. Car ${lost.at(-1)!.id} is ready at <b>${exact(lost.at(-1)!.ready)}</b>, too late for either train, and <b>${usd(p.earned - d.earned, 0)}</b> stays in the yard${lost.length > 1 ? " with both loads" : " with it"}.`
        : local.leaves > local.asked
          ? `The local leaves ${span(local.leaves - local.asked)} late and both loads still make a train. Car 2 is ready at <b>${exact(d.cars[1]!.ready)}</b>.`
          : `The local leaves on time and both loads make a train. Car 2 is ready at <b>${exact(d.cars[1]!.ready)}</b>.`);
  }
  const rerun = newest(async (a: Ask) => {
    bar.busy();
    try {
      const { day: next, ms } = await runDay(a);
      day = next;
      plan ??= next;
      draw();
      tell();
      bar.done([`${fixed(next.steps.length)} postings`, `trace ${String(next.trace).slice(0, 8)}`], ms, ARGS);
    } catch (error) {
      bar.failed(error);
    }
  });
  const change = () => {
    found = "";
    tips.replaceChildren();
    show();
    void rerun({ ...ask });
  };
  for (const name of ["work", "yard"] as const)
    levers[name].querySelector("input")!.addEventListener("input", (e) => {
      ask[name] = +(e.target as HTMLInputElement).value;
      change();
    });
  segment(root, "servers", (v) => {
    ask.servers = +v;
    change();
  });

  /** Bisection to one millisecond, with every run drawn as it lands. */
  finder.addEventListener("click", async () => {
    finder.disabled = true;
    found = "";
    tips.replaceChildren();
    const min = 300_000, max = 2_100_000;
    const pace = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 70;
    let runs = 0, spent = 0;
    const probe = async (work: number) => {
      const r = await runDay({ ...ask, work });
      runs++;
      spent += r.ms;
      const ok = r.day.cars.every((c) => c.delivered);
      const mark = document.createElement("i");
      mark.className = ok ? "ok" : "bad";
      mark.style.left = `${((work - min) / (max - min)) * 100}%`;
      tips.append(mark);
      ask.work = work;
      day = r.day;
      show();
      draw();
      tell();
      bar.busy(`Run ${runs}: ${span(work, true)}`);
      if (pace) await new Promise((go) => setTimeout(go, pace));
      return ok;
    };
    try {
      let lo = min, hi = max;
      const [a, b] = [await probe(lo), await probe(hi)];
      if (a && !b) {
        while (hi - lo > 1) {
          const mid = (lo + hi) >> 1;
          if (await probe(mid)) lo = mid;
          else hi = mid;
        }
        const { day: last } = await runDay({ ...ask, work: hi });
        const { day: good } = await runDay({ ...ask, work: lo });
        ask.work = lo;
        day = good;
        const car = last.cars.find((c) => !c.delivered)!;
        found = `Found in ${runs} runs. At <b>${span(lo, true)}</b> of track work both loads make it. <b>One millisecond</b> more and car ${car.id} is ready at ${exact(car.ready)}, too late for the second train, and ${usd(good.earned - last.earned, 0)} stays in the yard.`;
      } else found = a ? "With these settings both loads make it however long the job takes, up to 35 minutes." : "With these settings a load is lost even at five minutes. Try faster yard work or a second crew.";
      show();
      draw();
      tell();
      bar.done([`${runs} runs`, "1 ms apart"], spent, ARGS);
    } catch (error) {
      bar.failed(error);
    }
    finder.disabled = false;
  });

  show();
  onWidth(svg, (w) => {
    width = w;
    draw();
  });
  void rerun({ ...ask });
}

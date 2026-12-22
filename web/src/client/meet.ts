/** Chapter 2: the meet with levers, as a dispatcher's time and distance chart or section by section. */
import { count, newest, strip } from "./engine";
import { asPlanned, gauges, levers } from "./lab";
import { PLAN, trial, type Levers, type Outcome } from "./plan";
import { Track, clock, crewAt, describe, dollars, layoutOf, ms, shortClock, viewAt, viewOf, type Run } from "./run";
import { Player, el, onWidth, scrub, segment, setRange } from "./util";

const DUTY: Record<string, string> = {
  other_mandatory_service: "Prep and waiting",
  operating: "Operating",
  securement: "Securing",
  administrative_handover: "Handover",
};
const PARTS: [key: string, name: string, colour: string][] = [
  ["start", "Start fee", "#7d7771"],
  ["activity:other_mandatory_service", "Prep and waiting", "#8f7bd0"],
  ["activity:operating", "Operating", "#3f8f79"],
  ["activity:securement", "Securing", "#a58a4b"],
  ["activity:administrative_handover", "Handover", "#6f6a64"],
];
const FROM = -900_000;

/** The longest stop: a head at the end of a section, waiting for the next one to come free. */
interface Stand {
  train: any;
  dir: string;
  unit: number;
  stop: number;
  go: number;
  clear: number;
  waited: number;
}
function standOf(run: Run): Stand | null {
  let best: Stand | null = null;
  for (const r of run.model.trains.values() as Iterable<any>) {
    const mine = run.events.filter((e) => e.action.train === r.train);
    for (const e of mine) {
      if (e.action.kind !== "head_exit") continue;
      const next = r.route[r.route.indexOf(e.action.unit) + 1];
      const go = next && mine.find((q) => q.action.kind === "enter" && q.action.unit === next);
      if (!go) continue;
      const waited = ms(go.t) - ms(e.t);
      if (waited > (best?.waited ?? 20_000))
        best = { train: r, dir: r.dir, unit: e.action.unit!, stop: e.i, go: go.i, clear: mine.find((q) => q.action.kind === "rear_clear" && q.action.unit === e.action.unit)!.i, waited };
    }
  }
  return best;
}
interface Moment {
  label: string;
  at: number;
  text: string;
}
const minutes = (t: number) => {
  const m = Math.floor(t / 60_000), s = ((t % 60_000) / 1000).toFixed(3);
  return m ? `${m} min ${s} s` : `${s} s`;
};
function momentsOf(run: Run, stand: Stand | null): Moment[] {
  const find = (kind: string, stage?: string) => run.events.find((e) => e.action.kind === kind && (!stage || e.action.stage === stage))?.i ?? 0;
  const list: Moment[] = [
    { label: "Work runs late", at: find("work", "overrun"), text: "The maintenance window has ended and the job is still going. Both trains wait in their yards with crews on the clock." },
    { label: "Track released", at: find("work", "released"), text: "The release commits first, then the trains enter on the same millisecond. Step with the arrows to see the order." },
  ];
  if (stand) {
    const at = (i: number) => ms(run.events[i - 1]!.t);
    const long = Math.round(Number(run.plan.trains.find((t: any) => t.r.train === stand.train.train).length) / 1000);
    const other = stand.dir === "West" ? "eastbound" : "westbound";
    list.push(
      { label: `${stand.dir}bound stops`, at: stand.stop, text: `The ${stand.dir.toLowerCase()}bound reaches the end of section ${stand.unit} and stands for ${minutes(stand.waited)} until the ${other} is out of its way. All ${long} m of it still hold the section.` },
      { label: "They pass", at: stand.go, text: `The way is free and the ${stand.dir.toLowerCase()}bound moves on the same tick. Its rear needs ${minutes(at(stand.clear) - at(stand.go))} more to leave section ${stand.unit}.` },
      { label: "Rear clears", at: stand.clear, text: `Section ${stand.unit} is free. Counting only the head would have given it away ${minutes(at(stand.clear) - at(stand.stop))} too early.` },
    );
  }
  list.push({ label: "Crews paid", at: run.events.length, text: "The last crew goes off duty and its pay posts." });
  return list.filter((m) => m.at);
}

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const track = new Track($<SVGSVGElement>("svg.track"));
  const chart = $<SVGSVGElement>("svg.sheet");
  const slider = $<HTMLInputElement>(".transport input");
  const moments = $<HTMLElement>("[data-moments]");
  const refusedBox = $<HTMLElement>("[data-refused]"), stage = $<HTMLElement>(".lab-stage");
  const out = { clock: $("[data-clock]"), event: $("[data-event]"), text: $("[data-text]"), pay: $("[data-pay]"), seed: $("[data-seeded]") };
  const bar = strip(root);
  const state: Levers = { ...PLAN };
  const planned = new Map<number, Outcome>([[PLAN.seed, asPlanned]]);

  let now: Outcome = asPlanned;
  let run: Run = asPlanned.run;
  let stand = standOf(run);
  let list = momentsOf(run, stand);
  let to = 4_380_000;
  let view: "line" | "rows" = "line";
  let t = 0;
  /** A commit chosen by the reader. Several events share a millisecond, so the clock alone can't name one. */
  let pinned = 0;
  let width = 0, trackWidth = 0;
  let cursor: SVGGElement | null = null;
  let heads: SVGCircleElement[] = [];
  let x = (time: number) => time;
  let y = (_train: number, _distance: number) => 0;

  /** Time across the top, and the two crews' duty along the bottom. Shared by both views. */
  function frame(w: number, body: number) {
    const small = w < 640;
    const left = small ? 34 : 104, top = 24, row = small ? 22 : 24;
    const crewTop = top + body + 14, height = crewTop + 2 * row + 4;
    chart.setAttribute("viewBox", `0 0 ${w} ${height}`);
    chart.setAttribute("height", String(height));
    chart.replaceChildren();
    x = (time) => left + ((time - FROM) / (to - FROM)) * (w - left - 4);
    const grid = el("g", { class: "grid" }, chart);
    const step = [10, 20, 30, 60, 120].find((n) => ((to - FROM) / 60_000 / n) * (small ? 58 : 66) < w - left)!;
    for (let minute = 0; minute * 60_000 < to - 60_000; minute += step) {
      const px = x(minute * 60_000);
      el("line", { x1: px, x2: px, y1: top - 6, y2: height - 2 }, grid);
      el("text", { x: px, y: 12, "text-anchor": "middle" }, grid).textContent = `${minute} min`;
    }
    crewAt(run, run.events.length).trains.forEach((crew: any, i: number) => {
      const ry = crewTop + i * row, dir = crew.dir === "East" ? "east" : "west";
      el("text", { x: 0, y: ry + row / 2 + 4, class: "row" }, chart).textContent = small ? crew.dir[0] : `${crew.dir}bound crew`;
      crew.closed.forEach((c: any, k: number) => {
        const a = x(ms(c.from)), b = x(ms(c.to));
        const r = el("rect", { x: a, y: ry + 3, width: Math.max(1.5, b - a - 1), height: row - 6, rx: 3, class: `duty ${dir} d${k}` }, chart);
        el("title", {}, r).textContent = `${crew.dir}bound crew: ${DUTY[c.activity] ?? c.activity}, ${shortClock(ms(c.from))} to ${shortClock(ms(c.to))}`;
        const words = DUTY[c.activity] ?? "";
        if (b - a > words.length * 6.6 + 14) el("text", { x: a + 7, y: ry + row / 2 + 4, class: "in" }, chart).textContent = words;
      });
    });
    return { small, left, top, height };
  }
  function finish(top: number, height: number) {
    cursor = el("g", { class: "cursor" }, chart);
    el("line", { x1: 0, x2: 0, y1: top - 8, y2: height - 2 }, cursor);
    el("circle", { cx: 0, cy: top - 8, r: 4 }, cursor);
    heads = view === "line" ? ["east", "west"].map((d) => el("circle", { r: 4.5, class: `head ${d}` }, chart)) : [];
  }

  /** Distance up, time across. Heights use the square root of each length, like the diagram above it. */
  function line(w: number) {
    const body = w < 640 ? 280 : 400;
    const { small, left, top, height } = frame(w, body);
    const { siding, main } = layoutOf(run);
    const sections = run.plan.sections, east = run.plan.trains[0], westbound = run.plan.trains[1];
    const weight = (unit: number) => Math.sqrt(Number(sections.get(unit).length));
    const order: number[] = east.route.map((s: any) => s.unit);
    const total = order.reduce((n, u) => n + weight(u), 0);
    // West yard at the bottom, east yard at the top.
    const span = new Map<number, [number, number]>();
    let at = 0;
    for (const u of order) {
      const next = at + weight(u) / total;
      span.set(u, [top + body * (1 - at), top + body * (1 - next)]);
      at = next;
    }
    const zone: [number, number] | null = main === undefined ? null : [span.get(siding[0]!)![0], span.get(siding.at(-1)!)![1]];
    if (zone) span.set(main!, zone);
    y = (i, distance) => {
      const route = (i ? westbound : east).route;
      const step = route.findLast((s: any) => Number(s.start) <= distance) ?? route[0];
      const f = Math.min(1, Math.max(0, (distance - Number(step.start)) / Number(step.length)));
      const [low, high] = span.get(step.unit)!;
      return i ? high + (low - high) * f : low + (high - low) * f;
    };

    if (zone) el("rect", { x: left, y: zone[1], width: w - left - 4, height: zone[0] - zone[1], class: "zone" }, chart);
    let last = Infinity;
    for (const u of order) {
      const [low, high] = span.get(u)!;
      if (u !== siding[0]) el("line", { x1: left, x2: w - 4, y1: high, y2: high, class: "station" }, chart);
      const mid = (low + high) / 2 + 4;
      if (siding.includes(u) || last - mid < 13) continue;
      last = mid;
      el("text", { x: 0, y: mid, class: "row" }, chart).textContent = small ? String(u) : `Section ${u}`;
    }
    el("line", { x1: left, x2: w - 4, y1: top + body, y2: top + body, class: "station" }, chart);
    if (zone) el("text", { x: 0, y: (zone[0] + zone[1]) / 2 + 4, class: "row strong" }, chart).textContent = small ? String(main) : "The siding";

    const when = (index: number) => ms(run.events[index - 1]!.t);
    const work = [...sections.values()].flatMap((s: any) => s.work);
    if (work.length) {
      const a = Math.min(...work.map((v: any) => when(v.granted))), b = Math.max(...work.map((v: any) => when(v.released)));
      const r = el("rect", { x: x(a), y: top, width: x(b) - x(a), height: body, class: "possession" }, chart);
      el("title", {}, r).textContent = `Track work holds the whole line, ${shortClock(a)} to ${shortClock(b)}`;
    }
    [east, westbound].forEach((train: any, i: number) => {
      const dir = i ? "west" : "east", length = Number(train.length), far = Number(train.distance);
      const mine = run.events.filter((e) => e.action.train === train.r.train && ["enter", "head_exit", "rear_clear"].includes(e.action.kind)).map((e) => ms(e.t));
      const from = mine[0]!, until = mine.at(-1)!;
      const times = [...new Set([...mine, ...Array.from({ length: 140 }, (_, k) => Math.round(from + ((until - from) * k) / 139))])].sort((a, b) => a - b);
      const points = times.map((time) => {
        const advance = Number(viewAt(run, time).trains[i].advance);
        return { time, head: Math.min(far, advance), rear: Math.max(0, advance - length) };
      });
      const path = (list: typeof points, key: "head" | "rear") => list.map((p) => `${x(p.time).toFixed(1)} ${y(i, p[key]).toFixed(1)}`);
      const band = (list: typeof points) => `M${path(list, "head").join("L")}L${path(list, "rear").reverse().join("L")}Z`;
      el("path", { d: band(points), class: `run ${dir}` }, chart);
      if (stand && stand.train.train === train.r.train) {
        const stop = when(stand.stop), clear = when(stand.clear);
        el("path", { d: band(points.filter((p) => p.time >= stop && p.time <= clear)), class: "standing", fill: `url(#stripe-${dir})` }, chart);
        const middle = Math.min(w - 90, Math.max(left + 90, (x(stop) + x(clear)) / 2));
        const top_ = Math.min(...points.filter((p) => p.time >= stop && p.time <= clear).map((p) => Math.min(y(i, p.head), y(i, p.rear))));
        el("text", { x: middle, y: Math.max(top + 14, top_ - 9), "text-anchor": "middle", class: `note ${dir}` }, chart).textContent = `waits ${minutes(stand.waited)}`;
      }
      el("path", { d: `M${path(points, "head").join("L")}`, class: `front ${dir}` }, chart);
    });
    finish(top, height);
  }

  /** One lane per section: who holds it, and when only a rear is left. */
  function rows(w: number) {
    const { order, main } = layoutOf(run);
    const step = w < 640 ? 28 : 44;
    const { small, left, top, height } = frame(w, order.length * step);
    order.forEach((unit, i) => {
      const ry = top + i * step, section = run.plan.sections.get(unit);
      el("rect", { x: left, y: ry + 3, width: w - left - 4, height: step - 6, rx: 4, class: "lane" }, chart);
      el("text", { x: 0, y: ry + step / 2 + 4, class: "row" }, chart).textContent = small ? String(unit) : unit === main ? `Main track ${unit}` : `Section ${unit}`;
      const strip = (a: number, b: number, cls: string, words: string) => {
        const r = el("rect", { x: x(a), y: ry + 3, width: Math.max(1.5, x(b) - x(a)), height: step - 6, rx: 3, class: cls }, chart);
        el("title", {}, r).textContent = words;
      };
      const at = (index: number) => ms(run.events[index - 1]!.t);
      for (const v of section.work) strip(at(v.granted), at(v.released), "band work", `Section ${unit}: track work, ${shortClock(at(v.granted))} to ${shortClock(at(v.released))}`);
      for (const v of section.visits) {
        const dir = v.dir === "East" ? "east" : "west";
        strip(at(v.enter), at(v.exit), `band ${dir}`, `Section ${unit}: ${dir}bound, head ${clock(at(v.enter))} to ${clock(at(v.exit))}`);
        strip(at(v.exit), at(v.clear), `rear ${dir}`, `Section ${unit}: ${dir}bound rear still here until ${clock(at(v.clear))}`);
      }
    });
    finish(top, height);
  }
  function layout() {
    if (!width || !trackWidth) return;
    track.layout(trackWidth, run);
    (view === "line" ? line : rows)(width);
  }

  function drawMoments() {
    moments.replaceChildren(
      ...list.map((m, i) => {
        const b = document.createElement("button");
        b.type = "button";
        b.textContent = m.label;
        b.dataset.m = String(i);
        b.addEventListener("click", () => {
          player.toggle(false);
          go(m.at);
        });
        return b;
      }),
    );
  }
  function drawPay() {
    const base = planned.get(state.seed) ?? now;
    const people = (r: Run) => crewAt(r, r.events.length).trains.flatMap((c: any) => c.people.map((p: any, i: number) => ({ dir: c.dir as string, role: i ? "conductor" : "engineer", cost: Number(p.cost), pay: p.pay.components })));
    const mine = people(run), was = people(base.run);
    const most = Math.max(...mine.map((p: any) => p.cost), ...was.map((p: any) => p.cost));
    const w = (n: number) => `${((n / most) * 100).toFixed(2)}%`;
    out.pay.innerHTML = mine
      .map((p: any, i: number) => {
        const by = p.cost - was[i].cost;
        const parts = PARTS.map(([key, name, c]) => (Number(p.pay[key] ?? 0) ? `<i style="--w:${w(Number(p.pay[key]))};--k:${c}" title="${name}: ${dollars(p.pay[key])}"></i>` : "")).join("");
        return `<li><span class="pay-who"><i class="${p.dir.toLowerCase()}"></i>${p.dir}bound ${p.role}</span><span class="pay-bar" aria-hidden="true">${parts}<u style="--x:${w(was[i].cost)}"></u></span><span class="pay-sum"><b>${dollars(p.cost)}</b><em data-way="${by > 0 ? "up" : by < 0 ? "down" : "same"}">${by ? `${by > 0 ? "+" : "−"}${dollars(Math.abs(by))}` : "As planned"}</em></span></li>`;
      })
      .join("");
  }

  function draw() {
    const first = ms(run.plan.start), last = ms(run.plan.end);
    const time = Math.min(last, Math.max(first, t));
    const at = pinned ? viewOf(run, pinned) : viewAt(run, time);
    const index = at.frame.index;
    if (width && trackWidth) {
      track.draw(run, at);
      cursor?.setAttribute("transform", `translate(${x(time).toFixed(1)} 0)`);
      heads.forEach((c, i) => {
        const train = at.trains[i];
        c.setAttribute("cx", x(time).toFixed(1));
        c.setAttribute("cy", y(i, Math.min(Number(run.plan.trains[i].distance), Number(train.advance))).toFixed(1));
        c.style.opacity = train.finished ? "0" : "1";
      });
    }
    setRange(slider, time);
    const e = run.events[index - 1];
    slider.setAttribute("aria-valuetext", `${clock(time)}, ${e ? describe(run, e) : ""}`);
    out.clock.textContent = clock(time);
    out.event.textContent = e ? `${index} of ${run.events.length} · ${describe(run, e)}` : "";
    const passed = list.findLastIndex((m) => m.at <= index);
    for (const b of moments.querySelectorAll("button")) {
      if (+b.dataset.m! === passed) b.setAttribute("aria-current", "true");
      else b.removeAttribute("aria-current");
    }
    const say = list[passed]?.text ?? "Four crew members report fifteen minutes before departure. Nobody has earned anything yet.";
    if (out.text.textContent !== say) out.text.textContent = say;
  }
  function go(index: number) {
    pinned = Math.min(run.events.length, Math.max(1, index));
    t = ms(run.events[pinned - 1]!.t);
    draw();
  }

  const player = new Player(root, $<HTMLButtonElement>("[data-play]"), (seconds) => {
    pinned = 0;
    const last = ms(run.plan.end);
    t = Math.min(last, t + (seconds * (last - FROM)) / 24);
    draw();
    return t < last;
  });
  $("[data-play]").addEventListener("click", () => {
    if (player.playing && t >= ms(run.plan.end)) t = FROM;
  });
  slider.addEventListener("input", () => {
    player.toggle(false);
    pinned = 0;
    t = +slider.value;
    draw();
  });
  const step = (by: number) => {
    player.toggle(false);
    go((pinned || viewAt(run, Math.max(ms(run.plan.start), t)).frame.index) + by);
  };
  $("[data-back]").addEventListener("click", () => step(-1));
  $("[data-next]").addEventListener("click", () => step(1));
  scrub(chart, (px) => {
    const left = x(FROM), right = x(to);
    pinned = 0;
    t = FROM + ((Math.min(right, Math.max(left, px)) - left) / (right - left)) * (to - FROM);
    player.toggle(false);
    draw();
  });
  segment(root, "view", (value) => {
    view = value as typeof view;
    layout();
    draw();
  });
  onWidth($("svg.track"), (w) => {
    trackWidth = w;
    layout();
    draw();
  });
  onWidth(chart, (w) => {
    width = w;
    layout();
    draw();
  });

  function show(next: Outcome) {
    now = next;
    run = next.run;
    stand = standOf(run);
    list = momentsOf(run, stand);
    to = Math.max(4_380_000, Math.ceil((ms(run.plan.end) + 60_000) / 60_000) * 60_000);
    slider.min = String(FROM);
    slider.max = String(Math.max(to, ms(run.plan.end)));
    drawMoments();
    layout();
    drawPay();
    pinned = 0;
    if (!player.playing) go(stand?.stop ?? run.events.length);
  }
  const ask = newest(async (l: Levers) => {
    bar.busy();
    try {
      if (!planned.has(l.seed)) {
        const plain = await trial({ ...PLAN, seed: l.seed });
        if (plain.outcome) planned.set(l.seed, plain.outcome);
      }
      const { answer, args, outcome, refusal } = await trial(l);
      out.seed.textContent = String(l.seed);
      gauges(root, outcome ?? null, planned.get(l.seed) ?? asPlanned);
      stage.classList.toggle("off", !!refusal);
      refusedBox.hidden = !refusal;
      if (refusal) refusedBox.innerHTML = `<b>${refusal.short}</b><p>${refusal.say}</p>`;
      if (outcome) show(outcome);
      bar.done(refusal ? ["Refused before departure", `exit ${answer.code}`] : [count(run.events.length, "event"), `trace ${answer.json().trace.slice(0, 8)}`], answer.ms, args);
    } catch (error) {
      bar.failed(error);
    }
  });
  const set = levers(root, state, () => void ask({ ...state }));
  $("[data-seed]").addEventListener("click", () => {
    state.seed = 1 + Math.floor(Math.random() * 99_999);
    set({});
  });
  $("[data-reset]").addEventListener("click", () => set({ ...PLAN }));
  show(asPlanned);
  void ask({ ...state });
}

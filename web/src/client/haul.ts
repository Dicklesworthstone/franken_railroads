/**
 * Chapter 1: railroads racing between two cities. The routes are found here, over the federal rail
 * map; the trains are run by `replay-corridor`, one engine thread for each railroad.
 */
import { command, newest, strip } from "./engine";
import { route, scenario, unpack, type Leg, type Rails } from "./rails";
import { Player, embedded, fixed, onWidth, segment, setRange } from "./util";

declare const __RAILS__: string;

interface Road {
  filed: string;
  name: string;
  full: string;
  colour: string;
  mph: number;
}
interface Runner {
  road: Road;
  legs: Leg[];
  mm: number;
  /** Points along the way: map x, map y, distance so far. */
  x: Float32Array;
  y: Float32Array;
  at: Float64Array;
  /** Where each link starts. */
  starts: Float64Array;
  arrives: number;
  events: number;
  trace: string;
  days: number;
  tonMiles: number;
}
interface Ask {
  from: number;
  to: number;
  cars: number;
  pace: "own" | "same";
  mph: number;
}
const MILE = 1_609_344;
const DAY = 86_400_000;
const ANY: Road = { filed: "", name: "Interline", full: "The shortest way, across several railroads", colour: "#f4eee6", mph: 24 };
const spell = (ms: number) => {
  const h = Math.round(ms / 3_600_000);
  return h < 24 ? `${h} h` : `${Math.floor(h / 24)} d ${h % 24} h`;
};
const gap = (ms: number) => (ms < 5_400_000 ? `${Math.round(ms / 60_000)} min` : spell(ms));
const OWNER: Record<string, string> = { CPRS: "CPKC", CP: "CPKC", KCS: "CPKC", AMTK: "Amtrak" };

export default async function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const { roads, trips } = embedded<{ roads: Road[]; trips: [string, string][] }>(root);
  const box = $<HTMLElement>(".race-map"), net = $<HTMLCanvasElement>("[data-net]"), top = $<HTMLCanvasElement>("[data-run]");
  const board = $<HTMLElement>("[data-board]"), owners = $<HTMLElement>("[data-owners]"), slider = $<HTMLInputElement>(".transport input");
  const out = { finding: $("[data-finding]"), clock: $("[data-clock]"), now: $("[data-now]"), owner: $("[data-owner]"), sub: $("[data-sub]"), mile: $("[data-mile]") };
  const bar = strip(root);

  const response = await fetch(__RAILS__);
  if (!response.ok) throw Error(`The rail map didn't download (${response.status}).`);
  const rails = unpack((await response.json()) as Rails);
  $("[data-load]").remove();
  const shapes = new Map(Object.entries(rails.shape).map(([k, v]) => [+k, v]));
  const byFiled = new Map(roads.map((r) => [r.filed, r]));
  const ownerOf = (link: number) => {
    const code = rails.owners[rails.owner[link]!] ?? "";
    return byFiled.get(code) ?? byFiled.get(OWNER[code] ?? "") ?? null;
  };
  const ownerName = (link: number) => {
    const code = rails.owners[rails.owner[link]!] ?? "";
    return ownerOf(link)?.name ?? OWNER[code] ?? code;
  };
  const city = (name: string) => rails.cities.findIndex(([c]) => c === name);

  const ask: Ask = { from: city(trips[0]![0]), to: city(trips[0]![1]), cars: 110, pace: "own", mph: 25 };
  let runners: Runner[] = [];
  let chosen = 0;
  let t = 0;
  let size = { w: 0, h: 0, d: 1 };
  let cam = { k: 1, x: 0, y: 0 };
  let ready = false;

  /* ---------- The map ---------- */
  const px = (x: number) => x * cam.k + cam.x, py = (y: number) => y * cam.k + cam.y;
  function frame() {
    const { w, h } = size;
    const [mw, mh] = rails.size;
    const wide = w >= 1100;
    const left = wide ? w * 0.27 : 26, right = wide ? w * 0.27 : 26, above = 40, below = wide ? 50 : 34;
    const pts = runners.length ? runners.flatMap((r) => [Math.min(...r.x), Math.max(...r.x)]) : [0, mw];
    const ptsY = runners.length ? runners.flatMap((r) => [Math.min(...r.y), Math.max(...r.y)]) : [0, mh];
    const [x0, x1, y0, y1] = [Math.min(...pts), Math.max(...pts), Math.min(...ptsY), Math.max(...ptsY)];
    const most = (wide ? 3.4 : 5) * Math.min(w / mw, h / mh);
    const k = Math.min(most, (w - left - right) / Math.max(80, x1 - x0), (h - above - below) / Math.max(60, y1 - y0));
    cam = { k, x: left + (w - left - right) / 2 - ((x0 + x1) / 2) * k, y: above + (h - above - below) / 2 - ((y0 + y1) / 2) * k };
  }
  function drawNet() {
    const { w, h, d } = size;
    net.width = w * d;
    net.height = h * d;
    const c = net.getContext("2d")!;
    c.scale(d, d);
    c.lineJoin = c.lineCap = "round";
    const paths = new Map<string, Path2D>();
    for (let i = 0; i < rails.a.length; i++) {
      const a = rails.a[i]!, b = rails.b[i]!;
      const ax = px(rails.x[a]! / 10), ay = py(rails.y[a]! / 10), bx = px(rails.x[b]! / 10), by = py(rails.y[b]! / 10);
      if (Math.max(ax, bx) < -20 || Math.min(ax, bx) > w + 20 || Math.max(ay, by) < -20 || Math.min(ay, by) > h + 20) continue;
      const colour = ownerOf(i)?.colour ?? "#a79b90";
      let p = paths.get(colour);
      if (!p) paths.set(colour, (p = new Path2D()));
      p.moveTo(ax, ay);
      const bends = shapes.get(i);
      if (bends) for (let j = 0; j < bends.length; j += 2) p.lineTo(px(bends[j]! / 10), py(bends[j + 1]! / 10));
      p.lineTo(bx, by);
    }
    for (const [colour, p] of paths) {
      c.strokeStyle = colour;
      c.globalAlpha = colour === "#a79b90" ? 0.2 : 0.34;
      c.lineWidth = Math.max(0.6, Math.min(1.5, cam.k * 0.75));
      c.stroke(p);
    }
    // City names, biggest trips first, skipping any that would touch.
    c.globalAlpha = 1;
    c.font = "500 11px Inter, sans-serif";
    c.textBaseline = "middle";
    const taken: [number, number, number, number][] = [];
    const order = [ask.from, ask.to, ...rails.cities.keys()];
    for (const [n, i] of order.entries()) {
      if (n > 1 && (i === ask.from || i === ask.to)) continue;
      const [name, , node] = rails.cities[i]!;
      const x = px(rails.x[node]! / 10), y = py(rails.y[node]! / 10);
      if (x < 8 || x > w - 8 || y < 12 || y > h - 12) continue;
      const end = n < 2;
      c.fillStyle = end ? "#fff" : "rgb(240 235 229 / .6)";
      c.beginPath();
      c.arc(x, y, end ? 5 : 2, 0, 7);
      c.fill();
      if (end) {
        c.strokeStyle = "rgb(116 200 255 / .55)";
        c.lineWidth = 6;
        c.beginPath();
        c.arc(x, y, 9, 0, 7);
        c.stroke();
      }
      c.font = end ? "700 14px Inter, sans-serif" : "500 11px Inter, sans-serif";
      const width = c.measureText(name).width;
      const side = x + width + 22 > w ? -1 : 1;
      const lx = side > 0 ? x + (end ? 18 : 7) : x - (end ? 18 : 7) - width;
      const r: [number, number, number, number] = [lx - 3, y - 9, lx + width + 3, y + 9];
      if (taken.some((q) => r[0] < q[2] && r[2] > q[0] && r[1] < q[3] && r[3] > q[1])) continue;
      taken.push(r);
      c.lineWidth = 4;
      c.strokeStyle = "rgb(7 9 12 / .85)";
      c.strokeText(name, lx, y);
      c.fillText(name, lx, y);
    }
  }
  /** Index of the last point at or before a distance. */
  const seek = (list: Float64Array, mm: number) => {
    let lo = 0, hi = list.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (list[mid]! <= mm) lo = mid;
      else hi = mid - 1;
    }
    return lo;
  };
  const placeAt = (r: Runner, mm: number): [number, number, number] => {
    const i = Math.min(seek(r.at, mm), r.at.length - 2);
    const span = r.at[i + 1]! - r.at[i]!;
    const f = span ? Math.min(1, (mm - r.at[i]!) / span) : 0;
    return [px(r.x[i]! + (r.x[i + 1]! - r.x[i]!) * f), py(r.y[i]! + (r.y[i + 1]! - r.y[i]!) * f), i];
  };
  const goneBy = (r: Runner) => (ready ? Math.min(r.mm, (r.mm * t) / r.arrives) : 0);
  function drawRun() {
    const { w, h, d } = size;
    if (top.width !== w * d || top.height !== h * d) (top.width = w * d), (top.height = h * d);
    const c = top.getContext("2d")!;
    c.setTransform(d, 0, 0, d, 0, 0);
    c.clearRect(0, 0, w, h);
    c.lineJoin = c.lineCap = "round";
    const line = (r: Runner, from: number, to: number) => {
      const [sx, sy, i] = placeAt(r, from), [ex, ey, j] = placeAt(r, to);
      c.beginPath();
      c.moveTo(sx, sy);
      for (let k = i + 1; k <= j; k++) c.lineTo(px(r.x[k]!), py(r.y[k]!));
      c.lineTo(ex, ey);
      c.stroke();
    };
    const drawn = [...runners.keys()].sort((a, b) => Number(a === chosen) - Number(b === chosen));
    for (const i of drawn) {
      const r = runners[i]!;
      const on = i === chosen;
      c.strokeStyle = r.road.colour;
      c.globalAlpha = on ? 0.2 : 0.1;
      c.lineWidth = on ? 11 : 8;
      line(r, 0, r.mm);
      c.globalAlpha = on ? 0.75 : 0.5;
      c.lineWidth = on ? 2.4 : 1.8;
      line(r, 0, r.mm);
    }
    for (const i of drawn) {
      const r = runners[i]!, gone = goneBy(r);
      if (!ready) continue;
      const tail = Math.max(0, gone - r.mm * 0.07);
      c.strokeStyle = r.road.colour;
      for (let k = 0; k < 6; k++) {
        c.globalAlpha = 0.16 + k * 0.15;
        c.lineWidth = 3 + k * 0.7;
        line(r, tail + ((gone - tail) * k) / 6, gone);
      }
      const [x, y] = placeAt(r, gone);
      c.globalAlpha = 0.35;
      c.fillStyle = r.road.colour;
      c.beginPath();
      c.arc(x, y, 13, 0, 7);
      c.fill();
      c.globalAlpha = 1;
      c.beginPath();
      c.arc(x, y, 6.5, 0, 7);
      c.fill();
      c.fillStyle = "#fff";
      c.beginPath();
      c.arc(x, y, 3, 0, 7);
      c.fill();
      // A name tag, kept inside the map.
      c.font = "700 12px Inter, sans-serif";
      const width = c.measureText(r.road.name).width + 16;
      const lx = Math.min(w - width - 6, Math.max(6, x - width / 2)), ly = Math.max(6, y - 38);
      const other = drawn.find((o) => o !== i && Math.hypot(placeAt(runners[o]!, goneBy(runners[o]!))[0] - x, placeAt(runners[o]!, goneBy(runners[o]!))[1] - y) < 46);
      const by = other !== undefined && i > other ? y + 16 : ly;
      c.fillStyle = "#0d1014";
      c.strokeStyle = r.road.colour;
      c.lineWidth = 1.5;
      c.beginPath();
      c.roundRect(lx, by, width, 22, 7);
      c.fill();
      c.stroke();
      c.fillStyle = "#fff";
      c.textBaseline = "middle";
      c.fillText(r.road.name, lx + 8, by + 11.5);
    }
    c.globalAlpha = 1;
  }

  /* ---------- The board and the strip ---------- */
  function drawBoard() {
    const least = Math.min(...runners.map((r) => r.arrives));
    board.replaceChildren(
      ...runners.map((r, i) => {
        const li = document.createElement("li");
        li.style.setProperty("--k", r.road.colour);
        const first = ready && r.arrives === least;
        li.innerHTML = `<button type="button" aria-pressed="${i === chosen}"><span class="lane-top"><b>${r.road.name}</b><em>${ready ? (first ? "First" : `+${gap(r.arrives - least)}`) : "Running"}</em></span>
<span class="lane-line"><i data-bar="${i}"></i></span>
<span class="lane-facts"><span><b>${fixed(r.mm / MILE)}</b> mi</span><span><b>${ready ? spell(r.arrives) : "…"}</b> rolling</span><span><b>${fixed(r.road.mph, 1)}</b> mph</span></span>${
          i === chosen && ready
            ? `<span class="lane-more"><span><small>Links crossed</small><b>${fixed(r.legs.length)}</b></span><span><small>Events, there and back</small><b>${fixed(r.events)}</b></span><span><small>Ton-miles, loaded</small><b>${fixed(r.tonMiles / 1e6, 1)} million</b></span><span><small>Round trip with two days loading</small><b>${fixed(r.days, 1)} days</b></span></span>`
            : ""
        }</button>`;
        li.querySelector("button")!.addEventListener("click", () => {
          chosen = i;
          drawBoard();
          drawOwners();
          drawRun();
          tick();
        });
        return li;
      }),
    );
  }
  let segments: { from: number; to: number; name: string; sub: string; tracks: number }[] = [];
  function drawOwners() {
    const r = runners[chosen];
    if (!r) return;
    segments = r.legs.map(({ link }, i) => ({ from: r.starts[i]!, to: r.starts[i + 1] ?? r.mm, name: ownerName(link), sub: rails.subs[rails.sub[link]!] ?? "", tracks: rails.tracks[link]! }));
    const runs: { name: string; colour: string; mm: number }[] = [];
    for (const [i, { link }] of r.legs.entries()) {
      const s = segments[i]!, last = runs.at(-1);
      if (last?.name === s.name) last.mm += s.to - s.from;
      else runs.push({ name: s.name, colour: ownerOf(link)?.colour ?? "#8d857d", mm: s.to - s.from });
    }
    owners.innerHTML = `${runs.map((s) => `<i style="--w:${((s.mm / r.mm) * 100).toFixed(3)}%;--k:${s.colour}" title="${s.name}, ${fixed(s.mm / MILE)} miles"></i>`).join("")}<u></u>`;
  }
  const title = (s: string) => s.toLowerCase().replace(/\b[a-z]/g, (c) => c.toUpperCase());
  function tick() {
    const r = runners[chosen];
    if (!r) return;
    const gone = goneBy(r);
    const end = Math.max(...runners.map((q) => q.arrives));
    setRange(slider, ready ? Math.round((1000 * t) / end) : 0);
    for (const [i, q] of runners.entries()) root.querySelector<HTMLElement>(`[data-bar="${i}"]`)?.style.setProperty("--w", `${(goneBy(q) / q.mm) * 100}%`);
    const s = segments[Math.min(segments.length - 1, seek(r.starts, gone))]!;
    out.owner.textContent = s.name === "" ? "Track" : `${s.name} track`;
    out.sub.textContent = [s.sub ? `${title(s.sub)} Subdivision` : "", s.tracks > 1 ? `${s.tracks} main tracks` : ""].filter(Boolean).join(" · ");
    out.mile.textContent = `mile ${fixed(gone / MILE)} of ${fixed(r.mm / MILE)}`;
    owners.querySelector<HTMLElement>("u")!.style.left = `${(gone / r.mm) * 100}%`;
    out.clock.textContent = spell(t);
    const inn = ready ? runners.filter((q) => q.arrives <= t + 1) : [];
    out.now.textContent = !ready ? "At the yard" : inn.length === runners.length ? "Everyone has arrived" : inn.length ? `${inn.map((q) => q.road.name).join(" and ")} arrived` : t ? "Rolling" : "At the yard";
    slider.setAttribute("aria-valuetext", `${spell(t)}, ${out.now.textContent}`);
  }

  /* ---------- A race ---------- */
  function trace(legs: Leg[], road: Road): Runner {
    const x: number[] = [], y: number[] = [], at: number[] = [], starts: number[] = [];
    let mm = 0;
    for (const { link, back } of legs) {
      starts.push(mm);
      const [from, to] = back ? [rails.b[link]!, rails.a[link]!] : [rails.a[link]!, rails.b[link]!];
      const bends = shapes.get(link) ?? [];
      const pts: [number, number][] = [[rails.x[from]!, rails.y[from]!]];
      for (let j = 0; j < bends.length; j += 2) pts.push([bends[j]!, bends[j + 1]!]);
      if (back && bends.length) pts.splice(1, pts.length - 1, ...pts.slice(1).reverse());
      pts.push([rails.x[to]!, rails.y[to]!]);
      const drawn = pts.slice(1).map((p, i) => Math.hypot(p[0] - pts[i]![0], p[1] - pts[i]![1]));
      const total = drawn.reduce((a, b) => a + b, 0) || 1;
      let so = 0;
      for (const [i, p] of pts.entries()) {
        if (i) so += drawn[i - 1]!;
        else if (x.length) continue;
        x.push(p[0] / 10);
        y.push(p[1] / 10);
        at.push(mm + (rails.mm[link]! * so) / total);
      }
      mm += rails.mm[link]!;
    }
    return { road, legs, mm, x: Float32Array.from(x), y: Float32Array.from(y), at: Float64Array.from(at), starts: Float64Array.from(starts), arrives: Infinity, events: 0, trace: "", days: 0, tonMiles: 0 };
  }
  const race = newest(async (a: Ask) => {
    const from = rails.cities[a.from]!, to = rails.cities[a.to]!;
    ready = false;
    t = 0;
    chosen = 0;
    const found = roads
      .map((road) => {
        const legs = route(rails, from[2], to[2], rails.roads.indexOf(road.filed));
        return legs?.length ? trace(legs, road) : null;
      })
      .filter((r): r is Runner => !!r)
      .sort((p, q) => p.mm - q.mm)
      .slice(0, 3);
    if (found.length < 2) {
      const legs = route(rails, from[2], to[2]);
      if (legs?.length && !found.some((r) => r.mm === legs.reduce((n, l) => n + rails.mm[l.link]!, 0))) found.push(trace(legs, ANY));
    }
    // Racers that share a route and a speed would draw on top of each other, so each keeps its own speed.
    runners = found.map((r) => ({ ...r, road: { ...r.road, mph: a.pace === "own" ? r.road.mph : a.mph } }));
    frame();
    drawNet();
    drawRun();
    drawBoard();
    drawOwners();
    tick();
    out.finding.innerHTML = `${from[0]} to ${to[0]}, <em class="g">${runners.length === 1 ? "one way through" : `${runners.length} ways`}</em>`;
    bar.busy(`Running ${runners.length === 1 ? "a train" : `${runners.length} trains`} over ${fixed(runners.reduce((n, r) => n + r.legs.length, 0))} links`);
    const started = performance.now();
    let args: string[] = [];
    try {
      await Promise.all(
        runners.map(async (r) => {
          args = ["replay-corridor", "--scenario", "trip.json"];
          const s = scenario(rails, r.legs, `${from[0]} to ${to[0]} by ${r.road.name}`, { cars: a.cars, mph: r.road.mph, payloadKg: 90_000, unloadMs: DAY, loadMs: DAY });
          const answer = await command(args, { "trip.json": JSON.stringify(s) });
          if (answer.code) throw Error(answer.err);
          const report = answer.json();
          r.arrives = report.loaded.rear_clear_ms;
          r.events = report.loaded.events + report.empty.events;
          r.trace = report.loaded.trace;
          r.days = report.cycle_ms / DAY;
          r.tonMiles = Number(BigInt(report.loaded.gross_kg_mm) / 1_000_000n) / 907.18474 / 1.609344;
        }),
      );
    } catch (error) {
      bar.failed(error);
      return;
    }
    const took = performance.now() - started;
    runners.sort((p, q) => p.arrives - q.arrives);
    ready = true;
    const [one, two] = runners as [Runner, Runner?];
    out.finding.innerHTML = two
      ? `${one.road.name} wins by <em class="g">${gap(two.arrives - one.arrives)}</em>, ${from[0]} to ${to[0]}`
      : `${from[0]} to ${to[0]} in <em class="g">${spell(one.arrives)}</em>`;
    top.setAttribute("aria-label", `Map of the race from ${from[0]} to ${to[0]}. ${runners.map((r) => `${r.road.name}: ${fixed(r.mm / MILE)} miles in ${spell(r.arrives)}`).join(". ")}.`);
    drawBoard();
    drawOwners();
    bar.done([`${fixed(runners.reduce((n, r) => n + r.events, 0))} events`, `${fixed(runners.reduce((n, r) => n + r.legs.length, 0))} links`, `trace ${one.trace.slice(0, 8)}`], took, args);
    tick();
    drawRun();
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) player.toggle(true);
    else {
      t = one.arrives * 0.6;
      tick();
      drawRun();
    }
  });

  const player = new Player(root, $<HTMLButtonElement>("[data-play]"), (seconds) => {
    if (!ready) return false;
    const end = Math.max(...runners.map((r) => r.arrives));
    t = Math.min(end, t + (seconds * end) / 13);
    drawRun();
    tick();
    return t < end;
  });
  $("[data-play]").addEventListener("click", () => {
    if (ready && player.playing && t >= Math.max(...runners.map((r) => r.arrives))) t = 0;
  });
  slider.addEventListener("input", () => {
    if (!ready) return;
    player.toggle(false);
    t = (+slider.value / 1000) * Math.max(...runners.map((r) => r.arrives));
    drawRun();
    tick();
  });

  /* ---------- Controls ---------- */
  const selects = { from: $<HTMLSelectElement>('[data-city="from"]'), to: $<HTMLSelectElement>('[data-city="to"]') };
  const go = () => {
    player.toggle(false);
    selects.from.value = rails.cities[ask.from]![0];
    selects.to.value = rails.cities[ask.to]![0];
    for (const b of root.querySelectorAll<HTMLButtonElement>("[data-trip]")) {
      const [a, z] = trips[+b.dataset.trip!]!;
      b.setAttribute("aria-pressed", String(a === selects.from.value && z === selects.to.value));
    }
    if (ask.from !== ask.to) void race({ ...ask });
  };
  for (const b of root.querySelectorAll<HTMLButtonElement>("[data-trip]"))
    b.addEventListener("click", () => {
      const [a, z] = trips[+b.dataset.trip!]!;
      [ask.from, ask.to] = [city(a), city(z)];
      go();
    });
  const set = (which: "from" | "to", i: number) => {
    const other = which === "from" ? "to" : "from";
    if (ask[other] === i) ask[other] = ask[which];
    ask[which] = i;
    go();
  };
  for (const which of ["from", "to"] as const) selects[which].addEventListener("change", () => set(which, city(selects[which].value)));
  $("[data-swap]").addEventListener("click", () => {
    [ask.from, ask.to] = [ask.to, ask.from];
    go();
  });
  // Tapping a city sends the next train there.
  top.addEventListener("click", (e) => {
    const b = top.getBoundingClientRect(), x = e.clientX - b.left, y = e.clientY - b.top;
    let best = -1, least = 26;
    for (const [i, [, , node]] of rails.cities.entries()) {
      const far = Math.hypot(px(rails.x[node]! / 10) - x, py(rails.y[node]! / 10) - y);
      if (far < least) (least = far), (best = i);
    }
    if (best >= 0 && best !== ask.to && best !== ask.from) set("to", best);
  });
  const levers = { cars: $<HTMLElement>('[data-range="cars"]'), mph: $<HTMLElement>('[data-range="mph"]') };
  const lever = (name: keyof typeof levers, words: (n: number) => string) => {
    const input = levers[name].querySelector("input")!;
    input.addEventListener("input", () => {
      ask[name] = +input.value;
      setRange(input, ask[name]);
      levers[name].querySelector("output")!.textContent = words(ask[name]);
    });
    input.addEventListener("change", go);
  };
  lever("cars", (n) => `${n} cars`);
  lever("mph", (n) => `${n} mph`);
  segment(root, "pace", (v) => {
    ask.pace = v as Ask["pace"];
    $<HTMLElement>("[data-same]").hidden = v === "own";
    go();
  });

  let started = false;
  onWidth(box, () => {
    const b = box.getBoundingClientRect();
    size = { w: Math.round(b.width), h: Math.round(b.height), d: Math.min(2, devicePixelRatio || 1) };
    frame();
    drawNet();
    drawRun();
    if (!started) {
      started = true;
      go();
    }
  });
}

/**
 * The twin's trains. Each large railroad's weekly report to the Surface Transportation Board (EP 724) gives its
 * carloads originated by commodity, its average train speed by train type and its dwell at each named terminal.
 * Those become trains between the railroad's own terminals, over the routes national_routes.py found on the track
 * the federal file lists it on, and the project's kernel (`cargo xtask replay-corridor`, compiled to WebAssembly)
 * times every trip. Where the reports say nothing (which terminal a car goes to, how many cars make a train), the
 * twin assumes, and the page says what it assumed.
 */
import { command, threads } from "../client/engine";
import { weeklyHeaders, type Facts, type Network, type Route, type Service, type Terminal } from "./data";

export const ROADS = ["BNSF", "UP", "CSXT", "NS", "CN", "CPKC"] as const;
export type Road = (typeof ROADS)[number];
export const KINDS = ["Intermodal", "Manifest", "Coal", "Grain", "Automotive"] as const;
export type Kind = (typeof KINDS)[number];

/** Assumed cars (or intermodal units) in one train of each kind. The reports don't give train sizes. */
export const CARS: Record<Kind, number> = { Intermodal: 220, Manifest: 90, Coal: 115, Grain: 110, Automotive: 70 };
/** Exclude short terminal pairs, such as North Platte East and West, from this allocation. */
const SHORTEST_MILES = 50;
const WEEK = 7 * 24 * 3_600_000;
const MM_PER_MILE = 1_609_344;
/** Car length the kernel is given, and the loads, as the corridor chapter gives them. */
const CAR_MM = 20_000;
const TARE_KG = 30_000;
const PAYLOAD_KG = 90_000;

const kindOf = (commodity: string): Kind =>
  /^(Containers|Trailers)/.test(commodity) ? "Intermodal" : commodity === "Coal" ? "Coal" : commodity === "Grain" ? "Grain" : /^Motor Vehicles/.test(commodity) ? "Automotive" : "Manifest";
const SPEED_KEY: Record<Kind, RegExp> = { Intermodal: /^Intermodal/, Manifest: /^Manifest/, Coal: /^Coal/, Grain: /^Grain/, Automotive: /^Automotive/ };
const plain = (s: string) => s.toLowerCase().replace(/\byard\b|[^a-z]/g, "");

type Reading = number | null;
type Values = Record<string, Reading>;
interface Observations {
  reporter: string;
  speed: Values;
  dwell: Values;
  online: Reading;
  held: Values;
  origins: Values;
}

export interface Week {
  road: Road;
  reporters: string[];
  observations: Observations[];
  speed: Partial<Record<Kind, number>>;
  /** A missing kind can use system speed. A reported zero stays zero. */
  speedFrom: Partial<Record<Kind, string>>;
  system: { speed: Reading; dwell: Reading };
  dwell: Values;
  dwellFrom: Record<string, string>;
  carloads: Record<Kind, Reading>;
  commodities: [string, number][];
  online: Reading;
  held: Reading;
}

/** The reporting population changes on a specific date, even if a speed cell is empty. */
export function reportersOn(road: Road, date: string): string[] {
  if (road === "CPKC" && date < "2025-05-14") return ["CP", "KCS"];
  return [road === "CSXT" ? "CSX" : road];
}

// national_data.py publishes hundredths. Add them as integers so, for
// example, the mean of 25.4 and 25.7 is 25.55 when formatted to tenths.
function aggregate(xs: Reading[], mode: "sum" | "mean") {
  let hundredths = 0, count = 0;
  for (const value of xs) {
    if (value === null) continue;
    hundredths += Math.round(value * 100);
    count++;
  }
  if (!count) return null;
  return hundredths / (mode === "mean" ? 100 * count : 100);
}
export const sum = (xs: Reading[]) => aggregate(xs, "sum");
const mean = (xs: Reading[]) => aggregate(xs, "mean");

function observation(svc: Service, reporter: string, w: number): Observations {
  const source = svc.series[reporter];
  if (!source) throw Error(`Missing weekly series for ${reporter}`);
  const rows = (field: string, suffix = ""): Values => Object.fromEntries(
    Object.entries(source[field] ?? {})
      .filter(([k]) => k.endsWith(suffix) && (field !== "carloads" || !/total/i.test(k)))
      .map(([k, values]) => [k.slice(0, k.length - suffix.length), values[w] ?? null]),
  );
  return { reporter, speed: rows("speed"), dwell: rows("dwell"), online: source.online?.Total?.[w] ?? null,
    held: rows("held", " / Total"), origins: rows("carloads", " / Originated") };
}

const systemKey = (reporter: string) => reporter === "CN" ? "System (U.S.)" : "System";
export const system = (o: Observations, field: "speed" | "dwell") => o[field][systemKey(o.reporter)] ?? null;
export const kindSpeed = (o: Observations, kind: Kind) =>
  Object.entries(o.speed).find(([k]) => SPEED_KEY[kind].test(k))?.[1] ?? null;

/** Check the relationships between the files before allocating any trains.
 * A null is an observation gap. Losing a column or a whole route must not
 * silently reallocate that traffic to the remaining pairs. */
export function validateWeekly(net: Network, facts: Facts, routes: Route[],
  terminals: Record<string, Record<string, Terminal | null>>, service: Service,
  expected: ReturnType<typeof weeklyHeaders>) {
  if (!Array.isArray(service?.weeks) || !service.weeks.length) throw Error("Missing reporting dates.");
  const reporters = new Set<string>();
  if (service.weeks.length !== expected.weeks.length) throw Error("Missing reporting dates.");
  for (const [i, date] of service.weeks.entries()) {
    if (date !== expected.weeks[i] || !/^\d{4}-\d\d-\d\d$/.test(date) || !Number.isFinite(Date.parse(date)) ||
        new Date(date).toISOString().slice(0, 10) !== date || (i && date <= service.weeks[i - 1]!))
      throw Error("Invalid reporting date.");
    for (const road of ROADS) for (const name of reportersOn(road, date)) {
      if (service.reporters?.[name] !== road) throw Error(`Wrong weekly reporter for ${road}.`);
      reporters.add(name);
    }
  }
  const actual = weeklyHeaders(service);
  for (const name of reporters) {
    const src = service.series?.[name];
    const key = systemKey(name);
    if (!src?.speed?.[key] || !src.dwell?.[key] || !src.online?.Total ||
        !Object.keys(src.held ?? {}).some(k => k.endsWith(" / Total")) ||
        !Object.keys(src.carloads ?? {}).some(k => k.endsWith(" / Originated")) ||
        actual.reporters[name] !== expected.reporters[name])
      throw Error(`Missing weekly series for ${name}.`);
    for (const measure of Object.values(src)) {
      for (const sequence of Object.values(measure)) {
        if (!Array.isArray(sequence) || sequence.length !== service.weeks.length ||
            sequence.some(v => v !== null && (v < 0 || !Number.isSafeInteger(Math.round(v * 100)) ||
              Math.round(v * 100) / 100 !== v)))
          throw Error(`Invalid weekly readings for ${name}.`);
      }
    }
  }

  if (!Array.isArray(routes) || !routes.length || facts.nodeid.length !== net.nodes ||
      [facts.arc, facts.miles, facts.sub, facts.yard, facts.flags, facts.zone, facts.state].some(a => a.length !== net.links))
    throw Error("Incomplete map inputs.");
  // national_routes.py places all located terminals on the railroad's
  // largest connected component, then emits each ordered pair exactly once.
  const pairs = new Set<string>();
  const key = (road: string, a: string, b: string) => JSON.stringify([road, a, b]);
  for (const road of ROADS) {
    const located: string[] = [];
    for (const [name, place] of Object.entries(terminals?.[road] ?? {})) {
      if (place === null) continue;
      if (!Number.isFinite(place.x) || !Number.isFinite(place.y) || !(place.points > 0))
        throw Error(`Invalid ${road} terminal.`);
      located.push(name);
    }
    if (!located.length) throw Error(`Missing terminals for ${road}.`);
    for (const a of located) for (const b of located) if (a !== b) pairs.add(key(road, a, b));
  }
  // A route for a different pair can itself be continuous and the right
  // length. All paths to/from a given terminal must agree on its node.
  const nodes = new Map<string, number>();
  const colocated: [string, string][] = [];
  function bind(terminal: string, node: number) {
    if (nodes.has(terminal) && nodes.get(terminal) !== node) throw Error("Inconsistent route endpoint.");
    nodes.set(terminal, node);
  }
  for (const { road, from, to, legs, miles } of routes) {
    const bit = net.roads.indexOf(road);
    if (!pairs.delete(key(road, from, to)) || bit < 0 || !Array.isArray(legs))
      throw Error("Unknown or duplicate route.");
    let start: number | undefined, end: number | undefined, distance = 0;
    for (const leg of legs) {
      const j = Math.abs(leg) - 1;
      if (!Number.isInteger(leg) || j < 0 || j >= net.links || !(net.rights[j]! & (1 << bit)) ||
          !["M", "S", "Y"].includes(net.nets[net.net[j]!]!))
        throw Error(`Invalid ${road} route link.`);
      const entry = leg > 0 ? net.a[j]! : net.b[j]!;
      if (end !== undefined && end !== entry) throw Error(`Discontinuous ${road} route.`);
      start ??= entry;
      end = leg > 0 ? net.b[j] : net.a[j];
      distance += facts.miles[j]!;
    }
    if (distance / 1000 !== miles) throw Error(`Invalid ${road} route distance.`);
    const a = JSON.stringify([road, from]), b = JSON.stringify([road, to]);
    if (start === undefined || end === undefined) colocated.push([a, b]);
    else {
      bind(a, start);
      bind(b, end);
    }
  }
  if (pairs.size) throw Error("Missing terminal routes.");
  for (const [a, b] of colocated) {
    if (!nodes.has(a) || nodes.get(a) !== nodes.get(b)) throw Error("Inconsistent route endpoint.");
  }
}

/** The chart and the headline use the same reporters, readings and unweighted mean. */
export function systemSpeed(svc: Service, road: Road, w: number) {
  const reporters = reportersOn(road, svc.weeks[w]!);
  const readings = reporters.map(r => svc.series[r]?.speed?.[systemKey(r)]?.[w] ?? null);
  return { reporters, measured: reporters.filter((_, i) => readings[i] !== null), speed: mean(readings) };
}

/** One railroad's numbers for one week of reports. */
export function week(svc: Service, road: Road, terminals: Record<string, Terminal | null>, w: number): Week {
  const headline = systemSpeed(svc, road, w);
  const reporters = headline.reporters;
  const observations = reporters.map(r => observation(svc, r, w));
  const speed: Week["speed"] = {}, speedFrom: Week["speedFrom"] = {};
  for (const kind of KINDS) {
    const own = mean(observations.map(o => kindSpeed(o, kind)));
    const mph = own ?? headline.speed;
    if (mph !== null) {
      speed[kind] = mph;
      speedFrom[kind] = own === null ? "System" : kind;
    }
  }
  const dwell: Values = {}, dwellFrom: Record<string, string> = {};
  for (const name of Object.keys(terminals)) {
    dwell[name] = null;
    for (const o of observations) {
      const match = Object.entries(o.dwell).find(([k, hours]) => hours !== null && plain(k) === plain(name));
      if (match) {
        dwell[name] = match[1];
        dwellFrom[name] = o.reporter;
        break;
      }
    }
  }
  const carloads = Object.fromEntries(KINDS.map(k => [k, null])) as Week["carloads"];
  const byCommodity = new Map<string, number>();
  for (const o of observations)
    for (const [commodity, n] of Object.entries(o.origins)) {
      if (n === null) continue;
      const kind = kindOf(commodity);
      carloads[kind] = (carloads[kind] ?? 0) + n;
      byCommodity.set(commodity, (byCommodity.get(commodity) ?? 0) + n);
    }
  return {
    road, reporters, observations, speed, speedFrom, dwell, dwellFrom, carloads,
    system: { speed: headline.speed, dwell: mean(observations.map(o => system(o, "dwell"))) },
    commodities: [...byCommodity].sort((p, q) => q[1] - p[1]),
    online: sum(observations.map(o => o.online)),
    held: sum(observations.flatMap(o => Object.values(o.held))),
  };
}

/** Running time to cover `mm`, rounded once as the kernel rounds it. */
const time = (mm: bigint, milliMph: number) => {
  const by = BigInt(milliMph) * 1_609_344n;
  return (mm * 3_600_000_000n + by - 1n) / by;
};

export interface Group {
  road: Road;
  kind: Kind;
  route: Route;
  /** Link numbers and directions, and the distance at the start of each leg, in mm. */
  links: Int32Array;
  back: Uint8Array;
  at: Float64Array;
  mm: number;
  cars: number;
  /** mm per ms. */
  pace: number;
  milliMph: number;
  dwellMs: number;
  originMs: number;
  /** One train every `every` ms, the first at `phase`. */
  every: number;
  phase: number;
  /** From the kernel: ms from leaving until the rear clears the destination, and its trace. */
  transit: number | null;
  events: number;
  trace: string;
}

/** The trains of one week: every railroad's kinds over every route between its terminals. */
export function plan(net: Network, facts: Facts, routes: Route[], weeks: Record<Road, Week>, cars = CARS): Group[] {
  const groups: Group[] = [];
  for (const road of ROADS) {
    const wk = weeks[road];
    const mine = routes.filter((r) => r.road === road && r.miles >= SHORTEST_MILES);
    if (!mine.length) continue;
    for (const kind of KINDS) {
      const mph = wk.speed[kind];
      const count = wk.carloads[kind];
      if (mph === undefined || mph <= 0 || count === null || count <= 0 || cars[kind] <= 0) continue;
      const trains = count / cars[kind];
      // The reports don't say where cars go, so each route between two of the railroad's terminals gets an equal share.
      const perRoute = trains / mine.length;
      mine.forEach((route, n) => {
        const origin = wk.dwell[route.from] ?? wk.system.dwell, destination = wk.dwell[route.to] ?? wk.system.dwell;
        if (origin === null || destination === null) return;
        const links = new Int32Array(route.legs.length), back = new Uint8Array(route.legs.length), at = new Float64Array(route.legs.length + 1);
        route.legs.forEach((leg, i) => {
          links[i] = Math.abs(leg) - 1;
          back[i] = leg < 0 ? 1 : 0;
          at[i + 1] = at[i]! + Math.round((facts.miles[links[i]!]! * MM_PER_MILE) / 1000);
        });
        const every = WEEK / perRoute;
        groups.push({
          road,
          kind,
          route,
          links,
          back,
          at,
          mm: at[route.legs.length]!,
          cars: Math.max(1, Math.min(500, Math.round(cars[kind]))),
          milliMph: Math.round(mph * 1000),
          pace: (mph * MM_PER_MILE) / 3_600_000,
          dwellMs: Math.round(destination * 3_600_000),
          originMs: Math.round(origin * 3_600_000),
          every,
          // Spread the routes' first departures through the interval, so trains don't all leave at midnight.
          phase: (((n * 0.6180339887) % 1) + KINDS.indexOf(kind) * 0.137) % 1 * every,
          transit: null,
          events: 0,
          trace: "",
        });
      });
    }
  }
  return groups;
}

/** The file the kernel reads for one trip: out loaded, dwell, back empty, dwell. */
export function scenario(g: Group, facts: Facts, net: Network, reference: string) {
  const tail = BigInt(g.cars * CAR_MM);
  const leg = time(BigInt(g.mm) + tail, g.milliMph);
  return {
    schema: "frr.structural-cycle/v1",
    reference,
    links: Array.from(g.links, (link, i) => {
      const from = g.back[i] ? net.b[link]! : net.a[link]!, to = g.back[i] ? net.a[link]! : net.b[link]!;
      return { arc: facts.arc[link]!, from: facts.nodeid[from]!, to: facts.nodeid[to]!, mm: g.at[i + 1]! - g.at[i]! };
    }),
    cars: g.cars,
    length_mm: CAR_MM,
    tare_kg: TARE_KG,
    payload_kg: PAYLOAD_KG,
    milli_mph: g.milliMph,
    destination_ms: g.dwellMs,
    origin_ms: g.originMs,
    expected_cycle_ms: Number(leg * 2n) + g.dwellMs + g.originMs,
  };
}

type Scenario = ReturnType<typeof scenario>;
type Output = Pick<import("../client/wasi").Run, "code" | "out" | "err">;
type Clock = { transit: number; events: number; trace: string };

/** Only a complete loaded trip and empty return can supply a map clock. */
export function replayClock(s: Scenario, answer: Output): Clock {
  if (answer.code !== 0 || answer.err) throw Error(answer.err || `replay-corridor exited ${answer.code}`);
  const r = JSON.parse(answer.out);
  const requireMatch = (ok: boolean, field: string) => {
    if (!ok) throw Error(`Invalid replay-corridor ${field} for ${s.reference}`);
  };
  const hash = (value: unknown) => typeof value === "string" && /^[0-9a-f]{64}$/.test(value) && !/^0+$/.test(value);
  requireMatch(r?.schema === "frr.corridor-replay/v1", "schema");
  requireMatch(r.reference === s.reference, "reference");
  requireMatch(r.reality === "no-claim", "reality");
  requireMatch(r.scope === "hypothetical movement with supplied proxy speed and terminal times", "scope");
  requireMatch(hash(r.input), "input");
  const mm = s.links.reduce((total, link) => total + link.mm, 0);
  const transit = Number(time(BigInt(mm) + BigInt(s.cars * s.length_mm), s.milli_mph));
  const cycle = transit * 2 + s.origin_ms + s.destination_ms;
  requireMatch(s.links.length > 0 && Number.isSafeInteger(cycle) && transit > 0 &&
    r.cycle_ms === cycle && s.expected_cycle_ms === cycle, "cycle_ms");
  const carMm = BigInt(mm) * BigInt(s.cars);
  for (const name of ["loaded", "empty"] as const) {
    const leg = r[name], out = name === "loaded";
    const start = out ? 0 : transit + s.destination_ms;
    const end = out ? s.links.at(-1)!.to : s.links[0]!.from;
    const kg = s.tare_kg + (out ? s.payload_kg : 0);
    requireMatch(leg?.terminal === end, name + ".terminal");
    requireMatch(leg.start_ms === start, name + ".start_ms");
    requireMatch(leg.rear_clear_ms === start + transit, name + ".rear_clear_ms");
    requireMatch(leg.cars_arrived === s.cars, name + ".cars_arrived");
    requireMatch(leg.distance_mm === mm, name + ".distance_mm");
    requireMatch(leg.car_mm === String(carMm), name + ".car_mm");
    requireMatch(leg.gross_kg_mm === String(carMm * BigInt(kg)), name + ".gross_kg_mm");
    requireMatch(leg.events === s.links.length * 3, name + ".events");
    requireMatch(hash(leg.trace), name + ".trace");
    requireMatch(Array.isArray(leg.arcs) && leg.arcs.length === s.links.length &&
      s.links.every((link, i) => leg.arcs[out ? i : s.links.length - 1 - i] === link.arc), name + ".arcs");
  }
  return { transit: r.loaded.rear_clear_ms, events: r.loaded.events + r.empty.events, trace: r.loaded.trace };
}

const encoder = new TextEncoder();
async function keyOf(input: string) {
  // The reference (including the date) and ordered link geometry are part of
  // the engine input. On an insecure origin without Web Crypto just run it.
  const subtle = globalThis.crypto?.subtle;
  if (!subtle) return null;
  const bytes = await subtle.digest("SHA-256", encoder.encode(input));
  return String.fromCharCode(...new Uint8Array(bytes));
}

/** Keep validated results local to one engine and bound memory while scrubbing through years. */
export function tripTimer(replay: (input: string, cancelled: () => boolean) => Promise<Output>) {
  const cache = new Map<string, Clock>();
  return async function timeAll(groups: Group[], facts: Facts, net: Network, label: string,
    progress: (done: number, total: number) => void, stale: () => boolean, first: Group[] = []) {
    let done = 0, next = 0, failed = false;
    // Alternate railroads and train types after prioritising the visible scenic stops.
    const seen = new Map<string, number>();
    const queue = groups.map(g => {
      const kind = `${g.road}|${g.kind}`, order = (seen.get(kind) ?? 0) + 1;
      seen.set(kind, order);
      const priority = first.indexOf(g);
      return { g, rank: priority === -1 ? order : priority - first.length };
    }).sort((a, b) => a.rank - b.rank);
    const cancelled = () => failed || stale();
    const one = async () => {
      while (next < queue.length && !cancelled()) {
        const { g } = queue[next++]!;
        const s = scenario(g, facts, net, `${g.road} ${g.kind.toLowerCase()} train, ${g.route.from} to ${g.route.to}, ${label}`);
        const input = JSON.stringify(s);
        const key = await keyOf(input);
        if (cancelled()) return;
        let hit = key === null ? undefined : cache.get(key);
        if (!hit) {
          const answer = await replay(input, cancelled);
          if (cancelled()) return;
          hit = replayClock(s, answer);
        }
        if (key !== null) {
          cache.delete(key);
          cache.set(key, hit);
          if (cache.size > 10000) cache.delete(cache.keys().next().value!);
        }
        Object.assign(g, hit);
        progress(++done, groups.length);
      }
    };
    try {
      await Promise.all(Array.from({ length: Math.min(queue.length, threads) }, one));
    } catch (error) {
      failed = true;
      if (!stale()) throw error;
    }
  };
}

export const timeAll = tripTimer((input, cancelled) =>
  command(["replay-corridor", "--scenario", "trip.json"], { "trip.json": input }, false,
    { cancelled, replyMs: 60_000 }));

export interface Moving {
  group: Group;
  /** Which of the group's trains, and when (ms into the week) it left. */
  trip: number;
  start: number;
  /** Distance of the head and the rear from the origin, in mm. */
  head: number;
  rear: number;
}
/**
 * Where every timed train is at `t` ms into the week. A train leaves every `every` ms; it runs until its rear
 * clears the destination, then dwells there. The week repeats, so trains that left late last week are still out.
 */
export function trains(groups: Group[], t: number, each: (m: Moving) => void, dwelling?: (g: Group, n: number) => void) {
  for (const g of groups) {
    if (g.transit === null) continue;
    const tail = g.cars * CAR_MM;
    const first = Math.ceil((t - g.transit - g.dwellMs - g.phase) / g.every);
    const last = Math.floor((t - g.phase) / g.every);
    let staying = 0;
    for (let k = first; k <= last; k++) {
      const elapsed = t - (g.phase + k * g.every);
      if (elapsed < 0) continue;
      if (elapsed >= g.transit) {
        // The candidate at the lower boundary may already have left,
        // including a zero-dwell train at the instant its rear clears.
        if (elapsed < g.transit + g.dwellMs) staying++;
        continue;
      }
      const head = Math.min(g.mm, elapsed * g.pace);
      const rear = Math.max(0, Math.min(g.mm, elapsed * g.pace - tail));
      each({ group: g, head, rear, trip: k, start: g.phase + k * g.every });
    }
    if (staying && dwelling) dwelling(g, staying);
  }
}

/** A point `mm` along a group's route, in map metres, from the shapes `shape` gives. */
export function along(g: Group, mm: number, shape: (link: number) => ArrayLike<number>, out: number[]) {
  let lo = 0, hi = g.links.length - 1;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (g.at[mid]! <= mm) lo = mid;
    else hi = mid - 1;
  }
  const link = g.links[lo]!, span = g.at[lo + 1]! - g.at[lo]!;
  const f = span > 0 ? Math.max(0, Math.min(1, (mm - g.at[lo]!) / span)) : 0;
  return pointOn(shape(link), g.back[lo] ? 1 - f : f, out);
}

/** The point a fraction of the way along a polyline, by length. */
export function pointOn(p: ArrayLike<number>, f: number, out: number[]) {
  let total = 0;
  for (let j = 0; j + 3 < p.length; j += 2) total += Math.hypot(p[j + 2]! - p[j]!, p[j + 3]! - p[j + 1]!);
  let want = f * total;
  for (let j = 0; j + 3 < p.length; j += 2) {
    const d = Math.hypot(p[j + 2]! - p[j]!, p[j + 3]! - p[j + 1]!);
    if (want <= d || j + 4 >= p.length) {
      const u = d > 0 ? Math.min(1, want / d) : 0;
      out[0] = p[j]! + (p[j + 2]! - p[j]!) * u;
      out[1] = p[j + 1]! + (p[j + 3]! - p[j + 1]!) * u;
      return out;
    }
    want -= d;
  }
  out[0] = p[0]!;
  out[1] = p[1]!;
  return out;
}

export { WEEK };

/** The track a train covers from its rear to its head, as straight pieces handed to `emit`. */
export function stretch(g: Group, rear: number, head: number, shape: (link: number) => ArrayLike<number>, emit: (x0: number, y0: number, x1: number, y1: number) => void) {
  const legAt = (mm: number) => {
    let lo = 0, hi = g.links.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (g.at[mid]! <= mm) lo = mid;
      else hi = mid - 1;
    }
    return lo;
  };
  const first = legAt(rear), last = legAt(head);
  let px = NaN, py = NaN;
  const to = (x: number, y: number) => {
    if (px === px && (x !== px || y !== py)) emit(px, py, x, y);
    px = x;
    py = y;
  };
  for (let i = first; i <= last; i++) {
    const p = shape(g.links[i]!), span = g.at[i + 1]! - g.at[i]!;
    const n = p.length / 2;
    const x = (k: number) => p[(g.back[i] ? n - 1 - k : k) * 2]!, y = (k: number) => p[(g.back[i] ? n - 1 - k : k) * 2 + 1]!;
    let total = 0;
    for (let k = 0; k + 1 < n; k++) total += Math.hypot(x(k + 1) - x(k), y(k + 1) - y(k));
    const f0 = i === first && span > 0 ? (rear - g.at[i]!) / span : 0;
    const f1 = i === last && span > 0 ? (head - g.at[i]!) / span : 1;
    let walked = 0;
    for (let k = 0; k + 1 < n; k++) {
      const d = Math.hypot(x(k + 1) - x(k), y(k + 1) - y(k));
      const s0 = walked / (total || 1), s1 = (walked + d) / (total || 1);
      walked += d;
      if (s1 < f0 || s0 > f1) continue;
      const u0 = Math.max(0, (f0 - s0) / (s1 - s0 || 1)), u1 = Math.min(1, (f1 - s0) / (s1 - s0 || 1));
      to(x(k) + (x(k + 1) - x(k)) * u0, y(k) + (y(k + 1) - y(k)) * u0);
      to(x(k) + (x(k + 1) - x(k)) * u1, y(k) + (y(k + 1) - y(k)) * u1);
    }
  }
}

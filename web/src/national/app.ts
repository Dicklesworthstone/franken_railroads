/** The national twin's page: the map, its colours, the week's trains, the clock and the panels. */
import { facts as readFacts, network, tile, type Facts, type Network, type Route, type Service, type Terminal, type Tile } from "./data";
import { fitCountry, mapArea, mapScale, NationalMap } from "./map";
import { day, dwellLabel, reportHtml } from "./report";
import { trainTarget } from "../portal";
import { Boarding } from "../ride/session";
import type { CarModel } from "../ride/consist";
import { boardable, crossing, openingTrain, type Passage } from "../ride/places";
import type { Asset, ReliefIndex } from "../ride/relief";
import { CARS, KINDS, ROADS, WEEK, plan, stretch, timeAll, trains, validateWeekly, week, type Group, type Road, type Week } from "./ops";

declare const __NATIONAL__: { lines: string; facts: string; routes: string; terminals: string; service: string;
  headers: ReturnType<typeof import("./data").weeklyHeaders>;
  tiles: string; line: string; fleet: CarModel[]; kits: string; packs: Record<string, string>; source: string; relief: ReliefIndex; stock: Record<string, Asset> };
const urls = __NATIONAL__;

const COLOUR: Record<string, [number, number, number]> = {
  BNSF: [255, 122, 61],
  UP: [255, 200, 97],
  CSXT: [95, 180, 255],
  NS: [126, 232, 199],
  CN: [255, 107, 129],
  CPKC: [183, 155, 255],
};
const OTHER: [number, number, number] = [112, 104, 97];
const NAMES: Record<string, string> = { BNSF: "BNSF Railway", UP: "Union Pacific", CSXT: "CSX", NS: "Norfolk Southern", CN: "CN", CPKC: "CPKC" };
const CLASSES: [code: string, label: string, rgb: [number, number, number]][] = [
  ["M", "Main line", [236, 226, 212]],
  ["Y", "Yard", [126, 232, 199]],
  ["S", "Siding", [183, 155, 255]],
  ["I", "Industry track", [255, 200, 97]],
  ["O", "Other track (O)", [140, 132, 124]],
  ["AXRTF", "Codes A, X, R, T, F as filed", [78, 74, 70]],
];
const TRACKS: [label: string, rgb: [number, number, number]][] = [
  ["Not given", [70, 66, 62]],
  ["Single track", [150, 142, 134]],
  ["Double track", [255, 200, 97]],
  ["Three or more", [255, 122, 61]],
];
/** Width of a line, in sixteenths of a pixel, by network class. */
const WIDTH: Record<string, number> = { M: 22, O: 12, Y: 9, S: 10, I: 9, X: 8, A: 7, R: 7, T: 8, F: 8 };

const fixed = (n: number, places = 0) => n.toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places });
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);

export async function mount(root: HTMLElement) {
  const $ = <T extends Element = HTMLElement>(s: string) => root.querySelector<T>(s)!;
  const canvas = $<HTMLCanvasElement>(".nt-map");
  const marks = $<SVGSVGElement>(".nt-marks");
  const tip = $(".nt-tip");
  const wait = $("[data-wait]");
  const say = (text: string) => ($("[data-wait-text]").textContent = text);
  const engine = $("[data-engine]");
  const ran = $("[data-ran]");
  const clock = $("[data-clock]");
  const pending = $("[data-pending]");
  const result = $("[data-result]");
  const panel = $("[data-report]");
  const slider = $<HTMLInputElement>("[data-week]");
  const retry = document.createElement("button");
  retry.type = "button";
  const clearFailure = () => {
    retry.remove();
    retry.onclick = null;
    clock.hidden = false;
  };
  const state = (phase: "busy" | "failed" | "done", message: string) => {
    engine.dataset.engine = phase;
    engine.setAttribute("aria-busy", String(phase === "busy"));
    if (phase !== "busy") pending.textContent = "";
    result.textContent = message;
  };
  function failure(message: string, action: string, again: () => void, track = false) {
    state("failed", message + " " + action + ".");
    ran.title = "";
    ran.textContent = message;
    clock.hidden = true;
    retry.dataset.retry = "";
    retry.textContent = action;
    retry.onclick = () => {
      clearFailure();
      again();
    };
    if (track) {
      say(message);
      root.dataset.noMap = "";
      const train = document.createElement("a");
      train.href = "/simulator/train/";
      train.textContent = "Open the physics simulator";
      wait.append(retry, train);
    } else $(".nt-when").prepend(retry);
  }

  // Get the track started first. The independent reports can travel while it
  // downloads, but a failure there must still leave a usable track map.
  const lines = network(urls.lines, AbortSignal.timeout(60_000));
  async function readWeekly() {
    // Each retry starts a fresh set. Cancel any outstanding siblings when
    // one file fails, including an unresponsive server that never sends EOF.
    const loading = new AbortController();
    const signal = AbortSignal.any([loading.signal, AbortSignal.timeout(60_000)]);
    const reportData = async (url: string) => {
      const response = await fetch(url, { signal });
      if (!response.ok) throw Error(`Report input ${url} returned HTTP ${response.status}.`);
      return response.json();
    };
    try {
      const data = await Promise.all([
        readFacts(urls.facts, signal),
        reportData(urls.routes).then(j => j.routes as Route[]),
        reportData(urls.terminals),
        reportData(urls.service).then(j => j as Service),
      ]);
      validateWeekly(await lines, ...data, urls.headers);
      return { data };
    } catch (error) {
      if (signal.aborted) return { error: Error("Weekly report download timed out.") };
      loading.abort();
      return { error };
    }
  }
  const weekly = readWeekly();
  state("busy", "Loading the map and weekly reports.");
  let net: Network;
  try {
    net = await lines;
  } catch (error) {
    console.warn("National track unavailable", error);
    failure("The track didn't download.", "Retry map", () => location.reload(), true);
    return;
  }
  let map: NationalMap;
  try {
    map = new NationalMap(canvas, net);
    void map.hills(urls.relief).catch((reason) => console.warn("Shaded relief unavailable", reason));
    $<HTMLAnchorElement>("[data-terrain-sources]").href = `${urls.relief.base}/sources.json`;
  } catch (error) {
    console.warn("National renderer unavailable", error);
    failure("The map needs a working WebGL2 renderer.", "Retry map", () => location.reload(), true);
    return;
  }

  let routes: Route[] = [], terminals: Record<string, Record<string, Terminal | null>> = {}, svc: Service | null = null;
  let w = 0;
  let weeks = {} as Record<Road, Week>;
  let groups: Group[] = [];
  let generation = 0;
  let t = 0.4 * WEEK;
  let pace = 4;
  let playing = false;
  let moveQueued = false;
  let strokes = new Float32Array(8 * 4096);
  const running: Record<string, number> = {};
  const atTerminal = new Map<string, number>();
  /** The trains on the map now, and which train each drawn piece belongs to, so one can be pointed at. */
  let shown: { g: Group; trip: number; start: number }[] = [];
  let pieceTrain = new Int32Array(4096);
  let drawnPieces = 0;
  let pieces = new Float32Array(7 * 4096);

  /* ---------- The view ---------- */
  const compact = matchMedia("(max-width: 1079px)");
  let fitted = true;
  // Opening the explanation sheet must not choose a different train for its
  // Ride button just because the panel moves the map up the screen.
  let boardingCentre: [number, number] | undefined;
  /** The part of the map no panel covers, in CSS pixels. */
  const open = () => {
    const box = root.getBoundingClientRect();
    const r = (sel: string) => {
      const n = root.querySelector<HTMLElement>(sel);
      const b = n && n.offsetParent ? n.getBoundingClientRect() : null;
      return b && b.width ? b : null;
    };
    const left = r(".nt-left"), right = r(".nt-right") ?? r(".nt-about");
    const sheet = compact.matches && (left ?? right);
    const head = r(".nt-head"), tabs = r(".nt-tabs"), zoom = r(".nt-zoom");
    // With tabs beside the zoom controls the panel shares the right edge
    // with the ride controls, so opening a report leaves the map in place.
    if (compact.matches && tabs && zoom && zoom.right <= tabs.left) {
      return mapArea(box.width, box.height, head ? head.bottom - box.top : 0,
        zoom.top - box.top, 0, tabs.left - box.left);
    }
    const foot = sheet || (compact.matches && r(".nt-excursion")) || r(".nt-engine") || tabs;
    const top = sheet ? zoom ?? head : head;
    return mapArea(box.width, box.height, top ? top.bottom - box.top : 0, foot ? foot.top - box.top : box.height,
      left && !sheet ? left.right - box.left : 0, right && !sheet ? right.left - box.left : box.width);
  };
  const fit = () => {
    map.resize();
    fitted = true;
    Object.assign(map.view, fitCountry(map.width, map.height, open(), net.lower48));
    moved();
  };
  const MIN = 1 / 100_000, MAX = 2;
  const manual = () => {
    fitted = false;
    boardingCentre = undefined;
    tip.hidden = true;
  };
  const zoomAt = (sx: number, sy: number, factor: number) => {
    manual();
    const [mx, my] = map.toMap(sx, sy);
    map.view.scale = Math.min(MAX, Math.max(MIN, map.view.scale * factor));
    const [nx, ny] = map.toMap(sx, sy);
    map.view.x += mx - nx;
    map.view.y += my - ny;
    moved();
  };
  const zoom = (factor: number) => {
    const { cx, cy } = open();
    zoomAt(cx, cy, factor);
  };

  /* ---------- Colours ---------- */
  let mode = "owner";
  let focus: Road | null = null;
  const roadBit = (r: string) => 1 << net.roads.indexOf(r);
  function style() {
    const rgba = new Uint8Array(net.links * 4);
    for (let i = 0; i < net.links; i++) {
      const code = net.nets[net.net[i]!] ?? "X";
      let c: [number, number, number] = OTHER, w = WIDTH[code] ?? 8;
      const owner = net.owners[net.owner[i]!]!;
      if (mode === "owner") {
        c = COLOUR[owner] ? dim(COLOUR[owner]!, 0.66) : OTHER;
        if (focus && owner !== focus) (c = dim(c, 0.4)), (w *= 0.8);
        if (!COLOUR[owner]) c = dim(c, focus ? 0.5 : 0.9);
      } else if (mode === "class") {
        c = (CLASSES.find(([k]) => k.includes(code)) ?? CLASSES[5]!)[2];
      } else if (mode === "tracks") {
        const t = net.tracks[i]!;
        c = TRACKS[Math.min(3, t)]![1];
        if (t >= 2) w *= 1.25;
      } else {
        const r = focus ?? "BNSF";
        const listed = net.rights[i]! & roadBit(r);
        c = listed ? (owner === r ? COLOUR[r]! : mix(COLOUR[r]!, [255, 255, 255], 0.55)) : dim(OTHER, 0.45);
        if (!listed) w *= 0.75;
      }
      // Ferry crossings (F) are drawn as no track: they would be straight lines across the water.
      rgba.set([c[0], c[1], c[2], code === "F" ? 0 : Math.max(1, Math.min(255, Math.round(w)))], i * 4);
    }
    map.setStyle(rgba);
    legend();
  }
  const dim = (c: [number, number, number], f: number): [number, number, number] => [c[0] * f, c[1] * f, c[2] * f].map(Math.round) as any;
  const mix = (a: [number, number, number], b: [number, number, number], f: number): [number, number, number] => a.map((v, i) => Math.round(v + (b[i]! - v) * f)) as any;
  const hex = (c: [number, number, number]) => `rgb(${c.join(" ")})`;
  function legend() {
    const rows =
      mode === "owner"
        ? [...ROADS.map((r) => [NAMES[r]!, dim(COLOUR[r]!, 0.66)] as const), ["Every other owner", OTHER] as const]
        : mode === "class"
          ? CLASSES.map(([, l, c]) => [l, c] as const)
          : mode === "tracks"
            ? TRACKS
            : [[`Owned by ${focus ?? "BNSF"}`, COLOUR[focus ?? "BNSF"]!] as const, [`${focus ?? "BNSF"} runs as a tenant`, mix(COLOUR[focus ?? "BNSF"]!, [255, 255, 255], 0.55)] as const, ["Not listed for it", dim(OTHER, 0.45)] as const];
    $("[data-legend]").innerHTML = rows.map(([l, c]) => `<li><i style="background:${hex(c as any)}"></i>${esc(l)}</li>`).join("");
    $("[data-mode-note]").textContent =
      mode === "rights"
        ? `Track the federal file lists ${focus ?? "BNSF"} on, as owner or under trackage rights. Pick a railroad below to see its reach.`
        : mode === "class"
          ? "Network classes as the federal file codes them. Zoom in on a city to see its yards track by track."
          : mode === "tracks"
            ? "Main tracks side by side, where the file gives a count."
            : "Each link's first-listed owner. Pick a railroad to bring its lines forward.";
  }
  style();
  fit();
  wait.hidden = true;
  // The index the pointer searches is built when the page is idle, so the first hover doesn't wait for it.
  ("requestIdleCallback" in window ? requestIdleCallback : setTimeout)(() => map.indexLinks(), { timeout: 3000 } as any);

  /* ---------- Moving and zooming ---------- */
  const pointers = new Map<number, [number, number]>();
  let pinch: { d: number; scale: number; mx: number; my: number } | null = null;
  let dragged = 0;
  canvas.addEventListener("pointerdown", (e) => {
    canvas.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, [e.offsetX, e.offsetY]);
    dragged = 0;
    if (pointers.size === 2) {
      dragged = 99;
      const [a, b] = [...pointers.values()] as [[number, number], [number, number]];
      const [mx, my] = map.toMap((a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
      pinch = { d: Math.hypot(a[0] - b[0], a[1] - b[1]), scale: map.view.scale, mx, my };
    }
  });
  canvas.addEventListener("pointermove", (e) => {
    const was = pointers.get(e.pointerId);
    if (!was) return hover(e.offsetX, e.offsetY);
    const now: [number, number] = [e.offsetX, e.offsetY];
    pointers.set(e.pointerId, now);
    manual();
    if (pointers.size === 2 && pinch) {
      const [a, b] = [...pointers.values()] as [[number, number], [number, number]];
      const cx = (a[0] + b[0]) / 2, cy = (a[1] + b[1]) / 2;
      map.view.scale = Math.min(MAX, Math.max(MIN, (pinch.scale * Math.hypot(a[0] - b[0], a[1] - b[1])) / Math.max(1, pinch.d)));
      const [nx, ny] = map.toMap(cx, cy);
      map.view.x += pinch.mx - nx;
      map.view.y += pinch.my - ny;
      dragged = 99;
    } else if (pointers.size === 1) {
      map.view.x -= (now[0] - was[0]) / map.view.scale;
      map.view.y += (now[1] - was[1]) / map.view.scale;
      dragged += Math.abs(now[0] - was[0]) + Math.abs(now[1] - was[1]);
    }
    tip.hidden = true;
    moved();
  });
  const up = (e: PointerEvent) => {
    pointers.delete(e.pointerId);
    if (pointers.size < 2) pinch = null;
  };
  canvas.addEventListener("pointerup", (e) => {
    if (dragged < 6 && e.pointerType !== "touch") choose(e.offsetX, e.offsetY);
    else if (dragged < 6) {
      // A tap on a train rides it; anywhere else it says what the track is.
      const train = trainAt(e.offsetX, e.offsetY);
      if (train) open3d(train);
      else hover(e.offsetX, e.offsetY);
    }
    up(e);
  });
  canvas.addEventListener("pointercancel", up);
  canvas.addEventListener("pointerleave", () => (tip.hidden = true));
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      zoomAt(e.offsetX, e.offsetY, Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.0016)));
    },
    { passive: false },
  );
  canvas.addEventListener("dblclick", (e) => zoomAt(e.offsetX, e.offsetY, 2.5));
  canvas.addEventListener("keydown", (e) => {
    const step = 80 / map.view.scale;
    const keys: Record<string, () => void> = {
      ArrowLeft: () => (map.view.x -= step),
      ArrowRight: () => (map.view.x += step),
      ArrowUp: () => (map.view.y += step),
      ArrowDown: () => (map.view.y -= step),
      "+": () => zoom(1.6),
      "=": () => zoom(1.6),
      "-": () => zoom(1 / 1.6),
      "0": fit,
    };
    if (!Object.hasOwn(keys, e.key) || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    manual();
    keys[e.key]!();
    moved();
  });
  root.querySelectorAll<HTMLButtonElement>("[data-zoom]").forEach((b) =>
    b.addEventListener("click", () => {
      if (b.dataset.zoom === "fit") {
        boardingCentre = undefined;
        fit();
      } else zoom(b.dataset.zoom === "in" ? 2 : .5);
    }),
  );
  const layout = new ResizeObserver(changes => {
    if (changes.some(change => change.target === canvas)) boardingCentre = undefined;
    else if (!compact.matches) return;
    if (fitted) return fit();
    map.resize();
    moved();
  });
  layout.observe(canvas);
  // A phone sheet grows when the reports arrive, even at a fixed viewport.
  root.querySelectorAll(".nt-side").forEach(side => layout.observe(side));

  /* ---------- Close in: full shapes, a tile at a time ---------- */
  const requested = new Set<string>();
  const arriving = new Map<string, Tile>();
  let loading = 0;
  const tiles = new Set(net.tiles.map(([x, y]) => `${x}_${y}`));
  function fetchTiles() {
    if (map.view.scale < 1 / 60) return;
    const [x0, y1] = map.toMap(0, 0), [x1, y0] = map.toMap(map.width, map.height);
    const want: string[] = [];
    // A link sits in the tile of its first point, so links reaching in from a neighbour need that neighbour too.
    for (let tx = Math.floor(x0 / net.tile) - 1; tx <= Math.floor(x1 / net.tile) + 1; tx++)
      for (let ty = Math.floor(y0 / net.tile) - 1; ty <= Math.floor(y1 / net.tile) + 1; ty++) {
        const k = `${tx}_${ty}`;
        if (tiles.has(k) && !requested.has(k)) want.push(k);
      }
    // A failed detail tile leaves its overview in place. Retrying in the
    // completion handler would keep the same request running indefinitely.
    for (const k of want.slice(0, 6 - loading)) {
      requested.add(k);
      loading++;
      tile(`${urls.tiles}/${k}.bin.gz`, AbortSignal.timeout(8000))
        .then((t) => {
          arriving.set(k, t);
          moved();
        })
        .catch((e) => console.warn(`Tile ${k}:`, e))
        .finally(() => {
          loading--;
          fetchTiles();
        });
    }
  }

  /* ---------- Scale bar and terminals follow the view ---------- */
  function moved() {
    map.redraw();
    if (moveQueued) return;
    moveQueued = true;
    requestAnimationFrame(() => {
      moveQueued = false;
      fetchTiles();
      scaleBar();
      // Publish new bends and the strokes that follow them in the same
      // frame. This also handles multiple arrivals while the map is paused.
      for (const [key, data] of arriving) map.addTile(key, data);
      if (!playing || arriving.size) drawTrains();
      arriving.clear();
      placeMarks();
    });
  }
  function scaleBar() {
    const narrow = map.width < 375 || (map.width < 660 && map.height <= 560);
    const { width, miles } = mapScale(map.view.scale, narrow ? 78 : 110);
    $("[data-scale-bar]").style.width = width + "px";
    $("[data-scale]").textContent = `${miles < 1 ? miles : fixed(miles)} mi`;
  }

  /* ---------- Pointing at the track ---------- */
  let facts: Facts | null = null;
  /** The nearest point on a drawn car, with a 14px hit radius for a direct tap. */
  function trainAt(sx: number, sy: number, radius = 14, kind?: string | null) {
    let best = radius * radius, which = -1;
    for (let i = 0; i < drawnPieces; i++) {
      if (kind && shown[pieceTrain[i]!]?.g.kind !== kind) continue;
      const p = i * 7;
      const [ax, ay] = map.toScreen(pieces[p]!, pieces[p + 1]!), [bx, by] = map.toScreen(pieces[p + 2]!, pieces[p + 3]!);
      const dx = bx - ax, dy = by - ay, l = dx * dx + dy * dy;
      const u = l > 0 ? Math.max(0, Math.min(1, ((sx - ax) * dx + (sy - ay) * dy) / l)) : 0;
      const d = (ax + u * dx - sx) ** 2 + (ay + u * dy - sy) ** 2;
      if (d < best) {
        best = d;
        which = pieceTrain[i]!;
      }
    }
    return which >= 0 ? shown[which]! : null;
  }
  function hover(sx: number, sy: number) {
    const train = trainAt(sx, sy);
    canvas.style.cursor = train ? "pointer" : "";
    if (train) {
      const { g } = train;
      tip.innerHTML = `<p class="nt-tip-train"><strong>${esc(NAMES[g.road] ?? g.road)} ${g.kind === "Manifest" ? "manifest" : g.kind.toLowerCase()} train</strong> ${esc(g.route.from)} to ${esc(g.route.to)}<br>${fixed(g.cars)} cars · ${fixed(g.milliMph / 1000, 1)} mph</p><p class="nt-tip-go">Click to ride it in 3D</p>`;
      tip.hidden = false;
      const w = tip.offsetWidth, h = tip.offsetHeight;
      tip.style.transform = `translate(${Math.min(map.width - w - 8, sx + 14)}px, ${sy + h + 18 > map.height ? sy - h - 14 : sy + 14}px)`;
      return;
    }
    const link = map.pick(sx, sy);
    if (link < 0) return void (tip.hidden = true);
    const owner = net.owners[net.owner[link]!] || "Not given";
    const code = net.nets[net.net[link]!] ?? "?";
    const rights = net.roads.filter((r, i) => net.rights[link]! & (1 << i) && r !== owner);
    const rows: [string, string][] = [
      ["Owner", owner],
      ["Class", `${CLASSES.find(([k]) => k.includes(code))?.[1] ?? code} (${code})`],
      ["Tracks", net.tracks[link] ? String(net.tracks[link]) : "Not given"],
    ];
    if (rights.length) rows.push(["Also runs here", rights.join(", ")]);
    if (facts) {
      const sub = facts.subs[facts.sub[link]!], yard = facts.yards[facts.yard[link]!];
      if (sub) rows.push(["Subdivision", sub]);
      if (yard) rows.push(["Yard", yard]);
      rows.push(["Length", `${fixed(facts.miles[link]! / 1000, 2)} mi`], ["Federal link", String(facts.arc[link])]);
    }
    tip.innerHTML = `<dl>${rows.map(([k, v]) => `<dt>${k}</dt><dd>${esc(v)}</dd>`).join("")}</dl>`;
    tip.hidden = false;
    const w = tip.offsetWidth, h = tip.offsetHeight;
    tip.style.transform = `translate(${Math.min(map.width - w - 8, sx + 14)}px, ${sy + h + 18 > map.height ? sy - h - 14 : sy + 14}px)`;
  }
  /* ---------- One train in 3D ---------- */
  const rideButton = $<HTMLButtonElement>("[data-ride-any]");
  const stop = $<HTMLSelectElement>("[data-stop]"), board = $<HTMLButtonElement>("[data-board]");
  for (const p of urls.relief.stops) stop.add(new Option(p.label, p.id));
  let passages: (Passage | undefined)[] = [];
  const current = () => passages[stop.selectedIndex];
  const setBoard = () => {
    const p = current(), ready = !changingWeek && boardable(p);
    board.disabled = !ready;
    board.title = ready ? `Replay the ${p!.g.road} ${p!.g.kind.toLowerCase()} train at ${p!.stop.label}` :
      changingWeek || p ? "Timing this passage…" : "No passage at this stop this week";
    board.querySelector("span")!.textContent = changingWeek || (!ready && p) ? "Timing…" : p || !passages.length ? "Ride in 3D" : "No trip";
  };
  stop.addEventListener("change", setBoard);
  board.addEventListener("click", () => {
    const p = current();
    if (p && boardable(p)) open3d(p, board, p);
  });
  // Prime the split renderer on interest, including keyboard focus.
  const prepare = () => void import("../ride/ride").catch((reason) => console.warn("Ride preload", reason));
  const connection = (navigator as Navigator & { connection?: { saveData: boolean; effectiveType?: string } }).connection;
  let warmOnIdle = !connection?.saveData && !connection?.effectiveType?.includes("2g") && "requestIdleCallback" in window;
  for (const button of [stop, board, rideButton]) {
    button.addEventListener("pointerenter", prepare, { once: true });
    button.addEventListener("focus", prepare, { once: true });
  }
  let changingWeek = false;
  const boarding = new Boarding($<HTMLDialogElement>("[data-ride]"), (on) => play(on));
  function open3d({ g, trip, start }: { g: Group; trip: number; start: number }, trigger: HTMLElement = canvas, replay?: Passage) {
    if (changingWeek || !svc || !facts || g.transit === null) return;
    tip.hidden = true;
    const selected = { group: g, trip, start, t: replay?.t ?? t, weekOf: svc.weeks[w]!, week: weeks[g.road], net, facts };
    const title = `${g.road} ${g.kind.toLowerCase()} train · ${g.route.from} to ${g.route.to}`;
    // The first trip can be boarded while other trips are still being timed.
    // A failure behind the dialog disables boarding and leaves Retry trips.
    boarding.board(() => retry.isConnected ? retry : trigger, playing, title, async (session, host) => {
      const { signal } = session;
      const [{ ride }, line] = await Promise.all([
        import("../ride/ride"),
        fetch(urls.line, { signal }).then((r) => {
          if (!r.ok) throw Error(`Train model unavailable (HTTP ${r.status}).`);
          return r.json();
        }),
      ]);
      session.signal.throwIfAborted();
      await ride({
        host, session, ...selected,
        relief: urls.relief, stock: urls.stock, stop: replay?.stop,
        tiles: urls.tiles,
        line, fleet: urls.fleet,
        kits: urls.kits || undefined,
        packs: [urls.packs[g.road], urls.packs.fleet].filter((u): u is string => !!u),
        source: urls.source,
      });
    });
  }
  // On a phone the centre of the canvas itself can be under a panel.
  function mapCentre(): [number, number] {
    if (!compact.matches) return [map.width / 2, map.height / 2];
    const { cx, cy } = open();
    return [cx, cy];
  }
  $("[data-ride-any]").addEventListener("click", () => {
    // A developer's switch: ?rdkind=Intermodal (or Coal, Grain, …) rides the nearest train of that kind.
    const kind = new URLSearchParams(location.search).get("rdkind");
    const [cx, cy] = boardingCentre ? map.toScreen(...boardingCentre) : mapCentre();
    const train = trainAt(cx, cy, Infinity, kind);
    if (train) open3d(train, rideButton);
  });

  function choose(sx: number, sy: number) {
    const train = trainAt(sx, sy);
    if (train) return void open3d(train);
    const link = map.pick(sx, sy);
    const owner = link >= 0 ? net.owners[net.owner[link]!]! : "";
    pick((ROADS as readonly string[]).includes(owner) ? (owner as Road) : null);
  }

  /* ---------- Controls ---------- */
  const pressed = (sel: string, on: (b: HTMLButtonElement) => boolean) => root.querySelectorAll<HTMLButtonElement>(sel).forEach((b) => b.setAttribute("aria-pressed", String(on(b))));
  root.querySelectorAll<HTMLButtonElement>("[data-mode]").forEach((b) =>
    b.addEventListener("click", () => {
      mode = b.dataset.mode!;
      pressed("[data-mode]", (o) => o === b);
      style();
    }),
  );
  root.querySelectorAll<HTMLButtonElement>("[data-road]").forEach((b) => b.addEventListener("click", () => pick(focus === b.dataset.road ? null : (b.dataset.road as Road))));
  function pick(road: Road | null) {
    focus = road;
    tip.hidden = true;
    pressed("[data-road]", (o) => o.dataset.road === road);
    style();
    placeMarks();
    drawTrains();
    report();
    if (svc && !changingWeek && engine.dataset.engine !== "failed") announce();
    if (root.dataset.sheet || compact.matches) showPanel(road ? "roads" : "", true);
    $(".nt-right").scrollTop = 0;
  }
  function showPanel(next: string, moveFocus: boolean) {
    if (next !== "about") boardingCentre = undefined;
    else if (root.dataset.sheet !== "about") boardingCentre = map.toMap(...mapCentre());
    root.dataset.sheet = next;
    tip.hidden = true;
    pressed("[data-tab]", o => o.dataset.tab === next);
    if (fitted) fit();
    if (moveFocus) {
      const panel = next ? $(`[data-panel="${next}"]`) : canvas;
      panel.focus({ preventScroll: true });
      panel.scrollTop = 0;
    }
  }
  root.querySelectorAll<HTMLButtonElement>("[data-tab]").forEach((b) =>
    b.addEventListener("click", e => {
      const next = root.dataset.sheet === b.dataset.tab ? "" : b.dataset.tab!;
      showPanel(next, !!next && !e.detail);
    }),
  );
  root.addEventListener("keydown", e => {
    const tab = root.dataset.sheet;
    if (e.key === "Escape" && tab && !root.querySelector("dialog[open]")) {
      showPanel("", false);
      $(`[data-tab="${tab}"]`).focus({ preventScroll: true });
    }
  });
  compact.addEventListener("change", () => {
    if (root.dataset.sheet !== "about") showPanel("", false);
  });

  /* ---------- The week's trains ---------- */
  say("Loading the weekly reports");
  let reportsReady = await weekly;
  while ("error" in reportsReady) {
    console.warn("National reports unavailable", reportsReady.error);
    panel.textContent = "The weekly reports are unavailable. Use Retry reports above the week selector.";
    $("[data-week-label]").textContent = "Reports unavailable";
    stop.disabled = true;
    board.title = "Reports unavailable";
    await new Promise<void>(resume => failure("The weekly reports didn't load.", "Retry reports", resume));
    canvas.focus({ preventScroll: true });
    state("busy", "Retrying the weekly reports.");
    ran.textContent = "Loading weekly reports…";
    panel.textContent = ran.textContent;
    $("[data-week-label]").textContent = ran.textContent;
    reportsReady = await readWeekly();
  }
  [facts, routes, terminals, svc] = reportsReady.data;
  stop.disabled = false;
  const reports = svc;
  slider.max = String(reports.weeks.length - 1);
  slider.value = slider.max;
  w = reports.weeks.length - 1;
  const assume = () => {
    $("[data-assume]").innerHTML = [
      `Assumed train sizes are ${KINDS.map((k) => `${k.toLowerCase()} ${CARS[k]} ${k === "Intermodal" ? "units" : "cars"}`).join(", ")}.`,
      "We divide each type’s volume equally among the railroad’s ordered terminal pairs at least 50 route miles apart. The reports don’t give the destinations.",
      "Coal, grain and automotive carloads ride unit trains at those trains' reported speeds. Every other carload rides a manifest train, and containers and trailers ride intermodal trains. A kind with no speed of its own that week uses the railroad's system average.",
      "Each end uses its own terminal dwell where reported, otherwise the system dwell. We omit a trip if both are missing.",
      "Before May 14, 2025, CPKC uses simple means of available CP and KCS speeds and system dwell, and sums of reported counts. Cars can appear in both reports.",
      "One simulated out-and-back per route and train type supplies the clock for repeated departures. The simulation spreads them evenly through a repeating week. It does not resolve conflicts between trains or show live movements.",
      "The routes follow track the federal file lists each railroad on. They show where the railroad could run, not its operating plan.",
    ]
      .map((s) => `<li>${esc(s)}</li>`)
      .join("");
  };
  assume();
  let weekTimer = 0;
  function announce() {
    const selected = focus ? weeks[focus] : null;
    const speed = selected?.system.speed;
    const subject = focus ? NAMES[focus] : "All railroads";
    const measured = selected ? (speed == null ? " System speed unavailable." : ` System speed ${fixed(speed, 1)} mph.`) : "";
    const status = engine.dataset.engine === "done" ? panel.querySelector("[data-timed]")?.textContent : "Timing simulated trips.";
    result.textContent = `${subject}, week of ${day(reports.weeks[w]!)}.${measured} ${status}`;
  }
  function selectWeek(debounce: boolean) {
    const mine = ++generation;
    clearTimeout(weekTimer);
    clearFailure();
    changingWeek = true;
    w = slider.valueAsNumber;
    const date = reports.weeks[w]!, label = `week of ${day(date)}`;
    slider.setAttribute("aria-valuetext", label);
    root.querySelectorAll<HTMLButtonElement>(".nt-clock button").forEach(button => button.disabled = false);
    stop.disabled = false;
    for (const node of [root, panel, engine]) {
      node.dataset.generation = String(mine);
      node.dataset.runWeek = date;
    }
    // Clear old marks, text, trace and boarding targets synchronously, even
    // while the slider is still moving and the next run has not started.
    groups = [];
    passages = [];
    weeks = {} as Record<Road, Week>;
    tip.hidden = true;
    marks.replaceChildren();
    setBoard();
    drawTrains();
    ran.title = "";
    ran.textContent = "Preparing the new week…";
    pending.textContent = "Timing trips…";
    panel.setAttribute("aria-busy","true");
    delete panel.dataset.view;
    delete panel.dataset.reportWeek;
    delete panel.dataset.reportRoad;
    panel.textContent = `Loading the ${label}…`;
    $("[data-week-label]").textContent = `Reports for the ${label}`;
    state("busy", panel.textContent);
    if (!debounce) return load(mine,label);
    weekTimer = window.setTimeout(() => void load(mine,label), 180);
  }

  async function load(mine: number, label: string) {
    if (mine !== generation) return;
    const started = performance.now();
    try {
      const prepared = {} as Record<Road, Week>;
      for (const road of ROADS) prepared[road] = week(reports, road, terminals[road] ?? {}, w);
      groups = plan(net, facts!, routes, prepared);
      weeks = prepared;
      changingWeek = false;
      passages = urls.relief.stops.map(s => crossing(groups, s));
      setBoard();
      placeMarks();
      drawTrains();
      report();
      panel.setAttribute("aria-busy","false");
      announce();
      const first = openingTrain(groups, t);
      const priority = passages.flatMap(p => p ? [p.g] : []);
      if (first) priority.unshift(first);
      let lastDraw = -Infinity, lastReport = -Infinity, notice = 0;
      await timeAll(groups, facts!, net, label, (done, total) => {
        if (mine !== generation) return;
        if (board.disabled && boardable(current())) setBoard();
        const now = performance.now();
        if (done === 1 || now - notice > 140) {
          notice = now;
          ran.innerHTML = `<b>replay-corridor</b> has timed ${fixed(done)} of ${fixed(total)} trips`;
          pending.textContent = Math.floor(100 * done / total) + "% timed";
        }
        if (!playing && now - lastDraw >= (drawnPieces ? 1000 : 32)) {
          lastDraw = now;
          drawTrains();
        }
        if (now - lastReport > 1000) {
          lastReport = now;
          report();
        }
      }, () => mine !== generation, priority);
      if (mine !== generation) return;
      if (groups.some(g => g.transit === null)) throw Error("Incomplete trip timings.");
      const events = groups.reduce((n, g) => n + g.events, 0);
      state("done", "");
      ran.innerHTML = `<b>${fixed(groups.length)} trips</b><b>${fixed(events)} kernel events</b><b>${((performance.now() - started) / 1000).toFixed(1)} s in your browser</b>`;
      ran.title = groups.length ? `cargo xtask replay-corridor, one run per route and train kind. First trace ${groups[0]!.trace}` : "";
      drawTrains();
      report();
      announce();
    } catch (error) {
      if (mine !== generation) return;
      console.warn("National replay failed", error);
      const focused = document.activeElement;
      changingWeek = false;
      play(false);
      root.querySelectorAll<HTMLButtonElement>(".nt-clock button").forEach(button => button.disabled = true);
      stop.disabled = true;
      passages = [];
      groups = [];
      tip.hidden = true;
      setBoard();
      board.title = "Trip timing unavailable";
      panel.setAttribute("aria-busy","false");
      if (!weeks.BNSF) {
        panel.textContent = "The selected report is incomplete.";
        failure("The weekly inputs were incomplete.", "Reload reports", () => location.reload());
      } else {
        failure(`Trip timing failed for the ${label}.`, "Retry trips", () => {
          slider.focus({ preventScroll: true });
          void selectWeek(false);
        });
      }
      drawTrains();
      report();
      // Disabling a focused button or select drops focus onto the page body.
      // Leave other controls and the open ride's own keyboard navigation alone.
      if (focused?.matches(":disabled") && root.contains(focused)) retry.focus({ preventScroll: true });
    }
  }
  slider.addEventListener("input", () => void selectWeek(true));

  /* ---------- Drawing the trains ---------- */
  /** Each train's track pieces, gathered before they are written as a dark edge under a bright core. */
  function drawTrains() {
    let n = 0;
    shown = [];
    for (const r of ROADS) running[r] = 0;
    atTerminal.clear();
    const shape = (link: number) => map.shape(link);
    // A train is at least ten pixels long, so it can be seen across the whole country, and as wide as a car
    // (3.2 m) once that is wider than three pixels.
    const least = (10 / map.view.scale) * 1000;
    const core = Math.max(focus ? 3.6 : 3, 3.2 * map.view.scale);
    trains(
      groups,
      t,
      ({ group: g, head, rear, trip, start }) => {
        running[g.road]!++;
        if (focus && g.road !== focus) return;
        const which = shown.push({ g, trip, start }) - 1;
        const c = COLOUR[g.road]!;
        // Trains are lighter than their railroad's track: intermodal lightest, unit trains least.
        const rgb = mix(c, [255, 255, 255], g.kind === "Intermodal" ? 0.62 : g.kind === "Manifest" ? 0.45 : 0.3);
        stretch(g, Math.max(0, Math.min(rear, head - least)), head, shape, (x0, y0, x1, y1) => {
          if ((n + 1) * 7 > pieces.length) {
            const grown = new Float32Array(pieces.length * 2);
            grown.set(pieces);
            pieces = grown;
          }
          pieces.set([x0, y0, x1, y1, rgb[0] / 255, rgb[1] / 255, rgb[2] / 255], n * 7);
          if (n >= pieceTrain.length) {
            const grown = new Int32Array(pieceTrain.length * 2);
            grown.set(pieceTrain);
            pieceTrain = grown;
          }
          pieceTrain[n] = which;
          n++;
        });
      },
      (g, staying) => atTerminal.set(`${g.road}|${g.route.to}`, (atTerminal.get(`${g.road}|${g.route.to}`) ?? 0) + staying),
    );
    if (strokes.length < n * 16) strokes = new Float32Array(n * 24);
    for (let i = 0; i < n; i++) {
      const p = i * 7;
      // Under every core, a dark edge: widths go to the shader as pixels / 16.
      strokes.set([pieces[p]!, pieces[p + 1]!, pieces[p + 2]!, pieces[p + 3]!, 0.027, 0.035, 0.047, (core + 2.6) / 16], i * 8);
      strokes.set([pieces[p]!, pieces[p + 1]!, pieces[p + 2]!, pieces[p + 3]!, pieces[p + 4]!, pieces[p + 5]!, pieces[p + 6]!, core / 16], (n + i) * 8);
    }
    map.setStrokes(strokes, n * 2);
    drawnPieces = n;
    rideButton.disabled = changingWeek || n === 0;
    // Touch users don't have a hover before a tap. Wait for the first timed
    // train before spending idle time on the optional renderer.
    if (n && warmOnIdle) {
      warmOnIdle = false;
      requestIdleCallback(() => { if (!document.hidden) prepare(); });
    }
    for (const r of ROADS) $(`[data-running="${r}"]`).textContent = changingWeek || !weeks.BNSF || engine.dataset.engine === "failed" ? "·" : fixed(running[r]!);
  }

  /* ---------- Terminals ---------- */
  const measure = document.createElement("canvas").getContext("2d");
  if (measure) measure.font = "600 11px Inter, sans-serif";
  function placeMarks() {
    if (changingWeek || !weeks.BNSF) return;
    const points: { road: Road; name: string; sx: number; sy: number; c: string; r: number; hours: number | null }[] = [];
    for (const road of ROADS) {
      if (focus && road !== focus) continue;
      const c = hex(COLOUR[road]!);
      for (const [name, at] of Object.entries(terminals[road] ?? {})) {
        if (!at) continue;
        const [sx, sy] = map.toScreen(at.x * net.unit, at.y * net.unit);
        if (sx < -40 || sy < -40 || sx > map.width + 40 || sy > map.height + 40) continue;
        const hours = weeks[road].dwell[name] ?? null;
        const r = 3 + Math.sqrt(Math.max(0, hours ?? 0)) * (focus ? 1.15 : 0.8);
        points.push({ road, name, sx, sy, c, r, hours });
      }
    }
    // Adjacent yards can be less than a pixel apart at national scale.
    // Keep every marker. Prefer its right-hand label, then left, then the report.
    const area = open();
    const labels: { x: number; y: number; end: number }[] = [];
    marks.innerHTML = points.map(({ road, name, sx, sy, c, r, hours }) => {
      const text = name.replace(/,.*$/, "") + (hours === null ? "" : ` · ${dwellLabel(hours)}`);
      let label = "";
      if ((focus || map.view.scale > 1 / 900) && Math.abs(sy - area.cy) + 8 < area.height / 2) {
        const width = (measure?.measureText(text).width ?? text.length * 7) + 4;
        for (const x of [sx + r + 5, sx - r - 5 - width]) {
          const end = x + width;
          if (x < area.cx - area.width / 2 || end > area.cx + area.width / 2 ||
              labels.some(b => Math.abs(sy - b.y) < 17 && x < b.end + 3 && end + 3 > b.x) ||
              points.some(b => Math.abs(sy - b.sy) < b.r + 8 && x < b.sx + b.r && end > b.sx - b.r)) continue;
          label = `<text x="${(x - sx).toFixed(1)}" y="4">${esc(text)}</text>`;
          labels.push({ x, y: sy, end });
          break;
        }
      }
      return `<g data-terminal="${esc(name)}" data-carrier="${road}" transform="translate(${sx.toFixed(1)} ${sy.toFixed(1)})"><circle r="${r.toFixed(1)}" style="--c:${c}"/>${label || `<title>${esc(text)}</title>`}</g>`;
    }).join("");
  }

  /* ---------- The panel of reports ---------- */
  function report() {
    if (changingWeek || !weeks.BNSF || !svc) return;
    const key = generation + "/" + (focus ?? "all");
    if (panel.dataset.view !== key) {
      panel.dataset.view = key;
      panel.dataset.reportWeek = svc.weeks[w]!;
      panel.dataset.reportRoad = focus ?? "all";
      panel.innerHTML = reportHtml(svc, w, weeks, focus, focus ? NAMES[focus]! : "");
      panel.querySelectorAll<HTMLElement>("[data-row]").forEach(tr => tr.addEventListener("click", () => {
        pick(tr.dataset.row as Road);
        $(".nt-right").focus({ preventScroll: true });
      }));
    }
    // Progress and the simulation clock never rebuild a focused table or collapse an open category.
    let timed = 0, total = 0;
    for (const g of groups) {
      if (focus && g.road !== focus) continue;
      total++;
      if (g.transit !== null) timed++;
    }
    const text = engine.dataset.engine === "failed" ? "Trip timing failed. Use Retry trips above the week selector." :
      `${fixed(timed)} of ${fixed(total)} route and train type pairs timed. Departures reuse these simulated trips.`;
    const count = $("[data-timed]");
    if (count.textContent !== text) count.textContent = text;
    panel.querySelectorAll<HTMLElement>("[data-staying]").forEach(el => {
      const n = atTerminal.get(`${focus}|${el.dataset.staying}`);
      const text = n ? `· ${fixed(n)} in the simulation` : "";
      if (el.textContent !== text) el.textContent = text;
    });
  }

  /* ---------- The clock ---------- */
  const playButton = $<HTMLButtonElement>("[data-play]");
  const showClock = () => {
    const h = (((t % WEEK) + WEEK) % WEEK) / 3_600_000;
    clock.textContent = `Day ${Math.floor(h / 24) + 1}, ${String(Math.floor(h % 24)).padStart(2, "0")}:${String(Math.floor((h * 60) % 60)).padStart(2, "0")}`;
  };
  let lastFrame = 0, lastPanel = 0, mapFrame = 0;
  function frame(now: number) {
    if (!playing) return;
    const dt = Math.min(0.1, (now - (lastFrame || now)) / 1000);
    lastFrame = now;
    t = (t + dt * pace * 3_600_000) % WEEK;
    showClock();
    drawTrains();
    if (now - lastPanel > 1500 && focus) (lastPanel = now), report();
    mapFrame = requestAnimationFrame(frame);
  }
  const play = (requested: boolean) => {
    // A ride's saved play setting can predate a failed replay or a hidden tab.
    const on = requested && !document.hidden && !retry.isConnected;
    playing = on;
    // Retain the exact simulation instant when paused. Multiple trains can
    // arrive or depart within a single minute on the displayed clock.
    if (on) delete clock.dataset.pausedAt;
    else clock.dataset.pausedAt = String(t);
    playButton.setAttribute("aria-pressed", String(on));
    playButton.setAttribute("aria-label", on ? "Pause" : "Play");
    lastFrame = 0;
    cancelAnimationFrame(mapFrame);
    if (on) mapFrame = requestAnimationFrame(frame);
  };
  playButton.addEventListener("click", () => play(!playing));
  root.querySelectorAll<HTMLButtonElement>("[data-pace]").forEach((b) =>
    b.addEventListener("click", () => {
      pace = +b.dataset.pace!;
      pressed("[data-pace]", (o) => o === b);
    }),
  );
  document.addEventListener("visibilitychange", () => document.hidden && playing && play(false));
  showClock();
  slider.disabled = false;
  say("");
  // The clock runs while the kernel works: each train joins the map as soon as its trip is timed.
  play(!matchMedia("(prefers-reduced-motion: reduce)").matches);
  await selectWeek(false);
}

const root = document.querySelector<HTMLElement>("[data-national]");
if (root) {
  const followBookmark = () => {
    const target = trainTarget(location);
    if (target) location.replace(target);
    return !!target;
  };
  if (!followBookmark()) {
    window.addEventListener("hashchange", followBookmark);
    void mount(root);
  }
}

/** The 3D section of the page: tabs, choices, instruments, labels and the camera, joined to the stage. */
import * as T from "three";
import { FINAL } from "../../../tools/public_rail/final_drive.js";
import { fixed, scrub } from "../client/util";
import { PAD, chart as chartOf, type Chart } from "./charts";
import { CARS, PSI, SCENES, against, ask, clock, cutout, doing, enginesFor, finding, opening, scene, spanOf, type Journey, type Picks, type SceneId, type ShotName } from "./scenes";
import { Stage, type Urls } from "./stage";
import type { Trial, Trip } from "./types";

const MPH = 2.23694, ATM = 101_325;
const V = (x: number, y: number, z: number) => new T.Vector3(x, y, z);
const marked = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/\*(.+?)\*/g, '<em class="g">$1</em>');
interface Pin {
  p: T.Vector3;
  big: string;
  small: string;
  /** Which half of a split picture it belongs to. */
  on: "xray" | "both";
}
const CUTAWAY = { slide: "wheel", gears: "motor", lift: "pair" } as const;

export async function start(root: HTMLElement, urls: Urls, still: boolean) {
  const $ = <E extends Element = HTMLElement>(s: string) => root.querySelector<E>(s)!;
  const $$ = <E extends Element = HTMLElement>(s: string) => [...root.querySelectorAll<E>(s)];
  const small = matchMedia("(pointer: coarse)").matches || innerWidth < 900;
  const view = $("[data-view]"), frame = $("[data-frame]"), side = $("[data-side]");
  const stage = new Stage(view, urls, small ? { pixels: 1.1e6, shadow: 1024, reach: 750, grass: 30, spikes: false, detail: 26 } : { pixels: 2.6e6, shadow: 2048, reach: 1100, grass: 75, spikes: true, detail: 40 });
  await stage.open();

  let id = (root.dataset.scene as SceneId) ?? "ride";
  const picks = Object.fromEntries(SCENES.map((s) => [s.id, opening(s)])) as Record<SceneId, Picks>;
  stage.prepare(CARS[picks[id].car ?? "tank"]![0]);
  let pace = 1;
  let drawn: Chart | null = null;
  /** The scene and choices the run on the stage belongs to. The tabs move on before the next answer arrives. */
  let live = id, chosen = picks[id];

  /* ---------- Solving ---------- */
  const answers = new Map<string, Trial | Trip>();
  let turn = 0;
  let busy: Promise<unknown> = Promise.resolve();
  /** Runs one request at a time and drops those the visitor has already moved on from. */
  function solve(which: SceneId, p: Picks, mine: number): Promise<Trial | Trip | null> {
    const request = { ...ask(which, p), car: CARS[p.car ?? "tank"]![0] };
    const key = JSON.stringify(request);
    const known = answers.get(key);
    if (known) return Promise.resolve(known);
    const job = busy.then(async () => {
      if (mine !== turn) return null;
      const got = answers.get(key) ?? ((await stage.solve(request as any)) as Trial | Trip);
      answers.set(key, got);
      // Sixty cars for twelve seconds is a few megabytes, so only recent runs are kept.
      if (answers.size > 14) answers.delete(answers.keys().next().value!);
      return got;
    });
    busy = job.catch(() => {});
    return job;
  }
  // By class: three.js marks its canvas with a data-engine attribute of its own.
  const lamp = $(".engine"), ran = $("[data-ran]"), says = $("[data-finding]");
  let told = says.innerHTML;
  /** Puts a finding on the page. The same one twice would be read aloud twice. */
  const tell = (text: string) => {
    const html = marked(text);
    if (html !== told) says.innerHTML = told = html;
  };
  let latest = Promise.resolve(), ready = false;
  const update = () => (latest = run());
  /** Solves the scene and choices on show and puts them on the stage, unless something newer takes its place. */
  async function run() {
    const mine = ++turn, p = { ...picks[id] };
    lamp.dataset.engine = "busy";
    frame.dataset.busy = "";
    ran.textContent = id === "ride" ? "Planning the trip" : "Solving every quarter millisecond";
    try {
      const run = await solve(id, p, mine);
      if (!run || mine !== turn) return;
      if (run.kind === "trip" && run.failure) {
        tell(finding(id, p, run, null));
        ran.textContent = "The train stalled";
        return;
      }
      const arrived = present(run as Trial | Journey, p);
      if (ready) {
        if (arrived) {
          shoot(scene(id).shots[0]![0], 2.2);
          place(middle());
        }
        if (!still) play(true);
      }
      const rival = against(id, p), other = rival && (await solve(id, rival, mine));
      if (mine !== turn) return;
      tell(finding(id, p, run, other));
      root.dataset.solved = id;
    } catch (error) {
      if (mine !== turn) return;
      console.error(error);
      lamp.dataset.engine = "failed";
      ran.textContent = "That run didn’t finish. Pick another setting to try again.";
    } finally {
      if (mine === turn) {
        delete frame.dataset.busy;
        if (lamp.dataset.engine === "busy") lamp.dataset.engine = "done";
      }
    }
  }

  /** Shows a run. Says whether it's another scene's than the one before, so the camera has to move. */
  function present(run: Trial | Journey, p: Picks) {
    const cars = +(p.cars ?? 18), long = run.kind === "trip", arriving = !stage.run || live !== id;
    // The same journey carries on from the same place when only the train or the speed changes.
    const place = long && !arriving && stage.run?.kind === "trip" ? stage.head : null;
    const c = long ? { from: 0, to: run.seconds, rate: () => pace } : clock(id, run);
    // A changed setting is compared at the same moment, unless that moment has already played out in the new run.
    const again = arriving || stage.time < c.from || stage.time > c.to - 0.05 * (c.to - c.from);
    live = id;
    chosen = p;
    stage.rate = c.rate;
    stage.link = !long && run.peak.buff_N > run.peak.draft_N ? run.peak.buff_link! - 1 : !long && run.peak.draft_link ? run.peak.draft_link - 1 : 0;
    stage.show(run, {
      car: CARS[p.car ?? "tank"]![0],
      order: long ? stage.consist(enginesFor(cars), cars, CARS[p.car!]![0]) : undefined,
      cutaway: id in CUTAWAY ? CUTAWAY[id as keyof typeof CUTAWAY] : null,
      gears: id === "gears" ? +p.gap! : id === "lift" ? 0.6 : undefined,
      time: again && !long ? c.from : undefined,
      from: c.from,
      to: c.to,
    });
    if (long) stage.seek(stage.when(place ?? overItself()));
    drawn = chartOf(id, stage, p);
    paintChart();
    const legend = $("[data-legend]");
    legend.replaceChildren(...drawn.legend.map(([text, colour]) => {
      const li = document.createElement("li");
      li.textContent = text;
      li.style.setProperty("--k", colour);
      return li;
    }));
    slider.setAttribute("aria-label", drawn.says);
    slider.setAttribute("aria-valuemin", String(drawn.from));
    slider.setAttribute("aria-valuemax", String(drawn.to));
    const facts = long
      ? ["112 km", `${stage.train!.bodies.length} vehicles`]
      : [`${run.steps.toLocaleString("en-US")} steps`, `${run.vehicles} vehicles`];
    ran.replaceChildren(...[...facts, run.ms < 1000 ? `${Math.max(1, Math.round(run.ms))} ms` : `${(run.ms / 1000).toFixed(1)} s`].map((t) => {
      const b = document.createElement("b");
      b.textContent = t;
      return b;
    }));
    stage.onFrame();
    return arriving;
  }
  /** Just short of the bridge, so the head passes over the train's own tail a few seconds later. */
  function overItself() {
    const [under, over] = stage.line.source.cross as [number, number];
    return over - (stage.train!.length > over - under ? 40 : 260);
  }

  /* ---------- The divider ---------- */
  const wipe = $("[data-wipe]");
  let split = 1;
  const open = () => Math.max(1, view.clientWidth - stage.view.inset);
  /** Where the divider rests: about halfway, but clear of the teeth in contact, whose stress the x-ray shows. */
  const middle = () => ((stage.shot === "teeth" ? 0.3 : id in CUTAWAY ? 0.62 : 0.5) * open()) / view.clientWidth;
  function place(to: number, at_once = still) {
    split = to;
    if (at_once) stage.view.split = to;
    for (const b of $$("[data-look] button")) b.setAttribute("aria-pressed", String(b.dataset.v === (to > 0.97 ? "day" : to < 0.03 ? "xray" : "split")));
    wipe.setAttribute("aria-valuenow", String(Math.round(to * 100)));
    stage.view.wake();
  }
  $("[data-look]").addEventListener("click", (e) => {
    const v = (e.target as Element).closest<HTMLElement>("button")?.dataset.v;
    if (v) place(v === "day" ? 1 : v === "xray" ? 0 : middle());
  });
  wipe.addEventListener("pointerdown", (e) => {
    e.stopPropagation();
    e.preventDefault();
    wipe.setPointerCapture(e.pointerId);
    wipe.focus({ preventScroll: true });
    const move = (m: PointerEvent) => {
      const box = view.getBoundingClientRect();
      place(Math.min(1, Math.max(0, (m.clientX - box.left) / box.width)), true);
    };
    const end = () => {
      wipe.removeEventListener("pointermove", move);
      wipe.removeEventListener("pointerup", end);
      wipe.removeEventListener("pointercancel", end);
    };
    wipe.addEventListener("pointermove", move);
    wipe.addEventListener("pointerup", end);
    wipe.addEventListener("pointercancel", end);
  });
  wipe.addEventListener("keydown", (e) => {
    const by = { ArrowLeft: -0.04, ArrowRight: 0.04, Home: -1, End: 1 }[e.key];
    if (by === undefined) return;
    e.preventDefault();
    e.stopPropagation();
    place(Math.min(1, Math.max(0, split + by)), true);
  });

  /* ---------- The camera ---------- */
  const shots = $$("[data-shot]");
  function shoot(name: ShotName, seconds?: number) {
    for (const b of shots) b.setAttribute("aria-pressed", String(b.dataset.shot === name));
    if (name === "loop" && stage.run?.kind === "trip") {
      const [under, over] = stage.line.source.cross as [number, number];
      if (stage.head < under || stage.tail > over) stage.seek(stage.when(overItself()));
    }
    const resting = Math.abs(split - middle()) < 0.01;
    stage.go(name, still ? 0 : seconds);
    if (resting) place(middle());
  }
  for (const b of shots) b.addEventListener("click", () => shoot(b.dataset.shot as ShotName));
  const touches = new Map<number, { x: number; y: number }>();
  const span = () => {
    const [a, b] = [...touches.values()];
    return a && b ? Math.hypot(a.x - b.x, a.y - b.y) : 0;
  };
  view.addEventListener("pointerdown", (e) => {
    if (e.button || (e.target as Element).closest("button, a, [data-wipe]")) return;
    touches.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (e.pointerType !== "touch") view.setPointerCapture(e.pointerId);
    view.dataset.held = "";
  });
  view.addEventListener("pointermove", (e) => {
    const was = touches.get(e.pointerId);
    if (!was) return;
    const before = span();
    touches.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (touches.size === 2) stage.view.rig.zoom(Math.max(1, before) / Math.max(1, span()));
    else stage.view.rig.turn((e.clientX - was.x) * 0.0055, (e.clientY - was.y) * 0.0042);
    stage.view.wake();
  });
  const letGo = (e: PointerEvent) => {
    touches.delete(e.pointerId);
    if (!touches.size) delete view.dataset.held;
  };
  for (const type of ["pointerup", "pointercancel", "lostpointercapture"] as const) view.addEventListener(type, letGo);
  view.addEventListener("wheel", (e) => {
    // A plain scroll belongs to the page. A pinch on a trackpad arrives as a wheel with Ctrl held.
    if (!e.ctrlKey && !root.classList.contains("big")) return;
    e.preventDefault();
    stage.view.rig.zoom(Math.exp(Math.max(-40, Math.min(40, e.deltaY)) * (e.ctrlKey ? 0.012 : 0.003)));
    stage.view.wake();
  }, { passive: false });
  view.addEventListener("keydown", (e) => {
    if (e.target !== view) return;
    const { rig } = stage.view;
    const moves: Record<string, () => void> = {
      ArrowLeft: () => rig.turn(0.14, 0), ArrowRight: () => rig.turn(-0.14, 0), ArrowUp: () => rig.turn(0, 0.09), ArrowDown: () => rig.turn(0, -0.09),
      "+": () => rig.zoom(0.85), "=": () => rig.zoom(0.85), "-": () => rig.zoom(1.18), " ": () => play(!stage.playing),
    };
    const run = moves[e.key];
    if (!run) return;
    e.preventDefault();
    run();
    stage.view.wake();
  });
  for (const b of $$("[data-zoom]")) b.addEventListener("click", () => (stage.view.rig.zoom(b.dataset.zoom === "in" ? 0.78 : 1.28), stage.view.wake()));
  const dusk = $("[data-dusk]");
  dusk.addEventListener("click", () => {
    stage.view.dusk = !stage.view.dusk;
    dusk.setAttribute("aria-pressed", String(stage.view.dusk));
    stage.view.wake();
  });
  const grow = $("[data-grow]");
  /** The rest of the page, which the keyboard mustn't wander into while the stage covers it. */
  let covered: HTMLElement[] = [];
  function big(on: boolean) {
    for (const e of covered) e.inert = false;
    covered = [];
    if (on)
      for (let e: HTMLElement = frame; e !== document.body; e = e.parentElement!)
        for (const s of e.parentElement!.children) if (s !== e && s instanceof HTMLElement && !s.inert) (s.inert = true), covered.push(s);
    root.classList.toggle("big", on);
    document.documentElement.classList.toggle("locked", on);
    grow.setAttribute("aria-pressed", String(on));
    grow.setAttribute("aria-label", on ? "Leave full screen" : "Fill the screen");
    if (!on) grow.focus({ preventScroll: true });
  }
  grow.addEventListener("click", () => big(!root.classList.contains("big")));
  addEventListener("keydown", (e) => {
    if (e.key === "Escape" && root.classList.contains("big")) big(false);
  });

  /* ---------- The timeline ---------- */
  const slider = $("[data-timeline]"), canvas = $<HTMLCanvasElement>("[data-chart]"), head = $("[data-head]");
  const button = $<HTMLButtonElement>("[data-play]");
  let left = 0;
  const box = () => ({ left, top: PAD.top, width: slider.clientWidth - left - 1, height: slider.clientHeight - PAD.top - PAD.bottom });
  function paintChart() {
    if (!drawn || !slider.clientWidth) return;
    left = slider.clientWidth > 700 ? 58 : 0;
    const ratio = Math.min(2, devicePixelRatio || 1), w = slider.clientWidth, h = slider.clientHeight;
    canvas.width = Math.round(w * ratio);
    canvas.height = Math.round(h * ratio);
    const g = canvas.getContext("2d")!, b = box(), { from, to } = drawn;
    g.setTransform(ratio, 0, 0, ratio, 0, 0);
    drawn.draw(g, { ...b, x: (v) => b.left + ((v - from) / (to - from)) * b.width });
    head.style.height = `${b.height + 6}px`;
  }
  new ResizeObserver(() => requestAnimationFrame(() => (measure(), paintChart(), stage.view.wake()))).observe(frame);
  scrub(slider, (x) => {
    if (!drawn) return;
    const b = box();
    drawn.go(drawn.from + Math.min(1, Math.max(0, (x - b.left) / b.width)) * (drawn.to - drawn.from));
  });
  slider.addEventListener("keydown", (e) => {
    if (!drawn) return;
    const { from, to, step } = drawn, by = { ArrowLeft: -step, ArrowDown: -step, ArrowRight: step, ArrowUp: step, PageDown: -step * 10, PageUp: step * 10, Home: -Infinity, End: Infinity }[e.key];
    if (by === undefined) return;
    e.preventDefault();
    drawn.go(Math.min(to, Math.max(from, drawn.at() + by)));
  });
  function play(on: boolean) {
    button.dataset.on = String(on);
    button.setAttribute("aria-label", on ? "Pause" : "Play");
    stage.play(on);
  }
  button.addEventListener("click", () => play(!stage.playing));
  const paces = $("[data-seg='pace']");
  paces.addEventListener("click", (e) => {
    const v = (e.target as Element).closest<HTMLElement>("button")?.dataset.v;
    if (!v) return;
    pace = +v;
    for (const b of paces.querySelectorAll<HTMLElement>("button")) b.setAttribute("aria-pressed", String(b.dataset.v === v));
    play(true);
  });

  /* ---------- Readings ---------- */
  const shown = new Map<Element, string>();
  const put = (e: Element, text: string) => {
    if (shown.get(e) === text) return;
    shown.set(e, text);
    e.textContent = text;
  };
  const reads = Object.fromEntries($$("[data-reads] [data-read]").map((e) => [`${e.closest<HTMLElement>("[data-reads]")!.dataset.reads}.${e.dataset.read}`, e]));
  const read = (name: string, text: string) => put(reads[`${live}.${name}`]!, text);
  const clockText = $("[data-clock]"), now = $("[data-now]"), slowed = $("[data-slowed]");
  let spoken = 0;
  /** The hardest pull and squeeze in the train at this moment, and where they are. */
  function extremes(run: Trial) {
    let pull = 0, push = 0, pullAt = 0, pushAt = 0;
    for (let k = 0; k < run.couplers; k++) {
      const f = stage.at(run.force, run.couplers, k);
      if (f > pull) (pull = f), (pullAt = k);
      if (f < push) (push = f), (pushAt = k);
    }
    return { pull, push, pullAt, pushAt };
  }
  const psi = (run: Trial, car: number) => Math.max(0, (stage.at(run.air!.cylinder, run.cars, car) - ATM) / PSI);
  function instruments() {
    const { run, time: t } = stage;
    if (!run || !drawn) return;
    const p = chosen;
    if (run.kind === "trip") {
      const { station: s, speed, gallons, waiting } = stage.travel();
      read("speed", fixed(speed * MPH, 0));
      read("grade", fixed(((stage.world.at(s + 40).y - stage.world.at(s - 40).y) / 80) * 100, 1));
      read("fuel", fixed(gallons, 0));
      put(clockText, `km ${(s / 1000).toFixed(1)}`);
      put(now, waiting ? "Waiting" : `${spanOf(t)} out`);
      put(slowed, "");
    } else {
      const mph = stage.at(run.speed, 1, 0) * MPH;
      if (live === "power") {
        const { pull, push } = extremes(run);
        read("pull", fixed(pull / 1000, 0));
        read("push", fixed(Math.abs(push) / 1000, 0));
        read("speed", fixed(mph, 1));
      } else if (live === "brakes") {
        let on = 0;
        for (let c = 0; c < run.cars; c++) if (stage.at(run.air!.stroke, run.cars, c) > 0.0995) on++;
        read("braking", `${on} of ${run.cars}`);
        read("head", fixed(psi(run, 0), 1));
        read("tail", fixed(psi(run, run.cars - 1), 1));
      } else if (live === "slide") {
        const a = run.wheels!.axles[0]!;
        read("car", fixed(stage.fine("speed") * MPH, 1));
        read("rim", fixed(Math.max(0, stage.fine("omega") * run.wheels!.radius * MPH), 1));
        const slid = a.lock === null || t < a.lock ? 0 : stage.at(run.distance, run.vehicles, 1, Math.min(t, a.restart ?? t)) - stage.at(run.distance, run.vehicles, 1, a.lock);
        read("slid", fixed(Math.min(a.slid || 0, Math.max(0, slid)), 1));
      } else if (live === "gears") {
        const q = stage.fine("torque");
        read("torque", fixed(q / 1000, 1));
        read("face", Math.abs(q) < 60 ? "Crossing over" : q > 0 ? "Pulling side" : "Braking side");
        read("root", stage.teeth ? fixed(stage.teeth.root / 1e6, 0) : "–");
      } else {
        read("left", fixed(stage.fine("left") / 1000, 0));
        read("right", fixed(stage.fine("right") / 1000, 0));
        read("gap", fixed(stage.fine("rightGap") * 1000, 1));
      }
      const rate = stage.rate(t);
      put(clockText, `${t.toFixed(rate < 0.5 || stage.to - stage.from < 4 ? 3 : 1)} s`);
      put(now, doing(live, p, t));
      put(slowed, rate < 0.95 ? `Slowed ${Math.round(1 / rate)}×` : "");
    }
    const v = drawn.at(), b = box();
    head.style.transform = `translateX(${b.left + ((v - drawn.from) / (drawn.to - drawn.from)) * b.width}px)`;
    if (!stage.playing || performance.now() - spoken > 400) {
      spoken = performance.now();
      slider.setAttribute("aria-valuenow", v.toFixed(3));
      slider.setAttribute("aria-valuetext", drawn.words(v));
    }
  }

  /* ---------- Labels in the picture ---------- */
  function pins(): Pin[] {
    const { run, world, train, time: t } = stage, p = chosen, out: Pin[] = [];
    if (!run || !train) return out;
    const over = (slot: number, up: number) => V(0, up, 0).applyQuaternion(train.bodies[slot].quaternion).add(train.bodies[slot].position);
    if (run.kind === "trip") {
      const [under, cross] = stage.line.source.cross as [number, number];
      const at = world.at(cross).sub(world.base);
      at.y += 7;
      if (stage.head > cross && stage.tail < under) out.push({ p: at, big: `${fixed(train.length)} m of train`, small: "passes over itself", on: "both" });
      else if (stage.head > under - 900 && stage.tail < cross + 900) out.push({ p: at, big: "Tehachapi Loop", small: "23 m between the tracks", on: "both" });
      return out;
    }
    if (live === "power") {
      const { pull, push, pullAt, pushAt } = extremes(run), hard = pull > -push ? pull : push, k = pull > -push ? pullAt : pushAt;
      if (Math.abs(hard) > 60_000) out.push({ p: train.top(k, hard), big: `${fixed(Math.abs(hard) / 1000)} kN`, small: `${hard > 0 ? "pulling" : "squeezing"} coupler ${k + 1}`, on: "xray" });
      const late = p.place === "spread" ? +p.delay! : 0;
      for (const [sent, still_] of [[6, "Still coasting"], [4, "Still pulling"]] as const)
        if (t >= sent && t < sent + late) {
          // A second order can be on its way before the first has landed.
          const doing_ = sent === 6 && t < 4 + late ? "Still pulling" : still_;
          train.bodies.forEach((g: any, slot: number) => g.unit > 0 && out.push({ p: over(slot, 5.4), big: doing_, small: `order lands in ${(sent === 6 && t < 4 + late ? 4 + late - t : sent + late - t).toFixed(1)} s`, on: "both" }));
          break;
        }
    } else if (live === "brakes") {
      const n = run.vehicles - run.cars;
      let newest = -1, when = -1;
      run.air!.contact.forEach((c, i) => c !== null && c <= t && c >= when && ((newest = i), (when = c)));
      if (newest >= 0) out.push({ p: over(n + newest, 7.5), big: `Car ${newest + 1}`, small: t - when < 1.2 ? "starts braking" : "latest to brake", on: "both" });
      else if (t >= 1) out.push({ p: over(0, 7.5), big: "Signal sent", small: `pipe drops ${p.drop} psi`, on: "both" });
      if (p.then === "isolate") out.push({ p: over(n + cutout(run.cars) - 1, 5.4), big: `Car ${cutout(run.cars)}`, small: "cut out", on: "both" });
    } else {
      const { bogie, wheel } = stage.opened(CUTAWAY[live as keyof typeof CUTAWAY]);
      const spot = (x: number, y: number, z: number) => V(wheel.position.x + x, wheel.position.y + y, z).applyMatrix4(bogie.matrixWorld);
      if (live === "slide") {
        const a = run.wheels!.axles[0]!, held = a.lock !== null && t >= a.lock && t < (a.restart ?? Infinity);
        out.push({ p: spot(0.2, 0.3, 0.8), big: held ? "Locked" : "Turning", small: held ? "sliding on its tread" : `${fixed(Math.max(0, stage.fine("omega") * run.wheels!.radius * MPH), 1)} mph at the rim`, on: "both" });
        out.push({ p: spot(-0.55, 0.06, 0.75), big: `${fixed(psi(run, 0), 0)} psi`, small: "in the brake cylinder", on: "both" });
      } else if (live === "gears") {
        out.push({ p: spot(-0.44, -0.02, 0.62), big: "Motor pinion", small: "20 teeth", on: "both" });
        out.push({ p: spot(0.33, -0.12, 0.62), big: "Axle gear", small: "83 teeth", on: "both" });
        const [most] = [...(stage.teeth?.contacts ?? [])].sort((a, b) => b.newtons - a.newtons);
        if (most) out.push({ p: spot(most.x - FINAL.centers_m, most.y, FINAL.z + FINAL.face_m / 2), big: `${fixed(most.newtons / 1000)} kN`, small: "on this tooth", on: "xray" });
      } else {
        for (const [sign, name] of [[1, "right"], [-1, "left"]] as const) {
          const gap = sign > 0 ? stage.fine("rightGap") * 1000 : 0;
          out.push({ p: spot(0, 0.4, sign * 0.76), big: gap > 0.05 ? `${gap.toFixed(1)} mm up` : `${fixed(stage.fine(name) / 1000)} kN`, small: `on the ${name} rail`.replace("on", gap > 0.05 ? "off" : "on"), on: "both" });
        }
        const { rollers } = stage;
        if (rollers?.mesh.visible) out.push({ p: rollers.busiest.at.clone(), big: `${fixed(rollers.busiest.newtons / 1000)} kN`, small: "on this roller", on: "xray" });
      }
    }
    return out;
  }
  const layer = $("[data-pins]");
  const pool: { node: HTMLElement; big: Element; small: Element }[] = [];
  const tools = [...frame.querySelectorAll<HTMLElement>(".view-top > *")];
  function label() {
    const over = layer.getBoundingClientRect(), covered = tools.map((e) => e.getBoundingClientRect()).filter((b) => b.width);
    const list = pins(), [w, h] = stage.view.size, line = stage.view.split * w, taken: [number, number][] = [];
    let n = 0;
    for (const pin of list) {
      const at = stage.view.project(pin.p);
      if (!at || (pin.on === "xray" && at[0] < line) || at[0] > w - stage.view.inset - 8) continue;
      // Near an edge, or behind the divider's handle, the words slide aside and the pin stays put.
      const edge = w - stage.view.inset - 78, clear = 108;
      let x = at[0];
      if (split > 0 && split < 1 && Math.abs(at[1] - 40 - h / 2) < 50 && Math.abs(x - line) < clear) x = x < line ? line - clear : line + clear;
      x = Math.min(edge, Math.max(78, x));
      // Words that would be cut off at the top, or would cover another label's, are left out.
      if (at[1] < 74 || covered.some((b) => at[1] - 62 < b.bottom - over.top && x + 56 > b.left - over.left && x - 56 < b.right - over.left)) continue;
      if (taken.some(([a, b]) => Math.abs(a - x) < 130 && Math.abs(b - at[1]) < 44)) continue;
      taken.push([x, at[1]]);
      if (!pool[n]) {
        const node = document.createElement("p"), big = document.createElement("b"), small_ = document.createElement("span");
        node.append(big, small_);
        layer.append(node);
        pool.push({ node, big, small: small_ });
      }
      const { node, big, small: sub } = pool[n++]!;
      put(big, pin.big);
      put(sub, pin.small);
      node.style.transform = `translate(${at[0].toFixed(1)}px,${at[1].toFixed(1)}px)`;
      node.style.setProperty("--in", `${(x - at[0]).toFixed(0)}px`);
      node.hidden = false;
    }
    for (; n < pool.length; n++) pool[n]!.node.hidden = true;
  }

  stage.onFrame = () => {
    const { view: v } = stage, gap = split - v.split;
    if (Math.abs(gap) > 0.0008) {
      v.split += gap * 0.14;
      requestAnimationFrame(v.wake);
    } else v.split = split;
    wipe.style.transform = `translateX(${(v.split * v.size[0]).toFixed(1)}px)`;
    frame.style.setProperty("--split", String(v.split));
    instruments();
  };
  stage.view.after = label;

  /* ---------- Choosing ---------- */
  function measure() {
    // On a wide window the controls sit over the right of the picture, so the subject moves left.
    const over = side.offsetWidth > 0 && getComputedStyle(side).position === "absolute";
    const inset = over ? view.getBoundingClientRect().right - side.getBoundingClientRect().left : 0;
    if (Math.abs(inset - stage.view.inset) < 1) return;
    const centered = Math.abs(split - middle()) < 0.01;
    stage.view.inset = inset;
    if (centered) place(middle(), true);
  }
  const tabs = $$<HTMLButtonElement>("[role='tab'][data-scene]");
  function choose(next: SceneId, first = false) {
    if (next === id && !first) return;
    id = next;
    root.dataset.scene = id;
    const s = scene(id);
    for (const t of tabs) {
      const on = t.dataset.scene === id;
      t.setAttribute("aria-selected", String(on));
      t.tabIndex = on ? 0 : -1;
      if (on && !first) t.parentElement!.scrollTo({ left: t.offsetLeft - (t.parentElement!.clientWidth - t.offsetWidth) / 2, behavior: still ? "auto" : "smooth" });
    }
    for (const e of $$("[data-for]")) e.hidden = e.dataset.for !== id;
    $("[data-say]").textContent = s.say;
    if (first) return;
    tell(answered(id) ? s.first : s.name);
    void update();
  }
  /** Whether the choices are still the ones the page opened with, so its printed finding holds. */
  const answered = (which: SceneId) => JSON.stringify(picks[which]) === JSON.stringify(opening(scene(which)));
  for (const t of tabs) t.addEventListener("click", () => choose(t.dataset.scene as SceneId));
  $("[role='tablist']").addEventListener("keydown", (e) => {
    const k = tabs.findIndex((t) => t.dataset.scene === id), to = { ArrowRight: k + 1, ArrowLeft: k - 1, Home: 0, End: tabs.length - 1 }[(e as KeyboardEvent).key];
    if (to === undefined) return;
    e.preventDefault();
    const t = tabs[(to + tabs.length) % tabs.length]!;
    t.focus();
    choose(t.dataset.scene as SceneId);
  });
  function dim() {
    for (const s of SCENES)
      for (const k of s.knobs)
        if (k.when) for (const b of $$<HTMLButtonElement>(`[data-for="${s.id}"] [data-knob="${k.id}"] button`)) b.disabled = !k.when(picks[s.id]);
  }
  side.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLElement>("[data-knob] button");
    if (!b) return;
    const knob = b.closest<HTMLElement>("[data-knob]")!;
    if (picks[id][knob.dataset.knob!] === b.dataset.v) return;
    picks[id][knob.dataset.knob!] = b.dataset.v!;
    for (const o of knob.querySelectorAll<HTMLElement>("button")) o.setAttribute("aria-pressed", String(o === b));
    dim();
    void update();
  });
  /** Links elsewhere on the page can open a scene: #twin-brakes. */
  const linked = () => {
    const to = /^#twin-(\w+)$/.exec(location.hash)?.[1];
    if (to && SCENES.some((s) => s.id === to)) choose(to as SceneId);
  };
  addEventListener("hashchange", linked);
  document.addEventListener("click", (e) => {
    const a = (e.target as Element).closest<HTMLAnchorElement>('a[href^="#twin-"]');
    if (a && a.hash === location.hash) linked();
  });

  /* ---------- Opening ---------- */
  dim();
  choose(id, true);
  measure();
  void update();
  // A visitor may already have picked another scene, which takes the first one's place.
  for (let last: unknown; last !== latest; ) await (last = latest);
  if (!stage.train) throw Error("The first run didn’t finish");
  shoot(scene(id).shots[0]![0], 0);
  place(still ? middle() : 1, true);
  ready = true;
  await stage.settle();
  stage.view.onLost = () => root.classList.remove("live");
  stage.view.onBack = () => root.classList.add("live");
  root.classList.add("live");
  // For scripts/stage_stills.mjs, which photographs the stage for the thumbnails and share cards.
  (window as any).__stage = { stage, place, shoot };
  if (!still) {
    play(true);
    // Daylight first, then the divider slides in to show there's something under it.
    setTimeout(() => split === 1 && place(middle()), 900);
  }
  linked();
}

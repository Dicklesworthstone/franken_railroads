/**
 * Chapter 5: a small gym. The action is a departure and a speed limit, the score is the crew pay the engine
 * reports, and a plan the engine refuses has no score. Every point of the terrain is one full run.
 */
import { command, drop, strip, threads } from "./engine";
import { PLAN, cards, line } from "./plan";
import { onWidth, setRange, whenSeen } from "./util";

const LEAVE = Array.from({ length: 31 }, (_, i) => i * 2);
const LIMIT = Array.from({ length: 25 }, (_, i) => 26 + i);
const W = LEAVE.length, H = LIMIT.length;
const START = 10 * W;
const dollars = (cents: number) => `$${(cents / 100).toFixed(2)}`;
const plan = (i: number) => `+${LEAVE[i % W]} min, ${LIMIT[Math.floor(i / W)]} mph`;
/** A small seeded generator, so a pair of agents can be replayed. */
const random = (seed: number) => () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
type Agent = "greedy" | "scout";
interface Walk {
  path: number[];
  best: number;
  asked: Set<number>;
}

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const canvas = $<HTMLCanvasElement>("canvas"), pen = canvas.getContext("2d")!;
  const bar = strip(root);
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const inputs = { leave: $<HTMLInputElement>('[data-range="mine"] input'), limit: $<HTMLInputElement>('[data-range="pace"] input') };
  let seed = PLAN.seed;
  /** Cents of crew pay, null for a refusal, undefined until the run comes back. */
  let pay: (number | null | undefined)[] = Array(W * H).fill(undefined);
  let round = 0, chance = 7;
  let mine = 5 * 1 + 18 * W;
  const walks: Partial<Record<Agent, Walk>> = {};
  const shown: Record<Agent, number> = { greedy: 0, scout: 0 };
  let turn = -0.62, width = 0, height = 0, frame = 0;
  let lo = 24_000, hi = 32_500;

  /* ---------- The terrain ---------- */
  const lift = (cents: number) => Math.max(0, Math.min(1, (hi - cents) / (hi - lo)));
  function place(i: number, z: number): [number, number, number] {
    const u = ((i % W) / (W - 1) - 0.5) * 1.34, v = (Math.floor(i / W) / (H - 1) - 0.5) * 1;
    const c = Math.cos(turn), s = Math.sin(turn);
    const x = u * c - v * s, y = u * s + v * c;
    // The ground is 1.67 across at most, whichever way it is turned.
    const size = Math.min(width * 0.575, height * 1.12);
    return [width / 2 + x * size, height * 0.655 + y * size * 0.42 - z * height * 0.42, y];
  }
  const STOPS: [number, number, number][] = [[38, 26, 58], [112, 48, 104], [214, 84, 92], [255, 160, 92], [255, 232, 158]];
  function shade(z: number, light: number) {
    const at = Math.min(3.999, Math.max(0, z * 4)), k = Math.floor(at), f = at - k;
    const c = STOPS[k]!.map((a, n) => Math.round((a + (STOPS[k + 1]![n]! - a) * f) * light));
    return `rgb(${c.join(" ")})`;
  }
  const high = (i: number) => {
    const p = pay[i];
    return p == null ? 0 : 0.06 + 0.94 * lift(p) ** 1.35;
  };
  function draw() {
    frame = 0;
    if (!width) return;
    pen.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
    pen.clearRect(0, 0, width, height);
    const quads: { at: number; path: [number, number, number][]; fill: string; edge: string }[] = [];
    for (let r = 0; r < H - 1; r++)
      for (let c = 0; c < W - 1; c++) {
        const ids = [r * W + c, r * W + c + 1, (r + 1) * W + c + 1, (r + 1) * W + c];
        const known = ids.every((i) => pay[i] !== undefined), refused = ids.some((i) => pay[i] === null);
        const zs = ids.map((i) => (known && !refused ? high(i) : 0));
        const path = ids.map((i, k) => place(i, zs[k]!));
        const z = zs.reduce((a, b) => a + b) / 4;
        const light = 0.86 + Math.max(-0.3, Math.min(0.3, (zs[1]! + zs[2]! - zs[0]! - zs[3]!) * 1.5));
        quads.push({
          at: path.reduce((n, p) => n + p[2], 0),
          path,
          fill: !known ? "rgb(255 240 225 / .03)" : refused ? "rgb(255 106 82 / .12)" : shade(z, light),
          edge: !known ? "rgb(255 240 225 / .09)" : refused ? "rgb(255 106 82 / .34)" : "rgb(12 9 14 / .34)",
        });
      }
    quads.sort((a, b) => a.at - b.at);
    pen.lineWidth = 0.7;
    for (const q of quads) {
      pen.beginPath();
      for (const [x, y] of q.path) pen.lineTo(x, y);
      pen.closePath();
      pen.fillStyle = q.fill;
      pen.fill();
      pen.strokeStyle = q.edge;
      pen.stroke();
    }
    edges();
    for (const name of ["greedy", "scout"] as const) {
      const w = walks[name];
      if (!w) continue;
      const colour = name === "greedy" ? "#ffd166" : "#7ef0ff";
      const points = w.path.slice(0, shown[name]);
      if (!points.length) continue;
      pen.strokeStyle = colour;
      pen.lineWidth = 2.6;
      pen.lineJoin = "round";
      pen.shadowColor = colour;
      pen.shadowBlur = 10;
      pen.beginPath();
      let last = -1;
      for (const i of points) {
        const [x, y] = place(i, high(i) + 0.02);
        // The scout jumps between climbs, so its line starts again there.
        const near = last >= 0 && Math.abs((i % W) - (last % W)) + Math.abs(Math.floor(i / W) - Math.floor(last / W)) <= 1;
        if (near) pen.lineTo(x, y);
        else {
          pen.moveTo(x, y);
          if (name === "scout") pen.arc(x, y, 1.6, 0, 7);
        }
        last = i;
      }
      pen.stroke();
      pen.shadowBlur = 0;
      flag(points.at(-1)!, colour, name === "greedy" ? "Greedy" : "Scout", name === "greedy" ? -1 : 1);
    }
    if (pay[mine] !== undefined) flag(mine, "#ff9ab0", "You", 0);
  }
  /** Names the two edges nearest the viewer, whichever way the ground is turned. */
  function edges() {
    const y = (c: number, r: number) => place(r * W + c, 0)[1];
    const row = y(W >> 1, 0) > y(W >> 1, H - 1) ? 0 : H - 1, col = y(0, H >> 1) > y(W - 1, H >> 1) ? 0 : W - 1;
    const along = (words: string, from: [number, number], to: [number, number]) => {
      const [ax, ay] = place(from[1] * W + from[0], 0), [bx, by] = place(to[1] * W + to[0], 0);
      const back = bx < ax, tilt = Math.atan2(back ? ay - by : by - ay, Math.abs(bx - ax));
      if (Math.abs(tilt) > 1.1) return;
      pen.save();
      pen.translate((ax + bx) / 2, (ay + by) / 2);
      pen.rotate(tilt);
      pen.font = "600 12px Inter, sans-serif";
      pen.fillStyle = "rgb(226 214 203 / .9)";
      pen.textAlign = "center";
      pen.fillText(back ? `← ${words}` : `${words} →`, 0, 19);
      pen.restore();
    };
    along("Westbound leaves later", [0, row], [W - 1, row]);
    along("Higher speed limit", [col, 0], [col, H - 1]);
  }
  function flag(i: number, colour: string, words: string, side: number) {
    const [x, y] = place(i, high(i) + 0.01);
    const top = y - 34 - (side ? 12 : 0);
    pen.strokeStyle = colour;
    pen.lineWidth = 1.6;
    pen.beginPath();
    pen.moveTo(x, y);
    pen.lineTo(x, top);
    pen.stroke();
    pen.fillStyle = colour;
    pen.beginPath();
    pen.arc(x, y, 4.5, 0, 7);
    pen.fill();
    pen.font = "700 12px Inter, sans-serif";
    const w = pen.measureText(words).width + 14;
    const left = Math.min(width - w - 2, Math.max(2, x - w / 2 + side * w * 0.4));
    pen.beginPath();
    pen.roundRect(left, top - 20, w, 20, 6);
    pen.fill();
    pen.fillStyle = "#14100f";
    pen.textAlign = "left";
    pen.fillText(words, left + 7, top - 6);
  }
  const redraw = () => (frame ||= requestAnimationFrame(draw));

  /* ---------- The agents ---------- */
  const around = (i: number) => {
    const c = i % W, r = Math.floor(i / W);
    return [c ? i - 1 : -1, c < W - 1 ? i + 1 : -1, r ? i - W : -1, r < H - 1 ? i + W : -1].filter((n) => n >= 0);
  };
  const cost = (i: number) => pay[i] ?? Infinity;
  function climb(from: number, w: Walk) {
    let at = from;
    for (;;) {
      w.path.push(at);
      w.asked.add(at);
      if (cost(at) < cost(w.best)) w.best = at;
      const options = around(at);
      for (const o of options) w.asked.add(o);
      const next = options.reduce((a, b) => (cost(b) < cost(a) ? b : a), at);
      if (next === at) return;
      at = next;
    }
  }
  function send() {
    const greedy: Walk = { path: [], best: START, asked: new Set() };
    climb(START, greedy);
    const roll = random(chance);
    const scout: Walk = { path: [], best: START, asked: new Set() };
    const tries = Array.from({ length: 24 }, () => Math.floor(roll() * W * H));
    for (const i of tries) {
      scout.path.push(i);
      scout.asked.add(i);
      if (cost(i) < cost(scout.best)) scout.best = i;
    }
    for (const i of [...new Set(tries)].sort((a, b) => cost(a) - cost(b)).slice(0, 3)) climb(i, scout);
    scout.path.push(scout.best);
    Object.assign(walks, { greedy, scout });
    const mark = round;
    const go = (name: Agent) => {
      const w = walks[name]!, pace = name === "greedy" ? 70 : 45;
      shown[name] = calm ? w.path.length : 0;
      const step = () => {
        if (mark !== round || walks[name] !== w) return;
        shown[name] = Math.min(w.path.length, shown[name] + 1);
        const done = shown[name] === w.path.length;
        row(name, done ? w.best : w.path[shown[name] - 1]!, `${done ? w.asked.size : shown[name]} runs`, done);
        redraw();
        if (!done) setTimeout(step, pace);
        else if (shown.greedy === walks.greedy!.path.length && shown.scout === walks.scout!.path.length) tell();
      };
      step();
    };
    go("greedy");
    go("scout");
  }
  function row(name: Agent | "you", i: number, runs: string, done = true) {
    const node = $(`[data-agent="${name}"]`);
    const p = pay[i];
    node.querySelector("b")!.textContent = p == null ? (p === null ? "Refused" : "…") : dollars(p);
    node.querySelector("span")!.textContent = plan(i);
    node.querySelector("em")!.textContent = runs;
    node.classList.toggle("busy", !done);
  }
  function tell() {
    const { greedy, scout } = walks as Record<Agent, Walk>;
    const known = pay.filter((p): p is number => typeof p === "number");
    const best = Math.min(...known), saved = cost(START);
    const gap = cost(greedy.best) - cost(scout.best);
    $("[data-say]").textContent =
      gap > 0
        ? `Greedy takes every small win and stops on the first peak, ${dollars(gap)} short. Scout samples first and finds the higher one, where the westbound leaves after the line is clear.`
        : `Both agents finish at ${dollars(cost(scout.best))}, down from ${dollars(saved)}.`;
    $("[data-best]").textContent = cost(mine) <= best ? "You found the best plan on the map." : `The best plan here costs ${dollars(best)}. You’re ${dollars(cost(mine) - best).replace("$Infinity", "still refused")} away.`;
  }

  /* ---------- Every plan, run by the engine ---------- */
  let jobs = new Set<string>();
  async function survey() {
    const mark = ++round;
    drop(jobs);
    jobs = new Set();
    pay = Array(W * H).fill(undefined);
    delete walks.greedy;
    delete walks.scout;
    root.dataset.gym = "busy";
    const order = Array.from({ length: W * H }, (_, i) => i);
    const roll = random(seed);
    for (let i = order.length; i-- > 1; ) {
      const j = Math.floor(roll() * (i + 1));
      [order[i], order[j]] = [order[j]!, order[i]!];
    }
    let done = 0, refused = 0;
    const began = performance.now();
    bar.busy("Surveying the plans");
    const counter = $("[data-count]");
    try {
      await Promise.all(
        order.map(async (i) => {
          const { args, files } = line(cards({ ...PLAN, seed, leave: LEAVE[i % W]!, limit: LIMIT[Math.floor(i / W)]! }), seed, ["--max-events", "4096"]);
          jobs.add(args.join(" "));
          const answer = await command(args, files, false);
          if (mark !== round) return;
          pay[i] = answer.code ? null : (answer.json().crew.actual.pricing.charges as { cents: number }[]).reduce((n, c) => n + c.cents, 0);
          refused += answer.code ? 1 : 0;
          counter.textContent = String(++done);
          if (i === mine) showMine();
          redraw();
        }),
      );
    } catch (error) {
      if (mark === round) bar.failed(error);
      return;
    }
    if (mark !== round) return;
    const known = pay.filter((p): p is number => typeof p === "number");
    lo = Math.min(...known);
    hi = Math.max(...known);
    const took = performance.now() - began;
    root.dataset.gym = "done";
    bar.done([`${done} full runs`, `${refused} refused`, `${threads} threads`], took, line(cards(PLAN), seed).args);
    showMine();
    send();
    redraw();
  }
  function showMine() {
    row("you", mine, "1 run");
  }
  const move = () => {
    mine = +inputs.leave.value / 2 + (+inputs.limit.value - 26) * W;
    const words = [`+${inputs.leave.value} min`, `${inputs.limit.value} mph`];
    [inputs.leave, inputs.limit].forEach((input, k) => {
      setRange(input, +input.value);
      input.setAttribute("aria-valuetext", words[k]!);
      input.closest("label")!.querySelector("output")!.textContent = words[k]!;
    });
    showMine();
    if (walks.scout) tell();
    redraw();
  };
  inputs.leave.addEventListener("input", move);
  inputs.limit.addEventListener("input", move);

  /* Drag to turn the terrain, tap to put your flag there. */
  let held: { x: number; turn: number; moved: boolean } | null = null;
  canvas.addEventListener("pointerdown", (e) => {
    held = { x: e.clientX, turn, moved: false };
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!held) return;
    const by = e.clientX - held.x;
    if (Math.abs(by) > 5) held.moved = true;
    if (held.moved) {
      turn = held.turn - by * 0.006;
      redraw();
    }
  });
  canvas.addEventListener("pointerup", (e) => {
    if (held && !held.moved) {
      const box = canvas.getBoundingClientRect(), x = e.clientX - box.left, y = e.clientY - box.top;
      let best = -1, near = 40 * 40;
      for (let i = 0; i < W * H; i++) {
        const [px, py] = place(i, high(i)), d = (px - x) ** 2 + (py - y) ** 2;
        if (d < near) [best, near] = [i, d];
      }
      if (best >= 0) {
        inputs.leave.value = String(LEAVE[best % W]);
        inputs.limit.value = String(LIMIT[Math.floor(best / W)]);
        move();
      }
    }
    held = null;
  });
  canvas.addEventListener("pointercancel", () => (held = null));

  $("[data-again]").addEventListener("click", () => {
    if (root.dataset.gym !== "done") return;
    chance = Math.floor(Math.random() * 1e9);
    send();
  });
  $("[data-seed]").addEventListener("click", () => {
    seed = 1 + Math.floor(Math.random() * 99_999);
    $("[data-seeded]").textContent = String(seed);
    void survey();
  });
  onWidth(canvas, (w) => {
    width = w;
    height = Math.round(Math.min(540, Math.max(330, w * 0.62)));
    canvas.style.height = `${height}px`;
    canvas.width = Math.round(width * devicePixelRatio);
    canvas.height = Math.round(height * devicePixelRatio);
    redraw();
  });
  move();
  whenSeen(root, () => void survey());
}

/**
 * Chapter 5: a small gym. The action is a departure and a speed limit, the score is the crew pay the engine
 * reports, and a plan the engine refuses has no score. Every point represents one simulation request.
 */
import { command, strip, threads } from "./engine";
import { PLAN } from "./plan";
import { Survey, W, H, LEAVE, LIMIT, comparison, label, plan, scenario, search, selection, type Agent, type Walk } from "./gym-search";
import { onWidth, setRange, whenSeen } from "./util";

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const canvas = $<HTMLCanvasElement>("canvas"), pen = canvas.getContext("2d")!;
  const bar = strip(root);
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const inputs = { leave: $<HTMLInputElement>('[data-range="mine"] input'), limit: $<HTMLInputElement>('[data-range="pace"] input') };
  const again = $<HTMLButtonElement>("[data-again]");
  const railroad = $<HTMLInputElement>('[name="railroad"]'), searchSeed = $<HTMLInputElement>('[name="search"]');
  const say = $("[data-say]"), counter = $("[data-count]"), details = $("[data-summary]");
  let grid = new Survey(PLAN.seed), chance = 7, mine = 5 + 18 * W;
  let best: number | undefined;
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
    const p = grid.points[i];
    return p?.kind === "priced" ? 0.06 + 0.94 * lift(p.cents) ** 1.35 : 0;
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
        const known = ids.every((i) => grid.points[i]?.kind === "priced" || grid.points[i]?.kind === "refused");
        const refused = ids.some((i) => grid.points[i]?.kind === "refused");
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
    if (grid.points[mine]) flag(mine, "#ff9ab0", "You", 0);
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
  function row(name: Agent | "you", i: number | undefined, note: string, busy = false) {
    const node = $(`[data-agent="${name}"]`);
    node.querySelector("b")!.textContent = i === undefined ? "—" : label(grid.points[i]);
    node.querySelector("span")!.textContent = i === undefined ? "" : plan(i);
    node.querySelector("em")!.textContent = note;
    node.classList.toggle("busy", busy);
  }
  function send() {
    $("[data-search-seed]").textContent = String(chance);
    const read = (i: number) => grid.points[i];
    const greedy = search("greedy", chance, read), scout = search("scout", chance, read);
    Object.assign(walks, { greedy, scout });
    shown.greedy = shown.scout = 0;
    say.textContent = `Comparing crew bills with search seed ${chance}.`;
    for (const name of ["greedy", "scout"] as const) {
      const w = walks[name]!;
      const step = () => {
        if (walks[name] !== w) return;
        shown[name] = calm ? w.path.length : shown[name] + 1;
        const done = shown[name] === w.path.length;
        const note = done ? `${w.asked.size} plans read` : `Step ${shown[name]} of ${w.path.length}`;
        row(name, done ? w.best : w.path[shown[name] - 1]!, note, !done);
        redraw();
        if (!done) setTimeout(step, name === "greedy" ? 70 : 45);
        else if (shown.greedy === greedy.path.length && shown.scout === scout.path.length) {
          say.textContent = comparison(read(greedy.best), read(scout.best));
        }
      };
      step();
    }
  }

  function showMine() {
    const p = grid.points[mine];
    const waiting = !p && root.dataset.gym === "busy";
    row("you", p || waiting ? mine : undefined, p ? "Selected plan" : waiting ? "Checking" : "No result");
    $("[data-best]").textContent = p || waiting ? selection(p, best) : "This plan hasn’t run yet.";
  }

  /* ---------- One local worker submission per map point ---------- */
  async function survey(seed: number) {
    grid.cancelled = true;
    const current = grid = new Survey(seed);
    delete walks.greedy;
    delete walks.scout;
    best = undefined;
    root.dataset.gym = "busy";
    railroad.value = String(seed);
    $("[data-search-seed]").textContent = String(chance);
    $("[data-seeded]").textContent = String(seed);
    counter.textContent = "0";
    details.textContent = "";
    row("greedy", undefined, "Waiting for map");
    row("scout", undefined, "Waiting for map");
    again.setAttribute("aria-disabled", "true");
    $("[data-action]").textContent = "Pricing plans";
    say.textContent = `Calculating crew pay for railroad ${seed}.`;
    showMine();
    redraw();
    const began = performance.now();
    bar.busy("Surveying the plans");
    $("[data-line]").textContent = "";
    await current.fill(threads, (i) => {
      const { args, files } = scenario(seed, i);
      return command(args, files, false);
    }, (i) => {
      counter.textContent = String(current.settled);
      if (i === mine) showMine();
      redraw();
    });
    if (grid !== current) return;
    const { priced, refused, partial, unavailable, missing, error } = grid.counts;
    const pending = W * H - grid.settled;
    details.textContent = [`${priced} priced`, `${refused} refused`, `${error} errors`,
      partial && `${partial} unfinished`, unavailable && `${unavailable} without pay`,
      missing && `${missing} missing outputs`, pending && `${pending} unsubmitted`].filter(Boolean).join(" · ");
    const known = grid.points.flatMap((p) => p?.kind === "priced" ? [p.cents] : []);
    if (known.length) {
      lo = Math.min(...known);
      hi = Math.max(lo + 1, ...known);
    }
    again.setAttribute("aria-disabled", "false");
    if (priced + refused !== W * H) {
      root.dataset.gym = "failed";
      $("[data-engine]").setAttribute("data-engine", "failed");
      $("[data-ran]").textContent = "Grid incomplete. Retry this railroad.";
      $("[data-action]").textContent = "Retry grid";
      say.textContent = `No comparison for railroad ${seed}. ${details.textContent}. Retry the grid.`;
      row("greedy", undefined, "No comparison");
      row("scout", undefined, "No comparison");
    } else {
      root.dataset.gym = "done";
      $("[data-action]").textContent = "Send them again";
      bar.done([`${grid.settled} submissions`, `${threads} threads`], performance.now() - began, scenario(seed, mine).args);
      if (known.length) best = lo;
      send();
    }
    showMine();
    redraw();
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

  again.addEventListener("click", () => {
    if (root.dataset.gym === "failed") return void survey(grid.seed);
    if (root.dataset.gym !== "done") return;
    chance = Math.floor(Math.random() * 1e9);
    searchSeed.value = String(chance);
    send();
  });
  $(".gym-replay form").addEventListener("submit", (event) => {
    event.preventDefault();
    if (!railroad.checkValidity() || !searchSeed.checkValidity()) return;
    chance = searchSeed.valueAsNumber;
    const seed = railroad.valueAsNumber;
    if (grid.seed === seed && root.dataset.gym === "done") send();
    else void survey(seed);
  });
  $("[data-seed]").addEventListener("click", () => {
    void survey(1 + Math.floor(Math.random() * 99_999));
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
  whenSeen(root, () => {
    if (!root.dataset.gym) void survey(PLAN.seed);
  });
}

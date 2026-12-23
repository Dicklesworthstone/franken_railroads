/**
 * Chapter 2: force in all twenty couplers of a 21-vehicle train, recorded from the simulator's own
 * solver ten times a second (web/data/record-forces.cjs). Positive is pull, negative compression.
 */
import recorded from "../../data/recorded/forces.json";
import { Player, el, fixed, onWidth, scrub, segment, setRange } from "./util";

type Plan = "head" | "sync" | "late1" | "late4";
const plans = (recorded as any).plans as Record<Plan, { force: number[][]; mph: number[] }>;
const ENGINES: Record<Plan, number[]> = { head: [0, 1, 2], sync: [0, 10, 20], late1: [0, 10, 20], late4: [0, 10, 20] };
const LAST = 120, LINKS = 20, TOP = 1100;
const mix = (a: number[], b: number[], f: number) => a.map((c, i) => Math.round(c + (b[i]! - c) * f));
const REST = [19, 21, 26], PULL = [[42, 92, 150], [111, 184, 255], [226, 242, 255]], PUSH = [[140, 58, 26], [255, 138, 76], [255, 236, 214]];
function shade(kn: number) {
  const f = Math.min(1, Math.abs(kn) / TOP) * 3, ramp = kn >= 0 ? PULL : PUSH;
  const i = Math.min(2, Math.floor(f));
  return `rgb(${mix(i ? ramp[i - 1]! : REST, ramp[i]!, f - i).join(" ")})`;
}
const doing = (s: number) => (s < 4 ? "Full power" : s < 6 ? "Coasting" : "Half brakes");

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const train = $<SVGSVGElement>(".consist svg");
  const canvas = $<HTMLCanvasElement>("canvas");
  const g = canvas.getContext("2d")!;
  const slider = $<HTMLInputElement>('input[type="range"]');
  const clock = $("[data-clock]"), now = $("[data-now]");
  let plan: Plan = "late4";
  let k = 64;
  let wide = 0, chart = 0;
  let cars: { body: SVGGElement; x: number }[] = [];
  let links: SVGLineElement[] = [];
  let ties: SVGGElement;

  const box = () => ({ left: chart < 560 ? 28 : 62, top: 22, right: 4, bottom: 24, height: chart < 560 ? 270 : 300 });
  function layout() {
    if (!wide) return;
    train.setAttribute("viewBox", `0 0 ${wide} 64`);
    train.replaceChildren();
    ties = el("g", { class: "ties" }, train);
    for (let x = -24; x < wide + 24; x += 12) el("path", { d: `M${x} 50v7` }, ties);
    el("path", { d: `M0 50H${wide}`, class: "iron" }, train);
    // Front of the train on the right, so it runs the way the text reads.
    const pitch = wide / 21.2, long = pitch * 0.8;
    links = Array.from({ length: LINKS }, () => el("line", { class: "link", y1: 41, y2: 41 }, train));
    cars = Array.from({ length: 21 }, (_, i) => {
      const x = wide - (i + 1) * pitch + pitch * 0.05, engine = ENGINES[plan].includes(i);
      const body = el("g", { class: engine ? "engine" : "tank" }, train);
      if (engine) el("path", { d: `M0 40V22h${long * 0.68}v-6h${long * 0.22}l${long * 0.1} 12v12z` }, body);
      else el("rect", { x: 0, y: 21, width: long, height: 18, rx: Math.min(8, long / 3) }, body);
      for (const f of [0.2, 0.8]) el("circle", { cx: long * f, cy: 45, r: Math.min(4, long / 7) }, body);
      return { body, x };
    });
  }
  function paint() {
    if (!chart) return;
    const { left, top, right, bottom, height } = box();
    const scale = Math.min(2, devicePixelRatio || 1);
    if (canvas.width !== Math.round(chart * scale)) {
      canvas.width = Math.round(chart * scale);
      canvas.height = height * scale;
      canvas.style.height = `${height}px`;
    }
    g.setTransform(scale, 0, 0, scale, 0, 0);
    g.clearRect(0, 0, chart, height);
    const w = chart - left - right, h = height - top - bottom, col = w / (LAST + 1), row = h / LINKS;
    const { force } = plans[plan];
    for (let c = 0; c < LINKS; c++)
      for (let i = 0; i <= LAST; i++) {
        g.fillStyle = shade(force[i]![c]!);
        g.fillRect(left + i * col, top + c * row, col + 0.6, row - 1.4);
      }
    g.font = '500 11px "JetBrains Mono", ui-monospace, monospace';
    g.fillStyle = "#aaa29a";
    g.textAlign = "left";
    for (const [s, text] of [[0, "Full power"], [4, "Coast"], [6, "Half brakes"]] as const) {
      const px = left + (s / 12) * w;
      g.fillText(text, px + (s ? 5 : 0), 13);
      if (s) g.fillRect(px, 3, 1, height - bottom - 3);
    }
    g.textAlign = "center";
    for (let s = 0; s <= 12; s += 2) g.fillText(`${s} s`, Math.min(chart - 14, left + (s / 12) * w), height - 6);
    g.textAlign = "right";
    for (const c of [1, 10, 20]) g.fillText(chart < 560 ? String(c) : `link ${c}`, left - 8, top + (c - 0.5) * row + 4);
    const px = left + (k + 0.5) * col;
    g.fillStyle = "#fff";
    g.fillRect(px - 1, top - 4, 2, h + 6);
  }
  function draw() {
    const { force, mph } = plans[plan];
    const s = k / 10, f = force[k]!;
    // Each coupler opens with pull and closes with compression, exaggerated so it can be seen.
    let slip = 0;
    cars.forEach(({ body, x }, i) => {
      if (i) slip -= (f[i - 1]! / TOP) * (wide / 21.2) * 0.13;
      body.setAttribute("transform", `translate(${(x + slip * 0.35).toFixed(2)} 0)`);
      const link = links[i - 1];
      if (!link) return;
      const pitch = wide / 21.2;
      link.setAttribute("x1", (x + slip * 0.35 + pitch * 0.78).toFixed(1));
      link.setAttribute("x2", (x + slip * 0.35 + pitch * 1.06).toFixed(1));
      link.setAttribute("stroke", shade(f[i - 1]!));
      link.setAttribute("stroke-width", (3 + (Math.abs(f[i - 1]!) / TOP) * 9).toFixed(1));
    });
    let run = 0;
    for (let i = 1; i <= k; i++) run += mph[i]! * 0.44704 * 0.1;
    ties?.setAttribute("transform", `translate(${(-(run * 6) % 12).toFixed(2)} 0)`);
    setRange(slider, k);
    clock.textContent = `${s.toFixed(1)} s`;
    const most = f.reduce((m, v) => (Math.abs(v) > Math.abs(m) ? v : m), 0), at = f.indexOf(most) + 1;
    now.textContent = `${doing(s)} · hardest at coupler ${at}: ${fixed(Math.abs(most))} kN of ${most >= 0 ? "pull" : "compression"}`;
    slider.setAttribute("aria-valuetext", `${s.toFixed(1)} seconds. ${now.textContent}`);
    paint();
  }
  const mark = () => {
    for (const li of root.querySelectorAll<HTMLElement>(".peaks li")) li.classList.toggle("on", li.dataset.plan === plan);
  };
  let part = 0;
  const player = new Player(root, $<HTMLButtonElement>("[data-play]"), (seconds) => {
    part += seconds * 10;
    const steps = Math.floor(part);
    part -= steps;
    if (steps) {
      k = Math.min(LAST, k + steps);
      draw();
    }
    return k < LAST;
  });
  $("[data-play]").addEventListener("click", () => {
    if (player.playing && k >= LAST) k = 0;
  });
  slider.addEventListener("input", () => {
    player.toggle(false);
    k = +slider.value;
    draw();
  });
  scrub(canvas, (px) => {
    const { left, right } = box();
    k = Math.round(Math.min(1, Math.max(0, (px - left) / (chart - left - right))) * LAST);
    player.toggle(false);
    draw();
  });
  segment(root, "plan", (value) => {
    plan = value as Plan;
    layout();
    mark();
    draw();
  });
  onWidth(train, (w) => {
    wide = w;
    layout();
    draw();
  });
  onWidth(canvas.parentElement!, (w) => {
    chart = w;
    draw();
  });
  mark();
  draw();
}

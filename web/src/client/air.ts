/**
 * Chapter 2: a brake application running down a train. The solver is AirLine from
 * tools/public_rail/brakes.js, the one the 3D simulator uses, at its quarter-millisecond step.
 * The train stands still here, so only the air moves.
 */
import brakes from "../../../tools/public_rail/brakes.js";
import { onWidth, segment } from "./util";

const STEP = 0.00025;
const SECONDS = 12;
const COLUMNS = 240;
const POUND = 0.45359237;
const LOCOMOTIVE = { length: 22.460204, kg: 427_500 * POUND };
const TANK_CAR = { length: 17.831, kg: (92_000 + 0.8 * 194_000) * POUND };

/** One locomotive at each end and one in the middle, as in the simulator's default train. */
function consist(cars: number) {
  let offset = 0, car = 0;
  const half = cars / 2;
  return ["L", ...Array(half).fill("C"), "L", ...Array(half).fill("C"), "L"].map((kind) => {
    const size = kind === "L" ? LOCOMOTIVE : TANK_CAR;
    const item = { unit: kind === "L" ? 0 : null, car: kind === "L" ? null : car++, offset, ...size };
    offset += size.length;
    return item;
  });
}
// Dark to light, so pressure reads as brightness as well as hue.
const RAMP: [number, number, number][] = [[20, 20, 25], [74, 34, 32], [158, 58, 34], [240, 112, 48], [255, 186, 96], [255, 240, 208]];
/** Full scale for each pressure reduction: a little over the pressure the cylinders settle at. */
const FULL: Record<number, number> = { 6: 16, 10: 26, 15: 40 };
function shade(psi: number, top: number) {
  const f = Math.min(0.9999, Math.max(0, psi / top)) * (RAMP.length - 1);
  const i = Math.floor(f), u = f - i;
  return RAMP[i]!.map((c, k) => Math.round(c + (RAMP[i + 1]![k]! - c) * u));
}

/** Solver times fall on quarter milliseconds; round halves up, as the README does. */
const milli = (s: number) => (Math.round(s * 1000 + 1e-6) / 1000).toFixed(3);

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const canvas = $<HTMLCanvasElement>("canvas");
  const g = canvas.getContext("2d")!;
  const read = (name: string) => $(`[data-read="${name}"]`);
  const show = (name: string, value: string, note?: string) => {
    read(name).querySelector("b")!.textContent = value;
    if (note !== undefined) read(name).querySelector("span")!.textContent = note;
  };
  const tip = $<HTMLElement>("[data-tip]");
  const settings = { cars: 60, drop: 6, mode: "hold" };
  let width = 0;
  let ticket = 0;
  let grid = new Float32Array(0);
  let done = 0;
  let contact: (number | null)[] = [];
  let visible = true;

  const box = () => {
    const small = width < 640;
    return { left: small ? 34 : 62, top: 8, right: 8, bottom: 26, height: small ? 300 : 360 };
  };
  function paint() {
    if (!width) return;
    const { left, top, right, bottom, height } = box();
    const scale = Math.min(2, devicePixelRatio || 1);
    if (canvas.width !== width * scale) {
      canvas.width = width * scale;
      canvas.height = height * scale;
      canvas.style.height = `${height}px`;
    }
    g.setTransform(scale, 0, 0, scale, 0, 0);
    g.clearRect(0, 0, width, height);
    const w = width - left - right, h = height - top - bottom;
    const n = settings.cars, row = h / n, col = w / COLUMNS;
    for (let c = 0; c < n; c++)
      for (let k = 0; k < COLUMNS; k++) {
        const [r, gr, b] = k < done ? shade(grid[c * COLUMNS + k]!, FULL[settings.drop]!) : [15, 16, 20];
        g.fillStyle = `rgb(${r} ${gr} ${b})`;
        g.fillRect(left + k * col, top + c * row, col + 0.6, row - (row > 6 ? 1.5 : 0.4));
      }
    // Where each car's brake shoes first press on the wheels.
    g.strokeStyle = "#fff";
    g.lineWidth = 2;
    g.beginPath();
    contact.forEach((s, c) => {
      if (s === null) return;
      const px = left + (s / SECONDS) * w;
      g.moveTo(px, top + c * row);
      g.lineTo(px, top + (c + 1) * row - 1);
    });
    g.stroke();
    g.font = '500 11px "JetBrains Mono", ui-monospace, monospace';
    g.fillStyle = "#aaa29a";
    g.textAlign = "center";
    for (let s = 0; s <= SECONDS; s += width < 640 ? 3 : 2) g.fillText(`${s} s`, Math.min(width - 14, left + (s / SECONDS) * w), height - 6);
    g.textAlign = "right";
    for (const c of [1, n / 2, n]) g.fillText(width < 640 ? String(c) : `car ${c}`, left - 8, top + (c - 0.5) * row + 4);
  }

  function run() {
    const mine = ++ticket;
    const { cars, drop, mode } = settings;
    const order = consist(cars);
    const cut = mode === "isolate" ? cars / 2 + 1 : 0;
    const air = new brakes.AirLine(order, { drop_psi: drop, release: mode === "release", cutout: cut }, STEP);
    const bodies = order.map(() => ({ mid: 0 }));
    const ledger = { air_brake_J: 0 };
    grid = new Float32Array(cars * COLUMNS);
    contact = Array(cars).fill(null);
    done = 0;
    let i = 0;
    const every = SECONDS / STEP / COLUMNS;
    root.dataset.busy = "";
    root.querySelector(".ramp span:last-child")!.textContent = `${FULL[drop]} psi`;
    show("first", "…", "");
    show("last", "…", "");
    show("reached", "…", "");
    const work = () => {
      if (mine !== ticket) return;
      if (!visible) return void setTimeout(work, 200);
      const limit = performance.now() + 9;
      while (done < COLUMNS && performance.now() < limit) {
        for (let k = 0; k < every; k++) air.advance(++i * STEP, bodies, ledger);
        air.cars.forEach((car: any, c: number) => {
          grid[c * COLUMNS + done] = (car.cylinder - 101_325) / brakes.psi;
          contact[c] = car.contact_s ?? null;
        });
        done++;
      }
      paint();
      if (done < COLUMNS) return void requestAnimationFrame(work);
      delete root.dataset.busy;
      const touched = contact.filter((s): s is number => s !== null);
      const live = cars - (cut ? 1 : 0);
      const first = contact.findIndex((s) => s !== null && s === Math.min(...touched));
      const last = contact.findIndex((s) => s !== null && s === Math.max(...touched));
      show("first", touched.length ? `${milli(contact[first]!)} s` : "None", touched.length ? `Car ${first + 1}` : "");
      show("last", touched.length ? `${milli(contact[last]!)} s` : "None", touched.length ? `Car ${last + 1}` : "");
      show("reached", `${touched.length} of ${live}`, touched.length === live ? "Every working brake took hold" : "The rest had no shoe force by 12 s");
    };
    requestAnimationFrame(work);
  }

  const at = (e: PointerEvent) => {
    const { left, top, right, bottom, height } = box();
    const r = canvas.getBoundingClientRect();
    const px = e.clientX - r.left, py = e.clientY - r.top;
    const k = Math.floor(((px - left) / (width - left - right)) * COLUMNS);
    const c = Math.floor(((py - top) / (height - top - bottom)) * settings.cars);
    if (k < 0 || k >= done || c < 0 || c >= settings.cars) return void (tip.hidden = true);
    tip.hidden = false;
    tip.textContent = `Car ${c + 1} at ${((k + 1) * SECONDS / COLUMNS).toFixed(2)} s: ${Math.max(0, grid[c * COLUMNS + k]!).toFixed(1)} psi in the cylinder`;
    tip.style.left = `${Math.min(width - 250, Math.max(0, px + 14))}px`;
    tip.style.top = `${Math.max(0, py - 40)}px`;
  };
  canvas.addEventListener("pointermove", at);
  canvas.addEventListener("pointerdown", at);
  canvas.addEventListener("pointerleave", () => (tip.hidden = true));

  segment(root, "cars", (v) => ((settings.cars = +v), run()));
  segment(root, "drop", (v) => ((settings.drop = +v), run()));
  segment(root, "mode", (v) => ((settings.mode = v), run()));
  new IntersectionObserver(([e]) => (visible = e!.isIntersecting), { rootMargin: "200px" }).observe(root);
  onWidth(canvas.parentElement!, (w) => {
    width = w;
    paint();
  });
  run();
}

/** Chapter 3: the empty-car planner, live. Three numbers go into the scenario and the plan comes back. */
import base from "../../data/plans/empties-7.json";
import { command, newest, strip } from "./engine";
import { el, onWidth, setRange } from "./util";

interface Plan {
  cars: number;
  elevator: number;
  mill: number;
  left: number;
  moves: number;
  penalties: number;
  total: number;
  worst: number;
}
const usd = (cents: number) => `$${(cents / 100).toFixed(2)}`;
const ARGS = ["distribute-empties", "--scenario", "empties.json"];

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const svg = $<SVGSVGElement>("svg.empties");
  const bar = strip(root);
  const ask = { cars: 5, elevator: 12, mill: 8 };
  let width = 0;
  let plan: Plan | null = null;

  const say = (p: Plan) => {
    const { elevator: e, mill: m } = ask;
    if (p.left && p.elevator < 3 && p.mill < 3) return `Moving a car costs more than missing the order, so ${p.left} ${p.left === 1 ? "stays" : "stay"} put.`;
    if (p.left) return p.elevator === 3 && p.mill === 3 ? `Both trains are carrying all they can use, so ${p.left === 1 ? "one car stays" : `${p.left} cars stay`} at the interchange.` : `One of the moves costs more than the miss it prevents, so ${p.left} ${p.left === 1 ? "car stays" : "cars stay"} put.`;
    if (!p.mill) return `Every car goes to the elevator, where a miss costs $${e} against $${m} at the mill.`;
    if (!p.elevator) return `Every car goes to the mill, where a miss costs $${m} against $${e} at the elevator.`;
    if (p.elevator === 3) return `The elevator’s train is full at three, so the rest go to the mill an hour later.`;
    return `The mill gets its three first. A miss there costs $${m}, against $${e} at the elevator.`;
  };
  const run = newest(async (a: typeof ask) => {
    bar.busy();
    const s = structuredClone(base) as any;
    s.yards[0].initial_cars = a.cars;
    for (const yard of s.yards) yard.storage_capacity_cars = 7;
    for (const [i, yard] of (["elevator", "mill"] as const).entries()) s.orders[i].penalty_minor_per_unfilled_car = a[yard] * 100;
    try {
      const answer = await command(ARGS, { "empties.json": JSON.stringify(s) });
      if (answer.code) throw Error(answer.err);
      const o = answer.json();
      const to = (id: number) => o.deliveries.filter((d: any) => d.yard.id === id).reduce((n: number, d: any) => n + d.cars, 0);
      plan = {
        cars: a.cars,
        elevator: to(2),
        mill: to(3),
        left: a.cars - to(2) - to(3),
        moves: +o.cost_minor.movement,
        penalties: +o.cost_minor.unfilled_orders,
        total: +o.total_cost_minor,
        worst: (4 * a.elevator + 3 * a.mill) * 100,
      };
      draw();
      bar.done([`${o.cars.delivered} of ${o.cars.requested} orders filled`, "checked"], answer.ms, ARGS);
    } catch (error) {
      bar.failed(error);
    }
  });
  function draw() {
    if (!plan) return;
    const p = plan;
    const read = (name: string, cents: number) => ($(`[data-read="${name}"] b`).textContent = usd(cents));
    read("moves", p.moves);
    read("fines", p.penalties);
    read("total", p.total);
    const most = Math.max(p.worst, p.total, 1);
    $<HTMLElement>(".stack .moves").style.setProperty("--w", `${(p.moves / most) * 100}%`);
    $<HTMLElement>(".stack .fines").style.setProperty("--w", `${(p.penalties / most) * 100}%`);
    const words = say(p);
    if ($("[data-say]").textContent !== words) $("[data-say]").textContent = words;
    if (!width) return;
    const small = width < 520, height = small ? 300 : 350;
    svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
    svg.setAttribute("height", String(height));
    svg.replaceChildren();
    const size = small ? 25 : 34, tall = size * 0.62, gap = small ? 5 : 8;
    const right = width - 4 * (size + gap) - 2, left = 2, mid = height / 2;
    const rows = { elevator: small ? 62 : 76, mill: height - (small ? 66 : 80) };
    // Ribbons as wide as the cars they carry.
    const from = left + 2 * (size + gap) + 8, to = right - 14;
    const ribbon = (cars: number, y: number, cls: string, price: string, room: number) => {
      const bend = (from + to) / 2, off = y < mid ? -9 : 9;
      const d = `M${from} ${mid + off}C${bend} ${mid + off} ${bend} ${y} ${to} ${y}`;
      el("path", { d, class: `route ${cls}` }, svg);
      if (cars) el("path", { d, class: `ribbon ${cls}`, "stroke-width": cars * (small ? 8 : 11) }, svg);
      el("text", { x: bend, y: y < mid ? y - (small ? 4 : 8) : y + (small ? 16 : 20), "text-anchor": "middle", class: "rate" }, svg).textContent = small ? price : `${price} · room for ${room}`;
    };
    ribbon(p.elevator, rows.elevator, "east", "$1.00 a car", 3);
    ribbon(p.mill, rows.mill, "west", "$1.50 a car", 4);
    const car = (x: number, y: number, cls: string) => {
      const g = el("g", { class: `hopper ${cls}`, transform: `translate(${x} ${y})` }, svg);
      el("path", { d: `M1 0H${size - 1}V${tall * 0.62}L${size * 0.74} ${tall}H${size * 0.26}L1 ${tall * 0.62}Z` }, g);
      el("circle", { cx: size * 0.2, cy: tall + 3, r: size * 0.09 }, g);
      el("circle", { cx: size * 0.8, cy: tall + 3, r: size * 0.09 }, g);
    };
    const pitch = tall + 13;
    const stack = Math.ceil(p.cars / 2);
    for (let i = 0; i < p.cars; i++) car(left + (i % 2) * (size + gap), mid - (stack * pitch) / 2 + Math.floor(i / 2) * pitch, i >= p.cars - p.left ? "stays" : "full");
    const place = (name: string, note: string, filled: number, asked: number, y: number, cls: string) => {
      el("text", { x: right, y: y - (small ? 22 : 26), class: `place ${cls}` }, svg).textContent = name;
      for (let i = 0; i < asked; i++) car(right + i * (size + gap), y - tall / 2, i < filled ? `full ${cls}` : `short ${cls}`);
      el("text", { x: right, y: y + tall / 2 + (small ? 22 : 26), class: "rate" }, svg).textContent = note;
    };
    place(small ? "Elevator" : "Grain elevator", `${p.elevator} of 4`, p.elevator, 4, rows.elevator, "east");
    place("Feed mill", `${p.mill} of 3`, p.mill, 3, rows.mill, "west");
    el("text", { x: left, y: mid - (stack * pitch) / 2 - 14, class: "place" }, svg).textContent = "Interchange";
  }
  for (const name of ["cars", "elevator", "mill"] as const) {
    const node = $<HTMLElement>(`[data-range="${name}"]`), input = node.querySelector("input")!;
    input.addEventListener("input", () => {
      ask[name] = +input.value;
      setRange(input, ask[name]);
      const words = name === "cars" ? String(ask.cars) : `$${ask[name]}`;
      node.querySelector("output")!.textContent = words;
      input.setAttribute("aria-valuetext", words);
      void run({ ...ask });
    });
  }
  onWidth(svg, (w) => {
    width = w;
    draw();
  });
  void run({ ...ask });
}

/** Chapter 3: two cars on one order, and what each arrival does to the books. */
import { Player, el, embedded, fixed, onWidth, scrub, setRange } from "./util";

interface Cars {
  depart: number;
  cutoff: number;
  promise: number;
  yard: number;
  one: { ready: number; leaves: number; arrives: number };
  two: { ready: number; leaves: number; arrives: number; rebooked: number };
}
const FROM = 24_600_000, TO = 48_000_000;
const RECEIPT = 45_000_000, MATCHED = 46_000_000;
const hour = (ms: number) => `${String(Math.floor(ms / 3_600_000)).padStart(2, "0")}:${String(Math.floor(ms / 60_000) % 60).padStart(2, "0")}`;
const usd = (n: number) => `$${fixed(n)}`;

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const cars = embedded<Cars>(root);
  const svg = $<SVGSVGElement>("svg.journey");
  const slider = $<HTMLInputElement>('input[type="range"]');
  const read = (name: string) => $(`[data-read="${name}"]`);
  let t = cars.two.ready;
  let width = 0;
  let cursor: SVGGElement | null = null;
  let x = (time: number) => time;

  const money = (at: number) => {
    const earned = (at >= cars.one.arrives ? 1360 : 0) + (at >= cars.two.arrives ? 1360 : 0);
    return { earned, cash: at >= RECEIPT ? 900 : 100, owed: earned - (at >= MATCHED ? 600 : 0) };
  };
  const EVENTS: [number, string][] = [
    [FROM, "Both cars wait at the mill"],
    [cars.depart, "The local leaves the mill with both cars"],
    [cars.yard, "Both cars reach the yard and queue for one server"],
    [cars.one.ready, "Car 1 is ready for the express"],
    [cars.cutoff, "The express closes"],
    [cars.two.ready, "Car 2 is ready, 26.135 s after the cutoff"],
    [cars.one.leaves, "The express leaves with car 1"],
    [cars.two.rebooked, "Car 2 is rebooked on the next train"],
    [cars.one.arrives, "Car 1 arrives and earns $1,360"],
    [cars.two.leaves, "The next train leaves with car 2"],
    [cars.promise, "The promised delivery time passes"],
    [cars.two.arrives, "Car 2 arrives 11 min 33 s late and earns $1,360"],
    [RECEIPT, "The mill pays $800"],
    [MATCHED, "$600 of that payment is matched to the charges"],
  ].sort((a, b) => (a[0] as number) - (b[0] as number)) as [number, string][];

  function layout(w: number) {
    width = w;
    const small = w < 640;
    const left = small ? 50 : 74, right = 8, lane = small ? 34 : 38, top = 40;
    const chartTop = top + 2 * lane + 44, chartHeight = small ? 150 : 180, height = chartTop + chartHeight + 28;
    svg.setAttribute("viewBox", `0 0 ${w} ${height}`);
    svg.setAttribute("height", String(height));
    svg.replaceChildren();
    x = (time) => left + ((time - FROM) / (TO - FROM)) * (w - left - right);
    const y = (n: number) => chartTop + chartHeight * (1 - n / 3000);
    const grid = el("g", { class: "grid" }, svg);
    for (let h = 7; h <= 13; h += small ? 2 : 1) {
      const px = x(h * 3_600_000);
      el("line", { x1: px, x2: px, y1: top - 6, y2: height - 22 }, grid);
      el("text", { x: px, y: height - 6, "text-anchor": "middle" }, grid).textContent = hour(h * 3_600_000);
    }
    for (const n of [0, 1000, 2000, 3000]) {
      el("line", { x1: left, x2: w - right, y1: y(n), y2: y(n) }, grid);
      el("text", { x: left - 8, y: y(n) + 4, "text-anchor": "end" }, grid).textContent = usd(n);
    }
    const bar = (row: number, a: number, b: number, cls: string, words: string, short = "") => {
      const px = x(a), size = Math.max(2, x(b) - px - 1.5), ry = top + row * lane + 5;
      const r = el("rect", { x: px, y: ry, width: size, height: lane - 10, rx: 4, class: cls }, svg);
      el("title", {}, r).textContent = `Car ${row + 1}: ${words}, ${hour(a)} to ${hour(b)}`;
      const text = size > words.length * 7 + 10 ? words : size > short.length * 7 + 8 ? short : "";
      if (text) el("text", { x: px + size / 2, y: ry + (lane - 10) / 2 + 4, "text-anchor": "middle", class: `in ${cls}` }, svg).textContent = text;
    };
    const { one, two } = cars;
    [["Car 1", 0], ["Car 2", 1]].forEach(([name, row]) => (el("text", { x: 0, y: top + (row as number) * lane + lane / 2 + 4, class: "row" }, svg).textContent = name as string));
    bar(0, cars.depart, cars.yard, "ride", "Local", "Local");
    bar(0, cars.yard, one.ready, "serve", "Yard work", "Yard");
    bar(0, one.ready, one.leaves, "idle", "Waits", "");
    bar(0, one.leaves, one.arrives, "ride", "Express", "Exp.");
    bar(1, cars.depart, cars.yard, "ride", "Local", "Local");
    bar(1, cars.yard, one.ready, "idle", "Queue", "");
    bar(1, one.ready, two.ready, "serve", "Yard work", "Yard");
    bar(1, two.ready, two.leaves, "idle", "Waits for the next train", "Waits");
    bar(1, two.leaves, two.arrives, "ride", "Next train", "Next");
    const flag = (time: number, words: string, cls: string, anchor: string) => {
      el("line", { x1: x(time), x2: x(time), y1: top - 10, y2: top + 2 * lane + 2, class: `flag ${cls}` }, svg);
      el("text", { x: x(time) + (anchor === "end" ? -6 : 6), y: top - 14, "text-anchor": anchor, class: `flag ${cls}` }, svg).textContent = words;
    };
    flag(cars.cutoff, small ? "Cutoff 08:20" : "Express closes 08:20", "cut", small ? "end" : "end");
    flag(cars.promise, small ? "Due 09:40" : "Promised by 09:40", "due", "start");

    const steps: [number, ReturnType<typeof money>][] = [FROM, one.arrives, two.arrives, RECEIPT, MATCHED, TO].map((time) => [time, money(time)]);
    const path = (key: "earned" | "cash" | "owed") => steps.map(([time, m], i) => (i ? `H${x(time).toFixed(1)}V${y(m[key]).toFixed(1)}` : `M${x(time).toFixed(1)} ${y(m[key]).toFixed(1)}`)).join("");
    el("path", { d: `${path("earned")}V${y(0)}H${x(FROM)}Z`, class: "earned-area" }, svg);
    el("path", { d: `${path("cash")}V${y(0)}H${x(FROM)}Z`, class: "cash-area" }, svg);
    el("path", { d: path("earned"), class: "earned" }, svg);
    el("path", { d: path("owed"), class: "owed" }, svg);
    el("path", { d: path("cash"), class: "cash" }, svg);
    const note = (time: number, n: number, dy: number, words: string, cls: string, anchor = "start") =>
      (el("text", { x: x(time), y: y(n) + dy, class: `note ${cls}`, "text-anchor": anchor }, svg).textContent = words);
    note(cars.two.arrives + 400_000, 2720, -8, small ? "Earned $2,720" : "Earned: $2,720", "earned");
    note(RECEIPT - 300_000, 900, -8, small ? "Paid $800" : "The mill pays $800", "cash", "end");
    cursor = el("g", { class: "cursor" }, svg);
    el("line", { x1: 0, x2: 0, y1: top - 8, y2: height - 22 }, cursor);
    el("circle", { cx: 0, cy: top - 8, r: 4 }, cursor);
  }
  function draw() {
    if (width) cursor?.setAttribute("transform", `translate(${x(t).toFixed(1)} 0)`);
    setRange(slider, t);
    const said = EVENTS.findLast(([time]) => time <= t)![1];
    $("[data-clock]").textContent = hour(t);
    $("[data-now]").textContent = said;
    slider.setAttribute("aria-valuetext", `${hour(t)}. ${said}`);
    const m = money(t);
    read("earned").querySelector("b")!.textContent = usd(m.earned);
    read("cash").querySelector("b")!.textContent = usd(m.cash);
    read("owed").querySelector("b")!.textContent = usd(m.owed);
    const late = Math.min(t, cars.two.arrives) - cars.promise;
    read("late").querySelector("b")!.textContent = late <= 0 ? (t >= cars.two.ready ? "Rebooked" : "On time") : `${Math.floor(late / 60_000)} min ${Math.floor(late / 1000) % 60} s late`;
    read("late").classList.toggle("bad", late > 0);
  }
  const player = new Player(root, $<HTMLButtonElement>("[data-play]"), (seconds) => {
    t = Math.min(TO, t + seconds * 1_300_000);
    draw();
    return t < TO;
  });
  $("[data-play]").addEventListener("click", () => {
    if (player.playing && t >= TO) t = FROM;
  });
  slider.addEventListener("input", () => {
    player.toggle(false);
    t = +slider.value;
    draw();
  });
  scrub(svg, (px) => {
    const a = x(FROM), b = x(TO);
    t = FROM + ((Math.min(b, Math.max(a, px)) - a) / (b - a)) * (TO - FROM);
    player.toggle(false);
    draw();
  });
  onWidth(svg, (w) => {
    layout(w);
    draw();
  });
  draw();
}

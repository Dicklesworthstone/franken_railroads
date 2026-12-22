/** Chapter 6: weekly average train speed, as the railroads reported it (web/scripts/weekly_speed.py). */
import recorded from "../../data/recorded/speeds.json";
import { el, onWidth, scrub } from "./util";

const { weeks, mph } = recorded as unknown as { weeks: string[]; mph: Record<string, (number | null)[]> };
const NAMES: Record<string, string> = { UP: "Union Pacific", BNSF: "BNSF", CSX: "CSX", NS: "Norfolk Southern", CPKC: "CPKC", CN: "CN in the US", CP: "CP", KCS: "KCS" };
const LOW = 15, HIGH = 31;
const day = (iso: string) => new Date(`${iso}T00:00:00Z`).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" });

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const svg = $<SVGSVGElement>("svg.speeds");
  const buttons = [...root.querySelectorAll<HTMLButtonElement>(".net-pick button")];
  const colour = Object.fromEntries(buttons.map((b) => [b.dataset.road!, b.style.getPropertyValue("--k")]));
  let road = "NS";
  let at = weeks.length - 1;
  let width = 0;
  let cursor: SVGGElement | null = null;
  let x = (i: number) => i;
  const y = (v: number, height: number) => 14 + ((HIGH - v) / (HIGH - LOW)) * (height - 14 - 28);
  const tall = () => (width < 640 ? 280 : 340);
  // CPKC began reporting as one railroad in 2025; its two predecessors fill in the years before.
  const parts = () => (road === "CPKC" ? ["CP", "KCS", "CPKC"] : [road]);

  function layout() {
    if (!width) return;
    const height = tall(), left = 34, right = 6;
    svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
    svg.setAttribute("height", String(height));
    svg.replaceChildren();
    x = (i) => left + (i / (weeks.length - 1)) * (width - left - right);
    const grid = el("g", { class: "grid" }, svg);
    for (let v = LOW; v <= 30; v += 5) {
      el("line", { x1: left, x2: width - right, y1: y(v, height), y2: y(v, height) }, grid);
      el("text", { x: left - 8, y: y(v, height) + 4, "text-anchor": "end" }, grid).textContent = String(v);
    }
    el("text", { x: 0, y: 10 }, grid).textContent = "mph";
    for (let year = 2018; year <= 2026; year += width < 640 ? 2 : 1) {
      const i = weeks.findIndex((w) => w.startsWith(String(year)));
      el("line", { x1: x(i), x2: x(i), y1: 14, y2: height - 24 }, grid);
      el("text", { x: x(i), y: height - 6, "text-anchor": "middle" }, grid).textContent = String(year);
    }
    const path = (id: string) => {
      let d = "", pen = false;
      mph[id]!.forEach((v, i) => {
        if (v === null) return void (pen = false);
        d += `${pen ? "L" : "M"}${x(i).toFixed(1)} ${y(v, height).toFixed(1)}`;
        pen = true;
      });
      return d;
    };
    for (const id of Object.keys(mph)) if (!parts().includes(id)) el("path", { d: path(id), class: "other" }, svg);
    for (const id of parts()) {
      const line = el("path", { d: path(id), class: `mine ${id === road ? "" : "before"}` }, svg);
      line.style.stroke = colour[road]!;
      if (id !== road) {
        const last = mph[id]!.findLastIndex((v) => v !== null);
        el("text", { x: x(last) - 4, y: y(mph[id]![last]!, height) - 12, "text-anchor": "end", class: "note" }, svg).textContent = id;
      }
    }
    cursor = el("g", { class: "cursor" }, svg);
    el("line", { x1: 0, x2: 0, y1: 10, y2: height - 24 }, cursor);
    el("circle", { cx: 0, cy: 0, r: 5 }, cursor).style.fill = colour[road]!;
  }
  function draw() {
    const id = parts().findLast((p) => mph[p]![at] !== null) ?? road;
    const v = mph[id]![at] ?? null;
    $("[data-mph]").textContent = v === null ? "No report" : `${v.toFixed(1)} mph`;
    $("[data-week]").textContent = `${NAMES[id]}, week of ${day(weeks[at]!)}`;
    if (!cursor) return;
    cursor.setAttribute("transform", `translate(${x(at).toFixed(1)} 0)`);
    const dot = cursor.querySelector("circle")!;
    dot.style.display = v === null ? "none" : "";
    if (v !== null) dot.setAttribute("cy", y(v, tall()).toFixed(1));
  }
  const move = (px: number) => {
    at = Math.round(Math.min(1, Math.max(0, (px - x(0)) / (x(weeks.length - 1) - x(0)))) * (weeks.length - 1));
    draw();
  };
  svg.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "touch") move(e.clientX - svg.getBoundingClientRect().left);
  });
  scrub(svg, move);
  // The chart takes the arrow keys too: a week at a time, or a quarter with shift.
  svg.tabIndex = 0;
  svg.addEventListener("keydown", (e) => {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!by) return;
    e.preventDefault();
    at = Math.min(weeks.length - 1, Math.max(0, at + by * (e.shiftKey ? 13 : 1)));
    draw();
  });
  for (const b of buttons)
    b.addEventListener("click", () => {
      road = b.dataset.road!;
      for (const o of buttons) o.setAttribute("aria-pressed", String(o === b));
      layout();
      draw();
    });
  onWidth(svg, (w) => {
    width = w;
    layout();
    draw();
  });
  draw();
}

/**
 * The recorded meet. The two sheets in web/data were exported by `cargo xtask run-physical`
 * (see web/data/export-sheets.sh). The reader and the projection are the project's own
 * modules from tools/public_rail: they check the event sequence, then place each train
 * between two commits. Nothing here decides who holds a section.
 */
import crewReader from "../../../tools/public_rail/sheet_crew.js";
import reader from "../../../tools/public_rail/sheet.js";
import line from "../../../tools/public_rail/sheet_line.js";
import heldSheet from "../../data/held-crew.json";
import normalSheet from "../../data/normal-crew.json";
import { el } from "./util";

export type Mode = "work" | "plain";
export interface Event {
  i: number;
  t: bigint;
  key: { t: string; round: number; phase: number; target: string; origin: string; oseq: string };
  action: { kind: string; train?: string; unit?: number; stage?: string; pay?: any[]; units?: number[] };
}
export interface Run {
  mode: Mode;
  model: any;
  plan: any;
  events: Event[];
}
export const load = (sheet: unknown, mode: Mode = "plain"): Run => {
  const model = reader.validate(sheet);
  return { mode, model, plan: line.prepare(model), events: model.events };
};
export const runs: Record<Mode, Run> = { work: load(heldSheet, "work"), plain: load(normalSheet) };

/** Section numbers change from one generated railroad to the next. This names the ones that matter. */
export function layoutOf(run: Run) {
  const links = [...run.plan.map.links.values()] as any[];
  const siding = links.filter((l) => l.start.lane || l.end.lane).sort((a, b) => a.start.rank - b.start.rank).map((l) => l.unit as number);
  // When the trains never meet they can share one route, and there is no second track to draw.
  const main = links.find((l) => !l.start.lane && !l.end.lane && l.end.rank - l.start.rank > 1)?.unit as number | undefined;
  const [east, west] = ["East", "West"].map((dir) => [...run.model.trains.values()].find((r: any) => r.dir === dir) as any);
  // Every section once, west to east, with the main track after the siding it runs beside.
  const order = (east.route as number[]).flatMap((u) => (main !== undefined && u === siding.at(-1) ? [u, main] : [u]));
  return { siding, main, east, west, order };
}

export const viewAt = (run: Run, ms: number) => line.atTime(run.plan, BigInt(Math.round(ms)));
export const viewOf = (run: Run, index: number) => line.project(run.plan, index);
export const crewAt = (run: Run, index: number) => crewReader.crewAt(run.model, index);
export const ms = (t: bigint) => Number(t);
export const clock = (t: number) => reader.clock(BigInt(Math.round(t))) as string;
export const shortClock = (t: number) => clock(t).replace(/\.\d+$/, "");
export const dollars = (cents: bigint | number) => {
  const n = Number(cents);
  return `${n < 0 ? "−" : ""}$${(Math.abs(n) / 100).toLocaleString("en-US", { minimumFractionDigits: 2 })}`;
};

const trainName = (run: Run, key?: string) => {
  const train = [...run.model.trains.values()].find((r: any) => r.train === key);
  return train?.dir === "East" ? "Eastbound" : "Westbound";
};
const crewStage: Record<string, string> = {
  other_mandatory_service: "crew reports for duty",
  operating: "crew begins operating",
  securement: "crew begins securing the train",
  administrative_handover: "crew begins handover",
  released: "crew is released and paid",
  audit: "crew hours are checked",
};
const workStage: Record<string, string> = {
  proposed: "Track work asks for the whole line",
  granted: "Track work takes the whole line",
  work_started: "Track work starts",
  overrun: "The work window ends and the job is still running",
  work_completed: "Track work finishes; the crew clears the line",
  released: "Track work gives the line back",
};
/** One committed event, in words. */
export function describe(run: Run, e: Event): string {
  const { kind, unit, stage } = e.action;
  const who = trainName(run, e.action.train);
  if (kind === "enter") return `${who} enters section ${unit}`;
  if (kind === "head_exit") return `${who} head leaves section ${unit}`;
  if (kind === "rear_clear") return `${who} rear clears section ${unit}`;
  if (kind === "work") return workStage[stage!] ?? "Track work";
  if (kind === "crew") return `${who} ${crewStage[stage!] ?? "crew"}`;
  if (kind === "supply") return "Fuel pad receives 400 L";
  if (kind === "refuel") return "Locomotive 102 takes 350 L from the pad";
  if (kind === "meter") return "Fuel meter reading";
  if (kind === "switch") return "Eastbound picks up its cars";
  return kind;
}

/**
 * The line as a diagram. Section widths follow the square root of their length, so the two
 * 529 m siding tracks stay visible beside a 7.7 km block. Trains are drawn longer than scale.
 */
export class Track {
  private x = new Map<number, [number, number, number, number]>();
  private bands = new Map<number, SVGPathElement>();
  private rears = new Map<number, SVGPathElement>();
  private trains: { group: SVGGElement; body: SVGPathElement; lamp: SVGCircleElement }[] = [];
  private dip = 30;
  private y = 0;

  constructor(private svg: SVGSVGElement) {}

  layout(width: number, run: Run, compact = false) {
    const { main } = layoutOf(run);
    this.x.clear();
    this.bands.clear();
    this.rears.clear();
    const { map, sections } = run.plan;
    const small = width < 640;
    const height = compact ? 106 : small ? 118 : 132;
    this.dip = compact || small ? 28 : 36;
    this.y = compact ? 30 : small ? 38 : 42;
    this.svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
    this.svg.setAttribute("height", String(height));
    this.svg.replaceChildren();
    const pad = 6;
    const weight = (unit: number) => Math.sqrt(Number(sections.get(unit).length));
    // Rank positions come from the eastbound route, which includes the siding.
    const east = [...run.model.trains.values()].find((r: any) => r.dir === "East") as any;
    const total = east.route.reduce((n: number, u: number) => n + weight(u), 0);
    const at = [pad];
    for (const u of east.route) at.push(at.at(-1)! + (weight(u) / total) * (width - 2 * pad));
    const rail = el("g", { class: "rails" }, this.svg);
    const held = el("g", { class: "held" }, this.svg);
    const names = el("g", { class: "names" }, this.svg);
    for (const link of map.links.values()) {
      const a = at[link.start.rank]!, b = at[link.end.rank]!;
      const la = -link.start.lane, lb = -link.end.lane;
      this.x.set(link.unit, [a, b, la, lb]);
      const d = this.path(link.unit, 0, 1);
      el("path", { d, class: "bed" }, rail);
      el("path", { d, class: "rail" }, rail);
      this.bands.set(link.unit, el("path", { d, class: "band" }, held));
      this.rears.set(link.unit, el("path", { d, class: "rear" }, held));
      const label = el("text", { x: (a + b) / 2, y: la || lb ? this.y + this.dip + 22 : this.y + (link.unit === main ? -14 : 26), "text-anchor": "middle" }, names);
      label.textContent = small || b - a < 90 ? String(link.unit) : `Section ${link.unit}`;
    }
    for (const node of map.nodes.values()) el("circle", { cx: at[node.rank]!, cy: this.y - node.lane * this.dip, r: 2.6, class: "joint-dot" }, rail);
    const ends = el("g", { class: "ends" }, this.svg);
    el("text", { x: pad, y: height - 6 }, ends).textContent = "West yard";
    el("text", { x: width - pad, y: height - 6, "text-anchor": "end" }, ends).textContent = "East yard";
    this.trains = ["east", "west"].map((dir) => {
      const group = el("g", { class: `train ${dir}` }, this.svg);
      return { group, body: el("path", { class: "consist" }, group), lamp: el("circle", { r: 3, class: "headlamp" }, group) };
    });
  }

  private point(unit: number, f: number): [number, number] {
    const [a, b, la, lb] = this.x.get(unit)!;
    const s = f * f * (3 - 2 * f);
    return [a + (b - a) * f, this.y + this.dip * (la + (lb - la) * s)];
  }
  /** The part of a section between two fractions of its length, west to east. */
  private path(unit: number, from: number, to: number) {
    const [, , la, lb] = this.x.get(unit)!;
    const steps = la === lb ? 1 : 12;
    let d = "";
    for (let i = 0; i <= steps; i++) {
      const [x, y] = this.point(unit, from + ((to - from) * i) / steps);
      d += `${i ? "L" : "M"}${x.toFixed(2)} ${y.toFixed(2)}`;
    }
    return d;
  }

  draw(run: Run, view: any) {
    const { tracks } = view.frame;
    for (const [unit, band] of this.bands) {
      const state = tracks.get(unit);
      const owner = !state ? "" : state.work ? "work" : state.dir === "East" ? "east" : "west";
      band.setAttribute("class", `band ${owner} ${state?.rear ? "dim" : ""}`);
      this.rears.get(unit)!.setAttribute("class", `rear ${state?.rear ? owner : ""}`);
    }
    view.trains.forEach((t: any, i: number) => {
      const { group, body, lamp } = this.trains[i]!;
      const spans = run.plan.trains[i];
      // sheet_line.trainAt and prepare both supply millimetres as bigint.
      const advance: bigint = t.advance, length: bigint = spans.length;
      const rear = advance - length;
      // Before its first entry a train waits in the yard; after its last clearance it has left the line.
      group.setAttribute("data-state", t.finished ? "gone" : t.head || t.blocks.length ? "out" : "yard");
      if (t.finished) return;
      const flip = t.dir === "West";
      const place = (d: bigint): [number, number, number, number] => {
        const step = spans.route.findLast((s: any) => s.start <= d) ?? spans.route[0];
        const f = Math.min(1, Math.max(0, Number(d - step.start) / Number(step.length)));
        return [...this.point(step.unit, flip ? 1 - f : f), step.unit, f];
      };
      const front = d3(t.distance, spans.distance);
      const [x, y] = place(front);
      const back = rear < 0n ? 0n : rear;
      const [bx, by] = place(back);
      // Keep a train visible where 232 m would be a few pixels, but never past the last section it holds.
      const min = 20;
      const want = Math.max(min, Math.abs(x - bx));
      const dir = flip ? 1 : -1;
      const tail = Math.min(this.edge("max"), Math.max(this.edge("min"), x + dir * want));
      const slope = Math.abs(y - by) > 0.4 && Math.abs(x - bx) > 1 ? by : y;
      body.setAttribute("d", `M${tail.toFixed(2)} ${slope.toFixed(2)}L${x.toFixed(2)} ${y.toFixed(2)}`);
      lamp.setAttribute("cx", x.toFixed(2));
      lamp.setAttribute("cy", y.toFixed(2));
    });
  }
  private edge(which: "min" | "max") {
    const xs = [...this.x.values()].flatMap(([a, b]) => [a, b]);
    return Math[which](...xs);
  }
}
const d3 = (d: bigint, max: bigint) => (d < 0n ? 0n : d > max ? max : d);


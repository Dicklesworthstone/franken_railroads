/** Each scene's chart, which is also its timeline: the playhead runs along it and dragging it moves the run. */
import type { Journey, Picks, SceneId } from "./scenes";
import { PSI } from "./scenes";
import type { Stage } from "./stage";
import type { Trial } from "./types";

export interface Chart {
  /** Read aloud in place of the picture. */
  says: string;
  from: number;
  to: number;
  /** The smallest useful move, for the arrow keys. */
  step: number;
  at(): number;
  go(v: number): void;
  words(v: number): string;
  draw(g: CanvasRenderingContext2D, box: Box): void;
  legend: [text: string, colour: string][];
}
export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
  /** Where a value on the time or distance axis falls. */
  x(v: number): number;
}
export const PAD = { top: 20, bottom: 20 };
const TEXT = "#b9b1a8", BRIGHT = "#f0ebe5", GRID = "rgb(238 220 200 / 0.13)";
const LEFT = "#7ee8c7", RIGHT = "#ffb45c", PULL = "#6fb8ff", PUSH = "#ff8a4c";
type RGB = [number, number, number];
const REST: RGB = [20, 23, 29];
const BLUE: RGB[] = [[42, 92, 150], [111, 184, 255], [226, 242, 255]], ORANGE: RGB[] = [[140, 58, 26], [255, 138, 76], [255, 236, 214]];
function ramp(f: number, stops: RGB[]): RGB {
  const t = Math.min(1, Math.max(0, f)) * 3, i = Math.min(2, Math.floor(t)), a = i ? stops[i - 1]! : REST, b = stops[i]!;
  return a.map((c, k) => c + (b[k]! - c) * (t - i)) as RGB;
}
const label = (g: CanvasRenderingContext2D, text: string, x: number, y: number, o: { align?: CanvasTextAlign; colour?: string; bold?: boolean } = {}) => {
  g.font = `${o.bold ? 650 : 500} 11.5px Inter, system-ui, sans-serif`;
  g.textAlign = o.align ?? "left";
  g.textBaseline = "alphabetic";
  g.fillStyle = o.colour ?? TEXT;
  g.fillText(text, x, y);
};
/** Ticks at round numbers, as many as fit. */
function axis(g: CanvasRenderingContext2D, b: Box, from: number, to: number, unit: string, scale = 1) {
  const room = Math.max(2, Math.floor(b.width / 92)), raw = (to - from) / scale / room;
  const p = 10 ** Math.floor(Math.log10(raw)), step = [1, 2, 5, 10].map((m) => m * p).find((s) => s >= raw)!;
  const places = Math.max(0, -Math.floor(Math.log10(step) + 1e-9));
  for (let v = Math.ceil(from / scale / step - 1e-9) * step; v <= to / scale + 1e-9; v += step) {
    const x = b.x(v * scale);
    g.fillStyle = GRID;
    g.fillRect(Math.round(x), b.top, 1, b.height);
    const last = x > b.left + b.width - 26, first = x < b.left + 12;
    label(g, `${v.toFixed(places)}${last || first ? ` ${unit}` : ""}`, x, b.top + b.height + 15, { align: last ? "right" : first ? "left" : "center" });
  }
}
/** A mark at a moment, with its name. Names that would run off the right side go to the left of the line. */
function mark(g: CanvasRenderingContext2D, b: Box, v: number, text: string, row = 0) {
  const x = b.x(v);
  g.fillStyle = "rgb(255 255 255 / 0.55)";
  g.fillRect(Math.round(x), b.top - 4, 1, b.height + 4);
  g.font = "650 11.5px Inter, system-ui, sans-serif";
  const flip = x + g.measureText(text).width + 8 > b.left + b.width;
  label(g, text, x + (flip ? -6 : 6), b.top + 9 + row * 14, { align: flip ? "right" : "left", colour: BRIGHT, bold: true });
}
/** Paints a table once, a pixel per reading, and stretches it over the box. */
function sheet(columns: number, rows: number, colour: (column: number, row: number) => RGB) {
  const c = document.createElement("canvas");
  c.width = columns;
  c.height = rows;
  const g = c.getContext("2d")!, image = g.createImageData(columns, rows);
  for (let r = 0; r < rows; r++)
    for (let k = 0; k < columns; k++) {
      const [x, y, z] = colour(k, r), i = 4 * (r * columns + k);
      image.data[i] = x;
      image.data[i + 1] = y;
      image.data[i + 2] = z;
      image.data[i + 3] = 255;
    }
  g.putImageData(image, 0, 0);
  return c;
}
function heat(g: CanvasRenderingContext2D, b: Box, picture: HTMLCanvasElement, rows: number) {
  g.imageSmoothingEnabled = false;
  g.drawImage(picture, b.left, b.top, b.width, b.height);
  g.imageSmoothingEnabled = true;
  if (b.height / rows > 3.5) {
    g.fillStyle = "#0a0c10";
    for (let r = 1; r < rows; r++) g.fillRect(b.left, b.top + (b.height * r) / rows - 0.5, b.width, 1);
  }
}
/** Names the ends of the train beside a heat map, or inside it when there's no margin. */
function ends(g: CanvasRenderingContext2D, b: Box) {
  if (b.left < 30) return;
  label(g, "Front", b.left - 8, b.top + 10, { align: "right" });
  label(g, "Rear", b.left - 8, b.top + b.height, { align: "right" });
}
function trace(g: CanvasRenderingContext2D, b: Box, n: number, x: (i: number) => number, y: (i: number) => number, colour: string, fill?: number) {
  const path = new Path2D();
  for (let i = 0; i < n; i++) path.lineTo(x(i), y(i));
  if (fill !== undefined) {
    const under = new Path2D(path);
    under.lineTo(x(n - 1), fill);
    under.lineTo(x(0), fill);
    g.globalAlpha = 0.16;
    g.fillStyle = colour;
    g.fill(under);
    g.globalAlpha = 1;
  }
  g.strokeStyle = colour;
  g.lineWidth = 1.8;
  g.lineJoin = "round";
  g.stroke(path);
}
const scale = (g: CanvasRenderingContext2D, b: Box, rows: [text: string, y: number][]) => {
  for (const [text, y] of rows) {
    g.fillStyle = GRID;
    g.fillRect(b.left, Math.round(y), b.width, 1);
    if (b.left >= 30) label(g, text, b.left - 8, y + 4, { align: "right" });
    else label(g, text, b.left + 3, y - 3);
  }
};

function profile(stage: Stage, run: Journey): Chart {
  const { world } = stage, [, over] = stage.line.source.cross as [number, number];
  const N = 700, from = run.start, to = run.end, at = (i: number) => from + ((to - from) * i) / (N - 1);
  const high = Array.from({ length: N }, (_, i) => world.at(at(i)).y);
  const top = Math.max(...high), peak = high.indexOf(top);
  // Force at each point of the picture: which stretches the motors pull and which the brakes hold.
  let k = 0;
  const push = high.map((_, i) => {
    while (k < run.at.length - 1 && run.at[k + 1]! <= at(i)) k++;
    return run.force[k]!;
  });
  return {
    says: `Elevation of the line, 112 kilometers long, with its summit of ${Math.round(top).toLocaleString("en-US")} meters at kilometer ${(at(peak) / 1000).toFixed(0)}`,
    from,
    to,
    step: 500,
    at: () => stage.head,
    go: (v) => stage.seek(stage.when(v)),
    words: (v) => `Kilometer ${(v / 1000).toFixed(1)}, ${Math.round(world.at(v).y).toLocaleString("en-US")} meters up`,
    legend: [["Motors pulling", PUSH], ["Brakes holding", LEFT]],
    draw(g, b) {
      const y = (z: number) => b.top + b.height - (z / 1300) * b.height;
      axis(g, b, from, to, "km", 1000);
      const wide = b.width / (N - 1);
      for (let i = 0; i < N; i++) {
        const f = push[i]!;
        g.fillStyle = f >= 0 ? PUSH : LEFT;
        g.globalAlpha = 0.14 + 0.5 * Math.min(1, Math.abs(f) / 1.5e6);
        g.fillRect(b.left + i * wide, y(high[i]!), wide + 0.6, b.top + b.height - y(high[i]!));
      }
      g.globalAlpha = 1;
      trace(g, b, N, (i) => b.left + i * wide, (i) => y(high[i]!), "#ffd9bd");
      for (const [s, z, text] of [[over, world.at(over).y, "Tehachapi Loop"], [at(peak), top, `Summit, ${Math.round(top).toLocaleString("en-US")} m`]] as const) {
        const x = b.x(s), left = s === over;
        g.fillStyle = "#fff";
        g.beginPath();
        g.arc(x, y(z), 3.4, 0, 7);
        g.fill();
        label(g, text, x + (left ? -9 : 9), y(z) - (left ? 6 : 1), { align: left ? "right" : "left", colour: BRIGHT, bold: true });
      }
      if (run.stop !== null) mark(g, b, run.stop, "2 min stop", 1);
    },
  };
}

function forces(stage: Stage, run: Trial, p: Picks): Chart {
  const { couplers: n, frames, force, period } = run;
  const picture = sheet(frames, n, (k, r) => {
    const f = force[k * n + r]!;
    return ramp(Math.abs(f) / 1.1e6, f >= 0 ? BLUE : ORANGE);
  });
  const at = (peak: number | null) => (peak === null ? "" : `coupler ${peak}`);
  return {
    ...timed(stage),
    says: `Force in all ${n} couplers over ${Math.round(frames * period)} seconds. The hardest pull is ${Math.round(run.peak.draft_N / 1000)} kilonewtons at ${at(run.peak.draft_link)} and the hardest squeeze is ${Math.round(run.peak.buff_N / 1000)} at ${at(run.peak.buff_link)}`,
    legend: [["Pull", PULL], ["Squeeze", PUSH]],
    draw(g, b) {
      axis(g, b, 0, stage.to, "s");
      heat(g, b, picture, n);
      ends(g, b);
      const late = p.place === "spread" ? +p.delay! : 0;
      for (const [t, text] of [[4, "Coast"], [6, "Brake"]] as const) {
        label(g, text, b.x(t), b.top - 7, { align: "center", colour: BRIGHT, bold: true });
        g.fillStyle = "#fff";
        g.fillRect(Math.round(b.x(t)), b.top - 3, 1, b.height + 3);
      }
      if (late) {
        g.setLineDash([3, 3]);
        g.strokeStyle = "rgb(255 255 255 / 0.75)";
        g.lineWidth = 1;
        for (const t of [4 + late, 6 + late]) g.stroke(new Path2D(`M${Math.round(b.x(t)) + 0.5} ${b.top}V${b.top + b.height}`));
        g.setLineDash([]);
        if (b.width > 560) label(g, `The remote locomotives act ${late} s later`, b.x(6 + late) + (late < 4 ? 6 : 0), b.top - 7, { align: late < 4 ? "left" : "center" });
      }
      ring(g, b, run.peak.buff_N > run.peak.draft_N ? [run.peak.buff_s!, run.peak.buff_link!] : [run.peak.draft_s!, run.peak.draft_link!], n);
    },
  };
}
/** Circles the peak. Links are counted from one. */
function ring(g: CanvasRenderingContext2D, b: Box, [t, link]: [number, number], rows: number) {
  g.strokeStyle = "#fff";
  g.lineWidth = 1.6;
  g.beginPath();
  g.arc(b.x(t), b.top + (b.height * (link - 0.5)) / rows, 6, 0, 7);
  g.stroke();
}
const timed = (stage: Stage) => {
  const slow = stage.to - stage.from < 4;
  return {
    from: stage.from,
    to: stage.to,
    step: slow ? 0.005 : 0.1,
    at: () => stage.time,
    go: (v: number) => stage.seek(v),
    words: (v: number) => `${v.toFixed(slow ? 3 : 1)} seconds`,
  };
};

function pressures(stage: Stage, run: Trial, p: Picks): Chart {
  const { cylinder, contact } = run.air!, n = run.cars;
  const picture = sheet(run.frames, n, (k, r) => ramp((cylinder[k * n + r]! - 101_325) / (42 * PSI), ORANGE));
  return {
    ...timed(stage),
    says: `Brake cylinder pressure in all ${n} cars over ${Math.round(stage.to)} seconds. ${contact.filter((t) => t !== null).length} of them start braking`,
    legend: [["Cylinder pressure", PUSH], ["Shoes press the wheels", "#ffffff"]],
    draw(g, b) {
      axis(g, b, 0, stage.to, "s");
      heat(g, b, picture, n);
      ends(g, b);
      g.fillStyle = "#fff";
      const tall = b.height / n;
      contact.forEach((t, i) => t !== null && g.fillRect(b.x(t) - 1, b.top + i * tall, 2.4, Math.max(1.5, tall)));
      label(g, "Brakes set", b.x(1), b.top - 7, { colour: BRIGHT, bold: true });
      if (p.then === "release") label(g, "Released", b.x(7), b.top - 7, { colour: BRIGHT, bold: true });
    },
  };
}

function rolling(stage: Stage, run: Trial, p: Picks): Chart {
  const { names, data, rows, dt } = run.fine!, w = names.length, every = 40, n = Math.floor(rows / every);
  const read = (name: string, i: number) => data[Math.min(rows - 1, i * every) * w + names.indexOf(name)]!;
  const { radius, axles } = run.wheels!, a = axles[0]!;
  const car = Float32Array.from({ length: n }, (_, i) => read("speed", i) * 2.23694), rim = Float32Array.from({ length: n }, (_, i) => read("omega", i) * radius * 2.23694);
  const top = Math.ceil((Math.max(...car) + 1) / 5) * 5;
  return {
    ...timed(stage),
    says: `Speed of the car and of the wheel rim. ${a.lock === null ? "The wheel keeps turning" : `The wheel stops at ${a.lock.toFixed(2)} seconds${a.restart === null ? "" : ` and turns again at ${a.restart.toFixed(2)}`}`}`,
    legend: [["Car", LEFT], ["Wheel rim", RIGHT]],
    draw(g, b) {
      const y = (v: number) => b.top + b.height - (Math.max(0, v) / top) * b.height;
      axis(g, b, stage.from, stage.to, "s");
      if (a.entry !== null) {
        const x = b.x(a.entry), wide = b.x(Math.min(stage.to, a.exit ?? stage.to)) - x;
        g.fillStyle = "rgb(111 184 255 / 0.13)";
        g.fillRect(x, b.top, wide, b.height);
        label(g, p.rail === "0.34" ? "The same 26 m, dry" : "On the slick rail", x + wide / 2, b.top - 7, { align: "center", colour: BRIGHT, bold: true });
      }
      scale(g, b, [[`${top} mph`, y(top)], [`${top / 2}`, y(top / 2)]]);
      const first = Math.floor(stage.from / dt / every), count = n - first;
      const x = (i: number) => b.x((first + i) * every * dt);
      trace(g, b, count, x, (i) => y(car[first + i]!), LEFT);
      trace(g, b, count, x, (i) => y(rim[first + i]!), RIGHT, y(0));
      if (a.lock !== null) label(g, "Stopped", b.x((a.lock + Math.min(a.restart ?? stage.to, stage.to)) / 2), y(0) - 6, { align: "center", colour: BRIGHT, bold: true });
    },
  };
}

/** Thins a fine record to about one point per pixel but keeps the extremes, so no spike goes missing. */
function thin(stage: Stage, run: Trial, name: string, points = 900): { t: number[]; v: number[] } {
  const { names, data, rows, dt } = run.fine!, w = names.length, c = names.indexOf(name);
  const a = Math.max(0, Math.floor(stage.from / dt) - 1), b = Math.min(rows, Math.ceil(stage.to / dt)), size = Math.max(1, (b - a) / points);
  const t: number[] = [], v: number[] = [];
  for (let k = a; k < b; k += size) {
    let low = Math.floor(k), high = low;
    for (let i = Math.floor(k); i < Math.min(b, k + size); i++) {
      if (data[i * w + c]! < data[low * w + c]!) low = i;
      if (data[i * w + c]! > data[high * w + c]!) high = i;
    }
    for (const i of low < high ? [low, high] : low === high ? [low] : [high, low]) (t.push((i + 1) * dt), v.push(data[i * w + c]!));
  }
  return { t, v };
}

function torque(stage: Stage, run: Trial): Chart {
  const { t, v } = thin(stage, run, "torque");
  const most = Math.ceil(Math.max(...v.map(Math.abs)) / 10_000) * 10_000, change = run.drive!.change;
  return {
    ...timed(stage),
    says: `Torque in the first axle's shaft. It ${change === null ? "never reverses" : `crosses to the other side of the teeth at ${change.toFixed(3)} seconds`}`,
    legend: [["Pulling", PUSH], ["Braking", PULL]],
    draw(g, b) {
      const y = (n: number) => b.top + b.height / 2 - (n / most) * (b.height / 2);
      axis(g, b, stage.from, stage.to, "s");
      scale(g, b, [[`${most / 1000} kN·m`, y(most)], ["0", y(0)], [`−${most / 1000}`, y(-most)]]);
      for (const [colour, top, tall] of [[PUSH, b.top - 2, b.height / 2 + 2], [PULL, y(0), b.height / 2 + 2]] as const) {
        g.save();
        g.beginPath();
        g.rect(b.left, top, b.width, tall);
        g.clip();
        trace(g, b, t.length, (i) => b.x(t[i]!), (i) => y(v[i]!), colour, y(0));
        g.restore();
      }
      mark(g, b, 4, "Motors reverse");
      if (change !== null) mark(g, b, change, "Teeth change sides", 1);
    },
  };
}

function rails(stage: Stage, run: Trial): Chart {
  const left = thin(stage, run, "left"), right = thin(stage, run, "right");
  const most = Math.ceil(Math.max(...left.v, ...right.v) / 100_000) * 100_000;
  const airborne = run.ride!.events.filter((e) => e.side === "right");
  return {
    ...timed(stage),
    says: `Load under the left and right front wheels. ${airborne.length ? `The right wheel leaves the rail ${airborne.length === 1 ? "once" : `${airborne.length} times`}` : "Both wheels stay on the rail"}`,
    legend: [["Left wheel", LEFT], ["Right wheel", RIGHT]],
    draw(g, b) {
      const y = (n: number) => b.top + b.height - (n / most) * b.height;
      axis(g, b, stage.from, stage.to, "s");
      scale(g, b, [[`${most / 1000} kN`, y(most)], [`${most / 2000}`, y(most / 2)]]);
      for (const e of airborne) {
        g.fillStyle = "rgb(255 143 143 / 0.3)";
        g.fillRect(b.x(e.open), b.top, Math.max(2, b.x(e.back ?? stage.to) - b.x(e.open)), b.height);
      }
      trace(g, b, left.t.length, (i) => b.x(left.t[i]!), (i) => y(left.v[i]!), LEFT);
      trace(g, b, right.t.length, (i) => b.x(right.t[i]!), (i) => y(right.v[i]!), RIGHT);
      if (airborne.length) label(g, "Off the rail", b.x(airborne[0]!.open), b.top - 7, { align: "center", colour: BRIGHT, bold: true });
    },
  };
}

export function chart(id: SceneId, stage: Stage, p: Picks): Chart {
  const { run } = stage;
  if (run!.kind === "trip") return profile(stage, run as Journey);
  const t = run as Trial;
  return id === "power" ? forces(stage, t, p) : id === "brakes" ? pressures(stage, t, p) : id === "slide" ? rolling(stage, t, p) : id === "gears" ? torque(stage, t) : rails(stage, t);
}

import { corridor, force, must } from "../facts";
import { escape, readme } from "../layout";
import { chapterClose, chapterOpen, figure, icon, playButton, read, section, seg, tabs, type Chapter } from "../parts";

export const PULL = "#6fb8ff", PUSH = "#ff8a4c";

export const physics: Chapter = {
  id: "physics",
  number: "04",
  label: "Train dynamics",
  short: "Physics",
  colour: "#ff8a4c",
  title: "Physics you can *take apart.*",
  thesis: "The 3D simulator solves couplers, air brakes, gears and springs every quarter millisecond, in your browser. Change the slack, the friction or the radio delay, then run the same train again and compare.",
  jumps: [["Coupler forces", "forces"], ["Air brakes", "air"], ["Cutaways", "cutaway"]],
  card: {
    line: "Couplers, air brakes, gears and springs, solved every quarter millisecond in your browser.",
    facts: ["0.25 ms steps", "112 km of corridor", "Runs offline"],
  },
};

/** The corridor's height from USGS elevation, drawn at build time. */
function elevation() {
  const W = 560, H = 210, base = 176, left = 4;
  const { knots, loop_m, rise_m } = corridor;
  const length = knots.at(-1)![0], top = Math.max(...knots.map((k) => k[1]));
  must("The summit", [top, length], [1229.4, 112_330]);
  const x = (m: number) => left + (m / length) * (W - 2 * left), y = (z: number) => base - (z / 1300) * 140;
  const d = knots.map(([s, z], i) => `${i ? "L" : "M"}${x(s).toFixed(1)} ${y(z).toFixed(1)}`).join("");
  const at = knots.find(([s]) => s >= loop_m[0])!;
  const peak = knots.find((k) => k[1] === top)!;
  return `<svg class="elevation" viewBox="0 0 ${W} ${H}" role="img" aria-label="Elevation of the modeled corridor. It climbs from 128 meters to 1,229 at kilometer 78, passes Tehachapi Loop at kilometer 60, and falls to 812 meters."><defs><linearGradient id="hill" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#ff8a4c" stop-opacity=".55"/><stop offset="1" stop-color="#ff8a4c" stop-opacity=".02"/></linearGradient></defs>
<path d="${d}V${base}H${left}Z" fill="url(#hill)"/><path d="${d}" fill="none" stroke="#ffb48f" stroke-width="2.2"/>
<g class="flag"><path d="M${x(at[0])} ${y(at[1])}V34"/><circle cx="${x(at[0])}" cy="${y(at[1])}" r="4"/><text x="${x(at[0]) - 8}" y="32" text-anchor="end" class="strong">Tehachapi Loop</text><text x="${x(at[0]) - 8}" y="48" text-anchor="end" class="second">climbs ${rise_m.toFixed(0)} m over itself</text></g>
<g class="flag"><path d="M${x(peak[0])} ${y(top)}V20"/><circle cx="${x(peak[0])}" cy="${y(top)}" r="4"/><text x="${x(peak[0]) + 8}" y="18" class="strong">1,229 m</text></g>
<g class="axis">${[0, 25, 50, 75, 100].map((k) => `<text x="${Math.max(x(k * 1000), 12)}" y="198" text-anchor="middle">${k}</text>`).join("")}<text x="${W - 4}" y="198" text-anchor="end">km</text></g></svg>`;
}

/* ---------- The six cutaways ---------- */
interface Cut {
  id: string;
  name: string;
  finding: string;
  say: string;
  /** What the readout shows, in the order recorded in data/recorded/cutaway.json after the time. */
  dials: [label: string, unit: string, digits: number, max: number, colour?: string][];
  facts: [string, string][];
}
const LEFT = "#7ee8c7", RIGHT = "#ffc861";
export const cuts: Cut[] = [
  { id: "geared", name: "Geared drive", finding: "The teeth change sides *145 ms* after the command reverses", say: "At 4 s the command goes from full pull to full braking. The shaft loses its load, crosses the free play between the teeth, and the opposite faces meet at 4.145 s.", dials: [["Shaft torque", "N·m", 0, 12_000]], facts: [["83 : 20", "gear teeth"], ["41.548 kN·m", "peak on this axle"]] },
  { id: "slide", name: "Wheel slide", finding: "The wheel stops and the car *keeps going*", say: "The car runs onto a deliberately slick 26 m of rail with its brakes on. The rim stops at 7.044 s and turns again at 10.062 s. Watch the gold stripe.", dials: [["Car speed", "m/s", 2, 7, LEFT], ["Rim speed", "m/s", 2, 7, RIGHT]], facts: [["6 of 24", "wheelsets locked"], ["17.199 m", "longest slide"]] },
  { id: "separation", name: "Wheel lift", finding: "The right wheel leaves the rail and lands with *572 kN*", say: "A 10 mm dip under one rail at 45 mph. The wheel lifts, lands, and lifts again within 25 ms. In the full sweep, a replay at 50 frames a second misses 10 of 30 such openings.", dials: [["Left wheel", "kN", 1, 600, LEFT], ["Right wheel", "kN", 1, 600, RIGHT], ["Gap", "mm", 2, 8, "#ff8f8f"]], facts: [["6.856 mm", "largest gap"], ["0.25 ms", "per step"]] },
  { id: "crosslevel", name: "Crosslevel", finding: "One axle carries *155.93 kN* on the left and *91.88 kN* on the right", say: "The right rail dips 8 mm and the left stays level. Average the two rails and the lightest wheel reads 123.81 kN, which hides a 31.92 kN difference.", dials: [["Left wheel", "kN", 1, 260, LEFT], ["Right wheel", "kN", 1, 260, RIGHT]], facts: [["5.564 mrad", "peak axle roll"], ["8 mm", "dip, one rail"]] },
  { id: "suspension", name: "Suspension", finding: "A *5 mm* dip takes 22 kN off the axle", say: "Load falls from 306.72 kN to 284.78 as the axle drops into the dip, then overshoots on the way out. The springs and dampers move by their modeled travel, without exaggeration.", dials: [["Axle load", "kN", 1, 360]], facts: [["1.2 m", "dip length"], ["12", "degrees of freedom"]] },
  { id: "brakes", name: "Brake cylinder", finding: "The piston runs *100 mm* before the shoe presses", say: "Air reaches car 1, the piston takes up its travel, and only then does pressure turn into braking force. First force comes at 3.409 s.", dials: [["Cylinder", "psi", 1, 40], ["Piston travel", "mm", 0, 100, LEFT]], facts: [["15 psi", "reduction at 1 s"], ["2.409 s", "from command to force"]] },
];
const cutaway = () =>
  tabs(
    "cutaway",
    "Mechanism",
    cuts.map((c) => ({
      id: c.id,
      button: `<img src="/media/thumb-${c.id}.webp" width="320" height="180" alt="" loading="lazy" decoding="async"><b>${c.name}</b>`,
      body: `<div class="cut" data-cut="${c.id}"><div class="cut-film"><img src="/media/cut-${c.id}.webp" width="1280" height="720" loading="lazy" decoding="async" alt="Cutaway from the 3D simulator: ${escape(c.name.toLowerCase())}."><video muted playsinline preload="none" aria-hidden="true" tabindex="-1" data-src="/media/cut-${c.id}.mp4"></video>
<div class="hud"><p class="hud-clock"><small>Solver clock</small><b class="num" data-t>…</b></p>${c.dials.map(([label, unit, , , colour], i) => `<p data-dial="${i}"${colour ? ` style="--k:${colour}"` : ""}><small>${label}</small><b class="num"><span>…</span> <i>${unit}</i></b><span class="meter"><i></i></span></p>`).join("")}</div><button type="button" class="round" data-cut-play aria-label="Pause">${icon("play")}${icon("pause")}</button></div>
<div class="cut-side"><h5 class="finding">${finding(c.finding)}</h5><p>${c.say}</p><dl>${c.facts.map(([v, k]) => `<div><dd>${v}</dd><dt>${k}</dt></div>`).join("")}</dl><a class="btn" href="/simulator/train/#${c.id}">${icon("cube")}Open it in 3D</a></div></div>`,
    })),
    "films",
  );
const finding = (s: string) => escape(s).replace(/\*(.+?)\*/g, '<em class="g">$1</em>');

must("Peaks", [force.head.pull, force.sync.pull, force.late4.push], [1090.9, 377.3, 929.2]);
const plans: [id: string, name: string][] = [["head", "All in front"], ["sync", "Spread out"], ["late1", "1 s late"], ["late4", "4 s late"]];

export const renderPhysics = () =>
  chapterOpen(
    physics,
    { name: "The corridor it runs on", source: "USGS elevation, Mojave Subdivision", body: elevation(), foot: "112 km of track from the federal rail map. With speed capped at 45 mph, a through trip takes 115.2 minutes in the model. Stopping for two minutes costs another 46.9 seconds and 2.62 gallons of fuel to regain speed." },
    [
      ["0.25 ms", "per physics step, 48,000 steps in a 12 s trial", "#forces"],
      ["1,090.9 → 377.3 kN", "peak coupler pull when the power is spread out", "#forces"],
      ["6.856 mm", "largest modeled gap under a wheel, at 45 mph", "#cutaway"],
    ],
  ) +
  section({
    id: "forces",
    label: "Distributed power",
    title: "Where the train *pulls and squeezes*",
    lede: "Three locomotives and 18 tank cars speed up, coast and brake. Each row is one coupler, front of the train at the top.",
    more: ["Try it in 3D", "/simulator/train/#distributed"],
    body: figure({
      name: "forces",
      live: true,
      kind: "replay",
      chips: ["21 vehicles", "20 couplers"],
      finding: "Spreading the locomotives out cuts peak pull by *65%*. Send their commands 4 s late and compression reaches *929.2 kN*",
      hint: "Pick a train, then drag across the chart",
      body: `<div class="fig-tools">${seg("plan", "Where the locomotives are", plans, "late4")}<ul class="legend"><li style="--k:${PULL}">Pull</li><li style="--k:${PUSH}">Compression</li></ul></div>
<div class="consist"><svg height="64" aria-hidden="true"></svg></div>
<div class="force-grid"><div class="heat"><canvas role="img" aria-label="Force in all twenty couplers over twelve seconds. Blue is pull and orange is compression."></canvas></div>
<div class="peaks"><p>Peak force, kN</p><ul>${plans.map(([id, name]) => `<li data-plan="${id}"><span>${name}</span><i class="pull" style="--w:${(force[id as keyof typeof force].pull / 11).toFixed(1)}%"><b>${force[id as keyof typeof force].pull.toLocaleString("en-US", { minimumFractionDigits: 1 })}</b></i><i class="push" style="--w:${(force[id as keyof typeof force].push / 11).toFixed(1)}%"><b>${force[id as keyof typeof force].push.toLocaleString("en-US", { minimumFractionDigits: 1 })}</b></i></li>`).join("")}</ul></div></div>
<div class="transport short">${playButton}<input type="range" min="0" max="120" step="1" value="0" aria-label="Time in the trial"><p class="when"><b class="num" data-clock>0.0 s</b><span data-now></span></p></div>`,
      how: `Recorded from the simulator’s own solver at 10 samples a second. The bars are the peaks over all 48,000 steps, as published in the [README](${readme("what-changes-when-a-remote-command-arrives-late")}). In a sweep of 108 comparisons, compression rose in all 18 of the four-second braking cases, by 55.2 to 242.8 kN. Slack, stiffness and radio delay are all inputs in the 3D simulator.`,
    }),
  }) +
  section({
    id: "air",
    label: "Air brakes",
    title: "When does *the last car* brake?",
    lede: "The signal is a drop in air pressure that has to travel the length of the train. White ticks mark the moment each car’s shoes press on its wheels.",
    more: ["Try it in 3D", "/simulator/train/#brakes"],
    body: figure({
      name: "air",
      live: true,
      kind: "live",
      chips: ["0.25 ms steps"],
      finding: "With 60 cars and a gentle 6 psi reduction, only *21 of 60* have started braking after 12 seconds",
      hint: "Choose a train and apply the brakes. Point at a car to read its pressure",
      body: `<div class="fig-tools wrapd"><div><small>Cars</small>${seg("cars", "Number of cars", [["6", "6"], ["18", "18"], ["36", "36"], ["60", "60"]], "60")}</div><div><small>Pressure reduction</small>${seg("drop", "Pressure reduction", [["6", "6 psi"], ["10", "10 psi"], ["15", "15 psi"]], "6")}</div><div><small>Then</small>${seg("mode", "What happens next", [["hold", "Hold"], ["release", "Release at 7 s"], ["isolate", "Cut out one car"]], "hold")}</div></div>
<div class="air-grid"><div><div class="heat"><canvas role="img" aria-label="Brake cylinder pressure for every car over twelve seconds"></canvas><p class="tip" data-tip hidden></p></div><div class="ramp"><span>0 psi</span><i></i><span>16 psi</span></div></div>
<div class="reads" aria-live="polite">${read("first", "First car to brake", "…")}${read("last", "Last car to brake", "…")}${read("reached", "Braking by 12 s", "…")}</div></div>`,
      how: "This runs the simulator’s own brake solver on a standing train of 28,600-gallon tank cars with three locomotives. Air moves from car to car through the brake pipe, each car’s valve responds to the pressure it sees, and the piston has to travel before the shoe presses.",
    }),
  }) +
  section({
    id: "cutaway",
    label: "Under the floor",
    title: "Six mechanisms, *filmed at the solver’s clock*",
    lede: "Each clip steps through one event. The readings are the solver’s own values for the frame you’re looking at.",
    more: ["Open the simulator", "/simulator/train/"],
    body: `<div class="fig bare reveal" id="fig-cutaway" data-fig="cutaway">${cutaway()}</div><p class="fine">The whole simulator is one page, about 8 MB to download, and it keeps working offline once loaded.</p>`,
  }) +
  chapterClose;

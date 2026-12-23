/** The 3D digital twin: one live stage with six experiments. src/stage/ runs it; this is what the page says before it does. */
import line from "../../data/stage/line.json";
import { CARS, SCENES, enginesFor } from "../stage/scenes";
import { corridor, must } from "../facts";
import { escape } from "../layout";
import { chapterClose, copy, icon, playButton, seg, tiles, title, type Chapter } from "../parts";

export const twin: Chapter = {
  id: "twin",
  number: "01",
  label: "3D digital twin",
  short: "3D twin",
  colour: "#ff8a4c",
  title: "A freight train you can *take apart.*",
  thesis:
    "Run it over a mountain, then drag the divider and look inside. Change the slack, the brakes or the gears, and your browser solves the whole train again at 4,000 steps for every second of motion.",
  jumps: SCENES.map((s): [string, string] => [s.name, `twin-${s.id}`]),
  card: {
    line: "Drag from daylight to x-ray. Every coupler, brake, gear and spring is solved in your browser.",
    facts: ["0.25 ms steps", "112 km of real terrain", "6 live experiments"],
  },
};
/** The opening train: six locomotives and sixty tank cars, against the distance around the Loop. */
const loop = { train: 6 * line.engine.pulling_m + 60 * line.cars.find((c) => c.id === CARS.tank![0])!.size.length, around: line.cross[1]! - line.cross[0]! };
must("The train and the Loop", [Math.round(loop.train), Math.round(loop.around), enginesFor(60)], [1205, 1167, 6]);
must("The line", [corridor.knots.at(-1)![0], corridor.rise_m.toFixed(0)], [112_330, "23"]);

const look = `<div class="seg look" role="group" aria-label="How the train is drawn" data-look><button type="button" data-v="day" aria-pressed="false">Daylight</button><button type="button" data-v="split" aria-pressed="true">Split</button><button type="button" data-v="xray" aria-pressed="false">X-ray</button></div>`;
const first = SCENES[0]!;
const shown = (id: string) => (id === first.id ? "" : " hidden");

/** Places to start in the full simulator, with a picture from each. */
const more: [picture: string, name: string, say: string, hash: string][] = [
  ["cut-suspension", "Suspension", "Drop an axle into a 5 mm dip and watch springs and dampers catch it.", "#suspension"],
  ["cut-crosslevel", "Uneven rails", "Dip one rail and read the load on each side of the same axle.", "#crosslevel"],
  ["cut-brakes", "Brake rigging", "Follow the piston, lever and shoes of any car in the train.", "#brakes"],
  ["dusk", "Your own recording", "Load a file from a real train and score the model against it.", ""],
];

export const renderTwin = () => `
<div class="chapter" data-chapter="twin" style="--chapter:${twin.colour}">
<section class="opener wide" id="twin" aria-labelledby="twin-title"><span id="physics"></span><div class="wrap">
<div class="wide-head reveal" data-num="${twin.number}"><div><div class="opener-top"><p class="kick"><span class="joint on" aria-hidden="true"></span><span class="num">${twin.number}</span>${twin.label}</p></div>
<h2 class="d2" id="twin-title">${title(twin.title)}</h2></div>
<div><p class="lede">${copy(twin.thesis)}</p><button type="button" class="share" data-share="/twin/" data-title="${escape(twin.title.replaceAll("*", ""))}">${icon("share")}<span>Share</span></button></div></div>
</div>
<div class="twin" id="fig-stage" data-fig="stage" data-scene="${first.id}">
${SCENES.map((s) => `<span class="spot-anchor" id="twin-${s.id}"></span>`).join("")}<span class="spot-anchor" id="forces"></span><span class="spot-anchor" id="air"></span><span class="spot-anchor" id="cutaway"></span>
<div class="wrap"><div class="scenes" role="tablist" aria-label="Experiments">${SCENES.map(
  (s, i) =>
    `<button type="button" role="tab" id="scene-${s.id}" data-scene="${s.id}" aria-selected="${i === 0}" aria-controls="twin-stage"${i ? ' tabindex="-1"' : ""}><img src="/media/scene-${s.id}.webp" width="320" height="180" alt="" loading="lazy" decoding="async"><b>${escape(s.name)}</b><small>${escape(s.scale)}</small></button>`,
).join("")}</div></div>
<div class="twin-stage" id="twin-stage" role="tabpanel" aria-label="Live 3D view" data-frame>
<div class="view" data-view tabindex="0" role="group" aria-label="3D view of the train. Drag or use the arrow keys to turn it, plus and minus to zoom, space to play.">
<img class="poster" src="/media/scene-${first.id}-wide.webp" width="1600" height="900" alt="A 1,205 m freight train passing over itself on Tehachapi Loop, half in daylight and half as an x-ray." loading="lazy" decoding="async">
<div class="pins" data-pins aria-hidden="true"></div>
<div class="wipe" data-wipe tabindex="0" role="slider" aria-label="Divider between daylight and x-ray" aria-valuemin="0" aria-valuemax="100" aria-valuenow="50"><span aria-hidden="true">${icon("left")}${icon("right")}</span></div>
<div class="view-top">${look}<div class="view-keys"><button type="button" class="round" data-dusk aria-pressed="false" aria-label="Dusk">${icon("moon")}</button><button type="button" class="round" data-zoom="out" aria-label="Zoom out">${icon("minus")}</button><button type="button" class="round" data-zoom="in" aria-label="Zoom in">${icon("plus")}</button><button type="button" class="round" data-grow aria-pressed="false" aria-label="Fill the screen">${icon("grow")}</button></div></div>
<div class="view-low">${SCENES.map(
  (s) =>
    `<div data-for="${s.id}"${shown(s.id)}><dl class="dials" data-reads="${s.id}">${s.reads.map(([id, label, unit]) => `<div><dt>${escape(label)}</dt><dd><b data-read="${id}">…</b>${unit ? `<i>${escape(unit)}</i>` : ""}</dd></div>`).join("")}</dl><div class="shots" role="group" aria-label="Camera">${s.shots.map(([v, name], i) => `<button type="button" data-shot="${v}" aria-pressed="${i === 0}">${escape(name)}</button>`).join("")}</div></div>`,
).join("")}</div>
<p class="wait" data-wait>${icon("cube")}<span>Loading the train</span></p>
</div>
<div class="twin-side" data-side>
<div class="say"><h3 class="finding" data-finding aria-live="polite">${title(first.first)}</h3><p data-say>${escape(first.say)}</p></div>
${SCENES.map(
  (s) =>
    `<div class="knobs" data-for="${s.id}"${shown(s.id)}>${s.knobs.map((k) => `<div data-knob="${k.id}"><small id="knob-${s.id}-${k.id}">${escape(k.label)}</small><div class="seg" role="group" aria-labelledby="knob-${s.id}-${k.id}">${k.options.map(([v, text]) => `<button type="button" data-v="${v}" aria-pressed="${v === k.on}">${escape(text)}</button>`).join("")}</div></div>`).join("")}</div>`,
).join("")}
<div class="engine" data-engine="idle"><i class="lamp" aria-hidden="true"></i><p data-ran>Solves in this tab</p></div>
</div>
<div class="deck"><div class="deck-in">
<div class="deck-top">${playButton}<p class="when"><b class="num" data-clock>…</b><span data-now></span></p><p class="slowed" data-slowed></p><div data-for="ride">${seg("pace", "Playback speed", [["1", "1×"], ["5", "5×"], ["20", "20×"]], "1")}</div><ul class="legend" data-legend></ul></div>
<div class="timeline" data-timeline role="slider" tabindex="0" aria-label="Timeline of the run" aria-valuemin="0" aria-valuemax="1" aria-valuenow="0"><canvas data-chart aria-hidden="true"></canvas><i data-head aria-hidden="true"></i></div>
</div></div>
</div></div>
<div class="wrap">
${tiles([
  ["48,000 steps", "in a 12 second run, one every quarter millisecond", "#twin-power"],
  ["1,205 m", "of train on a 1,167 m loop, so it passes over its own tail", "#twin-ride"],
  ["572 kN", "when a wheel lands after leaving the rail at 45 mph", "#twin-lift"],
])}
<div class="beyond reveal"><div class="beyond-copy"><h3 class="d3">${title("Then open the *whole simulator*")}</h3><p class="kicker">64 car models, up to six locomotives, a dynamometer and side-by-side trials, all in one page that keeps working offline.</p><a class="btn go" href="/simulator/train/">${icon("cube")}Open the full simulator</a></div>
<ul>${more.map(([picture, name, say, hash]) => `<li><a href="/simulator/train/${hash}"><img src="/media/${picture}.webp" width="640" height="360" alt="" loading="lazy" decoding="async"><b>${escape(name)}</b><span>${escape(say)}</span></a></li>`).join("")}</ul></div>
<details class="how"><summary>How it works${icon("down")}</summary><p>${copy(
  "The track is 112 km of the federal rail map and the ground is USGS elevation. The pass scene uses the simulator’s trip planner. The other five call its train solver, which works out wheel slip, coupler slack, brake-pipe air, gear teeth and springs together. The page passes your choices to that code unchanged and draws what comes back. The slow-motion scenes read its record of every step. Profile details between surveyed points, paint and scenery are modeled.",
)}</p></details>
</div>
</section>${chapterClose}`;

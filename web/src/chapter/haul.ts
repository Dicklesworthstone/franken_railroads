import rails from "../../media/rails.json";
import { meanSpeed, must } from "../facts";
import { escape } from "../layout";
import { chapterClose, embed, engine, icon, playButton, range, seg, tiles, title, type Chapter } from "../parts";
import { ROADS } from "./data";

export const haul: Chapter = {
  id: "haul",
  number: "02",
  label: "Cross-country",
  short: "Haul",
  colour: "#74c8ff",
  title: "Send a freight train *across the country.*",
  thesis:
    "Pick two cities and the railroads race for the load. Every mile is real track from the federal rail map, each railroad keeps to lines it owns or has rights on, and the Rust engine runs the train over each link in this tab.",
  jumps: [["Race the railroads", "race"]],
  card: {
    line: "Pick two cities. Real track, real railroads, and a Rust engine that runs the train link by link in your browser.",
    facts: ["41,795 rail links", "64 cities", "6 railroads"],
  },
};

const r = rails as unknown as { cities: [string, string, number][]; a: number[]; mm: number[] };
const miles = Math.round(r.mm.reduce((a, b) => a + b, 0) / 1_609_344);
must("The haul map", [r.a.length, r.cities.length, miles], [41_795, 64, 73_138]);

/** The file's name for each railroad, and what this site calls it. */
const FILED: Record<string, string> = { BNSF: "BNSF", UP: "UP", CSX: "CSXT", NS: "NS", CN: "CN", CPKC: "CPKC" };
const roads = ROADS.filter((x) => x.id in FILED).map((x) => ({ filed: FILED[x.id]!, name: x.name, full: x.full, colour: x.colour, mph: meanSpeed(x.id, "2026") }));
must("Average speeds so far in 2026", roads.map((x) => [x.name, x.mph]), [["UP", 24.8], ["BNSF", 25.3], ["CSX", 24.1], ["NS", 20.9], ["CPKC", 21.7], ["CN", 23.5]]);

const TRIPS: [from: string, to: string][] = [
  ["Chicago", "Los Angeles"],
  ["Chicago", "New Orleans"],
  ["Houston", "Kansas City"],
  ["Atlanta", "Newark"],
  ["Seattle", "Chicago"],
];
for (const name of TRIPS.flat()) if (!r.cities.some(([c]) => c === name)) throw Error(`${name} isn't on the rail map.`);
const options = (on: string) =>
  [...r.cities]
    .sort((a, b) => a[0].localeCompare(b[0]))
    .map(([name, state]) => `<option value="${escape(name)}"${name === on ? " selected" : ""}>${escape(name)}, ${escape(state)}</option>`)
    .join("");
const pick = (name: string, label: string, on: string) => `<label class="pick"><small>${label}</small><select data-city="${name}">${options(on)}</select></label>`;

export const renderHaul = () => `
<div class="chapter" data-chapter="haul" style="--chapter:${haul.colour}">
<section class="opener wide" id="haul" aria-labelledby="haul-title"><div class="wrap">
<div class="wide-head reveal" data-num="${haul.number}"><div><div class="opener-top"><p class="kick"><span class="joint on" aria-hidden="true"></span><span class="num">${haul.number}</span>${haul.label}</p></div>
<h2 class="d2" id="haul-title">${title(haul.title)}</h2></div>
<div><p class="lede">${escape(haul.thesis)}</p><button type="button" class="share" data-share="/haul/" data-title="${escape(haul.title.replaceAll("*", ""))}">${icon("share")}<span>Share</span></button></div></div>
</div>
<figure class="race" id="race" data-fig="haul" aria-label="Freight trains racing between two cities on the US rail map">
${embed({ roads, trips: TRIPS })}
<div class="race-map"><canvas data-net aria-hidden="true"></canvas><canvas data-run role="img" aria-label="Map of the US main rail network with the routes of the race"></canvas><p class="race-load" data-load>Loading 73,138 miles of track</p></div>
<div class="race-over wrap">
<div class="race-set glass">
<div class="trips" role="group" aria-label="Trips to try">${TRIPS.map(([a, b], i) => `<button type="button" data-trip="${i}" aria-pressed="${i === 0}">${escape(a)}${icon("right")}${escape(b)}</button>`).join("")}</div>
<div class="picks">${pick("from", "From", "Chicago")}<button type="button" class="round" data-swap aria-label="Swap the two cities">${icon("swap")}</button>${pick("to", "To", "Los Angeles")}</div>
${range("cars", "Cars", 10, 150, 5, 110, "110 cars")}
<div class="race-speed"><small>Speed</small>${seg("pace", "Speed", [["own", "Their 2026 average"], ["same", "Same for all"]], "own")}</div>
<div data-same hidden>${range("mph", "All trains at", 10, 60, 1, 25, "25 mph")}</div>
</div>
<div class="race-board glass"><h3 class="finding" data-finding aria-live="polite">Chicago to Los Angeles, by <em class="g">railroad</em></h3><ol data-board></ol></div>
</div>
<div class="wrap race-foot"><div class="race-strip"><p><b data-owner>Track owner</b><span data-sub></span><em class="num" data-mile></em></p><div class="owners" data-owners aria-hidden="true"></div></div>
<div class="transport short">${playButton}<input type="range" min="0" max="1000" step="1" value="0" aria-label="Progress of the race"><p class="when"><b class="num" data-clock>0 h</b><span data-now>At the yard</span></p></div>
${engine("Ready to run", "replay-corridor --scenario trip.json")}
<details class="how"><summary>How it works${icon("down")}</summary><p>The track is the main network in the federal North American Rail Network file: 41,795 links, with owners and trackage rights. This page finds each railroad’s shortest way through, then <code>cargo xtask replay-corridor</code> runs the train over it link by link, out loaded and back empty. Average speeds are each railroad’s own weekly reports to the Surface Transportation Board for 2026.</p></details></div>
</figure>
<div class="wrap">${tiles([
  ["41,795 links", "of real main-line track, loaded in your browser", "#race"],
  ["2,016 pairs", "of cities you can send a train between", "#race"],
  ["3 events a link", "head in, head out and rear clear, each to the millisecond", "#race"],
])}</div>
</section>${chapterClose}`;

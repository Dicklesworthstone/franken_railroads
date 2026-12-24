/** The national twin's page. The map and its trains are drawn by src/national/app.ts. */
import { icon } from "./parts";
import { repo } from "./layout";

const ROADS: [id: string, name: string][] = [
  ["BNSF", "BNSF Railway"],
  ["UP", "Union Pacific"],
  ["CSXT", "CSX Transportation"],
  ["NS", "Norfolk Southern"],
  ["CN", "Canadian National (US lines)"],
  ["CPKC", "Canadian Pacific Kansas City (US lines)"],
];

export function national() {
  const roads = ROADS.map(
    ([id, name]) =>
      `<li><button type="button" class="nt-road" data-road="${id}" aria-pressed="false"><i style="--c:var(--r-${id})"></i><b>${id}</b><span>${name}</span><output aria-live="off" data-running="${id}">·</output></button></li>`,
  ).join("");
  return `<section class="nt" data-national data-sheet="">
  <div class="nt-stage">
    <canvas class="nt-map" tabindex="0" role="img" aria-label="US freight network with simulated trains. Arrow keys pan. Plus and minus zoom. Zero fits the country."></canvas>
    <svg class="nt-marks" aria-hidden="true"></svg>
    <div class="nt-tip" role="status" hidden></div>
    <p class="nt-wait" data-wait><span class="nt-spin" aria-hidden="true"></span><span data-wait-text>Loading 235,703 links of track</span></p>
    <div class="nt-zoom"><button type="button" class="nt-icon" data-zoom="in" aria-label="Zoom in">${icon("plus")}</button><button type="button" class="nt-icon" data-zoom="out" aria-label="Zoom out">${icon("minus")}</button><button type="button" class="nt-icon" data-zoom="fit" aria-label="Show the whole country">${icon("grow")}</button></div>
    <p class="nt-scale" aria-hidden="true"><i data-scale-bar></i><span data-scale></span></p>
  </div>
  <header class="nt-head">
    <div class="nt-title">
      <p class="nt-kicker">National twin</p>
      <h1>The US freight network, <em>week by week</em></h1>
    </div>
    <div class="nt-clock">
      <button type="button" class="nt-play" data-play disabled aria-label="Play" aria-pressed="false">${icon("play")}${icon("pause")}</button>
      <div class="nt-when">
        <output data-clock aria-live="off">Starting…</output>
        <span data-pending aria-hidden="true"></span>
        <span data-week-label>Loading reports…</span>
      </div>
      <div class="nt-seg" role="group" aria-label="Speed">
        <button type="button" data-pace="1" disabled aria-pressed="false">1 h/s</button><button type="button" data-pace="4" disabled aria-pressed="true">4 h/s</button><button type="button" data-pace="24" disabled aria-pressed="false">1 day/s</button>
      </div>
      <label class="nt-week"><span class="sr">Report week</span><input type="range" data-week disabled min="0" max="1" value="1" step="1" aria-label="Report week"></label>
    </div>
  </header>
  <nav class="nt-tabs" aria-label="Panels">
    <button type="button" data-tab="layers" aria-controls="nt-layers" aria-pressed="false">Layers</button><button type="button" data-tab="roads" aria-controls="nt-reports" aria-pressed="false">Railroads</button><button type="button" data-tab="about" aria-controls="nt-about" aria-pressed="false">How it works</button>
  </nav>
  <aside class="nt-side nt-left" id="nt-layers" tabindex="0" data-panel="layers" aria-label="Map layers">
    <h2>Colour the track by</h2>
    <div class="nt-seg nt-modes" role="group" aria-label="Colour the track by">
      <button type="button" data-mode="owner" aria-pressed="true">Owner</button><button type="button" data-mode="class" aria-pressed="false">Class</button><button type="button" data-mode="tracks" aria-pressed="false">Tracks</button><button type="button" data-mode="rights" aria-pressed="false">Rights</button>
    </div>
    <ul class="nt-legend" data-legend></ul>
    <h2>Railroads <small>simulated trains</small></h2>
    <ul class="nt-roads">${roads}</ul>
    <p class="nt-note" data-mode-note></p>
  </aside>
  <aside class="nt-side nt-right" id="nt-reports" tabindex="0" data-panel="roads" aria-label="The week's reports">
    <div data-report><p class="nt-note">Loading the weekly reports…</p></div>
  </aside>
  <aside class="nt-side nt-about" id="nt-about" tabindex="0" data-panel="about" aria-label="How the twin works">
    <h2>How it works</h2>
    <p>The track is the federal North American Rail Network file: all 235,703 US links, with owners, trackage rights, track counts, subdivisions and yards. Zoom in to see every yard track.</p>
    <p>Each week, the six largest railroads report to the Surface Transportation Board (docket EP 724): carloads originated by commodity, average train speed by train type, and dwell at named terminals. The twin turns those numbers into trains between each railroad's reporting terminals, over the shortest route on track the federal file lists that railroad on.</p>
    <p>Every trip is run by the project's kernel, <code>cargo xtask replay-corridor</code>, compiled to WebAssembly and running in your browser: link by link, at the reported speed, with the reported dwell at each end. A train is drawn only once the kernel has timed its trip.</p>
    <h3>What the twin assumes</h3>
    <ul class="nt-assume" data-assume></ul>
    <h3>Terrain and train rides</h3>
    <p>Click a moving train to follow it at the map clock. The scenic rides replay a simulated passage through a particular place that week. The map uses shaded relief. The ride fits an illustrative rail profile through the terrain. Equipment, trees and lighting are modeled.</p>
    <p>Mapzen Terrain Tiles via AWS Open Data. USGS 3DEP, GMTED2010 and SRTM, NOAA ETOPO1. Contains information licensed under the Open Government Licence – Canada. INEGI, Continental relief, 2016. Map services and data available from U.S. Geological Survey, National Geospatial Program. <a data-terrain-sources>Tile sources and dates</a></p>
    <p class="nt-links"><button type="button" class="btn sm" data-ride-any disabled>${icon("cube")}Ride a train in 3D</button><a class="btn sm" href="/simulator/train/">The physics simulator</a><a class="btn sm" href="${repo}">Source${icon("out")}</a></p>
  </aside>
  <div class="nt-excursion" role="group" aria-label="Scenic train ride">
    <select data-stop aria-label="Choose a scenic train passage"></select>
    <button type="button" data-board disabled>${icon("cube")}<span>Ride in 3D</span></button>
  </div>
  <div class="nt-engine" data-engine="idle"><span class="nt-dot" aria-hidden="true"></span><span data-ran>The kernel starts when the map is ready</span></div>
  <span class="sr" data-result role="status" aria-atomic="true"></span>
  <dialog class="nt-ride" data-ride hidden aria-label="One train in 3D"></dialog>
</section>`;
}

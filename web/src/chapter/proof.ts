import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { ARGS, readReference } from "../client/cut";
import { run } from "../client/wasi";
import { documented, held } from "../facts";
import { readme, repo } from "../layout";
import { bars, chapterClose, chapterOpen, engine, figure, icon, range, section, type Chapter } from "../parts";

export const proof: Chapter = {
  id: "proof",
  number: "06",
  label: "Proof",
  short: "Proof",
  colour: "#c4a5ff",
  title: "Don’t take our word. *Run it again.*",
  thesis:
    "Every run can be repeated to the byte, cut in half, carried to another computer and checked by a second program. You can do all of that from this page.",
  jumps: [["77 identical runs", "parity"], ["Cut and resume", "resume"], ["Shuffle the events", "order"], ["Your data", "recordings"]],
  card: {
    line: "77 native runs, repeated in your browser and matched byte for byte.",
    facts: ["77 of 77 identical", "2,406 tests", "No unsafe Rust"],
  },
};

const PHASE: Record<string, string> = { InfraChange: "#ff9b8a", Release: "#b79bff", Movement: "#7ee8c7", Grant: "#9fd6ff", Yard: "#e2c08a", Crew: "#ffc861", Observe: "#a6b0ba" };
const panel = {
  name: "Nine phases in every millisecond",
  source: "events in one meet",
  body: bars(held.phases.map((p, i) => ({ name: `${i} ${p.name}`, shown: String(p.count), parts: [[p.count, PHASE[p.name] ?? "#7cc4ff"]] })), Math.max(...held.phases.map((p) => p.count))),
  foot: "Release comes before Movement, so track is handed back before a train can enter it, even on the same tick.",
};

/* ---------- The wall ---------- */
/** Sixteen bars from the first sixteen hex digits: enough to tell two hashes apart by eye. */
const print = (sha: string) =>
  `<svg viewBox="0 0 64 20" preserveAspectRatio="none" aria-hidden="true">${[...sha.slice(0, 16)].map((c, i) => {
    const h = 3 + (parseInt(c, 16) / 15) * 17;
    return `<rect x="${i * 4}" y="${(20 - h).toFixed(1)}" width="3" height="${h.toFixed(1)}"/>`;
  }).join("")}</svg>`;
const groups = [...new Set(documented.map((r) => r.args[0]!))].map((c) => ({ c, list: documented.map((r, i) => ({ r, i })).filter(({ r }) => r.args[0] === c) })).sort((a, b) => b.list.length - a.list.length);
const wall = `<div class="wall-top"><p class="wall-count"><b class="num"><span data-same>0</span><i>/77</i></b><span>runs identical</span></p><p class="wall-count"><b class="num" data-bytes>0.00 MB</b><span>of output matched</span></p><button type="button" class="btn sm go" data-again>${icon("reset")}Run all 77 again</button></div>
<div class="wall">${groups.map(({ c, list }) => `<div class="wall-group" style="--n:${list.length}"><h5>${c}</h5><div>${list.map(({ r, i }) => `<button type="button" data-run="${i}" data-state="wait" aria-pressed="false" aria-label="Run ${i + 1}: ${c}">${print(r.sha256)}</button>`).join("")}</div></div>`).join("")}</div>
<div class="hashes"><code class="hash-line" data-command tabindex="0">cargo xtask ${documented[0]!.args.join(" ")}</code><dl><div><dt>Native program</dt><dd data-native>${documented[0]!.sha256}</dd></div><div><dt>Your browser</dt><dd data-mine>waiting for its turn</dd></div></dl><small data-took></small></div>
${engine("Ready to run")}`;

/* ---------- Cut and resume ---------- */
/**
 * The uncut run behind the figure, run here as the page is built so the figure starts at its real length. The
 * browser runs it again and the figure follows what that run reports.
 */
const REF = (() => {
  const engine = new WebAssembly.Module(readFileSync(new URL("../../engine/dist/frr.wasm", import.meta.url)));
  const whole = run(engine, ARGS);
  return readReference(whole.code, whole.out, createHash("sha256").update(whole.out).digest("hex"));
})();
const STOP = Math.min(24, REF.total);
const cut = `<div class="cut-line" aria-hidden="true">${Array.from({ length: REF.total }, (_, i) => (i < STOP ? '<i class="done"></i>' : "<i></i>")).join("")}</div>
<div class="cut-set">${range("cut", "Stop the run", 0, REF.total, 1, STOP, `After event ${STOP}`)}<button type="button" class="btn sm" data-tamper>${icon("aim")}Flip one bit in the file</button></div>
<ol class="cut-steps"><li><small>One run, start to finish</small><code data-whole>…</code></li><li><small>Stopped run, saved to a file</small><code data-file>…</code></li><li><small>Resumed from the file</small><code data-rest>…</code></li></ol>
<p class="told big" data-say aria-live="polite">Stop it anywhere.</p>
${engine("Ready to run", "run-physical --card shortline-mini/v1 --seed 42 --resume run.frr")}`;

const KEY: [name: string, bytes: number, what: string][] = [
  ["Tick", 8, "Millisecond"],
  ["Round", 2, "Pass within it"],
  ["Phase", 1, "0 to 8"],
  ["Target", 8, "Train or track"],
  ["Origin", 8, "Who sent it"],
  ["Sequence", 8, "Its nth message"],
];
const dots = (n: number, cls = "") => `<span class="dots ${cls}" aria-hidden="true">${"<i></i>".repeat(n)}</span>`;

/* ---------- A real train ---------- */
const MARKS: [name: string, low: number, high: number][] = [["Rigid train", 26.77, 27.67], ["All 107 vehicles", 26.17, 27.08]];
const at = (v: number) => (((v - 25.5) / 3) * 100).toFixed(2);
const field = `<div class="field-grid"><div class="speedline"><h5>Exit speed, mph</h5><div class="speed-rows" style="--at:${+at(27) / 100}"><span class="real">27 reported</span>${MARKS.map(([n, a, b]) => `<p><small>${n}</small><i style="--x:${at(a)}%;--w:${(+at(b) - +at(a)).toFixed(2)}%"><b>${a.toFixed(1)}</b><b>${b.toFixed(1)}</b></i></p>`).join("")}</div></div>
<ul class="field-facts"><li><b>107 vehicles</b><span>five ET44ACs and 102 loaded hoppers</span></li><li><b>5 timed positions</b><span>between 19:52:36 and 19:53:22</span></li><li><b>0 parameters</b><span>adjusted to improve the match</span></li></ul></div>`;
const RECORDINGS = ["Ground and wheel speed", "Coupler force", "Brake cylinder pressure", "Wheel rotation in a slide", "Motor and axle speed", "Suspension travel", "Left and right wheel load", "Rail profile"];

export const renderProof = () =>
  chapterOpen(proof, panel, [
    ["77 of 77", "documented runs, byte for byte the same here", "#parity"],
    ["1 bit", "changed in a saved run is enough to get it refused", "#resume"],
    ["178 bugs", "planted on purpose, for the tests to catch", "#behind"],
  ]) +
  section({
    id: "parity",
    label: "Same bytes",
    title: "77 native runs, *repeated in your browser*",
    lede: "Each tile is one command from the documentation. Its bars are drawn from the hash of the native program’s output, and it lights up when your browser produces the same one.",
    more: ["How the page is built", `${repo}/tree/main/web`],
    body: figure({
      name: "parity",
      live: true,
      kind: "live",
      chips: ["SHA-256", "4 MB of reports"],
      finding: "Freight, crews, fuel, yards and refusals: *the same output, to the byte*",
      body: wall,
      how: "The native program ran every command first and its hashes were recorded. This tab runs the same Rust source, compiled to WebAssembly, on the same input files and hashes what it prints.",
    }),
  }) +
  section({
    id: "resume",
    label: "Checkpoints",
    title: "Stop anywhere. *It ends the same way.*",
    lede: "A saved run holds every pending event. Load it on another machine and it carries on as if nothing happened.",
    more: ["How the scheduler works", readme("current-scheduler-foundation")],
    body: figure({
      name: "resume",
      live: true,
      kind: "live",
      chips: [`${REF.total} events`],
      finding: "Cut a run in half, *then try to tamper with it*",
      body: cut,
    }),
  }) +
  section({
    id: "order",
    label: "Event order",
    title: "Shuffle the events *and sort them by key*",
    lede: "Several events can share a millisecond. A 35-byte key gives them one legal order, however they were scheduled and however many threads ran.",
    body: figure({
      name: "order",
      live: true,
      kind: "replay",
      chips: ["events 14 to 21"],
      finding: "Five of these share *one millisecond*, and still have only one legal order",
      body: `<div class="key" aria-label="The 35 bytes of an event key">${KEY.map(([n, b, w]) => `<div style="--n:${b}"><b>${n}</b><small>${w}</small><span>${b} ${b === 1 ? "byte" : "bytes"}</span></div>`).join("")}</div>
<div class="order-grid"><ol class="events"></ol><div class="card"><p class="told" data-verdict aria-live="polite"></p><div class="btnrow"><button type="button" class="btn sm" data-shuffle>${icon("swap")}Shuffle</button><button type="button" class="btn sm go" data-sort>Sort by key</button></div></div></div>`,
    }),
  }) +
  section({
    id: "behind",
    label: "Behind the code",
    title: "What it takes *to be this sure*",
    body: `<ul class="cards three proofs">${[
      `<li class="card">${dots(178, "bugs")}<b>178</b><h4>planted bugs</h4><p>Deliberate faults behind switches, each one there for a test to catch.</p></li>`,
      `<li class="card"><span class="versus" aria-hidden="true"><i>solver</i><i>checker</i></span><b>2 crates</b><h4>for every freight plan</h4><p>One makes the plan. The other checks it without trusting the first.</p></li>`,
      `<li class="card"><span class="lock" aria-hidden="true">unsafe_code = "forbid"</span><b>0 lines</b><h4>of unsafe Rust</h4><p>Forbidden across the whole workspace, with 2,406 tests running on it.</p></li>`,
    ].join("")}</ul>`,
  }) +
  section({
    id: "field",
    label: "A real train",
    title: "Checked against *an investigator’s report*",
    lede: "The Transportation Safety Board of Canada [published](https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R16E0102/eng/r16e0102.pdf#page=14) the timed positions and exit speed of a 107-vehicle train. The 3D simulator’s solver ran the same train down the same grade.",
    more: ["The full comparison", readme("how-does-force-travel-through-the-train")],
    body: `<div class="fig reveal"><div class="fig-body">${field}</div><p class="fine">Position error was 5.7 to 9.6 m across the two grades the report supports. The README has every model’s numbers, including a constant-speed baseline.</p></div>`,
  }) +
  section({
    id: "recordings",
    label: "Your measurements",
    title: "Score it against *your own recording*",
    lede: "Load a file into the simulator and it reports the bias, the root-mean-square error and the worst sample. The file never leaves your computer.",
    more: ["Open the simulator", "/simulator/train/"],
    body: `<ul class="chips reveal">${RECORDINGS.map((s) => `<li>${icon("wave")}${s}</li>`).join("")}</ul>`,
  }) +
  chapterClose;

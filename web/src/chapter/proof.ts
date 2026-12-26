import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { ARGS, readReference } from "../client/cut";
import { run } from "../client/wasi";
import { omission } from "../proof-record";
import { comparisons, coverage, documented, held } from "../facts";
import { escape, readme, repo } from "../layout";
import { bars, chapterClose, chapterOpen, engine, figure, icon, range, section, type Chapter } from "../parts";

export const proof: Chapter = {
  id: "proof",
  number: "06",
  label: "Proof",
  short: "Proof",
  colour: "#c4a5ff",
  title: "Don’t take our word. *Run it again.*",
  thesis:
    "Compare native reports with the output of your own browser. Stop a synthetic freight run at any event, then resume it from the saved file.",
  jumps: [[`Compare ${coverage.paired} runs`, "parity"], ["Cut and resume", "resume"], ["Shuffle the events", "order"], ["Your data", "recordings"]],
  card: {
    line: `Repeat ${coverage.paired} native comparisons in your browser.`,
    facts: [`${coverage.exact} full commands`, `${coverage.outputFiles} files`, "No unsafe Rust"],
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
const { engine: pair, occurrences, producer, readme: basis } = comparisons;
const gaps = occurrences.filter(e => omission(e));
const notes = gaps.map(e => `<li data-omitted="${e.id}"><b>Line ${e.line} · ${e.id}</b> ${escape(omission(e)!)}
<code>${escape(e.example)}</code></li>`).join("");
const build = [
  `README.md · ${basis.sha256}`,
  `Engine revision · ${pair.revision}`,
  `Native · ${pair.native.target} · ${pair.native.sha256}`, pair.native.build,
  `Wasm · ${pair.wasm.sha256}`, pair.wasm.build,
  `Recorder base · ${producer.revision}`,
  ...producer.changed,
  ...Object.entries(producer.inputs).map(([path, fp]) => `${path} · ${fp.bytes} bytes · ${fp.sha256}`),
].join("\n");
const wall = `<div class="wall-top">
  <p class="wall-count"><b class="num"><span data-same>0</span><i>/${coverage.paired}</i></b><span>comparisons matched</span></p>
  <p class="wall-count"><b class="num" data-bytes>0.00 MB</b><span>of output matched</span></p>
  <button type="button" class="btn sm go" data-again>${icon("reset")}Run comparisons</button>
</div>
<div class="proof-status"><p><b data-failed>0</b> failed · <b data-left>${coverage.paired}</b> unexecuted</p><button class="btn sm" type="button" data-inspect hidden>Inspect first failure</button>${engine("Ready to compare")}</div>
<p class="proof-key">${coverage.exact} full commands · <b>−</b> ${coverage.transformed} with file flags removed · <b>+</b> ${coverage.supplemental} supplemental</p>
<div class="wall" role="group" aria-label="Comparisons. Use the arrow keys to select a command.">${groups.map(({ c, list }) => `<div class="wall-group"><h5>${c}</h5><div>${list.map(({ r, i }) => {
  const label = `${i + 1} · ${r.id} · ${r.kind} · ${c}`;
  return `<button type="button" data-run="${i}" data-case="${r.id}" tabindex="${i === 0 ? 0 : -1}" data-state="wait" aria-pressed="${i === 0}" aria-label="${label}" title="${label}">${print(r.sha256)}${r.kind === "exact" ? "" : `<span aria-hidden="true">${r.kind === "supplemental" ? "+" : "−"}</span>`}</button>`;
}).join("")}</div></div>`).join("")}</div>
<div class="hashes"><p data-basis></p><code class="hash-line" data-command tabindex="0">Select a comparison</code>
<dl><div><dt>Native stdout</dt><dd data-native>Waiting</dd></div><div><dt>Browser stdout</dt><dd data-mine>Waiting</dd></div></dl>
<small data-took role="status"></small>
<details><summary>Inputs, stderr and file hashes</summary><pre data-detail></pre></details></div>
<div class="proof-scope">
<p>${coverage.all} README examples include ${coverage.commands} xtask commands. The browser runs ${coverage.exact} in full. It can run ${coverage.transformedOnly} more after removing file flags. The remaining ${coverage.nativeOnly} need a native build. The other ${coverage.other} examples use separate programs.</p>
<details><summary>Which commands can’t run in full?</summary><ul>${notes}</ul></details>
<details><summary>Engine, recording and input versions</summary><pre>${escape(build)}</pre><pre data-assets></pre></details>
</div>`;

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

/* ---------- A real train ---------- */
const MARKS: [name: string, low: number, high: number][] = [["Rigid train", 26.77, 27.67], ["All 107 vehicles", 26.17, 27.08]];
const at = (v: number) => (((v - 25.5) / 3) * 100).toFixed(2);
const field = `<div class="field-grid"><div class="speedline"><h5>Exit speed, mph</h5><div class="speed-rows" style="--at:${+at(27) / 100}"><span class="real">27 reported</span>${MARKS.map(([n, a, b]) => `<p><small>${n}</small><i style="--x:${at(a)}%;--w:${(+at(b) - +at(a)).toFixed(2)}%"><b>${a.toFixed(1)}</b><b>${b.toFixed(1)}</b></i></p>`).join("")}</div></div>
<ul class="field-facts"><li><b>107 vehicles</b><span>five ET44ACs and 102 loaded hoppers</span></li><li><b>5 timed positions</b><span>between 19:52:36 and 19:53:22</span></li><li><b>0 parameters</b><span>adjusted to improve the match</span></li></ul></div>`;
const RECORDINGS = ["Ground and wheel speed", "Coupler force", "Brake cylinder pressure", "Wheel rotation in a slide", "Motor and axle speed", "Suspension travel", "Left and right wheel load", "Rail profile"];

export const renderProof = () =>
  chapterOpen(proof, panel, [
    [`${coverage.exact} of ${coverage.commands}`, "README commands you can run in full here", "#parity"],
    ["1 bit", "changed in a saved run is enough to get it refused", "#resume"],
    [`${coverage.outputFiles} files`, "checked as well as the printed reports", "#parity"],
  ]) +
  section({
    id: "parity",
    label: "Same bytes",
    title: `${coverage.paired} comparisons, *run in your browser*`,
    lede: "Pick a tile to inspect its command. The bars show a piece of the native report’s hash. A match requires the expected exit, both output streams and every listed file.",
    more: ["How the page is built", `${repo}/tree/main/web`],
    body: figure({
      name: "parity",
      live: true,
      kind: "live",
      chips: ["SHA-256", "Synthetic examples"],
      finding: "Do both engines give *the same answer?*",
      body: wall,
      how: "The native program ran each tile first. This tab runs WebAssembly on the same inputs and passes verified checkpoints to later commands. A shortened command gets no credit for files it skips. This comparison covers one native build.",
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
      `<li class="card"><span class="lock" aria-hidden="true">SHA-256</span><b>32 bytes</b><h4>per output hash</h4><p>Changing a single byte in a saved run changes the hash the browser checks.</p></li>`,
      `<li class="card"><span class="versus" aria-hidden="true"><i>solver</i><i>checker</i></span><b>2 crates</b><h4>for every freight plan</h4><p>One makes the plan. The other checks it without trusting the first.</p></li>`,
      `<li class="card"><span class="lock" aria-hidden="true">unsafe_code = "forbid"</span><b>0 lines</b><h4>of unsafe Rust</h4><p>The workspace forbids unsafe Rust.</p></li>`,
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

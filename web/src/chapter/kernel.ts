import { held } from "../facts";
import { readme } from "../layout";
import { bars, chapterClose, chapterOpen, figure, icon, section, type Chapter } from "../parts";

export const kernel: Chapter = {
  id: "kernel",
  number: "04",
  label: "The kernel",
  short: "Kernel",
  colour: "#7cc4ff",
  title: "Same inputs, *same run.*",
  thesis: "To know what one change did, everything else has to stay put. Every event carries a key, and events commit in key order, whatever order they were scheduled in and however many threads are running.",
  jumps: [["Shuffle the events", "order"], ["Stop and resume", "resume"]],
  card: {
    line: "Shuffle the events, split them across threads or stop halfway. The run comes out the same.",
    facts: ["35-byte keys", "58 of 58 cuts match", "0 lines of unsafe"],
  },
};

const PHASE: Record<string, string> = { InfraChange: "#ff9b8a", Release: "#b79bff", Movement: "#7ee8c7", Grant: "#9fd6ff", Yard: "#e2c08a", Crew: "#ffc861", Observe: "#a6b0ba" };
const most = Math.max(...held.phases.map((p) => p.count));
const panel = {
  name: "Nine phases in every millisecond",
  source: "events in the held meet",
  body: bars(held.phases.map((p, i) => ({ name: `${i} ${p.name}`, shown: String(p.count), parts: [[p.count, PHASE[p.name] ?? "#7cc4ff"]] })), most),
  foot: "Release comes before Movement, so a train can’t enter track in the instant before maintenance lets go of it.",
};

const KEY: [name: string, bytes: number, what: string][] = [
  ["Tick", 8, "Millisecond"],
  ["Round", 2, "Pass within it"],
  ["Phase", 1, "0 to 8"],
  ["Target", 8, "Train or track"],
  ["Origin", 8, "Who sent it"],
  ["Sequence", 8, "Its nth message"],
];

const dots = (n: number, cls = "") => `<span class="dots ${cls}" aria-hidden="true">${"<i></i>".repeat(n)}</span>`;

export const renderKernel = () =>
  chapterOpen(kernel, panel, [
    ["35 bytes", "in the key that orders every event", "#order"],
    ["58 of 58", "cut points gave the state of the full run", "#resume"],
    ["1 bit", "changed in a checkpoint makes it fail verification", "#resume"],
  ]) +
  section({
    id: "order",
    label: "Event order",
    title: "Shuffle the events *and sort them by key*",
    more: ["How the scheduler works", readme("current-scheduler-foundation")],
    body: figure({
      name: "order",
      live: true,
      kind: "live",
      chips: ["events 14 to 21"],
      finding: "Five of these share *one millisecond*, and still have only one legal order",
      hint: "Mix them up, then sort by key",
      body: `<div class="key" aria-label="The 35 bytes of an event key">${KEY.map(([n, b, w]) => `<div style="--n:${b}"><b>${n}</b><small>${w}</small><span>${b} ${b === 1 ? "byte" : "bytes"}</span></div>`).join("")}</div>
<div class="order-grid"><ol class="events"></ol><div class="card"><p class="told" data-verdict aria-live="polite"></p><div class="btnrow"><button type="button" class="btn sm" data-shuffle>${icon("swap")}Shuffle</button><button type="button" class="btn sm go" data-sort>Sort by key</button></div></div></div>`,
      how: "These are eight consecutive events of the meet in chapter one. The sort runs in this tab and compares the same fields, in the same order, as the Rust kernel.",
    }),
  }) +
  section({
    id: "resume",
    label: "Checkpoints",
    title: "Stop anywhere *and pick it up again*",
    lede: "A checkpoint is named by the hash of its contents and holds every pending event. An altered file, or one from another scenario, is refused.",
    body: `<div class="cards three proofs">${[
      `<li class="card">${dots(58)}<b>58 of 58</b><h4>cuts match the full run</h4><p>A 57-event meet, stopped after every possible number of events.</p></li>`,
      `<li class="card"><span class="fork" aria-hidden="true">${"<i></i>".repeat(6)}</span><b>6 of 6</b><h4>resumed runs match too</h4><p>Each one ended with the same export as the run that never stopped.</p></li>`,
      `<li class="card"><span class="threads" aria-hidden="true"><i></i><i></i></span><b>1 = 2</b><h4>worker threads</h4><p>Batches of worlds gave the same results with either, and with the seeds reversed.</p></li>`,
      `<li class="card"><span class="lock" aria-hidden="true">SHA-256</span><b>32 bytes</b><h4>per output hash</h4><p>Changing a single byte in a saved run changes the hash the browser checks.</p></li>`,
      `<li class="card"><span class="versus" aria-hidden="true"><i>solver</i><i>checker</i></span><b>2 crates</b><h4>for every freight plan</h4><p>One makes the plan. The other checks it without trusting the first.</p></li>`,
      `<li class="card"><span class="lock" aria-hidden="true">unsafe_code = "forbid"</span><b>0 lines</b><h4>of unsafe Rust</h4><p>The workspace forbids unsafe Rust.</p></li>`,
    ].join("")}</div>`,
  }) +
  chapterClose;

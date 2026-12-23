import { planUrl, readme } from "../layout";
import { chapterClose, chapterOpen, figure, icon, section, type Chapter } from "../parts";

export const evidence: Chapter = {
  id: "evidence",
  number: "05",
  label: "Evidence",
  short: "Evidence",
  colour: "#c4a5ff",
  title: "Claims that say *how they are known.*",
  thesis: "A simulator can be convincing and wrong. Statements here carry a label, and output about a railroad says `reality: no-claim` until that result has been scored against records.",
  jumps: [["Against a real train", "field"], ["Four flags", "flags"], ["Bring your data", "recordings"]],
  card: {
    line: "On position, the detailed train model lost to a constant speed. The site says so.",
    facts: ["TSB R16E0102", "0 parameters fitted", "4 flags always false"],
  },
};

const LABELS: [name: string, what: string, use: "yes" | "no" | "wait"][] = [
  ["FACT", "Checked against a cited source", "yes"],
  ["DESIGN", "A commitment, with its reason", "yes"],
  ["FACT[U]", "Stated by a source, not yet verified", "no"],
  ["HYPOTHESIS", "A belief, with the test that would sink it", "no"],
  ["TARGET", "A number to reach, not a result", "no"],
  ["OPEN", "Undecided, with an owner and a default", "wait"],
];
const panel = {
  name: "Six labels",
  source: "used across the plan and the code",
  body: `<ul class="ladder-list">${LABELS.map(([n, w, u]) => `<li class="${u}"><code>${n}</code><span>${w}</span></li>`).join("")}</ul>`,
  foot: `An unverified fact can’t be used as a threshold. <a class="txt" href="${planUrl}">Definitions in the plan</a>`,
};

/** Position error in meters at the two grade estimates, and exit speed against the reported 27 mph. */
const MODELS: [name: string, error: [number, number], exit: [number, number]][] = [
  ["Constant 28 mph", [5.36, 5.36], [28, 28]],
  ["One rigid train", [8.9, 5.66], [26.77, 27.67]],
  ["Every vehicle", [9.59, 6.16], [26.17, 27.08]],
];
function plot() {
  const dot = (p: number, c: string, label: string) => `<i class="${c}" style="--x:${p.toFixed(2)}%"><b>${label}</b></i>`;
  const row = (name: string, a: number, b: number, at: (n: number) => number, f: (n: number) => string) => {
    const [x, y] = [at(a), at(b)].sort((m, n) => m - n) as [number, number];
    return `<li><span>${name}</span><div class="lane"><u style="--x:${x.toFixed(2)}%;--w:${(y - x).toFixed(2)}%"></u>${a === b ? dot(at(a), "both", f(a)) : dot(at(a), "steep", f(a)) + dot(at(b), "shallow", f(b))}</div></li>`;
  };
  const error = (n: number) => (n / 11) * 100;
  const speed = (n: number) => ((n - 25.75) / 2.6) * 100;
  return `<div class="field"><div><h5>Position error, meters <small>lower is better</small></h5><ul class="dotplot">${MODELS.map(([n, [a, b]]) => row(n, a, b, error, (v) => v.toFixed(2))).join("")}</ul></div>
<div><h5>Exit speed, mph <small>27 was reported</small></h5><ul class="dotplot mph" style="--real:${speed(27).toFixed(2)}%">${MODELS.map(([n, , [a, b]]) => row(n, a, b, speed, (v) => (Number.isInteger(v) ? String(v) : v.toFixed(2)))).join("")}</ul></div></div>
<ul class="legend"><li style="--k:#c4a5ff">Grade taken as −0.76%</li><li style="--k:#7a5fc0">Grade taken as −0.84%</li></ul>`;
}

const FLAGS: [name: string, what: string][] = [
  ["movement_authority_issued", "a train is cleared to move"],
  ["track_safety_signoff", "a track is safe to use"],
  ["regulatory_compliance_claim", "a regulation has been met"],
  ["real_carrier_forecast", "this predicts a real railroad"],
];
const RECORDINGS = ["Ground and wheel speed", "Coupler force", "Brake cylinder pressure", "Wheel rotation in a slide", "Motor and axle speed", "Suspension travel", "Left and right wheel load", "Rail profile"];

export const renderEvidence = () =>
  chapterOpen(evidence, panel, [
    ["5.36 vs 9.59 m", "position error: constant speed against the full model", "#field"],
    ["0", "parameters tuned after seeing the answer", "#field"],
    ["4 flags", "that a normal build has no way to switch on", "#flags"],
  ]) +
  section({
    id: "field",
    label: "Against a real train",
    title: "The detailed model *missed by more*",
    lede: "A Canadian [investigation report](https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R16E0102/eng/r16e0102.pdf#page=14) gives five timed positions for a train of five ET44AC locomotives and 102 loaded hoppers. Three models tried to match it.",
    more: ["Read the comparison", readme("how-does-force-travel-through-the-train")],
    body: figure({
      name: "field",
      kind: "table",
      chips: ["TSB R16E0102", "nothing fitted"],
      finding: "On position, *constant speed won*. On the reported exit speed, the detailed models came closer",
      body: plot(),
      how: "Root-mean-square error over five positions between 19:52:36 and 19:53:22. The report supports two estimates of the grade, so each physical model ran twice. Locations in the report are rounded, and it has no wheel or drawbar measurements.",
    }),
  }) +
  section({
    id: "flags",
    label: "Guardrails",
    title: "Four things it *never says*",
    body: `<div class="flag-grid reveal"><div class="shell"><p class="shell-line">part of every <b>frr</b> response</p><pre tabindex="0" aria-label="Four flags in the response, all false">{
  <span class="c">"flags"</span>: {
${FLAGS.map(([k], i) => `    <span class="c">"${k}"</span>: <mark>false</mark>${i < 3 ? "," : ""}`).join("\n")}
  }
}</pre></div><ul class="never">${FLAGS.map(([, w]) => `<li>${icon("cross")}<span>That ${w}</span></li>`).join("")}</ul><p class="never-why">The type behind these flags stores nothing and has no setter, so a normal build has no way to switch one on.</p></div>`,
  }) +
  section({
    id: "recordings",
    label: "Your measurements",
    title: "Score it against *your own recording*",
    lede: "Load a file into the simulator and it reports the bias, the root-mean-square error and the worst sample. The file stays on your computer, and nothing is adjusted to improve the match.",
    more: ["Open the simulator", "/simulator/train/"],
    body: `<ul class="chips reveal">${RECORDINGS.map((s) => `<li>${icon("wave")}${s}</li>`).join("")}</ul>`,
  }) +
  chapterClose;

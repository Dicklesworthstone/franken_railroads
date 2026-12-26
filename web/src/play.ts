/** The playground: documented scenarios to edit and run in the page. */
import { comparisons } from "./facts";
import { embed, engine, figure, icon, title } from "./parts";

export interface Preset {
  id: string;
  name: string;
  what: string;
  args: string;
  file: string;
  /** Ready-made edits. Each one replaces a piece of text that occurs once in the file. */
  tries: [label: string, find: string, to: string][];
}
const S = "fixtures/shortline/";
export const presets: Preset[] = [
  { id: "meet", name: "Two trains meet", what: "17 cars, one siding", args: `run-physical --card shortline-mini/v1 --seed 42 --freight ${S}retimed-freight.json`, file: `${S}retimed-freight.json`, tries: [
    ["Steepen the grade to 2%", '"ruling_grade_ppm":12000', '"ruling_grade_ppm":20000'],
    ["Hold the westbound 30 min", '"west": {"cars":[9,10,11,12,13,14,15,16,17],"locomotives":1,"powered":1,"locomotive_length_mm":22000,"ready_ms":0', '"west": {"cars":[9,10,11,12,13,14,15,16,17],"locomotives":1,"powered":1,"locomotive_length_mm":22000,"ready_ms":1800000'],
    ["Put a 3% hill in the way", '"ruling_grade_ppm":12000', '"ruling_grade_ppm":30000'],
  ] },
  { id: "empties", name: "Place empty cars", what: "7 orders, 5 cars", args: `distribute-empties --scenario ${S}empty-car-orders.json`, file: `${S}empty-car-orders.json`, tries: [
    ["The mill pays more", '"penalty_minor_per_unfilled_car": 800', '"penalty_minor_per_unfilled_car": 2000'],
    ["The elevator needs only 2", '"requested_cars": 4', '"requested_cars": 2'],
    ["A 5-car train to the elevator", '"capacity_cars": 3', '"capacity_cars": 5'],
  ] },
  { id: "yard", name: "Assign yard tracks", what: "4 jobs, 2 bowl tracks", args: `assign-yard-tracks --scenario ${S}yard-track-allocation.json`, file: `${S}yard-track-allocation.json`, tries: [
    ["Extend the north bowl to 200 m", '"name": "North bowl",\n      "clear_mm": 100000', '"name": "North bowl",\n      "clear_mm": 200000'],
    ["Lengthen the river express", '"length_mm": 70000', '"length_mm": 120000'],
    ["Shorten the evening lumber", '"length_mm": 90000', '"length_mm": 40000'],
  ] },
  { id: "trip", name: "Plan a car’s trip", what: "3 services, 1 connection", args: `plan-trip --scenario ${S}weekday-freight.json`, file: `${S}weekday-freight.json`, tries: [
    ["Slow the connection to 20 min", '"standard_ms": 480000', '"standard_ms": 1200000'],
    ["Speed up the direct train", '"arrive_ms": 36600000', '"arrive_ms": 32400000'],
  ] },
  { id: "dispatch", name: "Fill a local train", what: "3 cars, room for 1", args: `dispatch-freight --scenario ${S}multistop-freight.json`, file: `${S}multistop-freight.json`, tries: [
    ["Make room for 2", '"cars": 1}', '"cars": 2}'],
    ["Put car 42 first", '"priority": 0, "release": {"car": 41', '"priority": 9, "release": {"car": 41'],
  ] },
  { id: "capacity", name: "Check yard capacity", what: "2 trains, a slot short", args: `yard-capacity --scenario ${S}yard-capacity.json`, file: `${S}yard-capacity.json`, tries: [
    ["Open the second slot", '"slots": 1}', '"slots": 2}'],
    ["Move the outbound to 09:00", '"from_ms": 29700000, "to_ms": 33300000', '"from_ms": 32400000, "to_ms": 36000000'],
  ] },
  { id: "day", name: "A freight day, to the cash", what: "quote, move, invoice", args: `run-freight --scenario ${S}commercial-journey.json --until-ms 100000000`, file: `${S}commercial-journey.json`, tries: [
    ["Raise the rate to $18 a ton", '"cents": 1500', '"cents": 1800'],
    ["Send the local 10 min later", '"depart_ms": 25800000', '"depart_ms": 26400000'],
    ["Start with $2,000", '"opening_cash_cents": 10000', '"opening_cash_cents": 200000'],
  ] },
];
const { files, runs } = comparisons;
for (const p of presets) {
  if (!runs.some(r => r.kind === "exact" && r.args.join(" ") === p.args && r.inputs.includes(p.file))) {
    throw Error(`Missing native baseline for ${p.id}`);
  }
  for (const [label, find] of p.tries)
    if (files[p.file]!.split(find).length !== 2) throw Error(`Playground: "${label}" should match once in ${p.file}.`);
}

export const play = () => `
<section class="ask play" id="play" aria-labelledby="play-title" style="--chapter:#ff7a3d"><div class="wrap">
<div class="sec-head reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Playground</p><h2 class="d2" id="play-title">${title("Edit a railroad. *Press run.*")}</h2></div>
<p class="aside">Each of these ${presets.length} synthetic scenarios starts with a native comparison. Edits run only in this tab and stay on your device.</p></div>
${figure({
  name: "play",
  live: true,
  kind: "live",
  finding: "Pick a scenario, *change a number*, run it",
  body: `${embed(presets)}<div class="play-pick" role="group" aria-label="Scenario">${presets.map((p, i) => `<button type="button" data-preset="${p.id}" aria-pressed="${i === 0}"><b>${p.name}</b><small>${p.what}</small></button>`).join("")}</div>
<div class="play-grid"><div class="editor"><div class="editor-top"><code data-file>${presets[0]!.file.split("/").at(-1)}</code><button type="button" class="btn sm" data-reset>${icon("reset")}Reset</button><button type="button" class="btn sm go" data-run>${icon("play")}Run</button></div><div class="tries" data-tries role="group" aria-label="Ready-made changes"></div><textarea disabled spellcheck="false" autocapitalize="off" autocomplete="off" aria-label="Scenario file, JSON" wrap="off"></textarea></div>
<div class="results"><div class="editor-top"><b data-verdict aria-live="polite">Not run yet</b></div><div class="moved-list" data-moved></div><details><summary>Full output${icon("down")}</summary><pre tabindex="0" aria-label="Full output" data-out></pre></details></div></div>
${engine("Ready to run", presets[0]!.args)}`,
})}</div></section>`;

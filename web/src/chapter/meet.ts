import { held, plain, section7, span, usd } from "../facts";
import { readme } from "../layout";
import { bars, chapterClose, chapterOpen, engine, figure, gauge, icon, legend, playButton, range, section, seg, type Chapter, type ICONS } from "../parts";

export const EAST = "#7ee8c7", WEST = "#ffc861", WORK = "#b79bff";
const HOLD = "repeating-linear-gradient(115deg,#ffc861 0 2px,rgb(255 200 97 / .18) 2px 6px)";

export const meet: Chapter = {
  id: "meet",
  number: "03",
  label: "The meet",
  short: "Meet",
  colour: EAST,
  title: "Two trains, one track, *your call.*",
  thesis:
    "They have to pass at the only siding on the line. Set the grade, the speed, the departure and the track work, and the engine dispatches both trains, holds the crews to their hours and pays them to the cent.",
  jumps: [["Run the meet", "sheet"], ["Crew pay", "hold"], ["Break the plan", "gate"]],
  card: {
    line: "Move a lever and watch two trains, four crew members and one siding rearrange themselves, live in your browser.",
    facts: ["10 ms a run", "Any seed, any railroad", "Exact cents"],
  },
};

const [east, west] = held.trains as [(typeof held.trains)[0], (typeof held.trains)[0]];
const release = 300_000;
const panel = {
  name: "Where an hour goes when work runs late",
  source: "seed 42",
  body:
    bars(
      [
        { name: "Eastbound", shown: span(release + east.rolling, 0), parts: [[release, WORK, "Waiting for track work"], [east.rolling, EAST, "Rolling"]] },
        { name: "Westbound", shown: span(release + west.rolling + west.waiting, 0), parts: [[release, WORK, "Waiting for track work"], [west.rolling, WEST, "Rolling"], [west.waiting, HOLD, "Waiting for the meet"]] },
        { name: "Main track", shown: span(section7.head + section7.rear, 0), parts: [[section7.head, WEST, "The westbound's head is on it"], [section7.rear, HOLD, "Only its rear is left"]] },
      ],
      release + west.rolling + west.waiting,
    ) + legend([["Track work", WORK], ["Eastbound rolling", EAST], ["Westbound rolling", WEST], ["Westbound standing", HOLD]]),
  foot: "The engine tracks both ends of every train, so a section stays taken until the last car is off it.",
};

/* ---------- The gate ---------- */
export const GATES: [id: string, icon: keyof typeof ICONS, name: string, rule: string][] = [
  ["roster", "file", "Roster", "Every car in one place"],
  ["track", "yard", "Track", "Free of trains and work crews"],
  ["crew", "crew", "Crew", "Qualified, rested, in hours"],
  ["power", "engine", "Locomotive", "Enough pull for the grade"],
  ["fuel", "fuel", "Fuel", "Enough for the next section"],
  ["fit", "car", "Fit", "Height, axle load and speed"],
];
/** The edits themselves are in client/gate.ts, under the same names. */
export const BREAKS: [id: string, name: string, change: string][] = [
  ["expired", "Lapse a certificate", "Conductor 102’s certificate ends an hour before departure."],
  ["tall", "Stack the cars too high", "The loaded cars grow from 4.5 m to 5.3 m."],
  ["slow", "Crawl up a 2% grade", "Both trains run in notch 1, and the crew’s hours keep counting."],
  ["steep", "Double the grade", "The ruling grade goes from 1.2% to 3%."],
  ["dry", "Send it nearly empty", "Every locomotive starts with 20 liters or less."],
  ["fast", "Run it at 60 mph", "Both trains ask for 60 mph on this track."],
  ["gangs", "Book two gangs at once", "Two maintenance jobs ask for the whole line from midnight."],
  ["twice", "Put one car on two trains", "Car 1 is on the eastbound and the westbound."],
  ["rest", "Skip the rest record", "Engineer 101 has no rest on file."],
  ["heavy", "Weaken the track", "The axle limit drops from 40 tonnes to 20."],
  ["stranger", "Send a stranger", "Conductor 202 isn’t qualified on this line."],
  ["engine", "Bench the locomotives", "Both locomotives at the east end go out of service."],
];

const stripes = `<svg width="0" height="0" aria-hidden="true"><defs>${[["east", EAST], ["west", WEST]].map(([id, c]) => `<pattern id="stripe-${id}" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(28)"><rect width="7" height="7" fill="${c}" fill-opacity="0.16"/><rect width="2.6" height="7" fill="${c}"/></pattern>`).join("")}<pattern id="stripe-work" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="9" height="9" fill="${WORK}" fill-opacity="0.1"/><rect width="2" height="9" fill="${WORK}" fill-opacity="0.55"/></pattern></defs></svg>`;

export const renderMeet = () =>
  chapterOpen(meet, panel, [
    ["10 ms", "to plan, run and price the whole meet in your browser", "#sheet"],
    ["67 events", "in one meet, each with its own place in the order", "#sheet"],
    ["12 ways", "to break the plan, and the reason each one is refused", "#gate"],
  ]) +
  section({
    id: "sheet",
    label: "The dispatcher’s chart",
    title: "Move a lever, *run the railroad again*",
    lede: "Time runs across and distance runs up. A flat line is a train standing still, and the colored band is its full length from head to rear.",
    body: figure({
      name: "meet",
      live: true,
      kind: "live",
      chips: ["run-physical"],
      finding: "Every drag is *a complete run*: dispatching, train forces, fuel, crew hours and pay",
      body: `<div class="lab">
<div class="lab-levers">${range("work", "Track work", 0, 60, 1, 0, "None")}${range("leave", "Westbound leaves", 0, 60, 1, 0, "Together")}${range("limit", "Speed limit", 15, 50, 1, 36, "36 mph")}${range("grade", "Eastbound grade", 0, 30, 1, 12, "1.2%")}${range("notch", "Throttle", 1, 8, 1, 8, "Notch 8")}
<div class="btnrow"><button type="button" class="btn sm go" data-seed>${icon("dice")}New railroad</button><button type="button" class="btn sm" data-reset>${icon("reset")}Reset</button></div><p class="seeded">Railroad <b class="num" data-seeded>42</b></p></div>
<div class="lab-main">
<div class="gauges four">${gauge("clear", "Last train clear", span(plain.lastClear, 0))}${gauge("wait", "Longest wait", span(plain.trains[1]!.waiting))}${gauge("pay", "Crew pay", usd(plain.paid))}${gauge("fuel", "Diesel burned", "339.3 L")}</div>
<div class="lab-stage"><svg class="track" height="132" aria-hidden="true"></svg>
${stripes}<svg class="sheet" height="420" role="img" aria-label="Time and distance chart of the two trains. Each train is a band as long as the train."></svg><div class="refused" data-refused hidden></div></div>
<div class="transport">${playButton}<button type="button" class="round" data-back aria-label="Previous event">${icon("left")}</button><button type="button" class="round" data-next aria-label="Next event">${icon("right")}</button><input type="range" min="-900000" max="4380000" step="1" value="0" aria-label="Clock of the run"><p class="when"><b class="num" data-clock>00:12:24.258</b><span data-event></span></p></div>
<div class="fig-tools">${seg("view", "Which chart", [["line", "Time and distance"], ["rows", "Section by section"]], "line")}<div class="moments" role="group" aria-label="Moments in the run" data-moments></div></div>
<p class="told" data-text aria-live="polite"></p>
</div></div>
<div class="payroll" id="hold"><h5>Who gets paid what <small>posted when each crew goes off duty</small></h5><ul class="pay-rows" data-pay></ul>${legend([["Start fee", "#7d7771"], ["Prep and waiting", "#8f7bd0"], ["Operating", "#3f8f79"], ["Securing", "#a58a4b"], ["Handover", "#6f6a64"]])}</div>
${engine("Ready to run", "run-physical --card shortline-mini/v1 --seed 42")}`,
      how: "The levers edit the repository’s own scenario files and `cargo xtask run-physical` does the rest. The chart is drawn from the run’s train sheet, whose event sequence is checked again before anything appears. Every seed generates a new 12-section railroad.",
    }),
  }) +
  section({
    id: "gate",
    label: "Refusals",
    title: "Twelve bad plans, *twelve straight answers*",
    lede: "Each button breaks one thing in the plan above and runs it. The engine stops the plan at the first check it fails and tells you exactly what it found.",
    more: ["Every check in order", readme("recheck-the-loaded-train-before-it-enters-each-track")],
    body: figure({
      name: "gate",
      live: true,
      kind: "live",
      chips: ["real messages"],
      finding: "Pick a way to *break the plan*",
      body: `<div class="breaks" role="group" aria-label="Ways to break the plan">${BREAKS.map(([id, name, change], i) => `<button type="button" data-break="${id}" data-change="${change}" aria-pressed="${i === 0}"><i class="lamp" aria-hidden="true"></i><b>${name}</b></button>`).join("")}</div>
<ol class="gates">${GATES.map(([id, i, name, rule]) => `<li data-gate="${id}"><span class="gate-lamp">${icon(i)}</span><b>${name}</b><small>${rule}</small></li>`).join("")}</ol>
<div class="verdict"><div class="verdict-say"><small data-change-text>${BREAKS[0]![2]}</small><p data-say aria-live="polite">Running it now.</p></div><div class="shell"><pre tabindex="0" aria-label="The engine’s message" data-message></pre></div></div>
${engine("Ready to run", "run-physical --card shortline-mini/v1 --seed 42")}`,
      how: "Each break edits one value in the scenario files behind the chart above, then runs `cargo xtask run-physical`. The message is what the command prints, unedited.",
    }),
  }) +
  chapterClose;

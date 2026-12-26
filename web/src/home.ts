import { art } from "./art";
import { chapters } from "./chapters";
import { clock, why } from "./clock";
import { coverage, digestOf, force, held, must, plain, span, usd } from "./facts";
import { readme, repo } from "./layout";
import { engine, gauge, icon, playButton, range, tabs, title, type ICONS } from "./parts";
import { play } from "./play";

export const homeNav = chapters
  .map(([c]) => `<a href="/#${c.id}" data-spy="${c.id}" style="--chapter:${c.colour}"><span class="joint" aria-hidden="true"></span>${c.short}</a>`)
  .join("");

/* ---------- Hero ---------- */
/** Readings pinned to the parked locomotive. client/console.ts knows where each one is in the film. */
const spots: [spot: string, gauge: string, head: string, value: string, to: string][] = [
  ["cab", "pay", "Crew pay", usd(plain.paid), "#hold"],
  ["truck", "fuel", "Diesel burned", "339.3 L", "#sheet"],
  ["track", "wait", "Westbound waits", span(plain.trains[1]!.waiting), "#sheet"],
];
const stats: [icon: keyof typeof ICONS, value: string, label: string, to: string][] = [
  ["map", "41,795", "real rail links to race a train across", "#race"],
  ["check", `${coverage.exact} of ${coverage.commands}`, "README commands you can replay in full", "#parity"],
  ["clock", "1 ms", "ticks, with one legal order for every event", "#order"],
  ["cube", "775", "plans checked live for two agents to explore", "#gym"],
  ["shield", `${coverage.outputFiles}`, "files checked alongside the printed reports", "#parity"],
];

const hero = () => `
<section class="hero" aria-labelledby="hero-title" data-hero>
<div class="hero-film"><picture><source media="(max-width: 899px)" srcset="/media/dusk-960.webp"><img src="/media/dusk.webp" width="1600" height="900" alt="A red freight locomotive leading its train around a hillside curve in low evening sun, rendered by the simulator." fetchpriority="high"></picture><video data-film="/media/dusk.mp4" muted loop playsinline preload="none" aria-hidden="true" tabindex="-1"></video></div>
<div class="wrap hero-grid"><div class="hero-copy">
<p class="pill"><span class="joint on" aria-hidden="true"></span>Open source<i></i>Rust<i></i>Running in this tab</p>
<h1 class="d1" id="hero-title">Every train, crew and dollar <em class="g">on one clock.</em></h1>
<p class="lede">A freight railroad simulator in Rust, and this page runs the real one. Drag a lever below: it dispatches both trains again, burns the fuel and pays the crew to the cent.</p>
<div class="cta"><a class="btn go" href="#clock">See one delay ripple${icon("down")}</a><a class="btn" href="#twin">${icon("cube")}Take a train apart</a></div>
</div></div>
<div class="wrap console-wrap"><div class="spots">${spots
  .map(([spot, g, head, value, to]) => `<a class="spot" data-spot="${spot}" data-gauge="${g}" data-way="same" href="${to}"><i aria-hidden="true"></i><span class="tag"><small>${head}</small><b data-value>${value}</b><em data-change>As planned</em></span></a>`)
  .join("")}</div>
<div class="console" id="fig-console" data-fig="console">
<div class="console-set">${range("work", "Track work", 0, 60, 1, 0, "None")}${range("limit", "Speed limit", 15, 50, 1, 36, "36 mph")}${range("grade", "Eastbound grade", 0, 30, 1, 12, "1.2%")}${gauge("clear", "Last train clear", span(plain.lastClear, 0))}</div>
<div class="console-map"><svg class="track" height="104" role="img" aria-label="Diagram of a single-track line with a siding, where an eastbound and a westbound train meet."></svg><p class="refused" data-refused role="status" hidden></p></div>
<div class="console-bar">${playButton}<input type="range" min="0" max="3416122" step="1" value="620000" aria-label="Clock of the run"><p class="console-now"><b class="num" data-clock>00:10:20</b><span data-event>Both trains are rolling</span></p></div>
${engine("Starting the engine")}
</div></div>
<button type="button" class="round film-toggle" data-film-toggle data-on="true" hidden aria-label="Pause the background film">${icon("play")}${icon("pause")}</button>
</section>
<div class="wrap"><ul class="stats">${stats.map(([i, n, label, to]) => `<li><a href="${to}"><span class="ico">${icon(i)}</span><b>${n}</b><span>${label}</span></a></li>`).join("")}</ul></div>`;

/* ---------- Questions ---------- */
must("What five minutes cost", held.paid - plain.paid, 1600);
must("Spread power", [Math.round(100 * (1 - force.sync.pull / force.head.pull)), force.head.pull, force.sync.pull], [65, 1090.9, 377.3]);
const questions: [ask: string, answer: string, why: string, where: string, picture: keyof typeof art][] = [
  ["What does a five-minute hold cost?", "$16.00", "Four people, five more minutes on duty", "#hold", "hold"],
  ["Why is that train just standing there?", "23:56.713", "The other train hasn’t cleared the main track yet", "#sheet", "waiting"],
  ["Can we pay the supplier on the day it’s due?", "Add a yard crew", "Cash stays at $100 instead of falling to −$500", "#cash", "cash"],
  ["When does the last car start braking?", "7.0 s after car 1", "In a 60-car train, after a 15 psi reduction", "#twin-brakes", "brake"],
  ["Which customers get the empties?", "3 and 2", "Five cars for seven orders. The cheapest split costs $26.00", "#empties", "empties"],
  ["What if we spread the locomotives out?", "−65%", "Peak coupler pull drops from 1,090.9 to 377.3 kN", "#twin-power", "spread"],
];
const ask = () => `
<section class="ask" id="questions" aria-labelledby="questions-title"><div class="wrap">
<div class="sec-head reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Put it to work</p><h2 class="d2" id="questions-title">${title("Ask it *something specific.*")}</h2></div>
<p class="aside">Each answer comes from a run you can repeat, down to the millisecond and the cent.</p></div>
<ul class="asks">${questions
  .map(([q, a, because, to, picture]) => `<li class="reveal"><a href="${to}">${art[picture]()}<div><h3>${q}</h3><p class="answer">${a}</p><p>${because}</p></div>${icon("down")}</a></li>`)
  .join("")}</ul></div></section>`;

/* ---------- Close ---------- */
const doors: [icon: keyof typeof ICONS, who: string, what: string, to: string, link: string][] = [
  ["yard", "You plan trains or yards", "Change a crew, a train or a work window and compare the two days car by car.", "#cash", "Compare two plans"],
  ["swap", "You write solvers", "Write a planner for empties, crews or yard tracks, and let the project’s checker grade it.", `${repo}/tree/main/crates`, "Browse the crates"],
  ["cube", "You build AI agents", "See how many plans each agent checks to find a lower crew bill, then try your own plan.", "#gym", "Race two agents"],
  ["wave", "You study train dynamics", "Change the friction or the slack, then score the model against your own recording.", "/simulator/train/", "Open the simulator"],
];
const commands: [id: string, name: string, note: string, lines: string][] = [
  ["meet", "Run a meet", "Two trains on a generated short line", "cargo xtask run-physical --card shortline-mini/v1 --seed 42 \\\n  --report meet.json"],
  ["freight", "Follow the freight", "Two cars from the quote to the payment", "cargo xtask run-freight --until-ms 100000000 \\\n  --scenario fixtures/shortline/commercial-journey.json"],
  ["compare", "Compare two plans", "The same day with one more yard crew", "cargo xtask compare-freight --until-ms 32000000 \\\n  --baseline fixtures/shortline/commercial-journey.json \\\n  --add-server-at-yard 2"],
];
const terminal = commands.map(([id, name, note, lines]) => ({
  id,
  button: `<b>${name}</b>`,
  body: `<div class="term"><pre id="cmd-${id}" tabindex="0" aria-label="Commands: ${name}"><code>git clone ${repo}
cd franken_railroads

<span class="c"># ${note}</span>
${lines}</code></pre><button type="button" class="btn sm copy" data-copy="#cmd-${id}">Copy</button></div>`,
}));
const close = () => `
<section class="close" id="run" aria-labelledby="close-title"><div class="wrap">
<div class="close-grid"><div class="reveal"><p class="kick"><span class="joint on" aria-hidden="true"></span>Get the code</p><h2 class="d2" id="close-title">${title("Take the railroad *home with you.*")}</h2>
<p class="lede">Clone it, run it with Rust 1.100, and every command writes a JSON report. They’re the same reports you’ve been making on this page.</p>
<div class="cta"><a class="btn go" href="${repo}">Get the code${icon("out")}</a><a class="btn" href="/simulator/train/">${icon("cube")}Open the 3D simulator</a></div></div>
<div class="terminal reveal">${tabs("terminal", "Command", terminal)}</div></div>
<ul class="doors">${doors.map(([i, who, what, to, link]) => `<li class="reveal"><a href="${to}"><span class="ico">${icon(i)}</span><h3>${who}</h3><p>${what}</p><span class="more">${link}${icon("right")}</span></a></li>`).join("")}</ul>
</div></section>`;

const difference = () => why(held.kinds, digestOf("run-physical --card shortline/v1 --seed 7"), "CrewHold { reason: ExpiredCertificate }");
/** The 3D twin comes straight after the hero, then the clock that the other chapters build on. */
export const home = () => {
  const [twin, ...rest] = chapters.map(([, render]) => render());
  return hero() + twin + clock() + difference() + rest.join("") + ask() + play() + close();
};

/* ---------- Search ---------- */
const experiments: [string, string][] = [
  ["Distributed power and late radio commands", "distributed"],
  ["Air brakes, car by car", "brakes"],
  ["Wheel slide on slick rail", "slide"],
  ["Geared drive reversal", "geared"],
  ["Suspension over a dip", "suspension"],
  ["Left and right rail loads", "crosslevel"],
  ["Wheel lift", "separation"],
];
const docs: [string, string][] = [
  ["What does a five-minute hold cost?", "what-does-a-five-minute-hold-cost"],
  ["Compare freight service under two plans", "compare-actual-freight-service-under-two-operating-plans"],
  ["Cover a supplier payment before the close", "can-the-railroad-cover-a-supplier-payment-before-the-next-close"],
  ["Distribute empty freight cars", "distribute-empty-freight-cars"],
  ["Run freight with named crews", "run-the-freight-journey-with-named-crews"],
  ["Run freight with a finite locomotive fleet", "run-the-freight-journey-with-a-finite-locomotive-fleet"],
  ["Transfer custody between carriers", "transfer-actual-freight-custody-between-carriers"],
  ["Allocate yard tracks", "allocate-yard-tracks-across-dated-work-windows"],
  ["Locomotive fuel: burn, refuel and value", "consume-replenish-and-value-locomotive-fuel"],
  ["Force through the train", "how-does-force-travel-through-the-train"],
  ["Explore the US rail map offline", "explore-us-rail-geography-and-reported-equipment-offline"],
  ["Weekly public service reports", "replay-car-supply-with-weekly-public-service-observations"],
  ["Scheduler foundation", "current-scheduler-foundation"],
  ["Delivery ladder", "delivery-ladder"],
];
export const searchRows: [string, string, string][] = [
  ["Drag a delay through the freight day", "Live demo", "#clock"],
  ["Edit a scenario and run it", "Live demo", "#play"],
  ["Every US freight line and the week's trains", "National twin", "/simulator/"],
  ...chapters.flatMap(([c]): [string, string, string][] => [[c.label, "Chapter", `#${c.id}`], ...c.jumps.map(([t, id]): [string, string, string] => [`${c.short}: ${t}`, "Figure", `#${id}`])]),
  ...questions.map(([q, , , to]): [string, string, string] => [q, "Question", to]),
  ...experiments.map(([t, id]): [string, string, string] => [t, "3D experiment", `/simulator/train/#${id}`]),
  ...docs.map(([t, id]): [string, string, string] => [t, "README", readme(id)]),
  ["Commands to run", "Section", "#run"],
];

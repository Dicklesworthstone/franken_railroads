/** The section after the hero: one freight day on one clock, and what a late track job does to it. */
import { coverage, verbs } from "./facts";
import { engine, figure, gauge, icon, range, seg, title } from "./parts";

export const clock = () => `
<section class="ask one" id="clock" aria-labelledby="clock-title" style="--chapter:#ff7a3d"><div class="wrap">
<div class="sec-head reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>One clock</p><h2 class="d2" id="clock-title">${title("Seven late minutes *lose a $1,360 load.*")}</h2></div>
<p class="aside">Track, trains, yards and crews share one queue of events here, and money posts on the event that earns it. So a late track gang reaches the bank account by itself.</p></div>
${figure({
  name: "clock",
  live: true,
  kind: "live",
  chips: ["1 ms ticks"],
  finding: "Drag the track job longer and follow *two carloads* through the day",
  body: `<div class="day-set"><div class="day-lever">${range("work", "Track work", 300_000, 2_100_000, 1_000, 600_000, "10:00")}<div class="tips" data-tips aria-hidden="true"></div></div>
${range("yard", "Yard work per car", 480_000, 1_200_000, 30_000, 900_000, "15:00")}
<div class="day-seg"><small>Yard crews</small>${seg("servers", "Yard crews", [["1", "One"], ["2", "Two"]], "1")}</div>
<button type="button" class="btn sm go" data-find-tip>${icon("aim")}Find the tipping point</button></div>
<div class="gauges four">${gauge("cars", "Carloads delivered", "2 of 2")}${gauge("earned", "Earned", "$2,720.00")}${gauge("crews", "Crew pay", "$590.96")}${gauge("left", "Left after crews", "$2,129.04")}</div>
<svg class="day" height="470" role="img" aria-label="A freight day drawn as lanes: track work, two local trains, the yard, two connecting trains and money."></svg>
<p class="told big" data-told aria-live="polite">Both cars reach their customer.</p>
${engine("Ready to run", "run-freight --scenario day.json --until-ms 100000000")}`,
  how: "Every drag reruns `cargo xtask run-freight` on `fixtures/shortline/possession-journey.json` with your numbers. The tipping point is found by bisection: each run halves the gap until the two sides are one millisecond apart.",
})}</div></section>`;

/* ---------- What makes it different ---------- */
const HUE: Record<string, string> = { work: "#b79bff", enter: "#7ee8c7", head_exit: "#7ee8c7", rear_clear: "#4fb596", crew: "#ffc861", switch: "#e2c08a", supply: "#74c8ff", refuel: "#74c8ff", meter: "#74c8ff" };
export interface Difference {
  title: string;
  say: string;
  to: string;
  link: string;
  picture: string;
  wide?: boolean;
}
export function why(kinds: string[], digest: string, refusal: string): string {
  const cards: Difference[] = [
    {
      wide: true,
      title: "One queue for the whole railroad",
      say: "Track work, train movements, yard jobs, crew duty and fuel commit to the same queue, in one order, to the millisecond. This strip is a real run, one tick for each event.",
      to: "#clock",
      link: "Follow a delay through the day",
      picture: `<div class="queue" aria-hidden="true">${kinds.map((k) => `<i style="--k:${HUE[k] ?? "#a79b90"}"></i>`).join("")}</div><ul class="legend">${[["Track work", "#b79bff"], ["Trains", "#7ee8c7"], ["Crews and pay", "#ffc861"], ["Yard", "#e2c08a"], ["Fuel", "#74c8ff"]].map(([n, c]) => `<li style="--k:${c}">${n}</li>`).join("")}</ul>`,
    },
    {
      wide: true,
      title: "Compare two reports",
      say: "Your browser runs a railroad and hashes the report. Compare that hash with the native program’s result.",
      to: "#parity",
      link: `Explore ${coverage.paired} comparisons`,
      picture: `<div class="twins" data-fig="twin" data-want="${digest}"><p><small>Native program</small><code>${digest.slice(0, 32)}</code></p><p><small>Your browser</small><code data-got>waiting</code></p></div>`,
    },
    {
      title: "It refuses, and says why",
      say: "A plan that breaks a rule stops before it runs. The message names the train, the rule and the numbers.",
      to: "#gate",
      link: "Break a plan",
      picture: `<div class="no" aria-hidden="true">${icon("cross")}<code>${refusal}</code></div>`,
    },
    {
      title: "Stop at any event, resume exactly",
      say: "Pause a run after any commit, move the file to another machine and carry on. The ending doesn’t change.",
      to: "#resume",
      link: "Cut a run in half",
      picture: `<div class="cutline" aria-hidden="true">${"<i></i>".repeat(24)}<u></u></div>`,
    },
    {
      title: "Every plan is checked twice",
      say: "One crate finds the plan for your empties, crews or yard tracks. A second crate checks it without trusting the first.",
      to: "#empties",
      link: "Watch the planner",
      picture: `<div class="pair" aria-hidden="true"><span>Solver</span>${icon("right")}<span>Checker</span>${icon("check")}</div>`,
    },
    {
      title: "Agents plan, people move trains",
      say: "The agent interface specifies 94 verbs. None of them can move a train.",
      to: "#verbs",
      link: "See all 94",
      picture: `<div class="verbgrid" aria-hidden="true">${["read", "run", "admin", "prepare"].flatMap((k) => verbs.filter((v) => v.kind === k)).map((v) => `<i class="v-${v.kind}"></i>`).join("")}</div>`,
    },
  ];
  return `<section class="ask why" id="why" aria-labelledby="why-title"><div class="wrap"><div class="sec-head reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>What’s different</p><h2 class="d2" id="why-title">${title("Built so you can *trust the answer.*")}</h2></div></div>
<ul class="bento">${cards.map((c) => `<li class="reveal ${c.wide ? "two" : ""}"><a href="${c.to}">${c.picture}<div><h3>${c.title}</h3><p>${c.say}</p><span class="more">${c.link}${icon("down")}</span></div></a></li>`).join("")}</ul></div></section>`;
}

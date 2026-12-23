import { must, verbs } from "../facts";
import { planUrl, readme, repo } from "../layout";
import { chapterClose, chapterOpen, engine, figure, icon, range, section, type Chapter } from "../parts";

export const agents: Chapter = {
  id: "agents",
  number: "05",
  label: "Agents",
  short: "Agents",
  colour: "#ff8fa8",
  title: "A railroad *for your agent to run.*",
  thesis:
    "When should the westbound leave, and how fast should it go? Watch two agents search for the lowest crew bill on a synthetic railroad. Then try your own plan.",
  jumps: [["Race two agents", "gym"], ["Every verb", "verbs"], ["The company", "company"]],
  card: {
    line: "Your browser checks 775 plans. How many does each agent need to read to find a lower crew bill?",
    facts: ["775 plans", "Two search policies", "94 agent verbs"],
  },
};

const LAYERS: [name: string, holds: string][] = [
  ["Commercial", "Quotes, contracts, invoices, cash"],
  ["Traffic", "Trains, blocks, meets, crews"],
  ["Service", "Promises, cutoffs, connections"],
  ["Rights", "Owners, trackage, haulage"],
  ["Physical", "Track, cars, locomotives, fuel"],
];
const panel = {
  name: "Five layers for one agent to manage",
  source: "the Shortline-1 design",
  body: `<ol class="layers">${LAYERS.map(([n, w], i) => `<li style="--i:${i}"><b>${n}</b><span>${w}</span></li>`).join("")}</ol>`,
  foot: "A quote made at the top has to be honored by the track, crews and cars at the bottom.",
};

const runner = (id: string, name: string, what: string) =>
  `<li data-agent="${id}"><i class="who" aria-hidden="true"></i><div><h5>${name}</h5><small>${what}</small></div><p><b class="num">…</b><span></span><em></em></p></li>`;
const gym = `<div class="gym"><div class="gym-stage"><canvas role="img" aria-label="775 departure and speed choices. Higher ground means lower crew pay. Red marks refused plans. Use the sliders to inspect a plan."></canvas>
<p class="gym-count"><b class="num" data-count>0</b> of 775 requests settled</p>
<details class="gym-replay"><summary class="seeded">Railroad seed <b class="num" data-seeded>42</b> · Search seed <b class="num" data-search-seed>7</b></summary>
<form><label>Railroad seed<input required type="number" inputmode="numeric" name="railroad" min="1" max="99999" value="42"></label>
<label>Search seed<input required type="number" inputmode="numeric" name="search" min="0" max="999999999" value="7"></label>
<button class="btn sm" type="submit">Replay</button></form></details>
<p class="seeded" data-summary></p>
<p class="fine">The goal is the lowest synthetic crew bill. Each agent reads a different part of the same map. A plan counts once per agent, even if refused or visited again.</p></div>
<div class="gym-side"><ol class="runners">${runner("greedy", "Greedy", "Moves to a cheaper neighbor")}${runner("scout", "Scout", "Draws 24 times, climbs from three starts")}${runner("you", "You", "Move the sliders or tap the map")}</ol>
${range("mine", "Westbound leaves", 0, 60, 2, 10, "+10 min")}${range("pace", "Speed limit", 26, 50, 1, 44, "44 mph")}
<p class="told" data-say role="status" aria-live="polite" aria-atomic="true">Two trains, four crew members. The engine checks every plan in your browser.</p><p class="yours" data-best aria-live="polite" aria-atomic="true"></p>
<div class="btnrow"><button type="button" class="btn sm go" data-again aria-disabled="true">${icon("play")}<span data-action>Pricing plans</span></button><button type="button" class="btn sm" data-seed>${icon("dice")}New railroad</button></div></div></div>
${engine("Ready to run", "run-physical --card shortline-mini/v1 --seed 42")}`;

/* ---------- The verbs ---------- */
const KINDS: Record<string, [name: string, colour: string]> = {
  read: ["Look", "#7ee8c7"],
  run: ["Simulate and plan", "#ff8fa8"],
  admin: ["Grant and revoke", "#ffc861"],
  prepare: ["Draft for a person", "#c4a5ff"],
};
const counts = Object.fromEntries(Object.keys(KINDS).map((k) => [k, verbs.filter((v) => v.kind === k).length]));
must("Verbs by kind", counts, { read: 55, run: 30, admin: 8, prepare: 1 });
const clusters = [...new Set(verbs.map((v) => v.cluster))].map((c) => ({ c, list: verbs.filter((v) => v.cluster === c) })).sort((a, b) => b.list.length - a.list.length);
const grid = `<ul class="legend verb-key">${Object.entries(KINDS).map(([k, [name, colour]]) => `<li style="--k:${colour}">${name} <b class="num">${counts[k]}</b></li>`).join("")}</ul>
<ul class="verbs">${clusters.map(({ c, list }) => `<li><b>${c}</b>${list.map((v) => `<code style="--k:${KINDS[v.kind]![1]}">${v.name.slice(c.length + 1)}</code>`).join("")}</li>`).join("")}</ul>
<div class="handoff"><div class="node agent">${icon("cube")}<b>Your agent</b><small>effect.prepare</small></div><span class="wire" aria-hidden="true"></span><div class="node draft">${icon("file")}<b>A draft</b><small>The plan, its cost and its reasons</small></div><span class="wire" aria-hidden="true"></span><div class="node person">${icon("crew")}<b>A named person</b><small>Approves it and carries it out</small></div></div>`;

const COMPANY: [icon: "cash" | "yard" | "crew" | "engine" | "check" | "clock", name: string, what: string][] = [
  ["clock", "Ten simulated years", "Long enough for skipped maintenance to come back"],
  ["cash", "Quote to bank account", "Prices, contracts, invoices and collections"],
  ["crew", "People with limits", "Hours, rest, qualifications and the ride home"],
  ["engine", "A fleet that wears", "Locomotives and cars that have to be somewhere"],
  ["yard", "A manager’s view", "The agent sees reports, as a manager would"],
  ["check", "Rules before profit", "Safety, law and contracts are scored first"],
];

export const renderAgents = () =>
  chapterOpen(agents, panel, [
    ["775 plans", "for a two-train meet, checked in your browser", "#gym"],
    ["94 verbs", "in the agent interface, from one registry", "#verbs"],
    ["0 verbs", "that can move a real train", "#verbs"],
  ]) +
  section({
    id: "gym",
    label: "A gym in this tab",
    title: "Can a second start *find a lower crew bill?*",
    lede: "Higher ground means lower crew pay. The engine tries every departure and speed combination. It refuses the speeds in the red strip, so those plans have no price.",
    more: ["The library behind it", `${repo}/tree/main/crates`],
    body: figure({
      name: "gym",
      live: true,
      kind: "live",
      chips: ["2 actions", "1 score"],
      finding: "*Drag to turn* the map. Tap or use the sliders to place your plan.",
      body: gym,
      how: "The browser runs the WebAssembly version of `cargo xtask run-physical` and adds the charges on each complete crew bill in cents. Both agents compare against +0 minutes at 36 mph. Greedy checks adjacent plans and moves only if the price falls. Scout uses the search seed to draw 24 times and repeats that climb from the three cheapest distinct draws. The steps show where each agent goes. Plans read include the neighbors it checks along the way. The agents can use different amounts of search effort.",
    }),
  }) +
  section({
    id: "verbs",
    label: "The interface",
    title: "94 verbs, and *a person holds the throttle*",
    lede: "One registry defines the agent interface for the command line, MCP, the terminal and Gymnasium. An agent can look, simulate, plan and draft. Carrying a plan out takes a named person.",
    more: ["See the registry", `${repo}/blob/main/registries/verbs.toml`],
    body: `<div class="fig reveal"><div class="fig-body">${grid}</div></div>`,
  }) +
  section({
    id: "company",
    label: "Next on the line",
    title: "Shortline-1, *a whole company to manage*",
    lede: "The engine on this page is the ground floor. Shortline-1 is designed to put an agent in charge of everything above it.",
    more: ["Read the design", planUrl],
    body: `<ul class="desk company reveal">${COMPANY.map(([i, n, w]) => `<li><div><span class="ico">${icon(i)}</span><b>${n}</b><small>${w}</small></div></li>`).join("")}</ul><p class="fine"><a class="txt" href="${readme("delivery-ladder")}">See the delivery plan</a></p>`,
  }) +
  chapterClose;

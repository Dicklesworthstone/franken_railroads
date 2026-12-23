import { cars, hour, must } from "../facts";
import { readme } from "../layout";
import { bars, chapterClose, chapterOpen, engine, figure, icon, legend, range, read, section, type Chapter, type ICONS } from "../parts";

export const CASH = "#7ee8c7", OWED = "#ffc861";

export const freight: Chapter = {
  id: "freight",
  number: "04",
  label: "Freight and cash",
  short: "Freight",
  colour: "#ffc861",
  title: "Follow a carload *to the cash.*",
  thesis:
    "A mill accepts a quote, orders two cars and ships. The engine carries them through the yard, the connection, the delivery and the invoice, and tells you what was in the bank at every moment on the way.",
  jumps: [["Pay the supplier", "cash"], ["Place the empties", "empties"], ["Everything else", "desk"]],
  card: {
    line: "Add one yard crew and a $600 bill clears an hour sooner. Run both plans yourself, live in your browser.",
    facts: ["Quote to cash", "Two plans, side by side", "Checked to the cent"],
  },
};

must("When the money moves", [cars.one.arrives, cars.two.arrives].map(hour), ["08:51", "09:51"]);
const usd = (n: number) => `$${n.toLocaleString("en-US")}`;
const ledger: [at: string, what: string, cash: number, owed: number][] = [
  ["08:51", "Car 1 arrives", 100, 1360],
  ["09:51", "Car 2 arrives", 100, 2720],
  ["12:46", "$600 of an $800 receipt is matched", 900, 2120],
  ["16:40", "The other $200 is matched", 900, 1920],
];
const panel = {
  name: "Earned, and in the bank",
  source: "one day, two carloads",
  body:
    bars(ledger.map(([at, what, cash, owed]) => ({ name: at, note: what, shown: usd(cash), parts: [[cash, CASH, `In the bank: ${usd(cash)}`], [owed, OWED, `Owed to the railroad: ${usd(owed)}`]] })), 3020) +
    legend([["In the bank", CASH], ["Owed to the railroad", OWED]]),
  foot: "By 09:51 the railroad has earned $2,720. Its bank balance moves when the mill pays, and the engine keeps the two apart.",
};

const desk: [icon: keyof typeof ICONS, name: string, what: string, anchor: string][] = [
  ["crew", "Named crews", "Hours, rest, relief and the ride home", "run-the-freight-journey-with-named-crews"],
  ["engine", "A finite fleet", "Trains wait for a locomotive to return", "run-the-freight-journey-with-a-finite-locomotive-fleet"],
  ["swap", "Interchange", "Custody passes between carriers, on record", "transfer-actual-freight-custody-between-carriers"],
  ["back", "Unload and return", "A released car goes back to the pool", "unload-delivered-cars-and-return-reported-empty-inventory"],
  ["yard", "Yard tracks", "Dated space, by length and time", "allocate-yard-tracks-across-dated-work-windows"],
  ["fuel", "Fuel to the milliliter", "Tanks, transfers and burn all balance", "consume-replenish-and-value-locomotive-fuel"],
];

export const renderFreight = () =>
  chapterOpen(freight, panel, [
    ["−$500 → $100", "the lowest cash balance, after one more yard crew", "#cash"],
    ["$26.00", "is the cheapest way to cover seven orders with five empties", "#empties"],
    ["38 scenarios", "of freight, crews and power ship with the code", "#play"],
  ]) +
  section({
    id: "cash",
    label: "Cash floor",
    title: "Can we pay the supplier *at 09:10?*",
    lede: "The same day runs twice, with one yard crew and with two. If the second car makes the express, the customer pays an hour sooner and the bill clears.",
    more: ["In the README", readme("can-the-railroad-cover-a-supplier-payment-before-the-next-close")],
    body: figure({
      name: "cash",
      live: true,
      kind: "live",
      chips: ["compare-freight"],
      finding: "Drag the bill up and see *which plan can pay it*",
      body: `<div class="cash-grid"><div><ul class="legend"><li style="--k:#ff7a3d">One yard crew</li><li style="--k:${CASH}">Two yard crews</li><li class="dash">$20 reserve</li></ul><svg class="cash" height="340" role="img" aria-label="Cash balance through the day under two plans"></svg></div>
<div class="cash-side">${range("opening", "Opening cash", 0, 800, 20, 100, "$100")}${range("bill", "Supplier’s bill", 100, 1000, 50, 600, "$600")}${range("yard", "Yard work per car", 480, 1200, 15, 900, "15:00")}<div class="reads two" aria-live="polite">${read("baseline", "Lowest with one crew", "−$500", "$520 short of the reserve")}${read("candidate", "Lowest with two crews", "$100", "The reserve holds")}</div><p class="told" data-say></p></div></div>
${engine("Ready to run", "compare-freight --baseline plan.json --add-server-at-yard 2 --until-ms 100000000")}`,
      how: "Each change runs the whole day under both plans with `cargo xtask compare-freight`, then reports every car, every payment and the lowest balance on each side. Yard work under 14:47 a car gets car 2 onto the express even with one crew.",
    }),
  }) +
  section({
    id: "empties",
    label: "Empty cars",
    title: "Seven orders, *not enough cars*",
    lede: "A grain elevator wants four covered hoppers and a feed mill wants three. Say how many cars you have and what a miss costs, and the planner finds the cheapest split.",
    more: ["The planner", readme("distribute-empty-freight-cars")],
    body: figure({
      name: "empties",
      live: true,
      kind: "live",
      chips: ["distribute-empties"],
      finding: "The planner solves it, and *a separate checker* signs off",
      body: `<div class="empties-grid"><svg class="empties" height="330" role="img" aria-label="Empty cars flowing from the interchange to a grain elevator and a feed mill"></svg><div class="empties-side">${range("cars", "Empty cars on hand", 1, 7, 1, 5, "5")}${range("elevator", "A miss at the elevator costs", 0, 20, 1, 12, "$12")}${range("mill", "A miss at the mill costs", 0, 20, 1, 8, "$8")}<div class="stack" aria-hidden="true"><i class="moves"></i><i class="fines"></i></div><div class="reads">${read("moves", "Moves", "$6.00")}${read("fines", "Misses", "$20.00")}${read("total", "Total", "$26.00")}</div><p class="told" data-say aria-live="polite"></p></div></div>
${engine("Ready to run", "distribute-empties --scenario empties.json")}`,
      how: "`cargo xtask distribute-empties` solves the assignment as a minimum-cost flow. A second crate then rebuilds the plan from the scenario and checks its cost, its car counts and its train capacities.",
    }),
  }) +
  section({
    id: "desk",
    label: "The rest of the day",
    title: "The same clock *also runs*",
    lede: "On a separate short line, car 7 misses its connection. Give it a place on the next train, then see which yard needs a second team to get it to the mill.",
    more: ["Follow car 7", "/simulator/train/#freight"],
    body: `<ul class="desk reveal">${desk.map(([i, n, w, a]) => `<li><a href="${readme(a)}"><span class="ico">${icon(i)}</span><b>${n}</b><small>${w}</small></a></li>`).join("")}</ul>`,
  }) +
  chapterClose;

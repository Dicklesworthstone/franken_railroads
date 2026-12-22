import { bigShare, meanSpeed, MILES, must } from "../facts";
import { readme } from "../layout";
import { bars, chapterClose, chapterOpen, embed, figure, section, type Chapter } from "../parts";

/** One color per railroad, on the map, the bars and the speed chart. */
export const ROADS: { id: string; name: string; full: string; colour: string; links: number; engines?: number; cars?: number }[] = [
  { id: "UP", name: "UP", full: "Union Pacific", colour: "#ffd166", links: 42_446, engines: 6_956, cars: 53_790 },
  { id: "BNSF", name: "BNSF", full: "BNSF", colour: "#ff8a4c", links: 34_967, engines: 6_682, cars: 70_716 },
  { id: "CSX", name: "CSX", full: "CSX", colour: "#6fb8ff", links: 27_990, engines: 3_308, cars: 43_985 },
  { id: "NS", name: "NS", full: "Norfolk Southern", colour: "#c4a5ff", links: 27_841, engines: 3_070, cars: 36_444 },
  { id: "CPKC", name: "CPKC", full: "CPKC in the US", colour: "#ff8fa8", links: 8_117, engines: 954, cars: 23_614 },
  { id: "CN", name: "CN", full: "CN in the US", colour: "#7ee8c7", links: 10_003, engines: 1_112, cars: 15_836 },
  { id: "Others", name: "Others", full: "857 other owners", colour: "#b8aa9c", links: 84_339 },
];
const file = (id: string) => ({ CSX: "csxt", Others: "other" })[id] ?? id.toLowerCase();

export const data: Chapter = {
  id: "data",
  number: "07",
  label: "Public data",
  short: "Data",
  colour: "#ffb38a",
  title: "The US rail network, *link by link.*",
  thesis: "The federal rail map, weekly service reports and annual equipment counts are all public. The project keeps its own copies, each stored with the hash of the page it came from.",
  jumps: [["The map", "network"], ["Weekly speeds", "speeds"]],
  card: {
    line: "Nine years of weekly service reports and the federal rail map, each kept with its source.",
    facts: ["235,703 US links", "505 weeks", "3,838 series"],
  },
};

const n = (v: number) => v.toLocaleString("en-US");
const panel = {
  name: "Miles of main network, by owner",
  source: "federal rail map",
  body: bars(ROADS.map((r) => ({ name: r.name, shown: n(MILES[r.id]!), parts: [[MILES[r.id]!, r.colour, r.full]] })), MILES.Others!),
  foot: `Six railroads own ${bigShare}% of the miles. The remaining 857 owners include Amtrak, regional lines and short lines.`,
};

const map = () => `${embed(ROADS.map(({ colour, name, ...r }) => ({ ...r, miles: MILES[r.id] })))}<div class="net"><div class="net-map" role="img" aria-label="Map of railroad lines in the contiguous United States, colored by owner. Union Pacific and BNSF cover the West, CSX and Norfolk Southern the East.">
${[...ROADS].reverse().map((r) => `<i class="net-layer" data-road="${r.id}" style="--k:${r.colour};--m:url(/media/net-${file(r.id)}.webp);--ms:url(/media/net-${file(r.id)}-900.webp)"></i>`).join("")}</div>
<div class="net-side"><div class="net-pick" role="group" aria-label="Railroad">${ROADS.map((r) => `<button type="button" data-road="${r.id}" aria-pressed="false" style="--k:${r.colour}"><i></i>${r.name}</button>`).join("")}</div>
<div class="card net-card" aria-live="polite"><h5 data-name>All owners</h5><dl><div><dt>Main-network miles</dt><dd data-miles>132,595</dd></div><div><dt>Track links</dt><dd data-links>235,703</dd></div><div><dt>Locomotives, 2025</dt><dd data-engines>22,082</dd></div><div><dt>Freight cars, 2025</dt><dd data-cars>244,385</dd></div></dl></div></div></div>`;

export const renderData = () =>
  chapterOpen(data, panel, [
    ["302,774", "track links across the continent, 235,703 in the US", "#network"],
    ["505 weeks", "of service reports, March 2017 to November 2026", "#speeds"],
    ["3,838", "series that railroads file with the regulator", "#speeds"],
  ]) +
  section({
    id: "network",
    label: "The network",
    title: "Who owns *the track*",
    more: ["Rebuild the map", readme("explore-us-rail-geography-and-reported-equipment-offline")],
    body: figure({
      name: "network",
      live: true,
      kind: "data",
      className: "wide-map",
      chips: ["FRA and BTS", "2025 annual reports"],
      finding: `*${n(235_703)}* links, drawn as published. Six railroads own *${bigShare}%* of the main miles`,
      hint: "Pick a railroad, or point at one",
      body: map(),
      how: "Lines come from the North American Rail Network, published by the Federal Railroad Administration and the Bureau of Transportation Statistics. The faint line crossing the Gulf of Mexico is in the source too. Miles add up the published lengths of main-network links by owner code. Equipment is what each carrier reported for its US operations, counting diesel units and freight cars without cabooses.",
    }),
  }) +
  section({
    id: "speeds",
    label: "Weekly service",
    title: "Nine years of *train speed*",
    more: ["The service archive", readme("replay-car-supply-with-weekly-public-service-observations")],
    body: figure({
      name: "speeds",
      live: true,
      kind: "data",
      chips: ["STB EP 724", "505 weeks"],
      finding: "Norfolk Southern averaged *23.2 mph* in 2020, *19.2* in 2022 and *20.9* so far in 2026",
      hint: "Pick a railroad and move along the weeks",
      body: `<div class="fig-tools"><div class="net-pick" role="group" aria-label="Railroad">${ROADS.slice(0, 6)
        .map((r) => `<button type="button" data-road="${r.id}" aria-pressed="${r.id === "NS"}" style="--k:${r.colour}"><i></i>${r.name}</button>`)
        .join("")}</div><p class="when"><b class="num" data-mph></b><span data-week></span></p></div><svg class="speeds" height="360" role="img" aria-label="Weekly average train speed for six railroads from March 2017 to November 2026"></svg>`,
      how: "System average train speed in miles per hour, as each railroad reported it to the Surface Transportation Board. Compare each line with its own past. CPKC’s line starts in 2025, when it began reporting as one railroad; CP and KCS reported separately before that.",
    }),
  }) +
  chapterClose;

must("Norfolk Southern by year", ["2020", "2022", "2026"].map((y) => meanSpeed("NS", y)), [23.2, 19.2, 20.9]);

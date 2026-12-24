/** EP 724 is weekly. The moving count below the chart belongs to the simulation. */
import { CARS, KINDS, ROADS, WEEK, kindSpeed, sum, system, systemSpeed, type Road, type Week } from "./ops";
import type { Service } from "./data";

const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
export const day = (iso: string) => new Date(`${iso}T12:00:00Z`).toLocaleDateString("en-US", {
  day: "numeric", month: "short", year: "numeric", timeZone: "UTC",
});
const reported = new Intl.NumberFormat("en-US", { maximumFractionDigits: 2 });
const onePlace = new Intl.NumberFormat("en-US", { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const value = (n: number | null | undefined, places?: 1) => n == null ? "n/a" :
  (places ? onePlace : reported).format(n);
export const dwellLabel = (hours: number | null) => hours === null ? "n/a" : value(hours, 1) + " h";

/** Round down once, before splitting the week into days, hours and minutes.
 * Converting through fractional hours can turn an exact 19:36 into 19:35. */
export function mapClock(ms: number) {
  const period = WEEK / 60_000;
  const whole = Math.floor(ms / 60_000);
  const minutes = ((whole % period) + period) % period;
  const hour = String(Math.floor(minutes / 60) % 24).padStart(2, "0");
  return `Day ${Math.floor(minutes / 1440) + 1}, ${hour}:${String(minutes % 60).padStart(2, "0")}`;
}

/** No line across a missing week, a change of reporter or a change in the mean's denominator. */
export function weeklyChart(svc: Service, road: Road, w: number) {
  const points = svc.weeks.map((date, i) => ({ date, ...systemSpeed(svc, road, i) }));
  const values = points.flatMap(p => p.speed === null ? [] : [p.speed]);
  const lo = values.length ? Math.floor(Math.min(...values)) : 0;
  const hi = values.length ? Math.max(lo + 1, Math.ceil(Math.max(...values))) : 1;
  const x = (i: number) => (26 + i * 267 / Math.max(points.length - 1, 1)).toFixed(2);
  const y = (mph: number) => (82 - 74 * (mph - lo) / (hi - lo)).toFixed(2);
  const spans: { start: number; end: number; source: string; d: string }[] = [];
  const periods: { source: string; first: string; last: string; readings: number; count: number; partial: string[] }[] = [];
  for (const [i, p] of points.entries()) {
    const source = p.reporters.join(" + ");
    let period = periods.at(-1);
    if (!period || period.source !== source) {
      period = { source, first: p.date, last: p.date, readings: 0, count: 0, partial: [] };
      periods.push(period);
    }
    period.last = p.date;
    period.count++;
    if (p.speed === null) continue;
    period.readings++;
    const who = p.measured.join(" + "), prev = spans.at(-1);
    if (who !== source) period.partial.push(`${day(p.date)} uses ${who} only`);
    const xy = x(i) + " " + y(p.speed);
    if (prev && prev.end + 1 === i && prev.source === who &&
        Date.parse(p.date) - Date.parse(points[i - 1]!.date) === 7 * 86400000) {
      prev.end = i;
      prev.d += "L" + xy;
    } else {
      spans.push({ start: i, end: i, source: who, d: "M" + xy });
    }
  }
  const selected = points[w]!;
  const formula = (source: string) => source.includes("+") ? source + " mean" : source;
  const caption = `${day(selected.date)} · ${formula(selected.measured.join(" + ")) || "No reading"} · ${value(selected.speed, 1)} mph`;
  const legend = periods.map(p => `<li><b>${formula(p.source)}</b> · ${p.readings}/${p.count} weeks<br>${day(p.first)} to ${day(p.last)}${p.partial.map(line => "<br>" + line).join("")}</li>`).join("");
  return `<figure class="nt-trend">
<h3>System speed · mph</h3>
<svg class="nt-spark" viewBox="0 0 300 92" role="img" aria-label="${caption}">
<title>${caption}</title>
<text x="1" y="12">${hi}</text><text x="1" y="86">${lo}</text>
<line x1="26" x2="293" y1="8" y2="8"/><line x1="26" x2="293" y1="82" y2="82"/>
${spans.map(s => `<path data-series="${s.source}" d="${s.d}${s.start === s.end ? "l0 0" : ""}"/>`).join("")}
<line class="nt-cursor" x1="${x(w)}" x2="${x(w)}" y1="4" y2="86"/>
${selected.speed === null ? "" : `<circle data-marker="${selected.date}" cx="${x(w)}" cy="${y(selected.speed)}" r="3.5"/>`}
</svg>
<figcaption>${caption}</figcaption>
<ul class="nt-periods">${legend}</ul>
</figure>`;
}

function sourceRows(k: Week, field: "origins" | "held") {
  const obs = k.observations;
  const keys = [...new Set(obs.flatMap(o => Object.keys(o[field])))].sort();
  const heading = field === "origins" ? "Originated this week" : "Trains held per day";
  return `<details class="nt-source"><summary>${heading} by category</summary>
<table class="nt-table" data-observations="${field}"><thead><tr><th>Category</th>${obs.map(o => `<th>${o.reporter}</th>`).join("")}</tr></thead>
<tbody>${keys.map(name => `<tr><th scope="row">${esc(name)}</th>${obs.map(o => `<td>${value(o[field][name])}</td>`).join("")}</tr>`).join("")}</tbody>
</table></details>`;
}

function readings(k: Week) {
  const obs = k.observations;
  const coverage = (field: "origins" | "held") => obs.map(o => {
    const rows = Object.values(o[field]);
    return `${o.reporter} ${rows.filter(n => n !== null).length}/${rows.length}`;
  }).join(", ");
  const row = (name: string, cells: (number | null)[]) =>
    `<tr><th scope="row">${name}</th>${cells.map(n => `<td>${value(n)}</td>`).join("")}</tr>`;
  return `<h3>As reported this week</h3>
<table class="nt-table" data-reported><thead><tr><th>Measure</th>${obs.map(o => `<th>${o.reporter}</th>`).join("")}</tr></thead>
<tbody>${row("Speed · mph", obs.map(o => system(o, "speed")))}
${row("Dwell · h", obs.map(o => system(o, "dwell")))}
${obs.length > 1 ? KINDS.map(kind => row(kind + " · mph", obs.map(o => kindSpeed(o, kind)))).join("") : ""}
${row("Cars on line", obs.map(o => o.online))}
${row("Held per day", obs.map(o => sum(Object.values(o.held))))}
${row("Originated", obs.map(o => sum(Object.values(o.origins))))}</tbody></table>
<p class="nt-note">Cars on line use each report’s Total. Held per day adds the Total for each train type (${coverage("held")}). Originated adds carloads, containers and trailers for the week (${coverage("origins")}). Counts include reported categories only. An n/a is missing, a zero is reported.</p>
${sourceRows(k, "held")}${sourceRows(k, "origins")}`;
}

function departures(k: Week) {
  const rows = KINDS.map(kind => {
    const speed = k.speed[kind], count = k.carloads[kind];
    const daily = count === null || speed === undefined || speed <= 0 ? null : count / (7 * CARS[kind]);
    return `<tr data-kind="${kind}"><th scope="row">${kind}</th><td>${value(speed, 1)}${k.speedFrom[kind] === "System" ? "*" : ""}</td>
<td>${value(count)}</td><td>${daily !== null && daily > 0 && daily < .05 ? "&lt;0.1" : value(daily, 1)}</td></tr>`;
  });
  return `<h3>Simulated departures</h3>
<table class="nt-table"><thead><tr><th>Train</th><th>mph</th><th>Weekly units</th><th>Trains / day</th></tr></thead><tbody>${rows.join("")}</tbody></table>
<p class="nt-note">${Object.values(k.speedFrom).includes("System") ? "* System average used where no speed was reported for the train type. " : ""}Weekly units divided by assumed train size and seven days. Intermodal counts containers and trailers. Other trains count cars. No clock runs without positive speed and volume.</p>`;
}

export function reportHtml(svc: Service, w: number, weeks: Record<Road, Week>, focus: Road | null, name: string) {
  const date = svc.weeks[w]!;
  const when = `<time datetime="${date}">${day(date)}</time>`;
  const counts = `<p class="nt-note" data-timed></p>`;
  if (!focus) {
    const roads = ROADS.map(road => {
      const k = weeks[road];
      return `<tr data-row="${road}"><th scope="row"><button type="button"><i style="--c:var(--r-${road})"></i>${road}</button></th>
<td>${value(k.system.speed, 1)}</td><td>${value(k.system.dwell, 1)}</td><td>${value(sum(Object.values(k.carloads)))}</td></tr>`;
    });
    return `<h2>The week’s reports</h2><p class="nt-note">Week of ${when}. Pick a railroad to see its sources, trips and terminals.</p>
<table class="nt-table"><thead><tr><th>Railroad</th><th>mph</th><th>Dwell · h</th><th>Originated</th></tr></thead><tbody>${roads.join("")}</tbody></table>
<p class="nt-note">System speeds and terminal dwell come from the STB weekly reports. Originated adds reported carloads, containers and trailers.
${weeks.CPKC.reporters.length > 1 ? "CPKC shows the mean of available CP and KCS system readings and the sum of originated units." : "CPKC reports as one system since May 14, 2025."} CSXT uses CSX. CN covers US lines.</p>${counts}`;
  }
  const k = weeks[focus];
  const paired = k.reporters.length > 1;
  const note = paired ? `Speeds and system dwell are simple means of available reports. System speed uses ${k.observations.filter(o => system(o, "speed") !== null).length} of 2, dwell ${k.observations.filter(o => system(o, "dwell") !== null).length} of 2. Counts add reported values only. A car can appear in both reports.`
    : focus === "CPKC" ? "CPKC reports as one system from May 14, 2025. Earlier weeks show CP and KCS separately." : "System figures from one weekly report.";
  const terms = Object.entries(k.dwell).sort((a, b) => (b[1] ?? -1) - (a[1] ?? -1)).map(([terminal, hours]) => {
    const source = hours !== null ? k.dwellFrom[terminal] : k.system.dwell !== null ? "System dwell used" : "No applicable dwell";
    return `<li><span>${esc(terminal)}</span><b>${dwellLabel(hours)}</b>
<small>${source} <span data-staying="${esc(terminal)}"></span></small>
<i style="width:${Math.min(100, ((hours ?? 0) / 60) * 100).toFixed(1)}%"></i></li>`;
  });
  return `<h2><i style="--c:var(--r-${focus})"></i>${esc(name)}</h2>
<p class="nt-note">Week of ${when} · ${k.reporters.join(" and ")}${focus === "CN" ? " (US)" : ""}</p>
<div class="nt-figs">
<div><b data-figure="speed">${value(k.system.speed, 1)}</b><span>mph, system</span></div>
<div><b data-figure="dwell">${value(k.system.dwell, 1)}</b><span>h terminal dwell</span></div>
<div><b data-figure="online">${value(k.online)}</b><span>cars on line${paired ? " · sum" : ""}</span></div>
<div><b data-figure="held">${value(k.held, 1)}</b><span>trains held a day</span></div></div>
<p class="nt-note">${note}</p>
${counts}${weeklyChart(svc, focus, w)}${readings(k)}${departures(k)}
<h3>Terminal dwell</h3><ul class="nt-bars">${terms.join("")}</ul>
<p class="nt-note">A named terminal uses its own reported hours where available. The simulation uses this week’s system dwell elsewhere. Trains shown here are simulated.</p>`;
}

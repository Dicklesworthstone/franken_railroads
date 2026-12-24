/** A scenic stop is a link and fraction, never a new schedule. Find an actual
 * passage in the selected week. A train can have left in the previous week. */
import type { Group, Kind, Week } from "../national/ops";
import type { Stop } from "./relief";

export interface Passage {
  g: Group;
  trip: number;
  start: number;
  t: number;
  stop: Stop;
}

const DAY = 86_400_000;

/** Distinguish the reported inputs from the choices made by the drawing. */
export function tripInfo(week: Pick<Week, "speedFrom" | "reporters">, kind: Kind, tracks: number | undefined,
  remainingMs: number | null) {
  const source = week.speedFrom[kind];
  const who = week.reporters.join(" and ");
  const speed = source === "System" ? `${who} system average used because no ${kind.toLowerCase()} speed was reported` :
    source === kind ? `${who} weekly average for ${kind.toLowerCase()} trains` : "Speed source unavailable";
  const track = !tracks ? "Track count unknown · one assumed" :
    `${tracks} main track${tracks > 1 ? "s" : ""}${tracks > 4 ? " · up to four drawn" : ""}`;
  const minutes = Math.round((remainingMs ?? 0) / 60_000);
  const duration = minutes < 60 ? `${minutes} min` : `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
  const remaining = remainingMs === null ? "" : remainingMs <= 0 ? "Rear clear" :
    `${minutes ? duration : "Less than 1 min"} until the rear clears`;
  return { speed, track, remaining };
}

/** Pick a cheap replay likely to put a train on the opening map. This only
 * orders work. The map still waits for the kernel's real rear clearance. */
export function openingTrain(groups: Group[], t: number): Group | undefined {
  let best: Group | undefined;
  for (const g of groups) {
    if (best && g.links.length >= best.links.length) continue;
    const trip = Math.floor((t - g.phase) / g.every);
    const head = (t - (g.phase + trip * g.every)) * g.pace;
    // Leave room for a whole consist and a view down the track.
    if (head > 4_000_000 && head < g.mm - 4_000_000) best = g;
  }
  return best;
}

export function crossing(groups: Group[], stop: Stop): Passage | undefined {
  if (!(stop.fraction >= 0 && stop.fraction <= 1)) return;
  let best = Infinity, chosen: Passage | undefined;
  for (const g of groups) {
    if (g.road !== stop.road || !Number.isFinite(g.phase) || !Number.isFinite(g.pace) ||
        !(g.pace > 0 && g.every > 0 && Number.isFinite(g.every))) continue;
    for (let at = g.links.indexOf(stop.link); at !== -1; at = g.links.indexOf(stop.link, at + 1)) {
      const f = g.back[at] ? 1 - stop.fraction : stop.fraction;
      const mm = g.at[at]! + f * (g.at[at + 1]! - g.at[at]!);
      if (!(mm > 0 && mm < g.mm)) continue;
      const elapsed = mm / g.pace;
      // Only the two passages bracketing each day's preferred time can win.
      // This also bounds the work for exceptionally short service intervals.
      for (let day = 0; day < 7; day++) {
        const before = Math.floor((day * DAY + 13.5 * 3_600_000 - g.phase - elapsed) / g.every);
        for (const trip of [before, before + 1]) {
          if (!Number.isSafeInteger(trip)) continue;
          const start = g.phase + trip * g.every, t = start + elapsed;
          if (!(t >= day * DAY && t < (day + 1) * DAY)) continue;
          const hour = t % DAY / 3_600_000;
          // Prefer daylight and room for the train on both sides. Break ties by
          // roster order, independent of the order in which workers finish.
          const cost = Math.abs(hour - 13.5) + (mm < 4000000 || g.mm - mm < 20000000 ? 8 : 0);
          if (cost < best) {
            best = cost;
            chosen = { g, trip, start, t, stop };
          }
        }
      }
    }
  }
  return chosen;
}

export function boardable(p: Passage | undefined) {
  return !!p && p.g.transit !== null && Number.isFinite(p.g.transit) && !!p.g.trace &&
    p.t >= p.start && p.t - p.start < p.g.transit && (p.t - p.start) * p.g.pace < p.g.mm;
}

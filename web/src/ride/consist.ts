/**
 * One of the twin's trains as vehicles: how many engines, which cars in what order. The twin knows a train's
 * railroad, its kind, its car count, its route and its speed (from the railroads' weekly reports, through the
 * kernel). What it does not know is assumed here, and said so on the page:
 * - engines: enough for the kind's usual horsepower per trailing ton, two to five, with one pushing at the rear of
 *   unit trains and long intermodals (distributed power);
 * - car types in a manifest train: the week's carloads originated by commodity, each commodity in the cars it
 *   usually rides in, cut into short blocks;
 * - reporting marks and numbers: made up.
 */
import type { Group, Kind, Road, Week } from "../national/ops";

export interface CarModel {
  id: string;
  model: string;
  family: string;
  size: { length: number; width: number; height: number; centers: number | null; diameter: number | null; barrel: number | null };
  dimensions: { light_lb: number; limit_lb: number; gross_lb?: number };
  source: { url: string };
  load?: string;
}

/** Horsepower per trailing ton the kinds are usually run with (assumed, from published railroad practice). */
const HP_PER_TON: Record<Kind, number> = { Intermodal: 1.6, Automotive: 1.5, Manifest: 1.0, Grain: 0.8, Coal: 0.75 };
/** Which cars a commodity usually rides in, as shares (assumed). */
const RIDES: Record<string, [string, number][]> = {
  Chemicals: [["tank", 0.6], ["covered hopper", 0.4]],
  "Petroleum Products": [["tank", 1]],
  Coke: [["open hopper", 1]],
  "Crushed Stone, Sand and Gravel": [["open hopper", 0.6], ["covered hopper", 0.4]],
  "Farm Products except Grain": [["covered hopper", 0.6], ["boxcar", 0.4]],
  "Food and Kindred Products": [["boxcar", 0.65], ["tank", 0.35]],
  "Grain Mill Products": [["covered hopper", 1]],
  "Iron and Steel Scrap": [["gondola", 1]],
  "Lumber and Wood Products": [["boxcar", 1]],
  "Metallic Ores": [["open hopper", 1]],
  Metals: [["gondola", 1]],
  "Non Metallic Minerals": [["covered hopper", 1]],
  "Primary Forest Products": [["gondola", 1]],
  "Pulp, Paper and Allied Products": [["boxcar", 1]],
  "Stone, Clay and Glass Products": [["covered hopper", 1]],
  "Waste and Scrap Materials": [["gondola", 1]],
  "All Other": [["boxcar", 0.7], ["tank", 0.3]],
};
const UNIT: Record<Exclude<Kind, "Manifest">, string> = { Coal: "open hopper", Grain: "covered hopper", Intermodal: "well car", Automotive: "autorack" };

/** A small seeded generator, so the same train has the same cars every time it is opened. */
function lcg(seed: number) {
  let s = seed >>> 0 || 1;
  return () => ((s = Math.imul(s, 48271) % 2147483647 >>> 0) & 0xfffffff) / 0x10000000;
}

// The stage also supports a single default car model. National trains
// instead require a model on every car and a railroad on every engine.
type Equipment = { length: number } & (
  | { unit: number; car: null; road: Road; model?: never }
  | { unit: null; car: number; road?: never; model: CarModel }
);
export type VehicleSpec = Equipment & { offset: number };

export interface Built {
  order: VehicleSpec[];
  engines: number;
  /** Engines at the rear (distributed power). */
  pushers: number;
  tons: number;
  horsepower: number;
  /** Count of each car family, for the panel. */
  families: Map<string, number>;
  length: number;
}

/** A departing train crosses the first route point one vehicle at a time.
 * Keep the lead in view as it enters. The rest need room for their full
 * length before they can be drawn or selected on the mapped section. */
export function onRoute(order: readonly VehicleSpec[], head: number) {
  let lo = Math.min(1, order.length), hi = order.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1, spec = order[mid]!;
    if (spec.offset + spec.length <= head) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

export function build(g: Group, trip: number, week: Week, engine: any, models: Map<string, CarModel>): Built {
  const rand = lcg((trip * 2654435761) ^ (g.route.legs.length * 40503) ^ g.cars);
  const pick = (family: string) => {
    const model = models.get(family);
    if (!model) throw Error(`Missing ${family} model for this train.`);
    return model;
  };
  const cars: CarModel[] = [];
  if (g.kind === "Manifest") {
    // The week's manifest commodities, as shares of car families.
    const share = new Map<string, number>();
    for (const [commodity, n] of week.commodities) {
      const rides = RIDES[commodity];
      if (!rides) continue;
      for (const [family, f] of rides) share.set(family, (share.get(family) ?? 0) + n * f);
    }
    const total = [...share.values()].reduce((a, b) => a + b, 0) || 1;
    const families = [...share.entries()];
    while (cars.length < g.cars) {
      let r = rand() * total, family = families[0]?.[0] ?? "boxcar";
      for (const [f, n] of families) if ((r -= n) <= 0) {
        family = f;
        break;
      }
      // Cars for one customer or yard travel together.
      const block = 1 + Math.floor(rand() * rand() * 7);
      for (let k = 0; k < block && cars.length < g.cars; k++) cars.push(pick(family));
    }
  } else for (let k = 0; k < g.cars; k++) cars.push(pick(UNIT[g.kind]));
  // Short tons (2,000 lb), every car loaded to its rated gross weight: the twin's trains are loaded ones.
  const pounds = (m: CarModel) => m.dimensions.gross_lb ?? m.dimensions.light_lb + m.dimensions.limit_lb;
  const tons = cars.reduce((t, m) => t + pounds(m) / 2000, 0);
  const horsepower = HP_PER_TON[g.kind] * tons;
  const engines = Math.max(2, Math.min(5, Math.round(horsepower / engine.hp)));
  const long = cars.reduce((l, m) => l + m.size.length, 0) > 2400;
  const pushers = (g.kind === "Coal" || g.kind === "Grain" || (g.kind === "Intermodal" && long)) && engines >= 3 ? 1 : 0;
  const order: VehicleSpec[] = [];
  let offset = 0, unit = 0, car = 0;
  const add = (b: Equipment) => {
    order.push({ ...b, offset });
    offset += b.length;
  };
  for (let k = 0; k < engines - pushers; k++) add({ unit: unit++, car: null, length: engine.pulling_m, road: g.road });
  for (const m of cars) add({ unit: null, car: car++, length: m.size.length, model: m });
  for (let k = 0; k < pushers; k++) add({ unit: unit++, car: null, length: engine.pulling_m, road: g.road });
  const families = new Map<string, number>();
  for (const m of cars) families.set(m.family, (families.get(m.family) ?? 0) + 1);
  return { order, engines, pushers, tons, horsepower: engines * engine.hp, families, length: offset };
}

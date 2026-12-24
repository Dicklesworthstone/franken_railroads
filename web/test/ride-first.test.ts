/** Offline clock and ownership checks. The real camera, drawing fence and
 * rendered pixels are exercised together in scripts/relief-browser.cjs. */
import { expect, test } from "bun:test";
import { trains, week, type Group, type Week } from "../src/national/ops";
import { build, onRoute, type CarModel } from "../src/ride/consist";
import { boardable, crossing, openingTrain, tripInfo } from "../src/ride/places";
import { RideSession, rideWindow } from "../src/ride/session";

const hour = 3_600_000, day = 24 * hour;
const stop = { road: "UP", id: "pass", label: "Pass", lon: -120, lat: 39, link: 2, fraction: .25 };
function service(reverse: boolean): Group {
  return {
    road: "UP", kind: "Manifest", cars: 60, pace: 10, milliMph: 22369, originMs: 0, dwellMs: 0,
    links: Int32Array.of(1, 2, 3), back: Uint8Array.of(0, +reverse, 0), mm: 900_000_000,
    at: Float64Array.of(0, 540_000_000, 612_000_000, 900_000_000),
    route: { road: "UP", from: "West", to: "East", miles: 559, legs: [2, reverse ? -3 : 3, 4] },
    every: day, phase: 21 * hour, transit: null, events: 0, trace: "",
  };
}

test("ride_first_picture prioritizes a moving train without manufacturing a kernel result", () => {
  const active = service(false), cheaper = { ...active, links: Int32Array.of(2) };
  const arrived = { ...cheaper, mm: 95_000_000 };
  const departed = { ...cheaper, phase: hour };
  expect(openingTrain([arrived, departed], hour)).toBeUndefined();
  expect(openingTrain([arrived, departed, active, cheaper], hour)).toBe(cheaper);
  expect(cheaper.transit).toBeNull();
  expect(cheaper.trace).toBe("");
  console.log("ride_first_picture prioritized a prior-week start and skipped terminal and dwell");
});

test("ride_first_picture counts a train exactly until its terminal dwell ends", () => {
  const trip = { ...service(false), transit: 2 * hour, dwellMs: hour, trace: "cleared" };
  const count = (t: number) => {
    let moving = 0, waiting = 0;
    trains([trip], t, () => moving++, (_, n) => waiting += n);
    return [moving, waiting];
  };
  expect(count(23 * hour - 1)).toEqual([1, 0]);
  expect(count(23 * hour)).toEqual([0, 1]);
  expect(count(day - 1)).toEqual([0, 1]);
  expect(count(day)).toEqual([0, 0]);
  expect(count(0)).toEqual([0, 0]);
  trip.dwellMs = 0;
  expect(count(23 * hour)).toEqual([0, 0]);
  console.log("ride_first_picture checked rear clearance, midnight wrap, exact dwell end and zero dwell");
});

test("ride_first_picture names the speed source, unknown track counts and actual clearance time", async () => {
  const reports = await Bun.file(import.meta.dir + "/../data/national/service.json").json();
  const index = reports.weeks.indexOf("2026-11-25");
  expect(index).toBe(504);
  const cn = week(reports, "CN", {}, index);
  expect(cn.speed.Automotive).toBe(23.79);
  const estimated = tripInfo(cn, "Automotive", 0, 2 * hour - 15000);
  expect(estimated.speed).toContain("CN system average");
  expect(estimated.track).toBe("Track count unknown · one assumed");
  expect(estimated.remaining).toBe("2 h 0 min until the rear clears");
  const known = tripInfo(cn, "Manifest", 1, hour - 60000);
  expect(known.speed).toBe("CN weekly average for manifest trains");
  expect(known.track).toBe("1 main track");
  expect(known.remaining).toBe("59 min until the rear clears");
  expect(tripInfo(cn, "Coal", 6, null)).toMatchObject({ track: "6 main tracks · up to four drawn", remaining: "" });
  expect(tripInfo(cn, "Coal", 2, 1).remaining).toBe("Less than 1 min until the rear clears");
  expect(tripInfo(cn, "Coal", 2, 0).remaining).toBe("Rear clear");
  expect(tripInfo(cn, "Coal", 2, -1).remaining).toBe("Rear clear");
  console.log("ride_first_picture actual CN system and train series, 0/1/6 tracks, rollover and clearance");
});

test("ride_first_picture never substitutes boxcars for missing unit train models", async () => {
  const data = import.meta.dir + "/../data/";
  const { engine, cars } = await Bun.file(data + "stage/line.json").json();
  const fleet = await Bun.file(data + "national/fleet.json").json();
  const models = new Map<string, CarModel>([...cars, ...fleet].map(m => [m.family, m]));
  for (const [kind, family] of [["Intermodal", "well car"], ["Automotive", "autorack"],
    ["Coal", "open hopper"], ["Grain", "covered hopper"]] as const) {
    const group = { ...service(false), kind, cars: 220 };
    const train = build(group, 4, {} as Week, engine, models);
    expect([...train.families]).toEqual([[family, group.cars]]);
    if (kind === "Intermodal") {
      expect(train.length).toBeGreaterThan(5200);
      expect(train.pushers).toBe(1);
      expect(onRoute(train.order, 0)).toBe(1);
      expect(onRoute(train.order, train.length)).toBe(225);
      expect(onRoute(train.order, train.length - .001)).toBe(224);
      for (const [slot, spec] of train.order.entries()) {
        const rear = spec.offset + spec.length;
        expect(onRoute(train.order, rear)).toBe(slot + 1);
        if (slot) expect(onRoute(train.order, rear - .001)).toBe(slot);
      }
    }
    const incomplete = new Map(models);
    incomplete.delete(family);
    expect(() => build(group, 4, {} as Week, engine, incomplete)).toThrow(family);
  }
  console.log("ride_first_picture checked four unit families and missing model controls");
});

test("ride_first_picture selects the actual timed crossing, including reverse legs and last week's start", () => {
  const forward = service(false), reverse = service(true);
  const wrong = { ...reverse, road: "BNSF" as const };
  const selected = crossing([wrong, forward, reverse], stop)!;
  expect(selected.g).toBe(reverse);
  expect([selected.trip, selected.start, selected.t]).toEqual([-1, -3 * hour, 13.5 * hour]);
  expect((selected.t - selected.start) * selected.g.pace).toBe(594_000_000);
  expect(crossing([forward], stop)?.t).toBe(12.5 * hour);
  expect(boardable(selected)).toBe(false);
  forward.transit = 26 * hour;
  forward.trace = "first to finish";
  expect(crossing([forward, reverse], stop)?.g).toBe(reverse);
  expect(boardable(selected)).toBe(false);
  reverse.transit = selected.t - selected.start;
  reverse.trace = "chosen service";
  expect(boardable(selected)).toBe(false);
  reverse.transit = 26 * hour;
  expect(boardable(selected)).toBe(true);
  const w = rideWindow(selected.t, selected.start, reverse.mm, reverse.pace, 26_000_000);
  expect(w.time(w.fraction(selected.t))).toBe(selected.t);
  expect(w.time(1) - selected.t).toBe(2_600_000);
  for (const fraction of [NaN, Infinity, -.1, 1.1])
    expect(crossing([reverse], { ...stop, fraction })).toBeUndefined();
  for (const invalid of [{ pace: 0 }, { every: Infinity }, { phase: NaN }, { at: Float64Array.of(1) }])
    expect(crossing([{ ...reverse, ...invalid }], stop)).toBeUndefined();
  expect(crossing([wrong], stop)).toBeUndefined();
  console.log("ride_first_picture checked direction, trip -1, exact 13:30 crossing, kernel completion and invalid schedules");
});

test("ride_first_picture never lets an old draw unlock or replace the selected train and camera", async () => {
  const seen: string[] = [];
  const trip = (name: string) => new RideSession((phase) => seen.push(name + "-" + phase), () => seen.push(name + "-leave"));
  const opening = Promise.withResolvers<void>(), second = Promise.withResolvers<void>();
  const old = trip("Iowa"), next = trip("Donner");
  old.own(() => seen.push("Iowa-renderer-disposed"));
  const late = old.firstPicture(opening.promise, () => seen.push("Iowa-overwrote-camera"));
  expect(old.phase).toBe("opening");
  old.close(true);
  const picture = next.firstPicture(second.promise, () => seen.push("Donner-chase-enabled"));
  await Promise.resolve();
  expect(next.phase).toBe("opening");
  second.resolve();
  await picture;
  opening.resolve();
  await late;
  await next.firstPicture(Promise.resolve(), () => seen.push("duplicate-unlock"));
  expect(seen).toEqual(["Iowa-renderer-disposed", "Iowa-closed", "Iowa-leave", "Donner-showing", "Donner-chase-enabled"]);
  expect(old.signal.aborted).toBe(true);
  expect(next.signal.aborted).toBe(false);
  const failed = trip("Cajon");
  await failed.firstPicture(Promise.reject(Error("drawing fence failed")), () => seen.push("blank-accepted"));
  expect(failed.signal.aborted).toBe(true);
  expect(seen.at(-1)).toBe("Cajon-failed");
  expect(seen).not.toContain("blank-accepted");
  console.log("ride_first_picture drawing fence withheld controls, late completion ignored, failed GPU draw rejected");
});

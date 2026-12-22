/** Joins the solver's runs to the picture: which run is showing, what time it is there, and what the camera follows. */
import * as T from "three";
import axles from "../../../tools/public_rail/axles.js";
import physics from "../../../tools/public_rail/pass_run.js";
import { loadLine, type Line } from "./line";
import { Train, type Cutaway, type Pose } from "./train";
import type { Journey, ShotName } from "./scenes";
import type { Body, Request, Trial, Trip } from "./types";
import type { Shot, ShotOf } from "./rig";
import { View, type Quality } from "./view";
import { World } from "./world";

export interface Urls {
  line: string;
  ground: string;
  tiles: string[];
  worker: string;
}
const V = (x = 0, y = 0, z = 0) => new T.Vector3(x, y, z);
const zoomed = (zoom: number) => (2 * Math.atan(Math.tan((39 * Math.PI) / 360) / zoom) * 180) / Math.PI;

/** Shots near enough to look inside a truck. */
const CLOSE = new Set<ShotName>(["truck", "gears", "teeth", "wheel", "pair", "side"]);

export class Stage {
  readonly view: View;
  line!: Line;
  world!: World;
  train: Train | null = null;
  run: Trial | Journey | null = null;
  /** Seconds into the run on show. */
  time = 0;
  playing = false;
  /** The part of the run that plays. */
  from = 0;
  to = 0;
  /** Simulated seconds per second, which may change through a run. */
  rate: (t: number) => number = () => 1;
  /** The coupler or car the close shots look at. */
  link = 9;
  car = 0;
  onFrame: () => void = () => {};
  private worker: Worker | null = null;
  private ticket = 0;
  private jobs = new Map<number, { resolve: (v: any) => void; reject: (e: Error) => void }>();
  private around = -Infinity;
  private hold = 0;
  private reach: number;
  private cutaway: Cutaway = null;
  private shot: ShotName = "loop";

  constructor(
    host: HTMLElement,
    private urls: Urls,
    private quality: Quality & { reach: number; grass: number; spikes: boolean; detail: number },
  ) {
    this.reach = quality.reach;
    this.view = new View(host, quality);
    this.view.tick = (seconds) => this.advance(seconds);
    this.hire();
  }
  /** Starts the solver thread. If one stops, whatever it was solving fails and the next request starts another. */
  private hire() {
    const worker = new Worker(this.urls.worker, { type: "module" });
    worker.onmessage = ({ data }) => {
      const job = this.jobs.get(data.id);
      this.jobs.delete(data.id);
      if (data.kind === "error") job?.reject(Error(data.message));
      else job?.resolve(data);
    };
    worker.onerror = (e) => {
      worker.terminate();
      if (this.worker === worker) this.worker = null;
      for (const job of this.jobs.values()) job.reject(Error(e.message || "The solver thread stopped"));
      this.jobs.clear();
    };
    worker.postMessage({ kind: "line", url: this.urls.line } satisfies Request);
    return (this.worker = worker);
  }
  async open() {
    this.line = await loadLine(this.urls.line);
    const route = physics.orient(this.line.source, false);
    this.world = new World(this.view.scene, route, this.line.engine.gauge_m, this.urls.ground, new Set(this.urls.tiles), { grass: this.quality.grass, spikes: this.quality.spikes });
    this.world.onChange = this.view.wake;
    this.view.rig.floor = (x, z) => this.world.floor(x + this.world.base.x, z + this.world.base.z) - this.world.base.y;
  }
  solve(ask: Omit<Extract<Request, { kind: "trial" }>, "id">): Promise<Trial>;
  solve(ask: Omit<Extract<Request, { kind: "trip" }>, "id">): Promise<Trip>;
  solve(ask: any) {
    return new Promise<any>((resolve, reject) => {
      const id = ++this.ticket;
      this.jobs.set(id, { resolve, reject });
      (this.worker ?? this.hire()).postMessage({ ...ask, id });
    });
  }

  /** Puts a run on the stage, keeping the camera and the time where they are when the train is the same. */
  show(run: Trial | Journey, o: { car: string; order?: Body[]; cutaway?: Cutaway; gears?: number; time?: number; from?: number; to?: number }) {
    const order = run.kind === "trial" ? run.order : o.order!;
    const { engine } = this.line;
    const model = this.line.cars.find((c) => c.id === o.car)!;
    const geometry = axles.geometry(engine);
    const springs = run.kind === "trial" && !!run.ride;
    const key = JSON.stringify([o.car, order.map((b) => b.unit), o.gears, springs]);
    this.run = run;
    if (key !== this.key) {
      this.train?.dispose();
      this.train = new Train(this.world, { order, model, engine, centers: geometry.truck_centers_m, pitch: geometry.pitch_m, gears: o.gears, springs }, this.quality.shadow > 0, this.quality.detail);
      this.view.scene.add(this.train.group);
      this.key = key;
    }
    this.cutaway = o.cutaway ?? null;
    this.train!.columns = !this.cutaway;
    this.view.lead = this.train!.bodies[0];
    this.world.setDip(run.kind === "trial" ? run.origin : 0, run.kind === "trial" && run.ride?.input ? run.ride.input : null);
    this.from = o.from ?? 0;
    this.to = o.to ?? run.seconds;
    this.time = Math.min(this.to, Math.max(this.from, o.time ?? this.time));
    this.around = -Infinity;
    this.hold = 0;
    this.place();
    this.view.wake();
  }
  private key = "";
  /** The vehicles of a through train, locomotives first. */
  consist(engines: number, cars: number, car: string): Body[] {
    const model = this.line.cars.find((c) => c.id === car)!;
    let offset = 0;
    return Array.from({ length: engines + cars }, (_, i) => {
      const length = i < engines ? this.line.engine.pulling_m : model.size.length;
      const body = { unit: i < engines ? i : null, car: i < engines ? null : i - engines, offset, length };
      offset += length;
      return body;
    });
  }
  /** Fetches and builds the ground for where the run is now, so the first picture is complete. Tiles that take over eight seconds are added when they come. */
  async settle() {
    const { head, tail } = this;
    await Promise.race([this.world.load(tail, head, this.reach), new Promise((next) => setTimeout(next, 8000))]);
    while (this.world.waiting) {
      this.world.pump(12);
      await new Promise((next) => setTimeout(next));
    }
    this.view.draw();
  }

  get head() {
    return this.front(0);
  }
  get tail() {
    return this.train ? this.head - this.train.length : this.head;
  }
  seek(t: number) {
    this.time = Math.min(this.to, Math.max(this.from, t));
    this.hold = 0;
    this.view.wake();
  }
  play(on: boolean) {
    this.playing = on;
    this.view.wake();
  }

  private advance(seconds: number) {
    if (!this.run || !this.train) return false;
    if (this.playing && seconds) {
      if (this.time >= this.to) {
        // Rest on the last moment, then start the run again.
        this.hold += seconds;
        if (this.hold > 1.4) {
          this.hold = 0;
          this.time = this.from;
        }
      } else this.time = Math.min(this.to, this.time + seconds * this.rate(this.time));
    }
    this.place();
    // Ground and track arrive a piece at a time, between frames.
    const built = this.world.pump(this.playing ? 5 : 14);
    this.onFrame();
    return this.playing || built || this.world.waiting > 0;
  }
  private place() {
    const { world, train, view } = this;
    if (!train) return;
    const before = world.base.clone();
    const head = this.head;
    if (world.settle(world.at(head))) view.rig.shift(world.base.clone().sub(before));
    if (Math.abs(head - this.around) > 120) {
      this.around = head;
      world.need(this.tail, head, this.reach);
    }
    const { camera } = view.rig;
    // Opened up, all but one truck of the train may be hidden, so from a distance it's whole. On the way out it closes once the camera is clear of it.
    const leaving = train.cutaway && view.rig.flying && this.opened(train.cutaway).bogie.getWorldPosition(V()).distanceTo(camera.position) < 14;
    train.cutaway = CLOSE.has(this.shot) || leaving ? this.cutaway : null;
    train.pose(this.pose(), camera.position);
    world.detail(camera.position.clone().add(world.base), 75);
    view.span = [this.tail, head];
    this.lamp();
  }
  /** A work light on whatever is cut open. */
  private lamp() {
    const { lamp } = this.view;
    const cut = this.train!.cutaway;
    lamp.intensity = 0;
    if (!cut) return;
    const { bogie, wheel } = this.opened(cut);
    const x = wheel.position.x;
    if (cut === "pair") lamp.position.set(x - 1.9, 1.18, 0.15);
    else lamp.position.set(x - 0.51, 0.97, 2.05);
    lamp.position.applyMatrix4(bogie.matrixWorld);
    lamp.intensity = cut === "pair" ? 8 : 4.4;
  }
  opened(cut: Cutaway) {
    const g = cut === "wheel" ? this.train!.bodies.find((b: any) => b.car === 0) : this.train!.bodies[0];
    const bogie = g.trucks.find((t: any) => t.center > 0);
    const wheel = bogie.wheels.find((w: any) => (w.axle ?? w.freightAxle) === 0);
    return { bogie, wheel };
  }

  /** Reads a 50-a-second table between its rows. */
  at(table: Float32Array, width: number, column: number, t = this.time) {
    const run = this.run as Trial;
    const x = Math.min(run.frames - 1, Math.max(0, t / run.period)), k = Math.min(run.frames - 2, Math.floor(x)), f = x - k;
    const a = table[k * width + column]!, b = table[(k + 1) * width + column]!;
    return a + (b - a) * f;
  }
  /** Reads the solver-rate recording of the close-up's axle. */
  fine(name: string, t = this.time) {
    const { fine } = this.run as Trial;
    const c = fine!.names.indexOf(name), w = fine!.names.length;
    const x = Math.min(fine!.rows - 1, Math.max(0, t / fine!.dt - 1)), k = Math.min(fine!.rows - 2, Math.floor(x)), f = x - k;
    const a = fine!.data[k * w + c]!, b = fine!.data[(k + 1) * w + c]!;
    return a + (b - a) * f;
  }
  /** Where a trip is at a time, from the planner's rows: constant force, so speed is linear in time. */
  travel(t = this.time) {
    const run = this.run as Journey;
    const { at, time, speed, dwell, force, work } = run;
    let lo = 0, hi = at.length;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (time[mid]! <= t) lo = mid;
      else hi = mid;
    }
    const last = lo === at.length - 1;
    const gone = Math.max(0, t - time[lo]! - dwell[lo]!);
    const long = last ? 0 : at[lo + 1]! - at[lo]!;
    const accel = last || !long ? 0 : (speed[lo + 1]! ** 2 - speed[lo]! ** 2) / (2 * long);
    const v = Math.max(0, speed[lo]! + accel * gone);
    const s = Math.min(run.end, at[lo]! + ((v + speed[lo]!) * gone) / 2);
    const waiting = !last && t - time[lo]! < dwell[lo]!;
    return { station: s, speed: waiting ? 0 : v, force: waiting ? 0 : force[lo]!, gallons: (work[lo]! + Math.max(0, force[lo]!) * (s - at[lo]!)) / run.joules, waiting };
  }
  /** The time a trip passes a station. */
  when(station: number) {
    const { at, time, speed, dwell } = this.run as Journey;
    let lo = 0, hi = at.length;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (at[mid]! <= station) lo = mid;
      else hi = mid;
    }
    if (lo === at.length - 1) return time[lo]!;
    const dx = station - at[lo]!, long = at[lo + 1]! - at[lo]!, accel = (speed[lo + 1]! ** 2 - speed[lo]! ** 2) / (2 * long);
    const v = Math.sqrt(Math.max(0, speed[lo]! ** 2 + 2 * accel * dx));
    return time[lo]! + dwell[lo]! + (dx ? (2 * dx) / (v + speed[lo]!) : 0);
  }
  front(slot: number) {
    const { run } = this;
    if (!run) return 0;
    if (run.kind === "trip") return this.travel().station - (this.train?.what.order[slot]!.offset ?? 0);
    return run.origin + this.at(run.distance, run.vehicles, slot) - run.order[slot]!.offset;
  }
  private pose(): Pose {
    const run = this.run!;
    if (run.kind === "trip") {
      const { station } = this.travel(), order = this.train!.what.order;
      return { front: (k) => station - order[k]!.offset, spin: () => null, roll: () => null, stroke: () => 0 };
    }
    const { air, wheels, fine } = run;
    const atm = 101_325;
    const pose: Pose = {
      front: (k) => this.front(k),
      spin: (a) => (a === 0 && fine && !wheels ? this.fine("angle") : this.at(run.angle, run.powered, a)),
      roll: (w) => (wheels ? (w === 0 && fine ? this.fine("angle") : this.at(wheels.angle, 4 * run.cars, w)) : null),
      stroke: (c) => (air ? this.at(air.stroke, run.cars, c) : 0),
      slip: (a) => this.at(run.slip, run.powered, a),
    };
    if (air) pose.heat = (c) => (this.at(air.cylinder, run.cars, c) - atm) / FULL_BRAKE;
    else pose.force = (k) => this.at(run.force, run.couplers, k);
    if (fine && run.drive) pose.drive = { angle_rad: this.fine("angle"), drive: { rotor_rad: this.fine("rotor"), pinion_rad: this.fine("pinion") } };
    if (fine && run.ride) {
      const of = (...names: string[]) => names.map((n) => this.fine(n));
      const six = (n: string) => of(...[0, 1, 2, 3, 4, 5].map((i) => n + i));
      pose.ride = {
        deck_m: this.fine("deck"), pitch_rad: this.fine("pitch"), truck_m: of("truck0", "truck1"), truck_rad: of("tip0", "tip1"), wheel_m: six("wheel"),
        roll: { deck_rad: this.fine("deckRoll"), truck_rad: of("truckRoll0", "truckRoll1"), wheel_rad: six("roll") },
      };
    }
    return pose;
  }

  /* ---------- Shots ---------- */
  go(name: ShotName, seconds?: number) {
    this.shot = name;
    this.view.rig.go(this.shots[name], seconds);
    this.view.wake();
  }
  /** A shot measured from a point on the track: metres back from the front, up, along, across and height. */
  private beside(back: number, rise: number, along: number, across: number, height: number, zoom: number, tangent = false): Shot {
    const s = this.head, { world } = this;
    const p = world.at(s - back).sub(world.base);
    const dir = tangent ? world.heading(s - back) : world.at(s).sub(world.at(s - 18)).normalize();
    p.y += rise;
    return { target: p, offset: V(dir.x * along - dir.z * across, height, dir.z * along + dir.x * across), fov: zoomed(zoom) };
  }
  private close(cut: Cutaway, at: T.Vector3, from: T.Vector3, far: number, zoom: number): Shot {
    const { bogie, wheel } = this.opened(cut);
    at.x += wheel.position.x;
    at.y += wheel.radius;
    return { target: at.applyMatrix4(bogie.matrixWorld), offset: from.transformDirection(bogie.matrixWorld).multiplyScalar(far), fov: zoomed(zoom) };
  }
  private back(slot: number) {
    return this.head - this.front(slot);
  }
  /** Tehachapi Loop from the side where the line passes over itself. */
  private ring: { middle: T.Vector3; way: T.Vector3; radius: number } | null = null;
  private shots: Record<ShotName, ShotOf> = {
    loop: () => {
      if (!this.ring) {
        const [a, b] = this.line.source.cross as [number, number];
        const points = Array.from({ length: 24 }, (_, i) => this.world.at(a + ((b - a) * i) / 24));
        const middle = points.reduce((m, p) => m.add(p), V()).divideScalar(24);
        const out = this.world.at(b).sub(middle).setY(0);
        this.ring = { middle, radius: Math.max(...points.map((p) => p.distanceTo(middle))), way: out.clone().normalize() };
      }
      const { middle, way, radius } = this.ring, turn = 0.62, c = Math.cos(turn), s = Math.sin(turn);
      const target = middle.clone().addScaledVector(way, radius * 0.22).sub(this.world.base);
      return { target, offset: V(way.x * c - way.z * s, 0.74, way.x * s + way.z * c).normalize().multiplyScalar(radius * 2.9), fov: 39 };
    },
    lead: () => this.beside(9.44, 2.29, 24.6, 16.5, 1.68, 1.74),
    rail: () => this.beside(6.3, 2.38, 35.4, 8.15, -0.72, 3.44),
    chase: () => this.beside(9.6, 2.74, -18.8, -9.3, 5.63, 1),
    air: () => this.beside(54, 2.5, 42, 117, 83, 1),
    truck: () => this.beside(5, 0.83, 3.2, 8.1, 0.24, 1.42, true),
    coupler: () => this.beside(this.back(Math.min(this.train!.bodies.length - 1, this.link + 1)), 0.84, -0.18, 3.12, 0.57, 1.42, true),
    rigging: () => {
      const g = this.train!.bodies.find((b: any) => b.car === this.car);
      return { target: V(0.867, 0.855, 0.69).applyMatrix4(g.matrixWorld), offset: V(-1.17, 0.056, 2.735).applyQuaternion(g.quaternion), fov: zoomed(1.33) };
    },
    gears: () => this.close("motor", V(-0.152, 0, 0.49), V(-0.53, 0.27, 1.85), 1.99, 1.44),
    teeth: () => this.close("motor", V(-0.332, 0, 0.576), V(-0.036, 0.022, 0.4), 0.402, 2.57),
    wheel: () => this.close("wheel", V(-0.13, 0, 0.755), V(-0.69, 0.22, 2.27), 2.37, 1.29),
    pair: () => this.close("pair", V(0, 0.035, 0), V(-1, 0.097, -0.137), 3.24, 1),
    side: () => this.close("pair", V(0, 0.04, 0.992), V(-0.76, 0.18, 2.5), 2.36, 1.3),
    /** The whole train from above and to one side, however long it is. */
    train: () => {
      const length = Math.min(this.train!.length, 520), s = this.head - length * 0.47;
      const p = this.world.at(s).sub(this.world.base), dir = this.world.at(this.head).sub(this.world.at(this.head - length)).setY(0).normalize();
      p.y += 5;
      const far = 0.3 + length * 0.0011;
      return { target: p, offset: V(dir.x * 0.5 - dir.z, 0.62, dir.z * 0.5 + dir.x).normalize().multiplyScalar(length * (0.9 - far * 0.2)), fov: 39 };
    },
  };
}
/** Cylinder pressure drawn at full height: a little over what a 15 psi reduction settles at. */
export const FULL_BRAKE = 40 * 6894.757;

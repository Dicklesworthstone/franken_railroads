/**
 * One of the national twin's modeled trains in 3D, along federal link shapes with terrain and aerial photos
 * where available, under the sun of that place and hour. Drawn with WebGPU (or WebGL 2
 * where a browser has no WebGPU), with temporal antialiasing, ambient occlusion, screen-space reflections and
 * global illumination, and bloom.
 */
import * as T from "three/webgpu";
import { metalness, mrt, normalView, output, pass, packNormalToRGB, roughness, sample, unpackRGBToNormal, vec2, vec4, velocity, diffuseColor, add } from "three/tsl";
import { traa } from "three/addons/tsl/display/TRAANode.js";
import { bloom } from "three/addons/tsl/display/BloomNode.js";
import { ao } from "three/addons/tsl/display/GTAONode.js";
import { ssr } from "three/addons/tsl/display/SSRNode.js";
import { ssgi } from "three/addons/tsl/display/SSGINode.js";
import axles from "../../../tools/public_rail/axles.js";
import { kitStore } from "../../../tools/public_rail/forge.js";
import { Train, thinStore } from "../stage/train";
import { install } from "../stage/kits";
import { REAL } from "../stage/look";
import type { Facts, Network } from "../national/data";
import type { Group, Week } from "../national/ops";
import { build as buildConsist, onRoute, type CarModel } from "./consist";
import { Land } from "./land";
import { convertAll } from "./materials";
import { Route } from "./route";
import { Sky } from "./sky";
import { sun, tileXY } from "./geo";
import { OVER, drawCover } from "./skylight";
import { Heights, RideTiles } from "./tiles";
import { Relief, type ReliefIndex, type Stop } from "./relief";
import { rollingModels, type StockIndex } from "./model-pack";
import { Rolling } from "./rolling";
import { SurfaceLighting, firstDraw, startShaders } from "./fast";
import { groundInfo, type Coverage } from "./profile";
import { tripInfo } from "./places";
import { rideWindow, type RideSession } from "./session";
import { REACH, SUBGRADE, Track, formation } from "./track";
import { approach } from "./terrain-mesh";

export interface RideInput {
  host: HTMLElement;
  group: Group;
  /** Which of the group's trains: it left at `start` ms into the twin's week. */
  trip: number;
  start: number;
  /** The twin's clock when the train was chosen, ms into the week. */
  t: number;
  /** The week's first day, YYYY-MM-DD; the clock is each place's own local time. */
  weekOf: string;
  week: Week;
  net: Network;
  facts: Facts;
  tiles: string;
  line: { engine: any; cars: CarModel[] };
  fleet: CarModel[];
  kits?: string;
  /** Parts only this view shows, on top of `kits`: this train's road's engines, and the extra cars (kit_bake.mjs). */
  packs?: string[];
  source?: string;
  session: RideSession;
  relief: ReliefIndex;
  stock: StockIndex;
  stop?: Stop;
}

type Mode = "chase" | "cab" | "lineside" | "above";
type Quality = "fast" | "high" | "ultra";

const MPH = 0.44704;
// The casting helper is JavaScript and starts with empty slots. Read the installed
// callbacks after each pack, preserving already decoded geometry from the others.
const cache = kitStore as {
  get: ((key: string) => T.Object3D | undefined) | null;
  put: ((key: string, root: T.Object3D) => void) | null;
};
const installed = () => ({ get: cache.get, put: cache.put, thin: thinStore.get });
/** Standard time offsets (hours) of the federal file's time zone letters; Arizona (Z) and Hawaii keep them all year. */
const ZONE: Record<string, [number, boolean]> = { E: [-5, true], C: [-6, true], M: [-7, true], P: [-8, true], K: [-9, true], H: [-10, false], Z: [-7, false] };
const ZONE_NAME: Record<string, string> = { E: "Eastern", C: "Central", M: "Mountain", P: "Pacific", K: "Alaska", H: "Hawaii", Z: "Mountain (Arizona)" };

/** US daylight saving time (since 2007): from 2 a.m. on March's second Sunday to 2 a.m. on November's first. */
function daylightSaving(localMs: number) {
  const d = new Date(localMs), y = d.getUTCFullYear();
  const sunday = (month: number, nth: number) => {
    const first = new Date(Date.UTC(y, month, 1)).getUTCDay();
    return Date.UTC(y, month, 1 + ((7 - first) % 7) + 7 * (nth - 1), 2);
  };
  return localMs >= sunday(2, 2) && localMs < sunday(10, 1);
}
/** UTC for a local clock time in a zone letter, and whether summer time applies. */
function utc(localMs: number, zone: string) {
  const [offset, dst] = ZONE[zone] ?? [Math.round(0), false];
  const summer = dst && daylightSaving(localMs);
  return { ms: localMs - (offset + (summer ? 1 : 0)) * 3_600_000, summer };
}

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const fixed = (n: number, d = 0) => n.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

export async function ride(input: RideInput) {
  const { host, group: g, net, facts, session } = input;
  const { signal } = session;
  const tiles = new RideTiles(signal);
  const relief = new Relief(input.relief, signal);
  if (input.stop) void relief.cover(input.stop.lon, input.stop.lat);
  const kindName = g.kind === "Manifest" ? "manifest (mixed freight)" : g.kind.toLowerCase();
  host.innerHTML = `
<div class="rd" data-quality="fast">
  <canvas class="rd-canvas" tabindex="0" aria-label="The train in 3D. Drag to look around, scroll or pinch to go nearer or further."></canvas>
  <div class="rd-top">
    <div class="rd-title"><span class="rd-road" style="--road: var(--r-${esc(g.road)})">${esc(g.road)}</span><strong data-r="title"></strong><span data-r="route"></span></div>
    <button class="rd-close" type="button" data-r="close" aria-label="Back to the map">Back to the map</button>
  </div>
  <aside class="rd-panel" data-r="panel">
    <button class="rd-sum" type="button" data-r="sum" aria-expanded="false" aria-controls="rd-facts"><span data-r="brief"></span><span class="rd-more">Details</span></button>
    <div class="rd-place">
      <p class="rd-coverage" role="status" data-r="coverage">Elevation loading · Aerial photos loading</p>
      <button class="rd-sun" type="button" data-r="sun" aria-pressed="false" aria-label="Use daytime lighting">Trip light</button>
    </div>
    <div class="rd-facts" id="rd-facts" data-r="facts"></div>
  </aside>
  <div class="rd-bar" inert>
    <div class="rd-seg" role="group" aria-label="Camera">
      <button type="button" data-cam="chase" aria-pressed="true">Chase</button>
      <button type="button" data-cam="cab" aria-pressed="false">Cab</button>
      <button type="button" data-cam="lineside" aria-pressed="false">Lineside</button>
      <button type="button" data-cam="above" aria-pressed="false">Above</button>
    </div>
    <label class="rd-along"><span>Along the train</span><input type="range" min="0" step="1" value="0" data-r="along" aria-label="Which vehicle the camera follows"></label>
    <div class="rd-seg" role="group" aria-label="Time">
      <button type="button" data-r="pause">Pause</button>
      <button type="button" data-pace="1" aria-pressed="true">1×</button>
      <button type="button" data-pace="10" aria-pressed="false">10×</button>
      <button type="button" data-pace="60" aria-pressed="false">60×</button>
    </div>
    <label class="rd-along rd-seek"><span>Route</span><input type="range" min="0" max="10000" value="0" data-r="seek" aria-label="Position within this section of the route"></label>
    <div class="rd-seg" role="group" aria-label="Picture quality">
      <button type="button" data-q="fast" aria-pressed="true">Fast</button>
      <button type="button" data-q="high" aria-pressed="false">High</button>
      <button type="button" data-q="ultra" aria-pressed="false">Ultra</button>
    </div>
  </div>
  <p class="rd-wait" role="status" data-r="wait">Fetching the track…</p>
</div>`;
  const $ = <E extends HTMLElement>(k: string) => host.querySelector<E>(`[data-r="${k}"]`)!;
  const canvas = host.querySelector<HTMLCanvasElement>(".rd-canvas")!;
  const wait = $("wait");
  const say = (s: string) => void (wait.textContent = s);
  $("title").textContent = input.stop ? `${input.stop.label} · ${g.kind} replay` : `${kindName} train`;
  $("route").textContent = `${g.route.from} to ${g.route.to}`;
  $("brief").textContent = `${g.road} · ${g.cars} cars`;
  $("close").focus({ preventScroll: true });
  $("sum").addEventListener("click", () => {
    const open = $("sum").getAttribute("aria-expanded") !== "true";
    $("sum").setAttribute("aria-expanded", String(open));
    $("panel").dataset.open = open ? "1" : "";
  }, { signal });

  /* ---------- What the twin knows, and the models ---------- */
  const packed = async (url?: string) => {
    if (!url) return null;
    try {
      const r = await fetch(url, { signal });
      if (!r.ok || !r.body) return null;
      return await new Response(r.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
    } catch (error) {
      signal.throwIfAborted();
      console.warn("Parts pack unavailable", error);
      return null;
    }
  };
  const adapterReady = (navigator as any).gpu?.requestAdapter({ powerPreference: "high-performance" }).catch(() => null);
  const { line, fleet } = input;
  signal.throwIfAborted();
  const engine = line.engine;
  const models = new Map<string, CarModel>();
  for (const m of [...line.cars, ...fleet] as CarModel[]) if (!models.has(m.family)) models.set(m.family, m);
  const consist = buildConsist(g, input.trip, input.week, engine, models);
  const modelReady = rollingModels(input.stock, [g.road, ...consist.families.keys()], signal).catch((error) => {
    if (!signal.aborted) console.warn("Using the full train builder", error);
    return null;
  });
  const routeMiles = g.mm / 1_609_344;

  /* ---------- The line where the train is ---------- */
  const pace = g.pace; // mm per ms
  const headAt = (t: number) => Math.max(0, Math.min(g.mm, (t - input.start) * pace));
  const head0 = headAt(input.t);
  const behind = (consist.length + 2500) * 1000, ahead = 26_000_000;
  const heights = new Heights(tiles.heights);
  const route = await Route.build(g, Math.max(0, head0 - behind), Math.min(g.mm, head0 + ahead), head0, net, input.tiles, heights, relief);
  signal.throwIfAborted();
  void relief.cover(route.origin.lon, route.origin.lat);
  const tracksAt = (s: number) => Math.max(1, net.tracks[route.linkAt(s)] ?? 1);
  let coveredAt = route.station(head0), fittedAt = -Infinity, fitting = false, refit = false;
  const fit = (s: number) => {
    // A jump can cross a regional grid boundary while the old location
    // still has pending off-site requests. Start local work independently.
    if (Math.abs(s - coveredAt) >= 1000) {
      coveredAt = s;
      const at = route.at(s);
      void relief.cover(...route.lonLat(at.x, at.z));
    }
    if (fitting || relief.elevation.count.pending || Math.abs(s - fittedAt) < 2600) return;
    fitting = true;
    void route.fitAround(s).then((changed) => {
      if (signal.aborted) return;
      fittedAt = s;
      refit ||= changed;
      fitting = false;
    }).catch((error) => session.fail(error));
  };

  /* ---------- Renderer ---------- */
  say("Starting the renderer…");
  const adapter = await adapterReady;
  signal.throwIfAborted();
  const attachBytes = Math.min(64, adapter?.limits?.maxColorAttachmentBytesPerSample ?? 32);
  const renderer = new T.WebGPURenderer({
    canvas,
    antialias: true,
    powerPreference: "high-performance",
    requiredLimits: attachBytes > 32 ? { maxColorAttachmentBytesPerSample: attachBytes } : {},
  } as any);
  try {
    await renderer.init();
  } catch (error) {
    void Promise.resolve(renderer.dispose()).catch((why) => console.warn("Renderer cleanup", why));
    throw error;
  }
  let pipeline: T.RenderPipeline | null = null;
  let loop = 0;
  session.own(() => {
    cancelAnimationFrame(loop);
    pipeline?.dispose();
    void Promise.resolve(renderer.dispose()).catch((why) => console.warn("Renderer cleanup", why));
  });
  signal.throwIfAborted();
  // Install together, with no intervening awaits. A superseded trip cannot replace a newer kit.
  const ready = await modelReady;
  signal.throwIfAborted();
  const packs = ready ? [] : await Promise.all([packed(input.kits), ...(input.packs ?? []).map(packed)]);
  signal.throwIfAborted();
  cache.get = cache.put = thinStore.get = null;
  for (const bytes of packs) {
    if (!bytes || !input.source) continue;
    const before = installed();
    try {
      install(bytes, input.source);
    } catch (error) {
      console.warn("Parts pack", error);
      continue;
    }
    if (!before.get) continue;
    const next = installed();
    cache.get = (key) => next.get?.(key) ?? before.get?.(key);
    cache.put = (key, root) => {
      before.put?.(key, root);
      next.put?.(key, root);
    };
    thinStore.get = (g, error) => next.thin?.(g, error) ?? before.thin?.(g, error);
  }

  // three puts an instanced mesh's matrices in a uniform buffer when they fit, under a name made from that mesh's
  // own node id, so each of the train's hundreds of instanced parts compiled a vertex shader of its own: some 1,100
  // pipelines, over ten seconds before the first frame. Read as instanced attributes, they share one per material.
  const caps = (renderer.backend as any).capabilities;
  if (typeof caps?.getUniformBufferLimit === "function") caps.getUniformBufferLimit = () => 0;
  const gpu = (renderer.backend as any).isWebGPUBackend === true;
  console.info(`3D view: drawing with ${gpu ? "WebGPU" : "WebGL 2"}`);
  renderer.toneMapping = T.AgXToneMapping;
  renderer.toneMappingExposure = 1;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = T.PCFShadowMap;
  const scene = new T.Scene();
  // A standard depth buffer: three's ambient occlusion, reflection and bounced-light passes find the sky by its
  // depth of 1, which a reversed buffer turns into the nearest surfaces. The near plane is as far out as the
  // camera allows, for depth precision out at the horizon.
  const camera = new T.PerspectiveCamera(50, 1, 0.8, 60_000);
  camera.layers.enable(REAL);
  const small = matchMedia("(max-width: 720px), (pointer: coarse)").matches;
  let quality: Quality = "fast";

  const sky = new Sky(scene, true);
  const surfaces = new SurfaceLighting();
  session.own(() => surfaces.dispose());
  const environment = scene.environment;
  sky.light.shadow.mapSize.set(2048, 2048);
  const fill = new T.HemisphereLight(0xcddfff, 0xaa8d6f, 1.24);
  scene.add(fill);
  scene.environment = null;
  session.own(() => sky.dispose());
  // More switches for checking the picture: ?rdfog=0 without the haze, ?rdenv=0 without the sky's light.
  const checks = new URLSearchParams(location.search);
  if (checks.get("rdfog") === "0") scene.fogNode = null;
  if (checks.get("rdenv") === "0") scene.environment = null;
  if (checks.get("rdshadow") === "0") renderer.shadowMap.enabled = false;
  const track = new Track(route, tracksAt, (x, z) => land.tint(x, z));
  session.own(() => track.dispose());
  scene.add(track.group);
  const carve = (natural: number, s: number, d: number, step: number) => {
    const f = formation(Math.min(4, tracksAt(s))), across = d + f.half;
    if (Math.abs(across) > REACH) return natural;
    return approach(across, natural, route.at(s).y - SUBGRADE, f.shoulder, step);
  };
  const land = new Land(route, tiles, carve, (c) => sky.setGround(c), tracksAt);
  session.own(() => land.dispose());
  scene.add(land.group);

  /* ---------- The train ---------- */
  say("Building the train…");
  const geometry = axles.geometry(engine);
  const firstCar = consist.order.find((b) => b.unit === null)?.model;
  if (!firstCar) throw Error("This train has no freight car model.");
  // The leading locomotive can straddle the first point of its route. Keep
  // the rear bogie on the entrance tangent instead of collapsing the two
  // bogies into one. Only the drawing uses this tangent, never the readouts.
  const rail = {
    base: route.base,
    at(s: number, out?: T.Vector3) {
      const point = route.at(s, out);
      return s < 0 ? point.addScaledVector(route.heading(0), s) : point;
    },
    heading: (s: number, out?: T.Vector3) => route.heading(Math.max(0, s), out),
    roll: (s: number) => route.roll(s),
  };
  const train = ready ? new Rolling(rail, consist.order, ready, geometry.truck_centers_m) :
    new Train(rail, { order: consist.order, model: firstCar, engine, centers: geometry.truck_centers_m, pitch: geometry.pitch_m }, true, small ? 26 : 40);
  session.own(() => train.dispose());
  if (!ready) convertAll(train.group);
  if (!ready) train.group.traverse((o: any) => {
    // Lettering and grime are skins laid on the bodies, which already cast their shadow and stand as high. Left out
    // of the passes drawn in one material of their own, they also stop three counting that material as changed
    // twice a frame, when it copies their alpha test on and off, and re-keying some 300 draws each time.
    if (o.material?.alphaTest > 0) o.castShadow = false;
    else o.layers.enable(OVER);
  });
  scene.add(train.group);
  // Headlight and ditch lights on the lead engine: they light the track ahead at night.
  // A sealed-beam headlight throws most of its light within five or six degrees of its axis.
  const headlight = new T.SpotLight(0xfff1d6, 0, 900, 0.1, 0.6, 2);
  headlight.castShadow = false;
  scene.add(headlight, headlight.target);

  /* ---------- Post-processing ---------- */
  const makePipeline = () => {
    pipeline?.dispose();
    pipeline = null;
    scene.environment = quality === "fast" || checks.get("rdenv") === "0" ? null : environment;
    fill.visible = quality === "fast";
    surfaces.set(scene, quality === "fast");
    host.querySelector<HTMLElement>(".rd")!.dataset.quality = quality;
    host.querySelectorAll<HTMLButtonElement>("[data-q]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.q === quality)));
    if (quality === "fast") return;
    const p = new T.RenderPipeline(renderer);
    // Fast draws straight to the multisampled canvas. High and Ultra use temporal
    // AA instead. Their occlusion and history passes sample or copy a single
    // depth value per pixel, which is invalid on a multisampled depth texture.
    const scenePass = pass(scene, camera, { samples: 0 });
    // Bytes a pixel: colour and motion 8 each (half floats), the rest 4 (aligned to 8 by WebGPU's count).
    const roomy = !gpu || attachBytes >= 40;
    const wants: Record<string, unknown> = { output, velocity, normal: packNormalToRGB(normalView), metalrough: vec2(metalness, roughness) };
    if (quality === "ultra" && roomy) wants.diffuseColor = diffuseColor;
    scenePass.setMRT(mrt(wants as any));
    const color = scenePass.getTextureNode("output"), depth = scenePass.getTextureNode("depth"), vel = scenePass.getTextureNode("velocity");
    let lit: any = color;
    {
      // (Asking the pass for a texture it doesn't make would add a buffer no material writes.)
      for (const k of ["normal", "metalrough", "diffuseColor"]) if (k in wants) scenePass.getTexture(k).type = T.UnsignedByteType;
      const normalTex = scenePass.getTextureNode("normal");
      const normal = sample((uv: any) => unpackRGBToNormal(normalTex.sample(uv)));
      const mr = scenePass.getTextureNode("metalrough");
      if (quality === "ultra" && roomy) {
        const gi: any = ssgi(color, depth, normal, camera);
        gi.sliceCount.value = 2;
        gi.stepCount.value = 10;
        gi.radius.value = 6;
        const diffuse = scenePass.getTextureNode("diffuseColor");
        lit = vec4(add(color.rgb.mul(gi.getAONode()), diffuse.rgb.mul(gi.getGINode().rgb)), color.a);
      } else {
        const occlusion: any = ao(depth, normal, camera);
        occlusion.resolutionScale = 0.5;
        occlusion.radius.value = 0.6;
        lit = vec4(color.rgb.mul(occlusion.getTextureNode().r), color.a);
      }
      const mirror: any = ssr(color, depth, normal, { metalnessNode: mr.r, roughnessNode: mr.g, camera } as any);
      mirror.quality.value = quality === "ultra" ? 0.8 : 0.45;
      mirror.maxDistance.value = 60;
      mirror.thickness.value = 0.4;
      lit = vec4(lit.rgb.add(mirror.rgb), color.a);
    }
    // Only what is brighter than the sky blooms: lamps, and the sun off glass and polished steel.
    const glow = bloom(lit, 0.06, 0.4, 2.2);
    const final = traa(vec4(lit.rgb.add(glow.rgb), 1), depth, vel, camera);
    p.outputNode = final;
    pipeline = p;
  };
  makePipeline();

  /* ---------- Size ---------- */
  let mode: Mode = "chase";
  const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
  const chase = { yawTo: .73, pitchTo: .145, farTo: 34 };
  const look = { yaw: chase.yawTo, pitch: chase.pitchTo, far: chase.farTo, ...chase };
  const resize = () => {
    const w = canvas.clientWidth || 800, h = canvas.clientHeight || 600;
    const most = quality === "ultra" ? 2 : quality === "high" ? 1.5 : 1;
    renderer.setPixelRatio(Math.min(devicePixelRatio, most));
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    // Keep the default framing in sync with the viewport. A manual zoom
    // belongs to the visitor until they choose Chase again.
    const framed = mode === "chase" && look.farTo === chase.farTo;
    chase.farTo = Math.max(34, 25 / camera.aspect);
    if (framed && look.farTo !== chase.farTo) look.far = look.farTo = chase.farTo;
  };
  const sized = new ResizeObserver(resize);
  sized.observe(canvas);
  session.own(() => sized.disconnect());
  resize();

  /* ---------- Clock ---------- */
  const zoneOf = (s: number) => facts.zones[facts.zone[route.linkAt(s)]!] ?? "";
  const weekStart = Date.parse(`${input.weekOf}T00:00:00Z`);
  const range = rideWindow(input.t, input.start, g.mm, pace, ahead);
  let twin = input.t, speedUp = 1, paused = twin >= range.last;
  const local = (t: number) => weekStart + t;
  // Switches for checking the picture: ?rdhour=13 puts the sun where it is at 1 p.m. that day (the train stays
  // where the twin has it), ?rdpost=0 draws without the post-processing.
  const dev = new URLSearchParams(location.search);
  const hour = dev.has("rdhour") ? Number(dev.get("rdhour")) : NaN;
  const noPost = dev.get("rdpost") === "0";
  // Keep the actual selected clock and head position. At night open under
  // afternoon light so the visitor can see the terrain. Make that choice
  // explicit, reversible, and independent of the running simulation.
  const sunlight = $("sun");
  const initial = utc(local(twin), zoneOf(route.station(head0)));
  let day = !Number.isFinite(hour) && sun(route.origin.lon, route.origin.lat, initial.ms).elevation < 8;
  const skyTime = (t: number) => {
    const at = day ? 14 : hour;
    return Number.isFinite(at) ? local(t) - local(t) % 86_400_000 + at * 3_600_000 : local(t);
  };
  const sunLabel = () => {
    sunlight.textContent = day ? "Daylight" : Number.isFinite(hour) ? "Test light" : "Trip light";
    sunlight.title = day ? "Illustrative 2 pm light. Use the trip’s local sun instead" : "Light the scene as at 2 pm";
    sunlight.setAttribute("aria-pressed", String(day));
  };
  sunLabel();
  sunlight.addEventListener("click", () => {
    day = !day;
    sunLabel();
    lastSky = lastPanel = -Infinity;
  }, { signal });

  /* ---------- Camera ---------- */
  let focus = 0; // vehicle the camera follows
  let entered = onRoute(consist.order, route.station(head0));
  const target = new T.Vector3(), eye = new T.Vector3(), tmp = new T.Vector3();
  let lineside: { s: number; side: number; eye: T.Vector3 } | null = null;
  const aim = new T.Vector3();
  /**
   * A place to watch the train from: some way ahead of it and to one side, at eye height on the ground, where the
   * ground doesn't hide the track the train will come along. Tries a few and keeps the clearest.
   */
  const spot = (head: number, lastSide: number) => {
    let best: { s: number; side: number; eye: T.Vector3 } | null = null, bestScore = -1;
    for (const ahead of [160, 240, 320])
      for (const side of [-lastSide, lastSide])
        for (const off of [16, 26, 40]) {
          const s = Math.min(route.length - 1, head + ahead), p = route.at(s), h = route.heading(s);
          const e = new T.Vector3(p.x - h.z * off * side, 0, p.z + h.x * off * side);
          const g = floor(e.x, e.z);
          if (!Number.isFinite(g)) continue;
          e.y = Math.max(g, p.y - 6) + 1.7;
          // How much of the approach, 200 m of it, the eye sees over the ground.
          let seen = 0;
          for (let k = 0; k < 10; k++) {
            const t = route.at(s - 20 - k * 20).add(new T.Vector3(0, 2.5, 0));
            let clear = true;
            for (let q = 1; q < 12 && clear; q++) {
              const f = q / 12, x = e.x + (t.x - e.x) * f, z = e.z + (t.z - e.z) * f, y = e.y + (t.y - e.y) * f;
              if (floor(x, z) > y - 0.3) clear = false;
            }
            if (clear) seen++;
          }
          const score = seen - off / 100;
          if (score > bestScore) (bestScore = score), (best = { s, side, eye: e });
        }
    return best ?? { s: head + 240, side: lastSide, eye: route.at(head + 240).add(new T.Vector3(0, 30, 0)) };
  };
  const pointers = new Map<number, [number, number]>();
  let pinch: { d: number; far: number } | null = null;
  canvas.addEventListener("pointerdown", (e) => {
    canvas.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, [e.clientX, e.clientY]);
    if (pointers.size === 2) {
      const [a, b] = [...pointers.values()];
      pinch = { d: Math.hypot(a![0] - b![0], a![1] - b![1]), far: look.farTo };
    }
  }, { signal });
  canvas.addEventListener("pointermove", (e) => {
    const was = pointers.get(e.pointerId);
    if (!was) return;
    const now: [number, number] = [e.clientX, e.clientY];
    pointers.set(e.pointerId, now);
    if (pinch && pointers.size === 2) {
      const [a, b] = [...pointers.values()];
      look.farTo = Math.max(4, Math.min(4000, (pinch.far * pinch.d) / Math.max(1, Math.hypot(a![0] - b![0], a![1] - b![1]))));
      return;
    }
    look.yawTo -= (now[0] - was[0]) * 0.0055;
    look.pitchTo = Math.max(-0.35, Math.min(1.45, look.pitchTo + (now[1] - was[1]) * 0.0045));
  }, { signal });
  const up = (e: PointerEvent) => {
    pointers.delete(e.pointerId);
    if (pointers.size < 2) pinch = null;
  };
  canvas.addEventListener("pointerup", up, { signal });
  canvas.addEventListener("pointercancel", up, { signal });
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      look.farTo = Math.max(4, Math.min(4000, look.farTo * Math.exp(e.deltaY * (e.deltaMode ? 0.05 : 0.0012))));
    },
    { passive: false, signal },
  );
  canvas.addEventListener("keydown", (e) => {
    const k: Record<string, () => void> = {
      ArrowLeft: () => (look.yawTo += 0.12),
      ArrowRight: () => (look.yawTo -= 0.12),
      ArrowUp: () => (look.pitchTo = Math.min(1.45, look.pitchTo + 0.08)),
      ArrowDown: () => (look.pitchTo = Math.max(-0.35, look.pitchTo - 0.08)),
      "+": () => (look.farTo = Math.max(4, look.farTo / 1.25)),
      "-": () => (look.farTo = Math.min(4000, look.farTo * 1.25)),
    };
    if (k[e.key]) {
      e.preventDefault();
      k[e.key]!();
    }
  }, { signal });
  const setMode = (m: Mode) => {
    mode = m;
    updateFocus();
    camera.near = m === "cab" ? 0.2 : 0.8;
    camera.updateProjectionMatrix();
    lineside = null;
    host.querySelectorAll<HTMLButtonElement>("[data-cam]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.cam === m)));
    if (m === "chase") Object.assign(look, chase);
    if (m === "above") Object.assign(look, { pitchTo: 1.2, farTo: 420 });
    if (m === "cab") Object.assign(look, { yaw: 0, yawTo: 0, pitch: -0.04, pitchTo: -0.04 });
  };
  host.querySelectorAll<HTMLButtonElement>("[data-cam]").forEach((b) => b.addEventListener("click", () => setMode(b.dataset.cam as Mode), { signal }));
  const along = $<HTMLInputElement>("along");
  const updateFocus = () => {
    // One arrow key step is one vehicle. Adding cars behind the selected
    // one must not pull the eye away from it, even while time is running.
    along.max = String(entered - 1);
    along.disabled = entered < 2 || mode === "cab" || mode === "lineside";
    focus = Math.min(entered - 1, along.valueAsNumber);
    along.valueAsNumber = focus;
    const spec = consist.order[focus]!;
    const what = spec.unit !== null ? `Engine ${spec.unit + 1}` : `Car ${spec.car! + 1}`;
    along.setAttribute("aria-valuetext", `${what}, vehicle ${focus + 1} of ${entered} on the route`);
    lastPanel = -Infinity;
  };
  along.addEventListener("input", updateFocus, { signal });
  const pause = $("pause"), seek = $<HTMLInputElement>("seek");
  const updateClock = () => {
    const caption = twin >= range.last ? "Replay" : paused ? "Play" : "Pause";
    if (pause.textContent !== caption) pause.textContent = caption;
    seek.value = String(Math.round(10000 * range.fraction(twin)));
    seek.setAttribute("aria-valuetext", `${fixed(headAt(twin) / 1_609_344, 1)} miles from ${g.route.from}`);
  };
  const seekTo = (t: number) => {
    twin = t;
    if (twin >= range.last) paused = true;
    lineside = null;
    lastPanel = -Infinity;
    updateClock();
  };
  pause.addEventListener("click", () => {
    if (twin >= range.last) seekTo(range.first);
    paused = !paused;
    updateClock();
  }, { signal });
  seek.addEventListener("input", () => seekTo(range.time(seek.valueAsNumber / 10000)), { signal });
  updateClock();
  host.querySelectorAll<HTMLButtonElement>("[data-pace]").forEach((b) =>
    b.addEventListener("click", () => {
      speedUp = Number(b.dataset.pace);
      host.querySelectorAll<HTMLButtonElement>("[data-pace]").forEach((o) => o.setAttribute("aria-pressed", String(o === b)));
    }, { signal }),
  );
  host.querySelectorAll<HTMLButtonElement>("[data-q]").forEach((b) =>
    b.addEventListener("click", () => {
      quality = b.dataset.q as Quality;
      resize();
      makePipeline();
    }, { signal }),
  );

  /* ---------- The panel ---------- */
  const famName: Record<string, string> = { tank: "tank cars", "covered hopper": "covered hoppers", "open hopper": "open hoppers", boxcar: "boxcars", gondola: "gondolas", "well car": "double-stack well cars", autorack: "autoracks" };
  const consistRows = [...consist.families].sort((a, b) => b[1] - a[1]).map(([f, n]) => `${fixed(n)} ${famName[f] ?? f}`).join(", ");
  let lastPanel = 0;
  let lastImagery: Coverage | undefined;
  const panel = (s: number, t: number, imagery: Coverage) => {
    const link = route.linkAt(s), zone = zoneOf(s), { ms, summer } = utc(local(t), zone);
    const title = (s: string) => s.toLowerCase().replace(/\b[a-z]/g, (c) => c.toUpperCase());
    const sub = title(facts.subs[facts.sub[link]!] || ""), state = facts.states[facts.state[link]!] || "";
    const p = route.at(s), [lon, lat] = route.lonLat(p.x, p.z);
    const clock = new Date(local(t));
    const hhmm = `${String(clock.getUTCHours()).padStart(2, "0")}:${String(clock.getUTCMinutes()).padStart(2, "0")}`;
    const date = clock.toLocaleDateString("en-US", { timeZone: "UTC", weekday: "short", month: "short", day: "numeric", year: "numeric" });
    const mm = headAt(t), left = (g.mm - mm) / 1_609_344;
    const bank = (Math.sin(Math.abs(route.roll(s))) * 1.5) / 0.0254;
    const reading = route.reading(s);
    const elevation = reading.grade !== null ? "available" : fitting || relief.elevation.count.pending ? "loading" :
      reading.height !== null || Number.isFinite(route.detail(lon, lat)) ? "partial" : "unavailable";
    const regional = Number.isFinite(relief.background(...tileXY(lon, lat, 0)));
    const info = groundInfo(reading, elevation, imagery, regional, Number.isFinite(relief.detail(lon, lat)));
    panelAt = { s, t, lon, lat, ...reading };
    if ($("coverage").textContent !== info.status) $("coverage").textContent = info.status;
    const owner = net.owners[net.owner[link]!];
    const trip = tripInfo(input.week, g.kind, net.tracks[link], g.transit === null ? null : g.transit - (t - input.start));
    const rows: [string, string][] = [
      ["Speed", `${fixed(g.milliMph / 1000, 1)} mph <small>${esc(trip.speed)} · trip timed by the kernel</small>`],
      ["Where", `${sub ? `${esc(sub)} subdivision, ` : ""}${esc(state)} <small>${lat.toFixed(4)}° N, ${Math.abs(lon).toFixed(4)}° W</small>`],
      ["Track", `${trip.track} · ${owner ? `owned by ${esc(owner)}` : "owner unknown"}${bank > 0.2 ? ` · modeled bank ${bank.toFixed(1)} in` : ""}`],
      [info.label, `<span data-height>${info.feet}</span> · grade <span data-grade>${info.percent}</span> <small>${info.basis}</small>`],
      ["Local time", `${date}, ${hhmm} ${ZONE_NAME[zone] ?? ""}${zone ? (summer ? " daylight" : " standard") : ""} time <small>${day ? "2 pm lighting · " : Number.isFinite(hour) ? "Test lighting · " : ""}sun ${sky.elevation >= 0 ? `${sky.elevation.toFixed(0)}° up` : `${(-sky.elevation).toFixed(0)}° below the horizon`}, ${compass(sky.azimuth)}</small>`],
      ["Trip", `${fixed(mm / 1_609_344, 1)} of ${fixed(routeMiles, 0)} miles · ${fixed(left, 0)} to go${trip.remaining ? ` · ${trip.remaining}` : ""}`],
      ["Engines", `${consist.engines} × GE ET44AC, ${fixed(consist.horsepower)} hp${consist.pushers ? `, ${consist.pushers} pushing at the rear` : ""} <small>assumed from the kind's usual horsepower per ton</small>`],
      ["Cars", `${fixed(g.cars)}: ${consistRows} <small>${fixed(consist.tons)} tons · ${fixed(consist.length * 3.28084)} ft long</small>`],
    ];
    // On a phone only this line shows until Details is pressed, so the facts don't cover the train.
    $("brief").textContent = `${fixed(g.milliMph / 1000, 1)} mph · ${sub ? `${sub} Sub, ` : ""}${state} · ${hhmm}`;
    const credit = (regional && reading.height === null ? " · Mapzen regional terrain" : "") +
      (route.simplified ? " · Simplified track where detailed shapes are missing" : "");
    if (entered < consist.order.length) rows.push(["Entering", `${entered} of ${consist.order.length} vehicles on the mapped section`]);
    $("facts").innerHTML = `<dl>${rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl><p class="rd-note">${info.sources}${credit}. Simulated trip with assumed equipment and track profile. Vegetation and gaps in ground coverage are illustrative. <a href="${esc(relief.index.base)}/sources.json" target="_blank" rel="noopener">Sources</a></p>`;
    return ms;
  };
  const compass = (az: number) => ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"][Math.round(az / 45) % 8];

  /* ---------- Each frame ---------- */
  const pose = {
    slack: 0,
    front: (slot: number) => sHead - consist.order[slot]!.offset,
    spin: () => null,
    roll: () => null,
    stroke: () => 0,
  };
  let sHead = route.station(head0);
  updateFocus();
  const showTrain = (pixel: number) => {
    if (train instanceof Rolling) return train.show(camera, pixel, entered);
    if (entered === train.bodies.length) return train.show(camera, pixel);
    // The fallback builder batches individual visible parts. Exclude any
    // vehicles still outside the section only for this frame's batch.
    const hidden: T.Mesh[] = [];
    for (let i = entered; i < train.bodies.length; i++) {
      train.bodies[i].traverse((part: T.Object3D) => {
        // Train.show tests the leaf directly, independently of its parents.
        if (part instanceof T.Mesh && part.visible) hidden.push(part);
      });
    }
    for (const part of hidden) part.visible = false;
    try {
      train.show(camera, pixel);
    } finally {
      for (const part of hidden) part.visible = true;
    }
  };
  let panelAt: { s: number; t: number; lon: number; lat: number; height: number | null; grade: number | null } | undefined;
  let groundRevision = -1, groundAt = -Infinity;
  const updateGround = (immediate = false) => {
    if (groundRevision === relief.revision) return;
    // Batch arrivals within a short interval. A single stalled neighbour
    // must not hold the central terrain back for the full request timeout.
    if (!immediate && groundRevision > 0 && relief.elevation.count.pending && performance.now() - groundAt < 180) return;
    groundRevision = relief.revision;
    if (!groundRevision) return;
    groundAt = performance.now();
    refit = route.fit(sHead) || refit;
    land.refit();
  };
  updateGround();
  fit(sHead);
  let last = performance.now(), frames = 0, utcNow = 0, lastSky = -1e12;
  wait.hidden = false;
  say("Laying the track…");
  const lead = new T.Vector3(), leadDir = new T.Vector3();
  /** The ground under a point as the eye would meet it: the true ground or, where a coarser patch is drawn for
   * now, that patch, whichever is higher, so the camera never ends up under the land. */
  const floor = (x: number, z: number) => {
    const a = route.groundAt(x, z), b = land.heightAt(x, z);
    return Number.isFinite(b) ? (Number.isFinite(a) ? Math.max(a, b) : b) : a;
  };
  const frame = () => {
    if (signal.aborted) return;
    const now = performance.now(), dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    if (!document.hidden && !paused && session.phase === "showing") {
      twin = Math.min(range.last, twin + dt * 1000 * speedUp);
      if (twin >= range.last) paused = true;
    }
    sHead = route.station(headAt(twin));
    const count = onRoute(consist.order, sHead);
    if (count !== entered) {
      entered = count;
      updateFocus();
    }
    updateGround(frames === 0);
    fit(sHead);
    const changed = refit;
    if (changed) {
      refit = false;
      track.refit();
      land.refit();
      lineside = null;
    }
    train.pose(pose as any);
    // The camera's subject.
    const slot = mode === "chase" || mode === "above" ? focus : 0;
    const body = train.bodies[slot];
    let trackAt = Math.max(0, pose.front(slot) - consist.order[slot]!.length / 2);
    target.copy(body.position);
    target.y += 2.4;
    lead.copy(train.bodies[0].position);
    route.heading(sHead, leadDir);
    // In reduced motion, frame the chosen subject on the first draw
    // instead of flying hundreds of metres between Above and Chase.
    const k = reducedMotion.matches ? 1 : 1 - Math.exp(-dt * 7);
    look.yaw += (look.yawTo - look.yaw) * k;
    look.pitch += (look.pitchTo - look.pitch) * k;
    look.far += (look.farTo - look.far) * k;
    if (mode === "cab") {
      // The engineer's eye: right-hand seat (+Z), just behind the windshield, level with the side windows
      // (locomotive.js builds the cab from 5.98 to 8.62 m ahead of the middle, windows 3.7 to 4.4 m up).
      const lead0 = train.bodies[0];
      eye.set(7.88, 4.16, 0.78).applyQuaternion(lead0.quaternion).add(lead0.position);
      const dir = tmp.set(Math.cos(look.yaw) * Math.cos(look.pitch), Math.sin(look.pitch), -Math.sin(look.yaw) * Math.cos(look.pitch)).applyQuaternion(lead0.quaternion);
      camera.position.copy(eye);
      camera.lookAt(tmp.multiplyScalar(100).add(eye));
    } else if (mode === "lineside") {
      // Standing beside the line ahead of the train, where the track it comes along can be seen, until it has
      // gone by; then further on.
      if (!lineside || sHead - consist.length > lineside.s + 40) {
        lineside = spot(sHead, lineside?.side ?? 1);
        aim.copy(lead);
      }
      eye.copy(lineside.eye);
      camera.position.copy(eye);
      trackAt = lineside.s;
      const near = train.bodies.reduce((best: any, b: any, i: number) => (i < entered && b.position.distanceToSquared(eye) < best.position.distanceToSquared(eye) ? b : best), train.bodies[0]);
      target.copy(near.position).y += 2.2;
      aim.lerp(target, 1 - Math.exp(-dt * 3));
      camera.lookAt(aim);
    } else {
      const direction = route.heading(trackAt, tmp);
      const yaw = Math.atan2(-direction.z, direction.x) + look.yaw;
      eye.set(Math.cos(yaw) * Math.cos(look.pitch), Math.sin(look.pitch), -Math.sin(yaw) * Math.cos(look.pitch)).multiplyScalar(look.far).add(target);
      const ground = floor(eye.x, eye.z);
      if (Number.isFinite(ground)) eye.y = Math.max(eye.y, ground + 1.2);
      camera.position.copy(eye);
      camera.lookAt(target);
    }
    // The sun, every few seconds of the twin's time.
    if (Math.abs(twin - lastSky) > 4000 * Math.max(1, speedUp)) {
      lastSky = twin;
      const [lon, lat] = route.lonLat(lead.x, lead.z);
      utcNow = utc(skyTime(twin), zoneOf(sHead)).ms;
      sky.set(lon, lat, utcNow);
      // The eye's adaptation, roughly: moonlight is drawn at a few hundredths of the sun's strength (sky.ts), so
      // the night is opened up by as much again to be seen at all.
      renderer.toneMappingExposure = 1 + 13 * sky.night;
    }
    fill.intensity = (1 - sky.night) * 1.47 + sky.night * .055;
    sky.follow(camera, renderer, target);
    // The lead engine's headlight, on in darkness.
    const lead0 = train.bodies[0];
    headlight.position.set(engine.pulling_m / 2 + 0.2, 3.4, 0).applyQuaternion(lead0.quaternion).add(lead0.position);
    headlight.target.position.copy(leadDir).multiplyScalar(300).add(headlight.position).setY(headlight.position.y - 8);
    headlight.intensity = 60000 * Math.max(sky.night, 0.02);
    // The rear helper can be more than five kilometres from the lead.
    // Keep the track window on the camera's subject as the train passes.
    track.update(trackAt, small ? 1600 : 2400, small ? 2400 : 3600);
    land.update(camera.position);
    if (quality === "fast") {
      surfaces.set(track.group, true);
      surfaces.set(land.group, true);
    }
    const pixel = (2 * Math.tan((camera.fov * Math.PI) / 360)) / renderer.domElement.height;
    if (train instanceof Rolling) train.windshield(mode === "cab");
    showTrain(pixel);
    drawCover(renderer, scene, target);
    if (noPost || !pipeline) renderer.render(scene, camera);
    else pipeline.render();
    frames++;
    const imagery = land.imagery(target.x, target.z);
    if (frames === 1 || now - lastPanel > 400 || changed || imagery !== lastImagery) {
      lastPanel = now;
      lastImagery = imagery;
      panel(sHead, twin, imagery);
      updateClock();
    }
  };
  say("Getting the picture ready…");
  // Filter invisible levels of detail before the compiler visits the scene. Elevations and
  // photographs stream independently. Never mutate a renderer while compileAsync owns its MRT.
  train.pose(pose as any);
  const first = train.bodies[0].position;
  camera.position.copy(first).add(new T.Vector3(-22, 9, -22));
  camera.lookAt(first);
  camera.updateMatrixWorld();
  showTrain((2 * Math.tan((camera.fov * Math.PI) / 360)) / canvas.height);
  track.update(sHead);
  land.update(camera.position);
  surfaces.set(scene, true);
  const t0 = performance.now();
  try {
    await startShaders(renderer, scene, camera, signal);
  } catch (error) {
    if (!signal.aborted) console.warn("3D view: compiling on first draw", error);
  }
  signal.throwIfAborted();
  console.info(`3D view: shaders ready in ${Math.round(performance.now() - t0)} ms`);
  await relief.beforeDraw();
  signal.throwIfAborted();
  const tick = () => {
    if (signal.aborted) return;
    try {
      frame();
      if (frames === 1) {
        void session.firstPicture(firstDraw(renderer, signal), () => {
          wait.hidden = true;
          host.querySelector<HTMLElement>(".rd-bar")!.inert = false;
          if (document.activeElement === $("close")) canvas.focus({ preventScroll: true });
          last = performance.now();
          loop = requestAnimationFrame(tick);
        });
      } else if (!signal.aborted) loop = requestAnimationFrame(tick);
    } catch (error) {
      session.fail(error);
    }
  };
  loop = requestAnimationFrame(tick);
  // For checking the page on a local server: how the tiles are coming in, what the camera sees.
  if (/^(localhost|127\.0\.0\.1|\[::1\])$/.test(location.hostname)) (globalThis as any).__ride = {
    tiles: tiles.counts,
    renderer,
    scene,
    origin: route.origin,
    scale: route.scale,
    // Longitude at each five-metre fit input. The offline checker projects its own
    // pixel ramp at those points without using the heights or fit from the page.
    longitudes: () => Array.from({ length: Math.ceil(route.length / 5) + 1 }, (_, i) => {
      const p = route.at(i * 5);
      return route.lonLat(p.x, p.z)[0];
    }),
    state: () => ({
      frames, phase: session.phase, aborted: signal.aborted, twin, playing: !paused, pace, destination: g.mm,
      originClock: input.t, stop: input.stop?.id, road: g.road, kind: g.kind, cars: g.cars, models: ready ? "cast" : "stage",
      quality, day, sunElevation: sky.elevation, lightTime: skyTime(twin), localTime: local(twin),
      trip: input.trip, start: input.start, week: input.weekOf, trace: g.trace, sHead, focus, speedUp,
      position: route.lonLat(route.at(sHead).x, route.at(sHead).z), reading: route.reading(sHead), panelAt,
      eye: camera.position.toArray().map((v) => +v.toFixed(1)),
      head: train.bodies[0].position.toArray().map((v: number) => +v.toFixed(1)),
      ground: +route.groundAt(camera.position.x, camera.position.z).toFixed(1),
      land: land.summary(),
      mode,
    }),
    pick: (x: number, y: number) => {
      const ray = new T.Raycaster();
      ray.layers.enableAll();
      ray.setFromCamera(new T.Vector2(x, y), camera);
      return ray.intersectObjects([train.group, land.group, track.group], true).slice(0, 4).map((h: any) => {
        const m = [h.object.material].flat()[0];
        const col = h.object.geometry.attributes.color, a = h.face?.a ?? 0;
        const vcol = col ? [col.getX(a), col.getY(a), col.getZ(a)].map((v: number) => +v.toFixed(3)) : null;
        const n = h.face ? h.face.normal.toArray().map((v: number) => +v.toFixed(2)) : null;
        return { name: h.object.name || h.object.parent?.name, metal: m.metalness, rough: m.roughness, vcol, n, sun: sky.toSun.toArray().map((v) => +v.toFixed(2)), d: +h.distance.toFixed(2), type: m.type, colour: m.color?.getHexString(), map: !!m.map, side: m.side, t: m.transparent, opacity: m.opacity, vc: m.vertexColors, node: !!m.colorNode, inst: h.instanceId ?? null, tris: h.object.geometry.index?.count };
      });
    },
    sky,
    hide: (type: string) =>
      train.group.traverse((o: any) => {
        if (o.isMesh && [o.material].flat().some((m: any) => m.type === type)) o.visible = false;
      }),
    materials: () => {
      const seen = new Map<string, number>();
      train.group.traverse((o: any) => {
        if (!o.isMesh || !o.layers.isEnabled(REAL)) return;
        for (const m of [o.material].flat()) {
          const k = `${m.type} ${m.name || "-"} metal=${(+m.metalness).toFixed(2)} rough=${(+m.roughness).toFixed(2)} node=${!!m.colorNode} t=${m.transparent}`;
          seen.set(k, (seen.get(k) ?? 0) + 1);
        }
      });
      return [...seen].map(([k, n]) => `${n}x ${k}`);
    },
  };
  session.own(() => {
    if ((globalThis as any).__ride?.renderer === renderer) delete (globalThis as any).__ride;
  });
}

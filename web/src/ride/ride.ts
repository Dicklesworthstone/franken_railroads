/**
 * One of the national twin's trains in 3D, where the twin says it is: on its railroad's real track, over the real
 * ground, under the sun of that place and hour, at the speed the kernel timed it at. Drawn with WebGPU (or WebGL 2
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
import type { Facts, Network, Route as TwinRoute } from "../national/data";
import type { Group, Week } from "../national/ops";
import { build as buildConsist, type CarModel } from "./consist";
import { Land } from "./land";
import { convertAll } from "./materials";
import { Route } from "./route";
import { Sky } from "./sky";
import { OVER, drawMaps } from "./skylight";
import { tileXY } from "./geo";
import { Heights, photoTile, tileCount } from "./tiles";
import { REACH, Track, formation, madeGround } from "./track";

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
  line: string;
  fleet?: string;
  kits?: string;
  /** Parts only this view shows, on top of `kits`: this train's road's engines, and the extra cars (kit_bake.mjs). */
  packs?: string[];
  source?: string;
  onClose: () => void;
}

type Mode = "chase" | "cab" | "lineside" | "above";
type Quality = "fast" | "high" | "ultra";

const MPH = 0.44704;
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
  const { host, group: g, net, facts } = input;
  host.innerHTML = `
<div class="rd" data-quality="high">
  <canvas class="rd-canvas" tabindex="0" aria-label="The train in 3D. Drag to look around, scroll or pinch to go nearer or further."></canvas>
  <div class="rd-top">
    <div class="rd-title"><span class="rd-road" style="--road: var(--r-${esc(g.road)})">${esc(g.road)}</span><strong data-r="title"></strong><span data-r="route"></span></div>
    <button class="rd-close" type="button" data-r="close" aria-label="Back to the map">Back to the map</button>
  </div>
  <aside class="rd-panel" data-r="panel" aria-live="off">
    <button class="rd-sum" type="button" data-r="sum" aria-expanded="false" aria-controls="rd-facts"><span data-r="brief"></span><span class="rd-more">Details</span></button>
    <div class="rd-facts" id="rd-facts" data-r="facts"></div>
  </aside>
  <div class="rd-bar">
    <div class="rd-seg" role="group" aria-label="Camera">
      <button type="button" data-cam="chase" aria-pressed="true">Chase</button>
      <button type="button" data-cam="cab" aria-pressed="false">Cab</button>
      <button type="button" data-cam="lineside" aria-pressed="false">Lineside</button>
      <button type="button" data-cam="above" aria-pressed="false">Above</button>
    </div>
    <label class="rd-along"><span>Along the train</span><input type="range" min="0" max="1000" value="0" data-r="along" aria-label="Which vehicle the camera follows"></label>
    <div class="rd-seg" role="group" aria-label="Time">
      <button type="button" data-pace="1" aria-pressed="true">1×</button>
      <button type="button" data-pace="10" aria-pressed="false">10×</button>
      <button type="button" data-pace="60" aria-pressed="false">60×</button>
    </div>
    <div class="rd-seg" role="group" aria-label="Picture quality">
      <button type="button" data-q="fast" aria-pressed="false">Fast</button>
      <button type="button" data-q="high" aria-pressed="true">High</button>
      <button type="button" data-q="ultra" aria-pressed="false">Ultra</button>
    </div>
  </div>
  <p class="rd-wait" data-r="wait">Fetching the track…</p>
</div>`;
  const $ = <E extends HTMLElement>(k: string) => host.querySelector<E>(`[data-r="${k}"]`)!;
  const canvas = host.querySelector<HTMLCanvasElement>(".rd-canvas")!;
  const wait = $("wait");
  const say = (s: string) => void (wait.textContent = s);
  let closed = false;
  const stops: (() => void)[] = [];
  const close = () => {
    if (closed) return;
    closed = true;
    for (const s of stops) s();
    host.innerHTML = "";
    input.onClose();
  };
  $("close").addEventListener("click", close);
  $("sum").addEventListener("click", () => {
    const open = $("sum").getAttribute("aria-expanded") !== "true";
    $("sum").setAttribute("aria-expanded", String(open));
    $("panel").dataset.open = open ? "1" : "";
  });
  const onKey = (e: KeyboardEvent) => e.key === "Escape" && close();
  addEventListener("keydown", onKey);
  stops.push(() => removeEventListener("keydown", onKey));

  /* ---------- What the twin knows, and the models ---------- */
  const packed = (url?: string) => (url ? fetch(url).then((r) => (r.ok ? r.arrayBuffer() : null), () => null) : Promise.resolve(null));
  const [line, fleet, ...packs] = await Promise.all([
    fetch(input.line).then((r) => r.json()),
    input.fleet ? fetch(input.fleet).then((r) => (r.ok ? r.json() : []), () => []) : Promise.resolve([]),
    packed(input.kits),
    ...(input.packs ?? []).map(packed),
  ]);
  if (closed) return { close };
  // The stage's parts, then this view's own: each pack answers for the parts it has and passes the rest on to the
  // one before. Cleared first, so a view opened again doesn't hold on to the packs of the last one.
  kitStore.get = kitStore.put = thinStore.get = null;
  for (const bytes of packs as (ArrayBuffer | null)[]) {
    if (!bytes || !input.source) continue;
    const before = { get: kitStore.get as any, put: kitStore.put as any, thin: thinStore.get };
    try {
      install(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer(), input.source);
    } catch (e) {
      console.warn("parts pack", e);
      continue;
    }
    if (!before.get) continue;
    const get = kitStore.get as any, put = kitStore.put as any, thin = thinStore.get!;
    kitStore.get = ((key: string) => get(key) ?? before.get(key)) as any;
    kitStore.put = ((key: string, root: T.Object3D) => (before.put(key, root), put(key, root))) as any;
    thinStore.get = (g, error) => thin(g, error) ?? before.thin?.(g, error);
  }
  const engine = line.engine;
  const models = new Map<string, CarModel>();
  for (const m of [...line.cars, ...fleet] as CarModel[]) if (!models.has(m.family)) models.set(m.family, m);
  const consist = buildConsist(g, input.trip, input.week, engine, models);
  const routeMiles = g.mm / 1_609_344;

  /* ---------- The line where the train is ---------- */
  const pace = g.pace; // mm per ms
  const headAt = (t: number) => Math.max(0, Math.min(g.mm, (t - input.start) * pace));
  const head0 = headAt(input.t);
  const behind = (consist.length + 2500) * 1000, ahead = 26_000_000;
  say("Fetching the track and the ground…");
  const heights = new Heights(14);
  const route = await Route.build(g, Math.max(0, head0 - behind), Math.min(g.mm, head0 + ahead), head0, net, input.tiles, heights, 900);
  if (closed) return { close };
  const tracksAt = (s: number) => Math.max(1, net.tracks[route.linkAt(s)] ?? 1);

  /* ---------- Renderer ---------- */
  say("Starting the renderer…");
  // The deferred buffers (colour, motion, normals, metal and roughness, albedo) need more than WebGPU's default 32
  // bytes a pixel; most GPUs allow more when asked.
  const adapter = await (navigator as any).gpu?.requestAdapter({ powerPreference: "high-performance" }).catch(() => null);
  const attachBytes = Math.min(64, adapter?.limits?.maxColorAttachmentBytesPerSample ?? 32);
  const renderer = new T.WebGPURenderer({
    canvas,
    antialias: false,
    powerPreference: "high-performance",
    requiredLimits: attachBytes > 32 ? { maxColorAttachmentBytesPerSample: attachBytes } : {},
  } as any);
  await renderer.init();
  // three puts an instanced mesh's matrices in a uniform buffer when they fit, under a name made from that mesh's
  // own node id, so each of the train's hundreds of instanced parts compiled a vertex shader of its own: some 1,100
  // pipelines, over ten seconds before the first frame. Read as instanced attributes, they share one per material.
  const caps = (renderer.backend as any).capabilities;
  if (typeof caps?.getUniformBufferLimit === "function") caps.getUniformBufferLimit = () => 0;
  if (closed) {
    renderer.dispose();
    return { close };
  }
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
  let quality: Quality = small || !gpu ? "fast" : "high";

  const sky = new Sky(scene, true);
  // More switches for checking the picture: ?rdfog=0 without the haze, ?rdenv=0 without the sky's light.
  const checks = new URLSearchParams(location.search);
  if (checks.get("rdfog") === "0") scene.fogNode = null;
  if (checks.get("rdenv") === "0") scene.environment = null;
  if (checks.get("rdshadow") === "0") renderer.shadowMap.enabled = false;
  const track = new Track(route, tracksAt, () => null);
  scene.add(track.group);
  const carve = (_x: number, _z: number, natural: number, s: number, d: number) => {
    const n = tracksAt(s), f = formation(n), centre = (-(n - 1) * 4.27) / 2, across = d - centre;
    if (Math.abs(across) > REACH) return null;
    const rail = route.at(s).y;
    const made = madeGround(across, rail, natural, f);
    // Under the ballast ribbon the ground sits just below it; beyond, the ground is the cut or the fill itself.
    if (Math.abs(across) <= f.shoulder + 0.25) return made - 0.7;
    return Math.abs(made - natural) > 0.02 ? made : null;
  };
  const land = new Land(route, carve);
  scene.add(land.group);

  /* ---------- The train ---------- */
  say("Building the train…");
  const geometry = axles.geometry(engine);
  const firstCar = consist.order.find((b) => b.model)?.model ?? line.cars[0];
  const train = new Train(route as any, { order: consist.order, model: firstCar, engine, centers: geometry.truck_centers_m, pitch: geometry.pitch_m }, true, small ? 26 : 40);
  convertAll(train.group);
  train.group.traverse((o: any) => {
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
  let pipeline: T.RenderPipeline | null = null;
  let warm: (() => Promise<void>) | null = null;
  const makePipeline = () => {
    pipeline?.dispose();
    const p = new T.RenderPipeline(renderer);
    const scenePass = pass(scene, camera);
    // Bytes a pixel: colour and motion 8 each (half floats), the rest 4 (aligned to 8 by WebGPU's count).
    const roomy = !gpu || attachBytes >= 40;
    const wants: Record<string, unknown> = quality === "fast" ? { output, velocity } : { output, velocity, normal: packNormalToRGB(normalView), metalrough: vec2(metalness, roughness) };
    if (quality === "ultra" && roomy) wants.diffuseColor = diffuseColor;
    scenePass.setMRT(mrt(wants as any));
    // Compiles the scene's shaders for this pass without stalling: made one by one as each first draws, the GPU
    // can be busy for ten seconds and more, with nothing on screen moving.
    warm = async () => {
      renderer.setRenderTarget((scenePass as any).renderTarget);
      renderer.setMRT((scenePass as any).getMRT());
      try {
        await renderer.compileAsync(scene, camera);
      } finally {
        renderer.setMRT(null);
        renderer.setRenderTarget(null);
      }
    };
    const color = scenePass.getTextureNode("output"), depth = scenePass.getTextureNode("depth"), vel = scenePass.getTextureNode("velocity");
    let lit: any = color;
    if (quality !== "fast") {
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
    host.querySelector<HTMLElement>(".rd")!.dataset.quality = quality;
  };
  makePipeline();

  /* ---------- Size ---------- */
  const resize = () => {
    const w = canvas.clientWidth || 800, h = canvas.clientHeight || 600;
    const most = quality === "ultra" ? 2 : quality === "high" ? 1.5 : 1;
    renderer.setPixelRatio(Math.min(devicePixelRatio, most));
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
  };
  const sized = new ResizeObserver(resize);
  sized.observe(canvas);
  stops.push(() => sized.disconnect());
  resize();

  /* ---------- Clock ---------- */
  const zoneOf = (s: number) => facts.zones[facts.zone[route.linkAt(s)]!] ?? "";
  const weekStart = Date.parse(`${input.weekOf}T00:00:00Z`);
  let twin = input.t, speedUp = 1;
  const local = (t: number) => weekStart + t;
  // Switches for checking the picture: ?rdhour=13 puts the sun where it is at 1 p.m. that day (the train stays
  // where the twin has it), ?rdpost=0 draws without the post-processing.
  const dev = new URLSearchParams(location.search);
  const hour = dev.has("rdhour") ? Number(dev.get("rdhour")) : NaN;
  const noPost = dev.get("rdpost") === "0";
  const skyTime = (t: number) => (Number.isFinite(hour) ? local(t) - (local(t) % 86_400_000) + hour * 3_600_000 : local(t));

  /* ---------- Camera ---------- */
  let mode: Mode = "chase";
  let focus = 0; // vehicle the camera follows
  const look = { yaw: 2.4, pitch: 0.18, far: 34, yawTo: 2.4, pitchTo: 0.18, farTo: 34 };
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
  });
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
  });
  const up = (e: PointerEvent) => {
    pointers.delete(e.pointerId);
    if (pointers.size < 2) pinch = null;
  };
  canvas.addEventListener("pointerup", up);
  canvas.addEventListener("pointercancel", up);
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      look.farTo = Math.max(4, Math.min(4000, look.farTo * Math.exp(e.deltaY * (e.deltaMode ? 0.05 : 0.0012))));
    },
    { passive: false },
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
  });
  const setMode = (m: Mode) => {
    mode = m;
    camera.near = m === "cab" ? 0.2 : 0.8;
    camera.updateProjectionMatrix();
    lineside = null;
    host.querySelectorAll<HTMLButtonElement>("[data-cam]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.cam === m)));
    if (m === "chase") Object.assign(look, { yawTo: 2.4, pitchTo: 0.18, farTo: 34 });
    if (m === "above") Object.assign(look, { pitchTo: 1.2, farTo: 420 });
    if (m === "cab") Object.assign(look, { yaw: 0, yawTo: 0, pitch: -0.04, pitchTo: -0.04 });
  };
  host.querySelectorAll<HTMLButtonElement>("[data-cam]").forEach((b) => b.addEventListener("click", () => setMode(b.dataset.cam as Mode)));
  const along = $<HTMLInputElement>("along");
  along.addEventListener("input", () => (focus = Math.round((Number(along.value) / 1000) * (consist.order.length - 1))));
  host.querySelectorAll<HTMLButtonElement>("[data-pace]").forEach((b) =>
    b.addEventListener("click", () => {
      speedUp = Number(b.dataset.pace);
      host.querySelectorAll<HTMLButtonElement>("[data-pace]").forEach((o) => o.setAttribute("aria-pressed", String(o === b)));
    }),
  );
  host.querySelectorAll<HTMLButtonElement>("[data-q]").forEach((b) =>
    b.addEventListener("click", () => {
      quality = b.dataset.q as Quality;
      host.querySelectorAll<HTMLButtonElement>("[data-q]").forEach((o) => o.setAttribute("aria-pressed", String(o === b)));
      resize();
      makePipeline();
    }),
  );

  /* ---------- The panel ---------- */
  const kindName = g.kind === "Manifest" ? "manifest (mixed freight)" : g.kind.toLowerCase();
  $("title").textContent = `${kindName} train`;
  $("route").textContent = `${g.route.from} to ${g.route.to}`;
  const famName: Record<string, string> = { tank: "tank cars", "covered hopper": "covered hoppers", "open hopper": "open hoppers", boxcar: "boxcars", gondola: "gondolas", "well car": "double-stack well cars", autorack: "autoracks" };
  const consistRows = [...consist.families].sort((a, b) => b[1] - a[1]).map(([f, n]) => `${fixed(n)} ${famName[f] ?? f}`).join(", ");
  let lastPanel = 0;
  const panel = (s: number, t: number) => {
    const link = route.linkAt(s), zone = zoneOf(s), { ms, summer } = utc(local(t), zone);
    const title = (s: string) => s.toLowerCase().replace(/\b[a-z]/g, (c) => c.toUpperCase());
    const sub = title(facts.subs[facts.sub[link]!] || ""), state = facts.states[facts.state[link]!] || "";
    const [lon, lat] = route.lonLat(route.at(s).x, route.at(s).z);
    const clock = new Date(local(t));
    const hhmm = `${String(clock.getUTCHours()).padStart(2, "0")}:${String(clock.getUTCMinutes()).padStart(2, "0")}`;
    const date = clock.toLocaleDateString("en-US", { timeZone: "UTC", weekday: "short", month: "short", day: "numeric", year: "numeric" });
    const mm = headAt(t), left = (g.mm - mm) / 1_609_344;
    const grade = route.grade(s) * 100, bank = (Math.sin(Math.abs(route.roll(s))) * 1.5) / 0.0254;
    const owner = net.owners[net.owner[link]!] || "Not given";
    const rows: [string, string][] = [
      ["Speed", `${fixed(g.milliMph / 1000, 1)} mph <small>the week's reported average for ${g.kind.toLowerCase()} trains, timed by the kernel</small>`],
      ["Where", `${sub ? `${esc(sub)} subdivision, ` : ""}${esc(state)} <small>${lat.toFixed(4)}° N, ${Math.abs(lon).toFixed(4)}° W · ${fixed((route.at(s).y + route.origin.height) * 3.28084)} ft above sea level</small>`],
      ["Track", `${tracksAt(s)} main track${tracksAt(s) > 1 ? "s" : ""}, owned by ${esc(owner)} · grade ${grade >= 0 ? "+" : "−"}${Math.abs(grade).toFixed(2)}%${bank > 0.2 ? ` · banked ${bank.toFixed(1)} in` : ""}`],
      ["Local time", `${date}, ${hhmm} ${ZONE_NAME[zone] ?? ""}${zone ? (summer ? " daylight" : " standard") : ""} time <small>sun ${sky.elevation >= 0 ? `${sky.elevation.toFixed(0)}° up` : `${(-sky.elevation).toFixed(0)}° below the horizon`}, ${compass(sky.azimuth)}</small>`],
      ["Trip", `${fixed(mm / 1_609_344, 1)} of ${fixed(routeMiles, 0)} miles · ${fixed(left, 0)} to go${g.transit ? ` · ${hours((g.transit - (t - input.start)) / 3_600_000)} left` : ""}`],
      ["Engines", `${consist.engines} × GE ET44AC, ${fixed(consist.horsepower)} hp${consist.pushers ? `, ${consist.pushers} pushing at the rear` : ""} <small>assumed from the kind's usual horsepower per ton</small>`],
      ["Cars", `${fixed(g.cars)}: ${consistRows} <small>${fixed(consist.tons)} tons · ${fixed(consist.length * 3.28084)} ft long</small>`],
    ];
    // On a phone only this line shows until Details is pressed, so the facts don't cover the train.
    $("brief").textContent = `${fixed(g.milliMph / 1000, 1)} mph · ${sub ? `${sub} Sub, ` : ""}${state} · ${hhmm}`;
    $("facts").innerHTML = `<dl>${rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl><p class="rd-note">Track shapes and counts from the federal North American Rail Network file; ground from USGS 3DEP elevations and USGS aerial photos; sun and moon computed for this place and time. Engines, car types and markings are assumed.</p>`;
    return ms;
  };
  const compass = (az: number) => ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"][Math.round(az / 45) % 8];
  const hours = (h: number) => (h < 0 ? "arrived" : h < 1 ? `${Math.round(h * 60)} min` : `${Math.floor(h)} h ${Math.round((h % 1) * 60)} min`);

  /* ---------- Each frame ---------- */
  const pose = {
    slack: 0,
    front: (slot: number) => sHead - consist.order[slot]!.offset,
    spin: () => null,
    roll: () => null,
    stroke: () => 0,
  };
  let sHead = route.station(head0);
  // The ground's average colour round the train, from the aerial photo's tile at zoom 11 (about 15 km across), for
  // the light it throws back up into the shade. Read on a canvas kept on the CPU: reading back one on the GPU
  // waits behind everything the GPU is busy with, which while the scene's shaders compile is many seconds.
  void (async () => {
    const at = route.at(sHead), [lon, lat] = route.lonLat(at.x, at.z), [x, y] = tileXY(lon, lat, 11);
    const tile = await photoTile(11, Math.floor(x), Math.floor(y), 0).catch(() => null);
    if (!tile) return;
    const c = new OffscreenCanvas(32, 32), g2 = c.getContext("2d", { willReadFrequently: true })!;
    g2.drawImage(tile, 0, 0, 32, 32);
    const d = g2.getImageData(0, 0, 32, 32).data;
    let r = 0, g = 0, b = 0, n = 0;
    for (let i = 0; i < d.length; i += 4) if (d[i + 3]) (r += d[i]!), (g += d[i + 1]!), (b += d[i + 2]!), n++;
    if (n) sky.setGround(new T.Color().setRGB(r / n / 255, g / n / 255, b / n / 255, T.SRGBColorSpace));
  })();
  let last = performance.now(), frames = 0, utcNow = 0, lastSky = -1e12;
  wait.hidden = false;
  say("Laying the track…");
  const opened = performance.now();
  const lead = new T.Vector3(), leadDir = new T.Vector3();
  /** The ground under a point as the eye would meet it: the true ground or, where a coarser patch is drawn for
   * now, that patch, whichever is higher, so the camera never ends up under the land. */
  const floor = (x: number, z: number) => {
    const a = route.groundAt(x, z), b = land.heightAt(x, z);
    return Number.isFinite(b) ? (Number.isFinite(a) ? Math.max(a, b) : b) : a;
  };
  const frame = () => {
    if (closed) return;
    const now = performance.now(), dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    if (!document.hidden) twin += dt * 1000 * speedUp;
    sHead = route.station(headAt(twin));
    train.pose(pose as any);
    // The camera's subject.
    const slot = Math.min(consist.order.length - 1, focus), body = train.bodies[slot];
    target.copy(body.position);
    target.y += 2.4;
    lead.copy(train.bodies[0].position);
    route.heading(sHead, leadDir);
    const k = 1 - Math.exp(-dt * 7);
    look.yaw += (look.yawTo - look.yaw) * k;
    look.pitch += (look.pitchTo - look.pitch) * k;
    look.far += (look.farTo - look.far) * k;
    const heading = Math.atan2(-leadDir.z, leadDir.x);
    if (mode === "cab") {
      // The engineer's eye: right-hand seat (+Z), a metre behind the windshield, level with the side windows
      // (locomotive.js builds the cab from 5.98 to 8.62 m ahead of the middle, windows 3.7 to 4.4 m up).
      const lead0 = train.bodies[0];
      eye.set(7.55, 4.08, 0.78).applyQuaternion(lead0.quaternion).add(lead0.position);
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
      const near = train.bodies.reduce((best: any, b: any) => (b.position.distanceToSquared(eye) < best.position.distanceToSquared(eye) ? b : best), train.bodies[0]);
      aim.lerp(tmp.copy(near.position).setY(near.position.y + 2.2), 1 - Math.exp(-dt * 3));
      camera.lookAt(aim);
    } else {
      const yaw = heading + look.yaw;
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
    sky.follow(camera, renderer, target);
    drawMaps(renderer, scene, target, frames);
    // The lead engine's headlight, on in darkness.
    const lead0 = train.bodies[0];
    headlight.position.set(engine.pulling_m / 2 + 0.2, 3.4, 0).applyQuaternion(lead0.quaternion).add(lead0.position);
    headlight.target.position.copy(leadDir).multiplyScalar(300).add(headlight.position).setY(headlight.position.y - 8);
    headlight.intensity = 60000 * Math.max(sky.night, 0.02);
    track.update(sHead, small ? 1600 : 2400, small ? 2400 : 3600);
    land.update(camera.position);
    const pixel = (2 * Math.tan((camera.fov * Math.PI) / 360)) / renderer.domElement.height;
    train.show(camera, pixel);
    if (noPost) renderer.render(scene, camera);
    else pipeline!.render();
    frames++;
    // The picture is shown once the finest ground round the camera is in (or after 15 s whatever happens), so it
    // doesn't open on the coarse patches that stand in while the fine ones load.
    if (!wait.hidden) {
      const left = land.pendingNear;
      if ((frames > 3 && left === 0) || now - opened > 15_000) wait.hidden = true;
      else if (frames % 15 === 0) say(left && Number.isFinite(left) ? `Fetching the ground: ${left} patch${left === 1 ? "" : "es"} to go` : "Laying the track…");
    }
    if (now - lastPanel > 500) {
      lastPanel = now;
      panel(sHead, twin);
    }
  };
  say("Getting the picture ready…");
  const t0 = performance.now();
  const compiled = (noPost || !warm ? renderer.compileAsync(scene, camera) : warm()).catch((e) => console.warn("3D view: shaders compiled as drawn,", e));
  // Never held up longer than this: what is left compiles as it is drawn.
  await Promise.race([compiled, new Promise((r) => setTimeout(r, 20_000))]);
  console.info(`3D view: shaders ready in ${Math.round(performance.now() - t0)} ms`);
  renderer.setAnimationLoop(frame);
  // For checking the page on a local server: how the tiles are coming in, what the camera sees.
  if (/^(localhost|127\.0\.0\.1|\[::1\])$/.test(location.hostname)) (globalThis as any).__ride = {
    tiles: tileCount,
    renderer,
    scene,
    state: () => ({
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
  stops.push(() => {
    renderer.setAnimationLoop(null);
    pipeline?.dispose();
    renderer.dispose();
  });
  canvas.focus({ preventScroll: true });
  void utcNow;
  return { close };
}

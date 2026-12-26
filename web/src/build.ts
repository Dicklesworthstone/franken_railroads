/**
 * Builds the site into out/. Files are written over the last build and never deleted, so an old
 * content-hashed script may linger in out/; the pages only refer to the current ones.
 */
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { checkInputs, fingerprint } from "../scripts/proof-recording";
import { comparisons, recordingBytes } from "./facts";
import { chapters } from "./chapters";
import { home, homeNav, searchRows } from "./home";
import { national } from "./national";
import { weeklyHeaders } from "./national/data";
import { networkPath, trainPath, trainViews, viewerNavigation } from "./portal";
import { origin, shareTags, shell, type Share } from "./layout";
import { icon } from "./parts";
import { three, threeGPU } from "./three";
import { modelCode, rideStamp } from "../scripts/ride_models";

const root = resolve(import.meta.dir, "..");
const out = resolve(root, process.env.OUT_DIR ?? "out");
const emit = (path: string, data: string | Uint8Array) => {
  const dest = join(out, path);
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, data);
};
const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);

/* ---------- The 3D simulator ---------- */
// Use the verified standalone page and the stage extracted from that same edition.
// The copy in data/ is ignored by Git. See web/README.md for the upgrade procedure.
const SIMULATOR = process.env.SIMULATOR ?? join(root, "data/simulator.html");
const SIMULATOR_SHA256 = "8bba5cce78e6cb285e9bbf8eda532975bbc03f8d7f27acb786a030e5fd73b4a5";
if (!existsSync(SIMULATOR)) throw Error(`The simulator isn't at ${SIMULATOR}. Set SIMULATOR to its path.`);
const simulator = readFileSync(SIMULATOR);
const digest = new Bun.CryptoHasher("sha256").update(simulator).digest("hex");
if (digest !== SIMULATOR_SHA256) throw Error(`The simulator changed: ${digest}. Check the new edition, then update the digest.`);
const line = readFileSync(join(root, "data/stage/line.json"));
const atEdition = simulator.indexOf('<span id="edition"');
const edition = simulator.toString("utf8", atEdition, atEdition + 144).match(/data-build="[0-9a-f]{64}">(BDX-\d{4})<\/span>/)?.[1];
if (atEdition < 0 || !edition || JSON.parse(line.toString()).edition !== edition)
  throw Error("The stage and simulator editions differ. Extract the stage from the pinned standalone page.");
const views = [...simulator.toString().matchAll(/location\.hash\s*===\s*"(#[a-z]+)"/g)].map(m => m[1]!);
if (views.length !== trainViews.length || !trainViews.every(hash => views.includes(hash)))
  throw Error(`Update the saved train links for ${edition}. Found ${views.join(", ")}.`);

/* ---------- Styles and scripts ---------- */
const homeCss = ["home.css", "live.css", "twin.css"].map((f) => readFileSync(join(root, "static", f), "utf8")).join("\n");
const homePath = `/assets/home.${hash(homeCss)}.css`;
emit(homePath, homeCss);
const versions = new Map<string, string>();
const version = (file: string) => {
  if (!versions.has(file)) versions.set(file, `${file}?v=${hash(readFileSync(join(root, "static", file)))}`);
  return versions.get(file)!;
};
const sizes: string[] = [];
const weigh = (path: string, data: string | Uint8Array) =>
  sizes.push(`${path} ${(Bun.gzipSync(typeof data === "string" ? new TextEncoder().encode(data) : new Uint8Array(data)).length / 1024).toFixed(1)} KB`);
/** Writes a file under a name with its hash in it, and returns the address. */
const asset = (name: string, data: string | Uint8Array) => {
  const path = `/assets/${name.replace(/(\.\w+)$/, `.${hash(data)}$1`)}`;
  emit(path, data);
  weigh(path, data);
  return path;
};
// The engine is the repository's own commands, compiled by engine/build.sh. The engine, the rail map
// and the documented scenarios are fetched only when a figure asks for them.
const wasmBytes = readFileSync(join(root, "engine/dist/frr.wasm"));
await checkInputs(comparisons, wasmBytes);
const wasmSha = fingerprint(wasmBytes).sha256;
const runsSha = fingerprint(recordingBytes).sha256;
const pins = {
  __WASM_SHA__: JSON.stringify(wasmSha),
  __WASM_SIZE__: String(wasmBytes.length),
  __RUNS_SHA__: JSON.stringify(runsSha),
  __PROOF_PAIR__: JSON.stringify(wasmSha + "/" + runsSha),
};
const wasm = asset("frr.wasm", wasmBytes);
const rails = asset("rails.json", readFileSync(join(root, "media/rails.json")));
const runs = asset("runs.json", recordingBytes);
async function bundled(entry: string, define: Record<string, string> = {}, plugins = [three]) {
  const bundle = await Bun.build({
    entrypoints: [join(root, entry)],
    target: "browser",
    format: "esm",
    splitting: true,
    minify: process.env.MINIFY !== "0",
    define,
    plugins,
    naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
  });
  if (!bundle.success) throw new AggregateError(bundle.logs, `${entry} did not bundle`);
  let start = "";
  for (const file of bundle.outputs) {
    const path = `/assets/${file.path.replace(/^\.?\//, "")}`;
    if (file.kind === "entry-point") start = path;
    const bytes = new Uint8Array(await file.arrayBuffer());
    weigh(path, bytes);
    emit(path, bytes);
  }
  return start;
}
const worker = await bundled("src/client/worker.ts", pins);
/* The 3D stage: the line and its cars in one file, and the ground in tiles fetched as the train nears them. */
const pack = readFileSync(join(root, "data/stage/ground.bin"));
const ground = `/assets/ground-${hash(pack)}`;
const index = pack.readUInt32LE(0);
const tileList = JSON.parse(pack.subarray(4, 4 + index).toString()) as [key: string, bytes: number][];
let at = 4 + index;
for (const [key, bytes] of tileList) {
  emit(`${ground}/${key.replace(",", "_")}.bin`, pack.subarray(at, at + bytes));
  at += bytes;
}
if (at !== pack.length) throw Error("data/stage/ground.bin doesn't match its own index. Run scripts/stage_data.ts again.");
/*
 * The train's parts cast ahead of time by scripts/kit_bake.mjs (src/stage/kits.ts). They stand only for the code
 * they were cast from: the train's modules, every simulator module they reach, and three.js. When that code
 * changes the old file is left out, the page casts the parts itself, and the build says to cast them again.
 */
/** The file's URL if it was cast from this code, or "" with a warning. */
const castHere = (name: string) => {
  const packed = readFileSync(join(root, "data/stage", name));
  const source = /^\{"source":"([0-9a-f]+)"/.exec(new TextDecoder().decode(Bun.gunzipSync(packed).subarray(12, 80)))?.[1];
  if (source === modelCode) return asset(name, packed);
  console.warn(`data/stage/${name} was cast from other model code (${source} ≠ ${modelCode}); the page will cast its parts. Run scripts/kit_bake.mjs.`);
  return "";
};
let kits = "";
if (existsSync(join(root, "data/stage/kits.bin.gz"))) kits = castHere("kits.bin.gz");
else console.warn("data/stage/kits.bin.gz is missing; the page will cast its parts. Run scripts/kit_bake.mjs.");
/** What only the simulator's 3D view shows: each railroad's engines (kits-<road>.bin.gz) and the extra cars (kits-fleet). */
const packs: Record<string, string> = {};
for (const name of readdirSync(join(root, "data/stage")).filter((f) => /^kits-[A-Za-z]+\.bin\.gz$/.test(f)).sort()) {
  const url = castHere(name);
  if (url) packs[name.slice(5, -7)] = url;
}
const stage = {
  line: asset("line.json", line),
  ground,
  worker: await bundled("src/stage/worker.ts"),
  tiles: tileList.map(([key]) => key).join(" "),
  kits,
  source: modelCode,
};
const client = await bundled("src/client/home.ts", {
  ...pins,
  __WASM__: JSON.stringify(wasm),
  __WORKER__: JSON.stringify(worker),
  __RAILS__: JSON.stringify(rails),
  __RUNS__: JSON.stringify(runs),
  __STAGE__: JSON.stringify(stage),
});
/*
 * The national twin: the federal network and the railroads' weekly reports, cut by scripts/national_data.py and
 * scripts/national_routes.py. The tiles of full shapes go in one folder named for all of them.
 */
const nationalDir = join(root, "data/national");
const tileNames = readdirSync(join(nationalDir, "tiles")).filter((f) => f.endsWith(".bin.gz")).sort();
const tileBytes = tileNames.map((f) => readFileSync(join(nationalDir, "tiles", f)));
const tileDir = `/assets/national-${hash(Buffer.concat(tileBytes))}`;
tileNames.forEach((f, i) => emit(`${tileDir}/${f}`, tileBytes[i]!));
const nationalFile = (name: string) => asset(name, readFileSync(join(nationalDir, name)));
const sha = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
// The map, the route coordinates and the pixels they address are one edition.
// Only a compact lookup travels with the app. The full source record is linked
// from the map and from the ride, and the individual grids are fetched on demand.
function reliefAssets() {
  const dir = join(nationalDir, "relief"), index = readFileSync(join(dir, "sources.json"));
  const { format, width, routes_sha256, shapes_sha256, stops, overview, sources } = JSON.parse(index.toString());
  if (format !== "FRRDEM1" || width !== 512 || routes_sha256 !== sha(readFileSync(join(nationalDir, "routes.json"))) ||
      tileNames.length !== Object.keys(shapes_sha256).length || tileNames.some((f, i) => sha(tileBytes[i]!) !== shapes_sha256[f]))
    throw Error("Relief belongs to another route or shape edition. Check scripts/terrain_inventory.py.");
  const base = `/assets/relief-${hash(index)}`;
  const tiles: Record<string, string> = {};
  for (const [source, row] of Object.entries(sources) as [string, any][]) {
    if (row.status === 404 && !row.file) continue;
    const { file, tile_sha256 } = row;
    if (!/^(dem-(8|12|13)-\d+-\d+\.bin\.gz|aerial-(13|15)-\d+-\d+\.jpg)$/.test(file) ||
        source.replace(/\.tif$/, ".bin.gz") !== file || row.status !== 200 || tiles[file])
      throw Error(`Invalid relief entry ${source}`);
    const bytes = readFileSync(join(dir, file));
    if (sha(bytes) !== tile_sha256 || bytes.length !== row.size) throw Error(`Relief tile changed: ${file}`);
    tiles[file] = tile_sha256;
    emit(`${base}/${file}`, bytes);
  }
  const hills = readFileSync(join(dir, "hills.png"));
  if (overview.file !== "hills.png" || overview.sha256 !== sha(hills)) throw Error("Relief map changed");
  emit(`${base}/hills.png`, hills);
  emit(`${base}/sources.json`, index);
  return { base, tiles, stops, overview };
}
function rollingStock() {
  const dir = join(root, "data/ride");
  const { version, files } = JSON.parse(readFileSync(join(dir, "models.json"), "utf8"));
  if (version !== rideStamp()) {
    console.warn("Ride models changed. Casting on demand until scripts/ride_models.ts is run again.");
    return {};
  }
  const result: Record<string, { url: string; sha256: string }> = {};
  for (const [id, part] of Object.entries(files) as [string, any][]) {
    if (!/^[A-Za-z-]+\.bin\.gz$/.test(part.file)) throw Error(`Invalid rolling stock file for ${id}`);
    const bytes = readFileSync(join(dir, part.file));
    if (sha(bytes) !== part.sha256) throw Error(`Ride geometry changed: ${part.file}`);
    result[id] = { url: asset(`ride-${part.file}`, bytes), sha256: part.sha256 };
  }
  return result;
}
const nationalCss = readFileSync(join(root, "static", "national.css"), "utf8");
const nationalCssPath = `/assets/national.${hash(nationalCss)}.css`;
emit(nationalCssPath, nationalCss);
const serviceBytes = readFileSync(join(nationalDir, "service.json"));
const nationalData = {
  relief: reliefAssets(),
  stock: rollingStock(),
  lines: nationalFile("lines.bin.gz"),
  facts: nationalFile("facts.bin.gz"),
  routes: nationalFile("routes.json"),
  terminals: nationalFile("terminals.json"),
  service: asset("service.json", serviceBytes),
  headers: weeklyHeaders(JSON.parse(serviceBytes.toString("utf8"))),
  tiles: tileDir,
  // The 3D view of one train: the stage's engine and cars, the extra cars, and the cast parts if they are current.
  line: stage.line,
  // These two short records also enter rideStamp. A train's equipment
  // shouldn't depend on the outcome of a separate request while boarding.
  fleet: JSON.parse(readFileSync(join(nationalDir, "fleet.json"), "utf8")),
  kits: stage.kits,
  packs,
  source: stage.source,
};
const nationalClient = await bundled(
  "src/national/app.ts",
  {
    ...pins,
    __WASM__: JSON.stringify(wasm),
    __WORKER__: JSON.stringify(worker),
    __NATIONAL__: JSON.stringify(nationalData),
  },
  [threeGPU],
);

/* ---------- Pages ---------- */
/** A file in media/ with its hash in the address, so a new picture is fetched again. */
const media = (name: string) => {
  const file = join(root, "media", name);
  return existsSync(file) ? `/media/${name}?v=${hash(readFileSync(file))}` : `/media/${name}`;
};
/** Each picture is made by scripts/share.ts at 1200 by 630, and again at 1200 by 600 for X. */
const card = (name: string, alt: string): Share => ({ src: media(`share-${name}.jpg`), wide: media(`share-${name}-wide.jpg`), alt });
const share = card("home", "A red freight locomotive at sunset beside the words: Every train, crew and dollar on one clock.");
const styles = `<link rel="stylesheet" href="${homePath}">`;
emit(
  "index.html",
  shell({
    path: "/",
    title: "FrankenRailroads · Every train, crew and dollar on one clock",
    body: home(),
    nav: homeNav,
    search: searchRows,
    share,
    version,
    head: `${styles}<link rel="modulepreload" href="${client}"><script type="module" src="${client}" onerror="document.documentElement.classList.remove('js')"></script>`,
  }),
);
const notice = (heading: string, text: string, href: string, link: string) =>
  `<section class="missing"><div class="wrap"><h1 class="d2">${heading}</h1><p class="lede">${text}</p><div class="cta"><a class="btn go" href="${href}">${link}${icon("right")}</a><a class="btn" href="/simulator/">Open the national twin</a></div></div></section>`;
emit(
  "404.html",
  shell({
    path: "/404/",
    title: "Page not found",
    nav: homeNav,
    share,
    version,
    solid: true,
    head: styles,
    body: notice('No track <em class="g">at this address.</em>', "The page may have moved, or the link may have a typo in it.", "/", "Go to the home page"),
  }),
);
// A chapter's own address carries its own picture and title, then opens the home page at that chapter.
// Chapters of earlier editions are now part of others, so their addresses open those.
const named = (id: string) => chapters.find(([c]) => c.id === id)![0];
for (const [at, c] of [...chapters.map(([c]) => [c.id, c] as const), ["evidence", named("proof")] as const, ["kernel", named("proof")] as const, ["physics", named("twin")] as const]) {
  const words = c.title.replaceAll("*", "");
  emit(
    `${at}/index.html`,
    shell({
      path: `/${c.id}/`,
      title: words,
      description: c.card.line,
      nav: homeNav,
      share: card(c.id, `${words} ${c.card.line}`),
      version,
      solid: true,
      head: `${styles}<script>location.replace("/#${c.id}")</script>`,
      body: notice(words, c.card.line, `/#${c.id}`, "Read this chapter"),
    }),
  );
}
emit(
  "simulator/index.html",
  shell({
    path: networkPath,
    title: "National freight rail twin",
    description: "Every US freight rail line from the federal network file, and trains that follow the six largest railroads' weekly reports to the Surface Transportation Board, each trip run by the FrankenRailroads kernel in your browser.",
    nav: homeNav,
    share: card("network", "US freight rail lines coloured by railroad on the national map."),
    version,
    solid: true,
    head: `<link rel="stylesheet" href="${nationalCssPath}"><link rel="modulepreload" href="${nationalClient}"><script type="module" src="${nationalClient}"></script>`,
    body: national(),
  }),
);
// The one-train 3D simulator, as pinned, with its own share tags.
const tags = `<link rel="canonical" href="${origin + trainPath}">` + shareTags({
  title: "FrankenRailroads 3D train simulator",
  description: "Couplers, air brakes, gears and springs, solved every quarter millisecond in your browser. Change an assumption and compare the runs.",
  path: trainPath,
  share: card("train", "A locomotive truck cut open in the FrankenRailroads 3D simulator, with solver readings beside it."),
}) + viewerNavigation;
const after = simulator.indexOf("</title>") + "</title>".length;
if (after < 8 || simulator.indexOf("og:image") >= 0) throw Error("The simulator's head changed; check where its share tags go.");
emit("simulator/train/index.html", Buffer.concat([simulator.subarray(0, after), Buffer.from(tags), simulator.subarray(after)]));

/* ---------- Files ---------- */
cpSync(join(root, "static"), out, { recursive: true, filter: (from) => !/(?:home|live|twin|national)\.css$/.test(from) });
// Pictures from earlier versions of the site may still be in media/, but no page uses them.
const retired = /\/(?:network(?:-\d+)?\.webp|share(?:-(?:evidence|kernel|physics))?(?:-wide)?\.jpg|(?:sim|thumb)-\w+\.webp|cut-(?:geared|separation|slide)\.webp|cut-\w+\.mp4|rails\.json)$/;
cpSync(join(root, "media"), join(out, "media"), { recursive: true, filter: (from) => !retired.test(from) });
emit(
  "sitemap.xml",
  `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${["/", "/simulator/", "/simulator/train/"].map((p) => `<url><loc>${origin}${p}</loc></url>`).join("")}</urlset>`,
);
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
emit(
  "_headers",
  `/*
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
/assets/*
  Cache-Control: public, max-age=31536000, immutable
/fonts/*
  Cache-Control: public, max-age=31536000, immutable
/media/*
  Cache-Control: public, max-age=86400
`,
);
console.log(`Built ${out}\n${sizes.join("\n")}`);

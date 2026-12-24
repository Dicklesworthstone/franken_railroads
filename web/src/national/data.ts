/** Reads the national twin's files: the federal network (scripts/national_data.py) and the routes between terminals. */

export interface Packed {
  head: Record<string, any>;
  arrays: Record<string, Int32Array | Uint32Array | Uint16Array | Int16Array | Uint8Array | Float32Array>;
}

const TYPES: Record<string, any> = { I: Uint32Array, i: Int32Array, H: Uint16Array, h: Int16Array, B: Uint8Array, f: Float32Array };

// Width and delta stride in the FRRNET2 writer. A changed stride can
// decode the right byte count but connect entirely different nodes.
const encoding: Record<string, string> = {
  owner: "H0", net: "B0", tracks: "B0", rights: "H0",
  a: "i1", b: "i1", istart: "i1", inner: "i2", nodes: "i2",
  arc: "i1", nodeid: "i1", miles: "I0", flags: "B0", sub: "H0", yard: "H0", zone: "B0", state: "B0",
  links: "i1", starts: "i1", points: "i2",
};

/** Fetches a gzipped FRRNET2 file and undoes its packing: byte planes, then differences. */
export async function unpack(url: string, signal?: AbortSignal): Promise<Packed> {
  const response = await fetch(url, { signal });
  if (!response.ok || !response.body) throw Error(`${url} didn't download (${response.status}).`);
  const raw = new Uint8Array(await new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  if (raw.length < 12 || new TextDecoder().decode(raw.subarray(0, 8)) !== "FRRNET2\0")
    throw Error("Invalid network file signature.");
  const n = new DataView(raw.buffer).getUint32(8, true);
  if (n > raw.length - 12 || n % 4) throw Error("Invalid network header length.");
  const head = JSON.parse(new TextDecoder().decode(raw.subarray(12, 12 + n)));
  const base = 12 + n;
  const arrays: Packed["arrays"] = Object.create(null);
  // subarray truncates silently. Check the packer's offsets and counts
  // before allocating, or a missing byte plane turns into reported zeroes.
  let offset = 0;
  for (const [name, [at, count, fmt, delta]] of Object.entries(head.arrays as Record<string, [number, number, string, number]>)) {
    if (at !== offset || !Number.isSafeInteger(count) || count < 0 ||
        typeof fmt !== "string" || !Object.hasOwn(TYPES, fmt) || ![0, 1, 2].includes(delta) ||
        (Object.hasOwn(encoding, name) && encoding[name] !== fmt + delta))
      throw Error(`Invalid network array ${name}.`);
    const Type = TYPES[fmt]!;
    const width = Type.BYTES_PER_ELEMENT as number;
    offset += 4 * Math.ceil(count * width / 4);
    if (offset > raw.length - base) throw Error(`Incomplete network array ${name}.`);
    const planes = raw.subarray(base + at, base + at + count * width);
    const bytes = new Uint8Array(count * width);
    for (let k = 0; k < width; k++) {
      const plane = planes.subarray(k * count, (k + 1) * count);
      for (let i = 0; i < count; i++) bytes[i * width + k] = plane[i]!;
    }
    const values = new Type(bytes.buffer);
    for (let i = delta; delta && i < count; i++) values[i] += values[i - delta];
    arrays[name] = values;
  }
  if (!offset || base + offset !== raw.length) throw Error("Invalid network payload length.");
  return { head, arrays };
}

export interface Network {
  links: number;
  nodes: number;
  unit: number;
  tile: number;
  tiles: [number, number][];
  roads: string[];
  nets: string;
  owners: string[];
  /** The box of the lower 48, in metres: x0, y0, x1, y1. */
  lower48: [number, number, number, number];
  /** Each link's two nodes, numbered in the order the links first reach them. */
  a: Uint32Array;
  b: Uint32Array;
  owner: Uint16Array;
  net: Uint8Array;
  tracks: Uint8Array;
  /** One bit per road in `roads`: listed on the link as owner or tenant. */
  rights: Uint16Array;
  /** Each link's bends, thinned to within 60 m: `inner` from istart[i] to istart[i + 1]. */
  istart: Uint32Array;
  inner: Int32Array;
  /** Node positions, x then y, in `unit` metres on the twin's equal-area map. */
  xy: Int32Array;
}

export async function network(url: string, signal?: AbortSignal): Promise<Network> {
  const { head, arrays } = await unpack(url, signal);
  const starts = arrays.istart;
  if (![head.links,head.nodes,head.unit,head.tile].every(v => Number.isSafeInteger(v) && v > 0) ||
      !Array.isArray(head.tiles) || !head.tiles.every((p: unknown) =>
        Array.isArray(p) && p.length === 2 && p.every(Number.isSafeInteger)) ||
      !Array.isArray(head.lower48) || head.lower48.length !== 4 || !head.lower48.every(Number.isFinite) ||
      head.lower48[0] >= head.lower48[2] || head.lower48[1] >= head.lower48[3] ||
      !Array.isArray(head.roads) || !Array.isArray(head.owners) || typeof head.nets !== "string" ||
      ["a","b","owner","net","tracks","rights"].some(k => arrays[k]?.length !== head.links) ||
      arrays.owner!.some(v => v >= head.owners.length) || arrays.net!.some(v => v >= head.nets.length) ||
      arrays.nodes?.length !== 2 * head.nodes || !starts || starts.length !== head.links + 1 ||
      arrays.inner?.length !== 2 * head.inner || starts.at(-1) !== head.inner ||
      starts[0] !== 0 || starts.some((v,i) => i > 0 && v < starts[i-1]!) ||
      arrays.a!.some(v => v < 0 || v >= head.nodes) || arrays.b!.some(v => v < 0 || v >= head.nodes))
    throw Error("Inconsistent track and node counts.");
  const u = (k: string) => new Uint32Array((arrays[k] as Int32Array).buffer);
  return {
    ...(head as any),
    a: u("a"),
    b: u("b"),
    istart: u("istart"),
    inner: arrays.inner as Int32Array,
    xy: arrays.nodes as Int32Array,
    owner: arrays.owner as Uint16Array,
    net: arrays.net as Uint8Array,
    tracks: arrays.tracks as Uint8Array,
    rights: arrays.rights as Uint16Array,
  };
}

/** What the map doesn't need to draw: the file's own numbers, lengths and names. */
export interface Facts {
  subs: string[];
  yards: string[];
  /** The federal file's link (FRAARCID) and node numbers. */
  arc: Uint32Array;
  nodeid: Uint32Array;
  /** Thousandths of a mile, as the file gives each link's length. */
  miles: Uint32Array;
  flags: Uint8Array;
  sub: Uint16Array;
  yard: Uint16Array;
  /** The file's time zone letter ("", E, C, M, P, K for Alaska, H for Hawaii, Z for Arizona) and state, by index. */
  zones: string[];
  zone: Uint8Array;
  states: string[];
  state: Uint8Array;
}
export async function facts(url: string, signal?: AbortSignal): Promise<Facts> {
  const { head, arrays } = await unpack(url, signal);
  if (!(head.links > 0) || !arrays.nodeid?.length || !Array.isArray(head.subs) || !Array.isArray(head.yards) ||
      ["arc", "miles", "flags", "sub", "yard"].some(k => arrays[k]?.length !== head.links) ||
      arrays.sub!.some(v => v >= head.subs.length) || arrays.yard!.some(v => v >= head.yards.length) ||
      (head.zones && arrays.zone?.length !== head.links) || (head.states && arrays.state?.length !== head.links))
    throw Error("Inconsistent network facts.");
  const u = (k: string) => new Uint32Array((arrays[k] as Int32Array).buffer);
  return {
    subs: head.subs,
    yards: head.yards,
    arc: u("arc"),
    nodeid: u("nodeid"),
    miles: arrays.miles as Uint32Array,
    flags: arrays.flags as Uint8Array,
    sub: arrays.sub as Uint16Array,
    yard: arrays.yard as Uint16Array,
    zones: head.zones ?? [""],
    zone: (arrays.zone as Uint8Array) ?? new Uint8Array(arrays.arc!.length),
    states: head.states ?? [""],
    state: (arrays.state as Uint8Array) ?? new Uint8Array(arrays.arc!.length),
  };
}

export interface Tile {
  links: Uint32Array;
  starts: Uint32Array;
  /** Full shapes, x then y, in metres. */
  points: Int32Array;
}
export async function tile(url: string, signal?: AbortSignal): Promise<Tile> {
  const { arrays } = await unpack(url, signal);
  if (!arrays.links?.length || arrays.starts?.length !== arrays.links.length + 1 ||
      arrays.starts[0] !== 0 || arrays.starts.some((v,i) => i > 0 && v < arrays.starts![i-1]! + 2) ||
      arrays.points?.length !== 2 * arrays.starts.at(-1)!)
    throw Error("Inconsistent detail tile offsets.");
  return {
    links: new Uint32Array((arrays.links as Int32Array).buffer),
    starts: new Uint32Array((arrays.starts as Int32Array).buffer),
    points: arrays.points as Int32Array,
  };
}

export interface Route {
  road: string;
  from: string;
  to: string;
  miles: number;
  /** Link index + 1, negative when the train runs from the link's b end to its a end. */
  legs: number[];
}
export interface Terminal {
  x: number;
  y: number;
  points: number;
}
export interface Service {
  weeks: string[];
  reporters: Record<string, string>;
  source: { name: string; url: string; captured_ms: number; sha256: string }[];
  /** reporter → measure → series name → one value a week, or null where the report has none. */
  series: Record<string, Record<string, Record<string, (number | null)[]>>>;
}

/** The file writer omits columns which were never reported. Keep each
 * carrier's actual columns and week labels with this edition of the app.
 * Losing a column is different from receiving a null in that column. */
export function weeklyHeaders(service: Service) {
  const reporters = Object.entries(service.series).map(([name, measures]) => [
    name, JSON.stringify([service.reporters[name], Object.keys(measures).sort().map(
      key => [key, Object.keys(measures[key]!).sort()])]),
  ] as const);
  return { weeks: service.weeks.slice(), reporters: Object.fromEntries(reporters) };
}

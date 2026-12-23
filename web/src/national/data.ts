/** Reads the national twin's files: the federal network (scripts/national_data.py) and the routes between terminals. */

export interface Packed {
  head: Record<string, any>;
  arrays: Record<string, Int32Array | Uint32Array | Uint16Array | Int16Array | Uint8Array | Float32Array>;
}

const TYPES: Record<string, any> = { I: Uint32Array, i: Int32Array, H: Uint16Array, h: Int16Array, B: Uint8Array, f: Float32Array };

/** Fetches a gzipped FRRNET2 file and undoes its packing: byte planes, then differences. */
export async function unpack(url: string, signal?: AbortSignal): Promise<Packed> {
  const response = await fetch(url, { signal });
  if (!response.ok || !response.body) throw Error(`${url} didn't download (${response.status}).`);
  const raw = new Uint8Array(await new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  if (new TextDecoder().decode(raw.subarray(0, 7)) !== "FRRNET2") throw Error(`${url} isn't a network file.`);
  const n = new DataView(raw.buffer).getUint32(8, true);
  const head = JSON.parse(new TextDecoder().decode(raw.subarray(12, 12 + n)));
  const base = 12 + n;
  const arrays: Packed["arrays"] = {};
  for (const [name, [at, count, fmt, delta]] of Object.entries(head.arrays as Record<string, [number, number, string, number]>)) {
    const Type = TYPES[fmt]!;
    const width = Type.BYTES_PER_ELEMENT as number;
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

export async function network(url: string): Promise<Network> {
  const { head, arrays } = await unpack(url);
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
export async function facts(url: string): Promise<Facts> {
  const { head, arrays } = await unpack(url);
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

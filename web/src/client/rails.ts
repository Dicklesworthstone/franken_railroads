/** The US main-line network in memory: 41,795 links from the federal rail file, and the shortest way between two cities. */
export interface Rails {
  size: [number, number];
  roads: string[];
  owners: string[];
  subs: string[];
  cities: [name: string, state: string, node: number][];
  node: number[];
  /** Map position of each node, in tenths of a pixel of the 1800 by 1116 map. */
  x: number[];
  y: number[];
  arc: number[];
  a: number[];
  b: number[];
  mm: number[];
  owner: number[];
  sub: number[];
  tracks: number[];
  /** One bit per road in `roads`: owner or tenant of the link. */
  listed: number[];
  /** Bends between a link's ends, from `a` to `b`. */
  shape: Record<string, number[]>;
}
export interface Leg {
  link: number;
  /** True when the trip runs from `b` to `a`. */
  back: boolean;
}

export function unpack(raw: Rails): Rails {
  for (const key of ["node", "arc"] as const) {
    let v = 0;
    raw[key] = raw[key].map((d) => (v += d));
  }
  return raw;
}

const near = new WeakMap<Rails, Int32Array[]>();
/** For each node, the links that touch it, packed as [start of node 0, ..., end] and link numbers. */
function touching(r: Rails) {
  let t = near.get(r);
  if (!t) {
    const at = new Int32Array(r.node.length + 1);
    for (let i = 0; i < r.a.length; i++) at[r.a[i]! + 1]!++, at[r.b[i]! + 1]!++;
    for (let i = 0; i < r.node.length; i++) at[i + 1]! += at[i]!;
    const fill = at.slice();
    const list = new Int32Array(r.a.length * 2);
    for (let i = 0; i < r.a.length; i++) (list[fill[r.a[i]!]!++] = i), (list[fill[r.b[i]!]!++] = i);
    near.set(r, (t = [at, list]));
  }
  return t as [Int32Array, Int32Array];
}

/** Dijkstra over published lengths. `road` keeps to links the file lists that railroad on, as owner or tenant. */
export function route(r: Rails, from: number, to: number, road = -1): Leg[] | null {
  const [at, list] = touching(r);
  const n = r.node.length;
  const best = new Float64Array(n).fill(Infinity);
  const via = new Int32Array(n).fill(-1);
  // A binary heap of [cost, node] pairs.
  const heap: [number, number][] = [[0, from]];
  best[from] = 0;
  while (heap.length) {
    const top = heap[0]!;
    const last = heap.pop()!;
    if (heap.length) {
      let i = 0;
      for (;;) {
        let c = 2 * i + 1;
        if (c >= heap.length) break;
        if (c + 1 < heap.length && heap[c + 1]![0] < heap[c]![0]) c++;
        if (heap[c]![0] >= last[0]) break;
        heap[i] = heap[c]!;
        i = c;
      }
      heap[i] = last;
    }
    const [cost, here] = top;
    if (cost > best[here]!) continue;
    if (here === to) {
      const legs: Leg[] = [];
      for (let k = to; k !== from; ) {
        const link = via[k]!;
        const back = r.a[link] === k;
        legs.push({ link, back });
        k = back ? r.b[link]! : r.a[link]!;
      }
      return legs.reverse();
    }
    for (let j = at[here]!; j < at[here + 1]!; j++) {
      const link = list[j]!;
      if (road >= 0 && !((r.listed[link]! >> road) & 1)) continue;
      const there = r.a[link] === here ? r.b[link]! : r.a[link]!;
      const c = cost + r.mm[link]!;
      if (c >= best[there]!) continue;
      best[there] = c;
      via[there] = link;
      let i = heap.push([c, there]) - 1;
      while (i) {
        const up = (i - 1) >> 1;
        if (heap[up]![0] <= c) break;
        heap[i] = heap[up]!;
        i = up;
      }
      heap[i] = [c, there];
    }
  }
  return null;
}

/** Running time, rounded once as the engine rounds it. */
const time = (mm: bigint, milliMph: number) => {
  const by = BigInt(milliMph) * 1_609_344n;
  return (mm * 3_600_000_000n + by - 1n) / by;
};
export interface Trip {
  cars: number;
  mph: number;
  payloadKg: number;
  unloadMs: number;
  loadMs: number;
}
/** The file `replay-corridor` reads: out loaded, unload, back empty, over the same links. */
export function scenario(r: Rails, legs: Leg[], reference: string, t: Trip) {
  const milli = Math.round(t.mph * 1000);
  const length = 20_000;
  const mm = legs.reduce((n, l) => n + r.mm[l.link]!, 0);
  const leg = time(BigInt(mm) + BigInt(t.cars * length), milli);
  return {
    schema: "frr.structural-cycle/v1",
    reference,
    links: legs.map(({ link, back }) => ({
      arc: r.arc[link]!,
      from: r.node[(back ? r.b : r.a)[link]!]!,
      to: r.node[(back ? r.a : r.b)[link]!]!,
      mm: r.mm[link]!,
    })),
    cars: t.cars,
    length_mm: length,
    tare_kg: 30_000,
    payload_kg: t.payloadKg,
    milli_mph: milli,
    destination_ms: t.unloadMs,
    origin_ms: t.loadMs,
    expected_cycle_ms: Number(leg * 2n) + t.unloadMs + t.loadMs,
  };
}

/** Keep README occurrences separate from actual executions. An output-only
 * projection never discharges the command that also produces files. */
export interface Fingerprint {
  bytes: number;
  sha256: string;
}
export interface Occurrence {
  id: string;
  line: number;
  example: string;
  binary: "xtask" | "shortline_meet" | "frr-bench";
  argv: string[];
  expected: number;
  inputs: string[];
  outputs: string[];
  previous: string | null;
}
export interface Plan {
  id: string;
  kind: "exact" | "transformed" | "supplemental";
  source: string | null;
  args: string[];
  inputs: string[];
  outputs: string[];
  previous: string | null;
  expected: number;
}
export interface Measured extends Fingerprint {
  exit: number;
  stderr: Fingerprint;
  written: Record<string, Fingerprint>;
}
export interface Comparison extends Plan, Measured {
  command: Fingerprint;
  reads: Record<string, Fingerprint>;
}
export interface Roster {
  readme: Fingerprint & { path: string };
  files: Record<string, string>;
  occurrences: Occurrence[];
}
export interface Recording extends Roster {
  schema: "frr-web-proof/2";
  engine: {
    revision: string;
    native: Fingerprint & { build: string; target: string };
    wasm: Fingerprint & { build: string; path: string };
  };
  producer: { revision: string; inputs: Record<string, Fingerprint>; changed: string[] };
  runs: Comparison[];
}
type Result = { code: number; out: string; err: string; wrote: Record<string, Uint8Array> };
export type Bytes = string | Uint8Array;
export type Identify = (bytes: Bytes) => Promise<Fingerprint>;
export const same = (a: Fingerprint | undefined, b: Fingerprint) => a?.bytes === b.bytes && a.sha256 === b.sha256;
export const tokens = (v: string[]) => JSON.stringify(v);
const usable = (p: Fingerprint) => p && Number.isSafeInteger(p.bytes) && p.bytes >= 0 && /^[0-9a-f]{64}$/.test(p.sha256);

export function omission(e: Occurrence): string | null {
  if (e.binary !== "xtask") return `Separate native executable (${e.binary}).`;
  if (e.argv[0] === "run-physical-batch") return "The browser has no native batch scheduler.";
  if (e.previous && e.inputs.some(p => p.endsWith("/seed-42.checkpoint"))) return "Requires a checkpoint from a native batch.";
  if (e.argv.includes("--traffic-window")) return "This engine predates the traffic window option.";
  if (e.argv[0] === "gen-topology" && e.argv.includes("--report")) return "Topology file output needs a native process ID. Only the stdout projection runs here.";
  return null;
}

// Retain the six independently useful stdout comparisons in the first release.
// Even when the full command runs as well, the two have different identities.
const projections = new Set(["executed-cut", "connection-cut", "physical-cut", "topology", "completed", "paused"]);
const outputFlags = new Set(["--report", "--train-sheet", "--checkpoint"]);

export function plan(occurrences: Occurrence[]): Plan[] {
  const rows: Plan[] = [];
  const seen = new Map<string, Occurrence>();
  for (const e of occurrences) {
    if (!e.id || seen.has(e.id) || !Number.isInteger(e.line) || e.line < 1 || !e.example ||
        !e.argv.length || !e.argv.every(t => /^[-a-zA-Z0-9_.,/]+$/.test(t) && !t.startsWith("/") && !t.split("/").includes(".."))) {
      throw Error(`Invalid or duplicate example ${e.id}`);
    }
    if (e.previous) {
      const input = e.argv[e.argv.indexOf("--resume") + 1]!;
      if (!e.argv.includes("--resume") || !e.inputs.includes(input) || !seen.get(e.previous)?.outputs.includes(input)) {
        throw Error(`${e.id} lost the checkpoint from ${e.previous}`);
      }
    } else if (e.argv.includes("--resume")) throw Error(`${e.id} lost its producer`);
    seen.set(e.id, e);
    const base = { source: e.id, expected: e.expected, inputs: e.inputs, previous: e.previous };
    if (!omission(e)) rows.push({ ...base, kind: "exact", id: e.id, args: e.argv, outputs: e.outputs });
    if (projections.has(e.id)) {
      const args = e.argv.filter((arg, i) => !outputFlags.has(arg) && !outputFlags.has(e.argv[i - 1]!));
      if (!e.outputs.length || args.length + 2 * e.outputs.length !== e.argv.length || e.previous) {
        throw Error(`Review the output flags for ${e.id}`);
      }
      rows.push({ ...base, kind: "transformed", id: `stdout-${e.id}`, args, outputs: [] });
    }
  }

  const extra = (id: string, args: string[]) => rows.push({
    id: "extra-" + id, kind: "supplemental", source: null, args, expected: 0,
    inputs: args.filter(s => s.endsWith(".json")), outputs: [], previous: null,
  });
  for (const seed of [1, 7, 1234567]) {
    for (const command of ["run-physical", "gen-topology"]) {
      extra(`${command}-${seed}`, [command, "--card", "shortline/v1", "--seed", String(seed)]);
    }
  }
  for (const p of ["empties-1", "empties-4", "empties-7"]) extra(p, ["distribute-empties", "--scenario", `web/data/plans/${p}.json`]);
  extra("cash-floor", ["compare-freight", "--baseline", "web/data/plans/cash-floor.json", "--add-server-at-yard", "2", "--until-ms", "100000000"]);
  if (new Set(rows.map(r => r.id)).size !== rows.length) throw Error("Duplicate comparison ID");
  return rows;
}

export function totals(proof: Pick<Recording, "occurrences" | "runs">) {
  const { occurrences, runs } = proof;
  const exact = new Set(runs.filter(r => r.kind === "exact").map(r => r.source));
  const changed = runs.filter(r => r.kind === "transformed");
  const projected = new Set(changed.map(r => r.source).filter(id => !exact.has(id)));
  const commands = occurrences.filter(e => e.binary === "xtask");
  const nativeOnly = commands.filter(e => !exact.has(e.id) && !projected.has(e.id));
  return { all: occurrences.length, commands: commands.length, other: occurrences.length - commands.length,
    exact: exact.size, transformedOnly: projected.size, nativeOnly: nativeOnly.length, transformed: changed.length,
    supplemental: runs.filter(r => r.kind === "supplemental").length, paired: runs.length,
    outputFiles: runs.reduce((n, r) => n + r.outputs.length, 0) };
}

// A nonzero exit alone is ambiguous. Check the reviewed domain reason on
// both engines before considering any byte comparison.
export function disposition(row: Plan, result: Pick<Result, "code" | "out" | "err">): string | null {
  if (result.code !== row.expected) return `exit: expected ${row.expected}, got ${result.code}`;
  if (result.code === 0) return null;
  let report;
  try { report = JSON.parse(result.out); } catch { return "missing typed diagnostic"; }
  if (row.args[0] === "audit-crew-duty" && result.code === 1 && report?.status === "violation" && Array.isArray(report.employees)) {
    const violations = report.employees.find((e: any) => e.employee_serial === 2)?.report?.violations;
    if (Array.isArray(violations) && ["tour_duty", "rolling_duty"].every(k => violations.some(v => v.clause === k))) return null;
  }
  if (row.args[0] === "yard-capacity" && result.code === 3 && report?.schema === "frr.yard-capacity/v1" &&
      report.status === "overloaded" && Array.isArray(report.conflicts) &&
      report.conflicts.some((c: any) => c.track === 8 && c.required_slots === "2" && c.available_slots === 1)) return null;
  return "unexpected refusal reason";
}

export async function measure(result: Result, identify: Identify): Promise<Measured> {
  const written: Record<string, Fingerprint> = {};
  for (const [name, data] of Object.entries(result.wrote)) written[name] = await identify(data);
  return { exit: result.code, ...await identify(result.out), stderr: await identify(result.err), written };
}

export function difference(row: Comparison, observed: Measured): string | null {
  if (observed.exit !== row.exit) return "exit";
  if (!same(observed, row)) return "stdout";
  if (!same(observed.stderr, row.stderr)) return "stderr";
  for (const path of row.outputs) if (!same(observed.written[path], row.written[path]!)) return path;
  if (Object.keys(observed.written).length !== row.outputs.length) return "unexpected file";
  return null;
}

const utf8 = new TextEncoder();
export const identify: Identify = async bytes => {
  const raw = typeof bytes === "string" ? utf8.encode(bytes) : bytes;
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new Uint8Array(raw)));
  return { bytes: raw.byteLength, sha256: Array.from(hash, b => b.toString(16).padStart(2, "0")).join("") };
};

// Keep the ordering visible. A matching hash for another occurrence, or for
// stdout alone when a checkpoint was promised, cannot take this one's place.
export async function validate(proof: Recording, wasm: Fingerprint): Promise<void> {
  if (proof.schema !== "frr-web-proof/2" || !usable(proof.readme) || !proof.readme.bytes || !proof.occurrences.length ||
      proof.readme.path !== "README.md" || !usable(proof.engine?.native) || !proof.engine.native.bytes ||
      !proof.engine.native.build || !proof.engine.native.target || !proof.engine.wasm.build ||
      !usable(wasm) || !wasm.bytes || !same(proof.engine.wasm, wasm) || !/^[0-9a-f]{40}$/.test(proof.engine.revision) ||
      !/^[0-9a-f]{40}$/.test(proof.producer.revision) || !Object.keys(proof.producer.inputs).length ||
      !Array.isArray(proof.producer.changed) || !Object.values(proof.producer.inputs).every(usable) ||
      !same(proof.producer.inputs["README.md"], proof.readme)) {
    throw Error("The recording and engine do not identify the same build.");
  }
  const expected = plan(proof.occurrences);
  if (expected.length !== proof.runs.length) throw Error("Incomplete comparison roster");
  const files = new Map<string, Fingerprint>();
  await Promise.all(Object.entries(proof.files).map(async ([path, text]) => {
    if (typeof text !== "string") throw Error(`Missing bytes for ${path}`);
    files.set(path, await identify(text));
  }));
  const required = new Set(expected.flatMap(p => p.inputs.filter(path => !p.previous || p.args[p.args.indexOf("--resume") + 1] !== path)));
  if ([...files.keys()].some(path => !required.has(path) && !proof.occurrences.some(e => e.inputs.includes(path)))) {
    throw Error("Scenario files differ from the reviewed set.");
  }
  const prior = new Map(proof.runs.map(row => [row.id, row]));
  await Promise.all(expected.map(async (p, i) => {
    const run = proof.runs[i]!;
    if (p.id !== run.id || p.kind !== run.kind || p.source !== run.source || p.previous !== run.previous ||
        tokens(p.args) !== tokens(run.args) || tokens(p.inputs) !== tokens(run.inputs) ||
        tokens(p.outputs) !== tokens(run.outputs) || p.expected !== run.expected || run.exit !== p.expected ||
        !usable(run) || !usable(run.stderr) || (!run.bytes && !p.outputs.length) ||
        tokens(Object.keys(run.written).sort()) !== tokens([...p.outputs].sort()) ||
        tokens(Object.keys(run.reads).sort()) !== tokens([...new Set(p.inputs)].sort())) {
      throw Error(`Incomplete or mislabelled recording for ${p.id}`);
    }
    for (const file of p.outputs) {
      if (!usable(run.written[file]!) || !run.written[file]!.bytes) throw Error(`${p.id} omitted ${file}`);
    }
    for (const file of p.inputs) {
      const resumed = p.previous && file === p.args[p.args.indexOf("--resume") + 1];
      const fingerprint = resumed ? prior.get(p.previous!)?.written[file] : files.get(file);
      if (!fingerprint || !same(run.reads[file], fingerprint)) throw Error(`${p.id} has a different input for ${file}`);
    }
    if (!same(run.command, await identify(tokens(run.args)))) throw Error(`Changed arguments for ${p.id}`);
  }));
}

export function inputSet(proof: Roster, row: Plan, previous: Record<string, Uint8Array> = {}) {
  return Object.fromEntries(row.inputs.map(path => {
    const resumed = row.previous && row.args[row.args.indexOf("--resume") + 1] === path;
    const content = resumed ? previous[path] : proof.files[path];
    if (content == null) throw Error(`${row.id} needs ${path}`);
    return [path, content];
  })) as Record<string, Bytes>;
}

// A failed acquisition has no cache entry. Both figures can attach to the
// same attempt. The first successful retry also wakes any blocked peer.
export function sharedRecording(load: () => Promise<Recording>) {
  let pending: Promise<Recording> | undefined;
  const waiting = new Set<() => void>();
  // Failed engine jobs may also have blocked a peer after the recording
  // loaded. A single user action retries both, without automatic retries.
  function retryPeers() {
    const peers = [...waiting];
    waiting.clear();
    for (const resume of peers) resume();
  }
  function read(): Promise<Recording> {
    if (!pending) {
      pending = Promise.resolve().then(load).then(proof => {
        const peers = [...waiting];
        waiting.clear();
        for (const resume of peers) queueMicrotask(resume);
        return proof;
      }, error => {
        pending = undefined;
        throw error;
      });
    }
    return pending;
  }
  return { read, retryPeers, retryWith: (resume: () => void) => waiting.add(resume), forget: (resume: () => void) => waiting.delete(resume) };
}

export function attempts() {
  let generation = 0;
  return {
    begin() {
      const id = ++generation;
      let settled = false;
      return { id, active: () => generation === id && !settled, end: () => { settled = true; } };
    },
    cancel() { generation++; },
  };
}

export interface Observation {
  actual?: Measured;
  ms?: number;
  mismatch?: string;
  blocked?: string;
}

// Every dependency is an earlier occurrence, never "the last file of that
// name". Hand a browser-produced checkpoint to its consumer only after
// verifying every selected channel against the independent native result.
export async function replay(
  proof: Recording,
  execute: (args: string[], files: Record<string, Bytes>) => Promise<Result & { ms: number }>,
  active: () => boolean,
  publish: (i: number, observed: Observation) => void,
) {
  const completed = new Map<string, Promise<Record<string, Uint8Array> | undefined>>();
  const checkpoints = new Set(proof.runs.map(r => r.previous));
  for (const [i, row] of proof.runs.entries()) {
    const earlier = row.previous && completed.get(row.previous);
    const compare = async () => {
      const files = earlier ? await earlier : undefined;
      if (!active()) return;
      if (row.previous && !files) {
        publish(i, { blocked: row.previous });
        return;
      }
      let answer;
      try {
        answer = await execute(row.args, inputSet(proof, row, files));
      } catch (error) {
        if (active()) publish(i, { mismatch: String(error) });
        throw error;
      }
      if (!active()) return;
      const actual = await measure(answer, identify);
      const mismatch = disposition(row, answer) ?? difference(row, actual);
      if (!active()) return;
      publish(i, { actual, ms: answer.ms, mismatch: mismatch ?? undefined });
      if (!mismatch && checkpoints.has(row.id)) return answer.wrote;
    };
    completed.set(row.id, compare());
  }
  await Promise.all(completed.values());
}

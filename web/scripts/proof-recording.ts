/** Only reviewed literal argv vectors reach the native process. Never run
 * Markdown, a stored command line, or arguments read from a recording. */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { difference, disposition, identify, inputSet, measure, plan, same, tokens, validate,
  type Bytes, type Comparison, type Fingerprint, type Plan, type Recording, type Roster } from "../src/proof-record";
import { run } from "../src/client/wasi";

export const repo = resolve(import.meta.dir, "../..");
export const stored = join(repo, "web/data/recorded/parity.json");
export const wasmFile = "web/engine/dist/frr.wasm";
export const engineRevision = "e39c907b4aa792f550e97d5678899a7932202abe";
const engineDigest = "cca9bea0563e9a30a41ff2c0847e98108b114e84f0ebf3d01c3129e066491c3b";
const producers = ["README.md", "e2e/lib/readme_commands.py", "e2e/lib/readme_simulations.py",
  "e2e/lib/freight_checks.py", "web/scripts/proof-inventory.py", "web/scripts/record-parity.ts",
  "web/scripts/proof-recording.ts", "web/src/proof-record.ts", "web/src/client/wasi.ts",
  "web/engine/Cargo.toml", "web/engine/Cargo.lock", "web/engine/build.sh"];

export const fingerprint = (bytes: Bytes): Fingerprint => ({
  bytes: typeof bytes === "string" ? Buffer.byteLength(bytes) : bytes.byteLength,
  sha256: createHash("sha256").update(bytes).digest("hex"),
});

function capture(cmd: string, args: string[], cwd = repo) {
  const child = spawnSync(cmd, args, { cwd, maxBuffer: 1 << 26, encoding: "buffer" });
  if (child.error || child.signal || child.status === null) {
    throw Error(`${cmd} failed to finish (${child.error?.message ?? child.signal ?? "unknown"})`);
  }
  return child;
}
function text(cmd: string, args: string[]) {
  const child = capture(cmd, args);
  if (child.status !== 0) throw Error(`${cmd} failed with exit ${child.status}. ${child.stderr.toString()}`);
  return child.stdout.toString().trim();
}

export function reviewed(): Roster {
  const roster: Roster = JSON.parse(text("python3", ["-B", "web/scripts/proof-inventory.py"]));
  for (const row of plan(roster.occurrences)) {
    if (row.kind === "supplemental") {
      for (const path of row.inputs) roster.files[path] = readFileSync(join(repo, path), "utf8");
    }
  }
  return roster;
}

function sourceInputs() {
  return Object.fromEntries(producers.map(path => [path, fingerprint(readFileSync(join(repo, path)))]));
}

export async function checkInputs(proof: Recording, wasm: Uint8Array) {
  const stamp = fingerprint(wasm);
  if (stamp.sha256 !== engineDigest || proof.engine.revision !== engineRevision || proof.engine.wasm.path !== wasmFile) {
    throw Error("Unexpected engine version. Check the native and Wasm build together.");
  }
  await validate(proof, stamp);
  const live = reviewed();
  if (!same(proof.readme, live.readme) || JSON.stringify(live.occurrences) !== JSON.stringify(proof.occurrences)) {
    throw Error("README occurrences changed. Review and record the examples again.");
  }
  if (JSON.stringify(live.files) !== JSON.stringify(proof.files)) throw Error("Scenario inputs changed.");
  for (const [path, now] of Object.entries(sourceInputs())) {
    if (!same(proof.producer.inputs[path], now)) throw Error(`Recording input changed (${path}).`);
  }
}

export function scratch() {
  const root = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  mkdirSync(root, {recursive: true});
  return mkdtempSync(join(root, "frr-proof-"));
}

const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
export function native(binary: string, base: string, row: Plan, files: Record<string, Bytes>) {
  const cwd = mkdtempSync(join(base, "case-"));
  for (const [path, content] of Object.entries(files)) {
    const dest = join(cwd, path);
    mkdirSync(dirname(dest), { recursive: true });
    writeFileSync(dest, content, { flag: "wx" });
  }
  const child = capture(binary, row.args, cwd);
  for (const [path, content] of Object.entries(files)) {
    if (!readFileSync(join(cwd, path)).equals(Buffer.from(content))) throw Error(`${row.id} changed ${path}`);
  }
  const wrote = Object.fromEntries(row.outputs.map(path => [path, readFileSync(join(cwd, path))]));
  return { code: child.status!, out: decoder.decode(child.stdout), err: decoder.decode(child.stderr), wrote };
}

export async function record(binary: string, base: string): Promise<Recording> {
  const roster = reviewed();
  const nativePin = fingerprint(readFileSync(binary));
  const wasm = readFileSync(join(repo, wasmFile));
  const build = process.env.FRR_NATIVE_BUILD;
  if (!build || process.env.FRR_NATIVE_REVISION !== engineRevision ||
      process.env.FRR_NATIVE_SHA256 !== nativePin.sha256 || fingerprint(wasm).sha256 !== engineDigest) {
    throw Error(`Identify the native build at ${engineRevision} with FRR_NATIVE_BUILD, FRR_NATIVE_REVISION and FRR_NATIVE_SHA256.`);
  }
  const revision = text("git", ["rev-parse", "HEAD"]);
  const changed = text("git", ["--no-optional-locks", "status", "--porcelain", "--untracked-files=all", "--", ...producers])
    .split("\n").filter(Boolean).map(line => line.trim());
  const proof: Recording = {
    ...roster, schema: "frr-web-proof/2",
    producer: { revision, changed, inputs: sourceInputs() },
    engine: {
      revision: engineRevision,
      native: { ...nativePin, build, target: `${process.arch}-${process.platform}` },
      wasm: { ...fingerprint(wasm), path: wasmFile, build: "web/engine/build.sh, wasm32-wasip1 release, wasm-opt -O3" },
    },
    runs: [],
  };
  const prior = new Map<string, Record<string, Uint8Array>>();
  for (const row of plan(roster.occurrences)) {
    const files = inputSet(roster, row, row.previous ? prior.get(row.previous) : undefined);
    const answer = native(binary, base, row, files);
    const why = disposition(row, answer);
    if (why) throw Error(`${row.id} native ${why}`);
    prior.set(row.id, answer.wrote);
    const reads = Object.fromEntries(Object.entries(files).map(([k, v]) => [k, fingerprint(v)]));
    proof.runs.push({ ...row, reads, command: fingerprint(tokens(row.args)), ...await measure(answer, identify) });
  }
  if (!same(nativePin, fingerprint(readFileSync(binary)))) throw Error("Native executable changed during capture.");
  await checkInputs(proof, wasm);
  return proof;
}

/** Independently execute the reviewed arguments. The two checkpoint maps
 * must stay separate. Compare bytes directly as well as the recorded hashes. */
export async function compare(proof: Recording, wasm: Uint8Array, binary: string, base: string) {
  await checkInputs(proof, wasm);
  if (!same(proof.engine.native, fingerprint(readFileSync(binary)))) throw Error("Native executable differs from the recording.");
  const roster = reviewed();
  const engine = new WebAssembly.Module(new Uint8Array(wasm));
  const previous = [new Map<string, Record<string, Uint8Array>>(), new Map<string, Record<string, Uint8Array>>()] as const;
  const results: Record<string, { files: string[]; exit: number; bytes: number }> = {};
  for (const [i, row] of plan(roster.occurrences).entries()) {
    const expected: Comparison = proof.runs[i]!;
    const inputs = (side: number) => inputSet(roster, row, row.previous ? previous[side]!.get(row.previous) : undefined);
    const n = native(binary, base, row, inputs(0));
    const w = run(engine, row.args, inputs(1));
    previous[0].set(row.id, n.wrote);
    previous[1].set(row.id, w.wrote);
    for (const [name, actual] of [["native", n], ["wasm", w]] as const) {
      const reason = disposition(row, actual) ?? difference(expected, await measure(actual, identify));
      if (reason) throw Error(`${row.id} ${name} differs in ${reason}`);
    }
    if (n.out !== w.out || n.err !== w.err) throw Error(`${row.id} stream bytes differ`);
    for (const file of row.outputs) {
      if (!n.wrote[file]!.equals(w.wrote[file]!)) throw Error(`${row.id} differs in ${file}`);
    }
    results[row.id] = { files: Object.keys(w.wrote), exit: w.code, bytes: Buffer.byteLength(w.out) };
  }
  return results;
}

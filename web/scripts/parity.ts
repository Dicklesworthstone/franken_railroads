/** Check the pinned recording against two independent runs, including file output. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compare, repo, scratch, stored, wasmFile } from "./proof-recording";
import { totals, type Recording } from "../src/proof-record";

const wasm = readFileSync(process.argv[2] ?? resolve(repo, wasmFile));
const binary = resolve(process.argv[3] ?? process.env.XTASK_BIN ?? `${repo}/target/debug/xtask`);
const proof: Recording = JSON.parse(readFileSync(process.argv[4] ?? stored, "utf8"));
const results = await compare(proof, wasm, binary, scratch());
console.log(JSON.stringify({ ...totals(proof), matched: Object.keys(results).length }));

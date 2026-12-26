/** Record the reviewed native invocations. See web/README.md for the build pin. */
import { resolve } from "node:path";
import { writeFileSync } from "node:fs";
import { record, repo, scratch, stored } from "./proof-recording";
import { totals } from "../src/proof-record";

const binary = resolve(process.argv[2] ?? process.env.XTASK_BIN ?? `${repo}/target/debug/xtask`);
const proof = await record(binary, scratch());
writeFileSync(process.argv[3] ?? stored, JSON.stringify(proof) + "\n");
console.log(JSON.stringify(totals(proof)));

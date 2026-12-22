/** Lets Bun bundle the simulator's scene modules, which import "three" by name. */
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import type { BunPlugin } from "bun";

/** The three.js the simulator itself is built with: the FrankenThreeD checkout beside this repository. */
const folder = process.env.THREE ?? resolve(import.meta.dir, "../../../franken_threed/upstream/three.js");
const file = join(folder, "build/three.module.js");
if (!existsSync(file)) throw Error(`three.js isn't at ${file}. Set THREE to a checkout of it.`);

export const three: BunPlugin = {
  name: "three",
  setup(build) {
    build.onResolve({ filter: /^three$/ }, () => ({ path: file }));
  },
};

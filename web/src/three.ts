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
    build.onResolve({ filter: /^three\/addons\// }, ({ path }) => ({ path: join(folder, "examples/jsm", path.slice(13)) }));
  },
};

/**
 * The same three.js with its WebGPU renderer, for pages drawn with WebGPU (the national twin's 3D view). The
 * simulator's modules import "three" by name; here that is the WebGPU build, which holds the same core classes.
 */
export const threeGPU: BunPlugin = {
  name: "three-webgpu",
  setup(build) {
    const gpu = join(folder, "build/three.webgpu.js"), tsl = join(folder, "build/three.tsl.js");
    build.onResolve({ filter: /^three(\/webgpu)?$/ }, () => ({ path: gpu }));
    build.onResolve({ filter: /^three\/tsl$/ }, () => ({ path: tsl }));
    build.onResolve({ filter: /^three\/addons\// }, ({ path }) => ({ path: join(folder, "examples/jsm", path.slice(13)) }));
  },
};

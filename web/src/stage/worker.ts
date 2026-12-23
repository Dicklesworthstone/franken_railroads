/** The 3D stage's solver thread. */
import { loadLine, type Line } from "./line";
import { grove, relief } from "./relief";
import { trial, trip } from "./solve";
import { solveTeeth } from "./tooth_solver";
import { pictures } from "../../../tools/public_rail/pile.js";
import type { Request } from "./types";

let url = "", line: Promise<Line> | null = null;
/** The line's data, asked for again if it didn't arrive the last time. */
const lined = () =>
  (line ??= loadLine(url).catch((error) => {
    line = null;
    throw error;
  }));
const buffers = (v: unknown, into: Transferable[] = []): Transferable[] => {
  if (ArrayBuffer.isView(v)) into.push(v.buffer as ArrayBuffer);
  else if (v && typeof v === "object") for (const x of Object.values(v)) buffers(x, into);
  return into;
};
const reply = (answer: unknown) => postMessage(answer, { transfer: buffers(answer) });
/** Thrown outside the promise, so that the page's `onerror` hears of it. */
const fail = (error: unknown) => void setTimeout(() => { throw error; });
onmessage = async ({ data }: MessageEvent<Request>) => {
  if (data.kind === "line") {
    url = data.url;
    lined().catch(() => {});
    return;
  }
  if (data.kind === "far") {
    // The page hires a thread for this and the trees on them, and goes without the mountains if it fails.
    return relief(data.url).then(reply, fail);
  }
  if (data.kind === "grove") return reply(grove(data.i, data.j, data.path));
  if (data.kind === "pile") return reply(pictures(data.n));
  if (data.kind === "teeth") {
    // Threads of their own too, since this takes a second or two and a new run may be asked for meanwhile.
    return solveTeeth(data).then(reply, fail);
  }
  try {
    const l = await lined();
    const answer = data.kind === "trial" ? trial(l, data) : trip(l, data);
    reply(answer);
  } catch (error) {
    postMessage({ kind: "error", id: data.id, message: String((error as Error)?.message ?? error) });
  }
};

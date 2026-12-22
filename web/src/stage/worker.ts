/** The 3D stage's solver thread. */
import { loadLine, type Line } from "./line";
import { trial, trip } from "./solve";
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
onmessage = async ({ data }: MessageEvent<Request>) => {
  if (data.kind === "line") {
    url = data.url;
    lined().catch(() => {});
    return;
  }
  try {
    const l = await lined();
    const answer = data.kind === "trial" ? trial(l, data) : trip(l, data);
    postMessage(answer, { transfer: buffers(answer) });
  } catch (error) {
    postMessage({ kind: "error", id: data.id, message: String((error as Error)?.message ?? error) });
  }
};

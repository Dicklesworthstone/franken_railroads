/** The seven chapters, in reading order. Each one's copy and figures are in src/chapter/. */
import { agents, renderAgents } from "./chapter/agents";
import { data, renderData } from "./chapter/data";
import { freight, renderFreight } from "./chapter/freight";
import { haul, renderHaul } from "./chapter/haul";
import { meet, renderMeet } from "./chapter/meet";
import { proof, renderProof } from "./chapter/proof";
import { renderTwin, twin } from "./chapter/twin";
import type { Chapter } from "./parts";

export const chapters: [Chapter, () => string][] = [
  [twin, renderTwin],
  [haul, renderHaul],
  [meet, renderMeet],
  [freight, renderFreight],
  [agents, renderAgents],
  [proof, renderProof],
  [data, renderData],
];

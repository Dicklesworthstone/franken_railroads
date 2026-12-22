/**
 * The small pictures on the question cards. Each one plots the numbers its card quotes; the
 * decoration is limited to track and wheels.
 */
import { force, held, plain } from "./facts";

const EAST = "#7ee8c7", WEST = "#ffc861", WORK = "#b79bff", HOT = "#ff7a3d", PULL = "#6fb8ff";
const svg = (body: string) => `<svg class="art" viewBox="0 0 360 190" preserveAspectRatio="xMidYMid slice" aria-hidden="true">${body}</svg>`;
const text = (x: number, y: number, s: string, attrs = "") => `<text x="${x}" y="${y}" ${attrs}>${s}</text>`;
const rail = (y: number, from = 0, to = 360) =>
  `<g stroke="#5b4a3d" stroke-width="2">${Array.from({ length: Math.floor((to - from) / 12) }, (_, i) => `<path d="M${from + 6 + i * 12} ${y - 5}v10"/>`).join("")}</g><path d="M${from} ${y}H${to}" stroke="#a89a8d" stroke-width="2"/>`;

/** Four people's pay with the extra five minutes on top. */
const hold = () => {
  const most = Math.max(...held.people.map((p) => p.cost));
  const bars = held.people
    .map((p, i) => {
      const x = 150 + i * 49, base = (plain.people[i]!.cost / most) * 104, extra = Math.max(5, ((p.cost - plain.people[i]!.cost) / most) * 104);
      return `<rect x="${x}" y="${158 - base}" width="34" height="${base}" rx="3" fill="${p.dir === "East" ? EAST : WEST}" opacity=".34"/><rect x="${x}" y="${156 - base - extra}" width="34" height="${extra}" rx="2" fill="${HOT}"/>${text(x + 17, 174, p.role === "engineer" ? "Eng." : "Cond.", 'text-anchor="middle"')}`;
    })
    .join("");
  return svg(`<circle cx="74" cy="98" r="46" fill="#0b0d11" stroke="#6b625a" stroke-width="2"/>${Array.from({ length: 12 }, (_, i) => `<path d="M74 57v6" stroke="#8d867e" stroke-width="2" transform="rotate(${i * 30} 74 98)"/>`).join("")}<path d="M74 98V58A40 40 0 0 1 94 63.400Z" fill="${HOT}" opacity=".9"/><path d="M74 98V64M74 98l17-30" stroke="#fff" stroke-width="3" stroke-linecap="round"/><circle cx="74" cy="98" r="4" fill="#fff"/>${bars}`);
};
/** A stopped train whose rear is still across the joint. */
const waiting = () =>
  svg(`<path d="M0 118H360M70 118C104 118 108 76 142 76H252C286 76 290 118 324 118" stroke="#2a2d33" stroke-width="16" fill="none"/>${rail(118)}<path d="M70 118C104 118 108 76 142 76H252C286 76 290 118 324 118" stroke="#a89a8d" stroke-width="2" fill="none"/>
<path d="M150 76H236" stroke="${EAST}" stroke-width="13" stroke-linecap="round"/><circle cx="238" cy="76" r="3.5" fill="#fff"/>
<path d="M126 118H206" stroke="${WEST}" stroke-width="13" stroke-linecap="round"/><g stroke="#07090c" stroke-width="3">${[166, 175, 184, 193, 202].map((x) => `<path d="M${x} 111l-6 14"/>`).join("")}</g><circle cx="124" cy="118" r="3.5" fill="#fff"/>
<path d="M156 100v36" stroke="#fff" stroke-dasharray="3 4" opacity=".7"/>${text(166, 152, "Section 7 still held", `fill="${WEST}"`)}${text(152, 58, "Eastbound in the siding", `fill="${EAST}"`)}`);
/** Lowest cash under the two plans. */
const cash = () =>
  svg(`<path d="M34 112H344" stroke="#8d867e" stroke-dasharray="4 5"/>${text(34, 128, "$0")}<path d="M96 112V150H206V112Z" fill="${HOT}" opacity=".3"/><path d="M34 104H96V150H206V73H344" fill="none" stroke="${HOT}" stroke-width="3.5"/><path d="M34 101H72V26H96V71H344" fill="none" stroke="${EAST}" stroke-width="3.5"/>${text(152, 168, "−$500", `text-anchor="middle" fill="${HOT}" class="big"`)}${text(110, 40, "a second server", `fill="${EAST}"`)}`);
/** When cars 1, 10, 20 and so on to 60 start braking, in seconds. scripts/stage_check.ts compares these with the solver. */
export const BRAKING = [3.81, 5.338, 7.37, 9.26, 10.376, 10.788, 10.851];
/** Sixty tank cars, each coloured by how long the signal took to reach it. */
const brake = () => {
  const first = BRAKING[0]!, last = BRAKING.at(-1)!;
  const car = (i: number) => {
    const k = Math.min(5, Math.floor((i + 1) / 10)), from = k ? 10 * k - 1 : 0, when = BRAKING[k]! + ((BRAKING[k + 1]! - BRAKING[k]!) * (i - from)) / (10 * k + 9 - from);
    const x = 18 + (i % 15) * 21.8, y = 58 + Math.floor(i / 15) * 26, f = (when - first) / (last - first);
    return `<rect x="${x.toFixed(1)}" y="${y - 14}" width="18.6" height="12" rx="5" fill="rgb(${Math.round(255 - f * 185)} ${Math.round(186 - f * 140)} ${Math.round(96 - f * 55)})"/><circle cx="${(x + 4.6).toFixed(1)}" cy="${y}" r="2.2" fill="#cfc7be"/><circle cx="${(x + 14).toFixed(1)}" cy="${y}" r="2.2" fill="#cfc7be"/>`;
  };
  return svg(`${[62, 88, 114, 140].map((y) => rail(y)).join("")}${Array.from({ length: 60 }, (_, i) => car(i)).join("")}${text(18, 32, `Car 1 · ${first.toFixed(3)} s`, 'class="big"')}${text(342, 166, `Car 60 · ${last.toFixed(3)} s`, 'text-anchor="end" class="big"')}`);
};
/** Five empties, two customers, seven orders. */
const empties = () => {
  const box = (x: number, y: number, on: boolean, c: string) => `<rect x="${x}" y="${y}" width="22" height="15" rx="3" fill="${on ? c : "none"}" stroke="${c}" stroke-width="1.8" ${on ? "" : 'stroke-dasharray="3 3" opacity=".75"'}/>`;
  return svg(`<path d="M78 95C130 95 138 54 206 54" stroke="${EAST}" stroke-width="15" opacity=".3" fill="none"/><path d="M78 95C130 95 138 138 206 138" stroke="${WEST}" stroke-width="10" opacity=".3" fill="none"/>
${[0, 1, 2, 3, 4].map((i) => box(28 + (i % 2) * 27, 62 + Math.floor(i / 2) * 22, true, "#cfc7be")).join("")}${[0, 1, 2, 3].map((i) => box(216 + i * 28, 46, i < 3, EAST)).join("")}${[0, 1, 2].map((i) => box(216 + i * 28, 130, i < 2, WEST)).join("")}
${text(216, 34, "Grain elevator", `fill="${EAST}"`)}${text(216, 166, "Feed mill", `fill="${WEST}"`)}${text(28, 144, "5 on hand")}`);
};
/** The same three locomotives in two places, with peak coupler pull. */
const spread = () => {
  const train = (y: number, at: number[], kn: number) =>
    `${rail(y + 11)}${Array.from({ length: 21 }, (_, i) => `<rect x="${12 + i * 16.2}" y="${y - 9}" width="13.5" height="14" rx="${at.includes(i) ? 2 : 6}" fill="${at.includes(i) ? HOT : "#59554f"}"/>`).join("")}<rect x="12" y="${y + 24}" width="${(kn / 1090.9) * 252}" height="8" rx="4" fill="${PULL}"/>${text(20 + (kn / 1090.9) * 252, y + 32, `${kn.toLocaleString("en-US")} kN`, `fill="${PULL}" class="big"`)}`;
  return svg(train(38, [0, 1, 2], force.head.pull) + train(124, [0, 10, 20], force.sync.pull));
};
export const art = { hold, waiting, cash, brake, empties, spread, WORK };

/** Illustrative scenery. The locations of particular plants, like the track
 * cross-section, are assumptions. No simulated input or readout uses them. */
export type Pixel = readonly [number, number, number];
export type Growth = "pine" | "oak" | "scrub" | "grass" | "stone";

const unit = (t: number) => Math.max(0, Math.min(1, t));
export function noise(x: number, z: number, channel: number) {
  let a = Math.imul(x, 173451337) ^ Math.imul(z, 1103515245) ^ Math.imul(channel, 158094437);
  a = Math.imul(a ^ (a >>> 16), 0x7feb352d);
  a = Math.imul(a ^ (a >>> 15), 0x846ca68b);
  return ((a ^ (a >>> 16)) >>> 0) / 4294967296;
}

/** Prefer dark green patches for canopy, open pixels for low growth and
 * scree. Separate the dry southwest from the higher forest belts. Outside
 * the photographs use a general palette, never an implied land survey. */
export function habitat(lon: number, lat: number, h: number, pixel: Pixel | null) {
  const mountain = lon < -103 && ((lat > 43 && h > 650) || h > 1600);
  const dry = lon < -99 && lat < 41 && h < 1600;
  const tree = mountain ? "pine" : "oak";
  let forest = mountain ? .39 : dry ? .015 : lon > -87 ? .32 : .09;
  if (pixel) {
    const [r, g, b] = pixel;
    if (b > g + 10 && b > r + 14 || Math.min(r, g, b) > 210)
      return { tree, forest: 0, bare: true, dry } as const;
    const green = unit((g - r + 1) / 14), dark = unit((125 - g) / 57);
    forest = green * dark * (mountain ? .81 : .68);
    if (dry) forest = .23 * forest + .016 * dark;
  }
  return { tree, forest: forest * unit((3280 - h) / 510), bare: false, dry } as const;
}

export interface Plant {
  kind: Growth;
  scale: number;
  width: number;
  turn: number;
  tone: number;
}

/** The rendering never fills the swept path of a train. The forest starts
 * beyond the normal chase camera. Only undergrowth lies on the shoulder. */
export function planting(
  i: number, j: number, fine: boolean, lon: number, lat: number, h: number, clearance: number, photo: Pixel | null,
): Plant | null {
  if (clearance < 6 || !Number.isFinite(h)) return null;
  const region = habitat(lon, lat, h, photo);
  if (region.bare) return null;
  const seed = fine ? 7 : 11;
  const use = noise(i, j, seed), tall = noise(i, j, seed + 1), radius = noise(i, j, seed + 2);
  const turn = noise(i, j, seed + 3) * Math.PI * 2;
  const tone = .69 + .76 * noise(i, j, seed + 4);
  // Patches of woodland and open ground. Leave breaks in the canopy.
  const patch = .48 + .22 * Math.sin(.51 * i + .23 * j) + .19 * Math.cos(.33 * i - .58 * j) +
    .17 * Math.sin(.18 * i - .09 * j);
  if (fine) {
    if (use > .3 + patch) return null;
    if (use < (region.dry ? .07 : .029) && patch < .64)
      return { kind: "stone", scale: .11 + .51 * tall ** 3, width: .21 + .85 * radius ** 2, turn, tone };
    if (use < .14 && clearance >= 8 && patch > .38)
      return { kind: "scrub", scale: .36 + 1.3 * tall * patch, width: .87 + 1.98 * radius, turn, tone };
    return { kind: "grass", scale: .31 + .85 * tall * patch, width: .59 + .97 * radius, turn, tone };
  }
  if (clearance < 36 || use > region.forest * unit(patch * 1.63) * unit((clearance - 36) / 46)) return null;
  if (region.tree === "pine") {
    const scale = (5.8 + 16.5 * tall) * unit(.56 + (clearance - 36) / 112);
    return { kind: "pine", scale, width: scale * (.265 + radius * .27), turn, tone };
  }
  const scale = (5 + 10 * tall) * (region.dry ? .57 : 1);
  return { kind: "oak", scale, width: scale * (.83 + radius * .78), turn, tone };
}

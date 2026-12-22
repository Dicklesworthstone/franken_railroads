/** The Mojave line as the simulator's own modules expect it, unpacked from data/stage/line.json. */
export interface CarModel {
  id: string;
  model: string;
  family: string;
  size: { length: number; width: number; height: number; centers: number | null; diameter: number | null; barrel: number | null };
  dimensions: { light_lb: number; limit_lb: number };
  source: { url: string };
}
export interface Line {
  edition: string;
  source: any;
  engine: any;
  cars: CarModel[];
}
export async function loadLine(url: string): Promise<Line> {
  // Better to say it didn't load than to wait for ever.
  const answer = await fetch(url, { signal: AbortSignal.timeout(45_000) });
  if (!answer.ok) throw Error(`The line data answered ${answer.status}`);
  const { edition, end, path: columns, knots, arcs, cross, grade_limit, engine, cars } = await answer.json();
  const running = [0, 0, 0, 0];
  const path = (columns[0] as number[]).map((_, i) => running.map((v, k) => (running[k] = v + columns[k][i])).map((v) => v / 100));
  // The solver checks that the curve and the profile end at exactly the same place.
  path.at(-1)![0] = end;
  return { edition, engine, cars, source: { path, knots, arcs, cross, grade_limit } };
}

// Runs the README's four distributed-power trials with the project's own solver and keeps the force in
// every coupler at 10 Hz, in whole kilonewtons. Needs data/simulator.html for its route, locomotive and car.
//   node web/data/record-forces.cjs
const fs = require("node:fs")
const { join } = require("node:path")
const tools = join(__dirname, "../../tools/public_rail")
const { simulate } = require(join(tools, "axles.js"))
const { orient, evaluate } = require(join(tools, "pass_run.js"))
const html = fs.readFileSync(join(__dirname, "simulator.html"), "utf8")
const read = (id) => JSON.parse(html.split('id="' + id + '">')[1].split("</script>")[0])
const { engine, models } = read("payload")
const car = models.find((x) => x.id === "28600-gallon-crude-oil-tank-car")
const route = orient(read("relief").route, false)
const train = { engines: 3, cars: 18, load: 0.8, mph: 18, rolling: 0.002, efficiency: 0.33 }
const changes = [[4, 0], [6, -0.5]]
const spread = { mid: 1, rear: 1, after: 9, loading: 0, changes }
const plans = {
  head: { mid: 0, rear: 0, after: 0, delay_s: 0, loading: 0, changes },
  sync: { ...spread, delay_s: 0 },
  late1: { ...spread, delay_s: 1 },
  late4: { ...spread, delay_s: 4 },
}
// The README's table, as [peak pull kN, peak compression kN]. A run that disagrees isn't recorded.
const published = { head: [1090.9, 770.0], sync: [377.3, 377.3], late1: [500.8, 483.5], late4: [425.2, 929.2] }

const out = { period_s: 0.1, seconds: 12, plans: {} }
for (const [name, power] of Object.entries(plans)) {
  const r = simulate(route, evaluate(route, engine, car, train), engine, car, train, 60889, { coupling: {}, power })
  if (r.reason) throw Error(name + " stopped early: " + r.reason)
  const { peak } = r.coupling
  const kN = [peak.draft_N, peak.buff_N].map((n) => (n / 1000).toFixed(1))
  if (kN.join() !== published[name].map((n) => n.toFixed(1)).join()) throw Error(name + ": " + kN + " but the README has " + published[name])
  const frames = r.frames.filter((_, i) => i % 5 === 0)
  const field = Object.keys(frames[1].vehicles).find((k) => /force/i.test(k))
  if (!field) throw Error("No link forces among " + Object.keys(frames[1].vehicles))
  out.plans[name] = {
    peak: { pull: +kN[0], pull_link: peak.draft_link, pull_s: peak.draft_s, push: +kN[1], push_link: peak.buff_link, push_s: peak.buff_s },
    force: frames.map((f) => (f.vehicles?.[field] ?? []).map((n) => Math.round(n / 1000))),
    mph: frames.map((f) => +(f.speed_mps / 0.44704).toFixed(2)),
  }
  console.log(name, field, "links", frames[1].vehicles[field].length, "frames", frames.length, "first", frames[0].vehicles?.[field]?.length, "peaks", kN.join(" / "), JSON.stringify(peak), "heavy at", r.coupling.masses_kg.flatMap((m, i) => (m > 150000 ? [i + 1] : [])).join())
}
fs.writeFileSync(join(__dirname, "recorded/forces.json"), JSON.stringify(out) + "\n")

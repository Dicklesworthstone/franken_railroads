"""Turns the readings film_scene.mjs saved beside each frame into web/data/recorded/cutaway.json,
and the simulator's corridor into web/data/recorded/profile.json.

    python3 web/scripts/cutaway_readings.py <folder of takes> <simulator.html> web/data/recorded
"""
import json
import re
import sys

takes, page, out = sys.argv[1:]
num = lambda s: float(s.replace(",", "").replace("−", "-"))


def grab(pattern, text):
    m = re.search(pattern, text)
    if not m:
        raise SystemExit(f"No match for {pattern} in: {text[:300]}")
    return [num(g) for g in m.groups()]


def torque(text):
    """Shaft torque in N·m. In free play the page prints no torque, because none is transmitted."""
    m = re.search(r"Full trial [\d.]+ s · [A-Za-z ]+ · (-?[\d.,]+) N·m", text)
    return [num(m[1])] if m else [0.0]


READ = {
    "brakes": lambda r: grab(r"^([\d.]+)", r["time"]) + grab(r"· ([\d.,-]+) psi · ([\d.,-]+) mm", r["title"]),
    "slide": lambda r: grab(r"^([\d.]+)", r["time"]) + grab(r"car ([\d.,-]+) m/s · rim ([\d.,-]+) m/s", r["panels"][2]),
    "geared": lambda r: grab(r"Full trial ([\d.]+) s", r["panels"][1]) + torque(r["panels"][1]),
    "suspension": lambda r: grab(r"Full trial ([\d.]+) s · ([\d.,]+) kN vertical", r["panels"][0]),
    "crosslevel": lambda r: grab(r"Full trial ([\d.]+) s · Load and travel · left ([\d.,]+) kN .*?/ right ([\d.,]+) kN", r["panels"][0]),
    "separation": lambda r: grab(r"Full trial ([\d.]+) s · left ([\d.,]+) kN", r["panels"][0])
    + grab(r"([\d.,]+)", r["right"]) + (grab(r"Gap ([\d.,]+)", r["right"]) if "Gap" in r["right"] else [0.0]),
}
result = {}
for name, read in READ.items():
    rows = json.load(open(f"{takes}/{name}/rows.json"))
    try:
        result[name] = [read(r) for r in rows]
    except (SystemExit, AttributeError) as e:
        print(name, "FAILED", e, "| panel:", rows[0]["panels"][1 if name == "geared" else 0][:500])
        continue
    print(name, len(rows), "first", result[name][0], "mid", result[name][len(rows) // 2], "last", result[name][-1])
json.dump({"fps": 24, "scenes": result}, open(f"{out}/cutaway.json", "w"), separators=(",", ":"))

html = open(page, encoding="utf8").read()
a = html.find('id="relief">') + len('id="relief">')
route = json.loads(html[a : html.find("</script>", a)])["route"]
knots = [[round(s), round(z, 1)] for s, z in route["knots"]]
json.dump({"knots": knots, "loop_m": route["cross"], "rise_m": route["rise"], "features": len(route["arcs"])}, open(f"{out}/profile.json", "w"), separators=(",", ":"))
top = max(knots, key=lambda k: k[1])
print("profile", len(knots), "from", knots[0], "to", knots[-1], "summit", top, "loop", route["cross"], route["rise"])

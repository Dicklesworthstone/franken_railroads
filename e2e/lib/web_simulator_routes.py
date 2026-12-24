"""BDX-0127. Read the emitted pages, independent weekly series and real trip reports."""
from collections import Counter
from datetime import date
from decimal import Decimal, ROUND_HALF_UP
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import time
from urllib.parse import urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parent))
from web_artifacts import BrowserRun, ROOT, WEB, executable, read, require, save, sha
sys.path.insert(0, str(WEB / "scripts"))
from national_routes import read as unpack

NETWORK = "/simulator/"
TRAIN = NETWORK + "train/"
BOOKMARKS = ["#motion", "#mojave", "#axles", "#coupled", "#distributed", "#brakes", "#slide",
             "#suspension", "#crosslevel", "#separation", "#geared", "#freight", "#sheet", "#work"]
HOME = [NETWORK, TRAIN, *(TRAIN + s for s in ("#suspension", "#crosslevel", "#brakes", "#freight"))]
ROADS = ["CN", "BNSF", "UP", "CSXT", "NS", "CPKC"]
CARS = dict(Intermodal=220, Manifest=90, Coal=115, Grain=110, Automotive=70)
SIZES = ["1080x720", "1350x900", "1440x900", "1536x864", "1920x1080", "768x1024",
         "390x844", "844x390", "320x640", "640x320", "320x568", "568x320"]
WEEKS = ["2017-03-29", "2025-05-07", "2025-05-14", "2026-11-25"]
OPENING_MS = 241920000  # 40% of the simulated week
CHARTS = {"pair": 423, "single": 424, "return": 423, "rounding": 272,
          "one": 421, "gap-left": 422, "gap-right": 425, "zero": 426}
DAMAGE = {"lost-route": "Missing terminal routes.", "short-speed": "Invalid weekly readings for CN.",
          "short-facts": "Incomplete network array state."}
CASES = {
    "check_public_entries": (["home" + p for p in HOME] + ["saved" + h for h in BOOKMARKS] +
                             ["map", "map#unlisted", "map#ride", "map#freight-other", "map#//elsewhere", "history"]),
    "reach_car_seven": ["home" + TRAIN + "#freight", "saved#freight", "train",
                        *("train" + h for h in BOOKMARKS), "map-to-train"],
    "operate_map": [size + "/" + road for size in SIZES for road in ["all", *ROADS]],
    "read_dated_reports": WEEKS + ["rapid-switch", "missing-routes.json", *DAMAGE],
    "compare_charts": list(CHARTS),
    "keyboard_recovery": ["default-1350", "keyboard-1350", "default-390", "keyboard-390",
                          "wrong-id", "broken-clock", "worker-error", "lost-reply", "stalled-report",
                          "ride-escape", "ride-back"],
}
ARGS = ["replay-corridor", "--scenario", "trip.json"]
BASIS = dict(edition="BDX-0109", weeks=WEEKS, ordered_minimum_miles=50, train_sizes=CARS, hit_grid=[5, 5],
             motion="reduced", serving="loopback only", selection=CHARTS, native_sample="most links per active group",
             wasm_target="wasm32-wasip1", wasm_profile="release", engine_recipe="web/engine/build.sh",
             native_scenario=ARGS, fresh=["keyboard_recovery"],
             evidence="Installed binaries, current sources and available dependency files. No rebuild attestation.",
             native_build=os.environ.get("FRR_NATIVE_BUILD", "installed xtask, compiler options unrecorded"),
             native=str(Path(os.environ.get("FRR_NATIVE", ROOT / "target/debug/xtask")).resolve()))
DEFECT = dict(first_differing_field="pair.online", expected="55,224", observed="27,612")
PUBLIC = Path(os.environ.get("FRR_PUBLIC", "/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20")).resolve()
DATABASES = ["atlas/rail.sqlite", "service/service.sqlite"]
NATIONAL = WEB / "data/national"


def encode(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def digest(data):
    return hashlib.sha256(data).hexdigest()


class PortalRun(BrowserRun):
    rebuild = frozenset(BASIS["fresh"])

    def inventory(self):
        hashes = super().inventory()
        require((WEB / "engine/src/public_corridor.rs").samefile(ROOT / "xtask/src/public_corridor.rs"),
                "different implementations of the corridor command")
        for path in [PUBLIC / name for name in DATABASES] + [executable(BASIS["native"]), executable("b3sum")]:
            hashes[str(path)] = sha(path)
        manifests = [Path(BASIS["native"]).with_suffix(".d")]
        if os.environ.get("BUILD_SSD"):
            manifests.append(Path(os.environ["BUILD_SSD"]) / "frr-web-target/wasm32-wasip1/release/frr-web.d")
        for manifest in manifests:
            if manifest.is_file():
                hashes[str(manifest)] = sha(manifest)
        return hashes


def regenerated(folder, inventory):
    """Run the same read-only generators in a new output directory, never in web/data."""
    built = folder / "site"
    out = folder / "regenerated"
    inputs = [sha(PUBLIC / name) for name in DATABASES]
    require(not out.exists(), "regeneration must start empty")
    for script, args in (("national_data", DATABASES), ("national_routes", [])):
        cmd = [sys.executable, "-IB", str(WEB / "scripts" / (script + ".py")), *map(str, args), str(out)]
        with (folder / (script + ".stdout")).open("xb") as stdout, (folder / (script + ".stderr")).open("xb") as stderr:
            # The scripts use SQLite URI filenames. Keep those arguments fixed even
            # when a volume name contains punctuation reserved in URI queries.
            child = subprocess.run(cmd, cwd=PUBLIC, stdout=stdout, stderr=stderr, timeout=1800)
        save(folder / (script + ".invocation.json"), dict(argv=cmd, cwd=str(PUBLIC), exit=child.returncode))
        require(child.returncode == 0, script + " failed")
    require(inputs == [sha(PUBLIC / name) for name in DATABASES], "source database changed")
    emitted = {str(p.relative_to(out)): sha(p) for p in out.rglob("*") if p.is_file()}
    served = {k: v for k, v in inventory["data"].items() if k != "frr.wasm"}
    prefix = inventory["tiles"]
    served.update({"tiles/" + p.name: prefix + "/" + p.name for p in (built / prefix[1:]).iterdir()})
    require(emitted.keys() == served.keys() and len(emitted) == 250 and inventory["details"] == 245,
            "wrong national output inventory")
    require(set(inventory["received"]) == set(served.values()) | {inventory["data"]["frr.wasm"]},
            "incomplete HTTP inventory")
    require(inventory["received"][inventory["data"]["frr.wasm"]] == sha(WEB / "engine/dist/frr.wasm"),
            "wrong served engine")
    for key, path in served.items():
        require(sha(built / path[1:]) == emitted[key] == sha(NATIONAL / key) == inventory["received"][path],
                "different national data " + key)
    save(folder / "national.json", dict(source=inputs, emitted=emitted, served=served,
         fleet=sha(NATIONAL / "fleet.json"), unreferenced=["lines.bin", "tiles/*.bin"]))


def navigation(name, row, check):
    def train(view, fragment):
        check("edition", "BDX-0109", view["edition"])
        check("rendered", True, view["canvases"] > 0)
        if fragment in ("#sheet", "#work", "#freight"):
            check("panel", fragment[1:], view["dialog"])
            return
        lens = {"#brakes": "brake", "#slide": "tread", "#crosslevel": "ride", "#suspension": "ride",
                "#separation": "ride", "#geared": "motor", "#mojave": "wide"}.get(fragment, "cab")
        check("lens", lens, view["lens"])
        check("depth", {"#crosslevel": "8", "#separation": "10"}.get(fragment, "5"), view["rideDepth"])
        if fragment in ("", "#motion"):
            check("cab", ["true", "true", "call"], [view["pass"], view["close"], view["mode"]])
        if fragment in ("#suspension", "#crosslevel"):
            check("dip", "right" if fragment == "#crosslevel" else "both", view["dipSide"])

    def network(view):
        check("network", [True, False, True], [view["renderer"], view["train"], view["state"] in ("busy", "done")])

    if name == "history":
        for key in ("start", "back"):
            network(row[key])
        for key, fragment in zip("abcde", ["#brakes", "#suspension", "#brakes", "#brakes", "#suspension"]):
            train(row[key], fragment)
        train(row["bare"], "")
        return
    if name.startswith(("saved", "map")) and "url" in row:
        url = urlsplit(row["url"])
        check("query", "scene=7&source=a%2Fb&n=1&n=2", url.query)
        check("path", TRAIN if name.startswith("saved") else NETWORK, url.path)
        check("host", "127.0.0.1", url.hostname)
        check("fragment", "" if name == "map#ride" else name.partition("#")[2], url.fragment)
    if name == "home" + NETWORK or "map" in row:
        network(row.get("map", row))
        if name != "map-to-train":
            return
    view = row.get("view", row)
    train(view, name[len(name.partition("#")[0]):])
    if name.endswith("#freight"):
        car = row.get("car", view.get("car"))
        before = "Car 7 · Load\nNo arrival\nMill due 09:38\nPending at 13:40\nOverdue by 242 min at 13:40"
        after = "Car 7 · Load\nLate\nMill due 09:38\n11:15:58.997\n97 min 58.997 s late"
        check("car seven", [before, before, after], [car["start"], car["first"], car["changed"]])

def targets(regions):
    errors = []
    width, height = regions["viewport"]
    for name in ("in", "out", "fit"):
        for key in ("button", "icon"):
            grid = regions["controls"][name][key]
            if not (0 <= grid["x"] < grid["x"] + grid["width"] <= width and
                    0 <= grid["y"] < grid["y"] + grid["height"] <= height and
                    grid["receivers"] == [name] * 25):
                errors.append(name + "." + key)
    area = regions["map"]
    if not regions["report"]:
        errors.append("report")
    if not regions["week"] or regions["overflow"] or regions["clipped"]:
        errors.append("week or overflow")
    if not area["hit"] or area["width"] < 300 or area["height"] < 150:
        errors.append("map")
    return errors


def zoomed(home, changed, factor):
    # Chromium lays out widths in 1/64 CSS-pixel units. Bound the two
    # independently quantized widths, then compare pixels per indicated mile.
    a, b = (x["width"] / x["miles"] for x in (home, changed))
    resolution = (factor / home["miles"] + 1 / changed["miles"]) / 64
    return a > 0 and abs(b - factor * a) <= resolution


def map_controls(folder, name, row, check):
    size, road = name.split("/")
    before = row["before"]
    check("viewport", list(map(int, size.split("x"))), before["viewport"])
    check("targets", [], targets(before))
    check("selection", road, before["carrier"])
    home = row["home"]
    for action, factor in (("zoomIn", 2), ("zoomOut", 1), ("away", 2), ("fit", 1)):
        check(action, True, zoomed(home, row[action], factor))
    check("fit positions", home["marks"], row["fit"]["marks"])
    check("actual geometry", True, len(home["marks"]) > 1 and row["zoomIn"]["marks"] != home["marks"])
    if road == "all":
        return
    check("scrolled targets", [], targets(row["scrolled"]))
    check("scrolled", True, row["scrolled"]["scroll"] > 0)
    if road != "CN":
        return
    check("capture", row["picture"], sha(folder / (size + "-CN.png")))
    check("about", [True, True, "about"], [row["about"]["focus"], row["about"]["canRead"], row["returned"]])
    for word in ("220 units", "90 cars", "115 cars", "110 cars", "70 cars", "50 route miles", "system average",
                 "repeating week", "conflicts", "CP and KCS"):
        check("assumption " + word, True, word in row["about"]["assumptions"])
    inputs = row["inputs"]
    for action, factor in (("wheel", math.exp(.0016 * 220)), ("keysFit", 1), ("keyZoom", 1.6),
                           ("pinch", 64 / 35), ("tapFit", 1)):
        check(action, True, zoomed(home, inputs[action], factor))
    for key in ("keysFit", "tapFit"):
        check(key + " positions", home["marks"], inputs[key]["marks"])
    for action, dx, dy in (("keyPan", -80, 0), ("drag", 37, 11)):
        moved = inputs[action]["marks"]
        common = moved.keys() & home["marks"].keys()
        check(action + " presence", True, len(common) >= 2)
        for key in common:
            # The marks are stored in tenths of a pixel. An integer shift
            # should move both rounded endpoints by exactly that integer.
            x, y = home["marks"][key]
            check(action + "." + key, [round(x+dx, 1), round(y+dy, 1)], [round(v, 1) for v in moved[key]])
    if size == "1350x900":
        bad = row["faults"]
        check("intercept", True, "in.button" in targets(bad["covered"]))
        check("ignored", True, "report" in targets(bad["ignored"]))
        check("inert click", False, zoomed(bad["before"], bad["after"], 2))
        check("inert control", bad["before"], bad["after"])

def fmt(n, places=None):
    if n is None:
        return "n/a"
    decimals = 2 if places is None else places
    rounded = Decimal(str(n)).quantize(Decimal(1).scaleb(-decimals), rounding=ROUND_HALF_UP)
    text = f"{rounded:,.{decimals}f}"
    return text.rstrip("0").rstrip(".") if places is None else text


def pretty(iso):
    d = date.fromisoformat(iso)
    return f"{d:%b} {d.day}, {d.year}"


def total(values, mean=False):
    valid = [Decimal(str(v)) for v in values if v is not None]
    if valid:
        return float(sum(valid) / len(valid) if mean else sum(valid))
    return None


def normalize(s):
    return re.sub(r"\byard\b|[^a-z]", "", s.lower())


def kind(name):
    if name in ("Containers", "Trailers"):
        return "Intermodal"
    if name == "Motor Vehicles and Equipment":
        return "Automotive"
    return name if name in ("Grain", "Coal") else "Manifest"


class Source:
    def __init__(self):
        reports = read(NATIONAL / "service.json")
        self.dates, self.series = reports["weeks"], reports["series"]
        self.terminals = read(NATIONAL / "terminals.json")
        self.routes = read(NATIONAL / "routes.json")["routes"]
        self.header, self.net = unpack(NATIONAL / "lines.bin.gz")
        self.net.update(unpack(NATIONAL / "facts.bin.gz")[1])
        self.links = {}
        for r in self.routes:
            road = r["road"]
            links = []
            miles = 0
            for arc in r["legs"]:
                j = abs(arc) - 1
                rights = self.net["rights"][j] & (1 << self.header["roads"].index(road))
                require(rights and self.header["nets"][self.net["net"][j]] in "MSY", "ineligible track")
                a, b = self.net["a"][j], self.net["b"][j]
                start, end = (a, b) if arc > 0 else (b, a)
                miles += self.net["miles"][j]
                links.append({"arc": self.net["arc"][j], "from": self.net["nodeid"][start],
                              "to": self.net["nodeid"][end], "mm": (1609344*self.net["miles"][j]+500)//1000})
            if not links:
                start, end = (self.terminals[road][r[k]] for k in ("from", "to"))
                require(r["from"] != r["to"] and start and end and
                        (start["x"], start["y"]) == (end["x"], end["y"]), "empty route between different places")
            require(all(a["to"] == b["from"] for a, b in zip(links, links[1:])), "discontinuous route")
            require(miles == round(r["miles"]*1000), "wrong miles")
            key = (road, r["from"], r["to"])
            if miles >= 50000:
                require(key not in self.links, "duplicate route")
                self.links[key] = links
        require((len(self.dates), len(self.routes), len(self.links)) == (505, 622, 616), "different source revision")

    def reporters(self, road, i):
        if road == "CPKC" and self.dates[i] <= "2025-05-07":
            return ["CP", "KCS"]
        return ["CSX" if road == "CSXT" else road]

    def weekly(self, road, i):
        who = self.reporters(road, i)
        def readings(field, prefix):
            return [next((series[i] for name, series in self.series[w][field].items()
                          if name.startswith(prefix)), None) for w in who]

        def details(field, suffix):
            return [{name.removesuffix(suffix): values[i] for name, values in self.series[w][field].items()
                     if name.endswith(suffix)} for w in who]

        by_type = details("held", " / Total")
        by_commodity = details("carloads", " / Originated")
        rows = {"Speed · mph": readings("speed", "System"), "Dwell · h": readings("dwell", "System")}
        system = total(rows["Speed · mph"], True)
        dwell = total(rows["Dwell · h"], True)
        operations = {}
        for k, cars in CARS.items():
            own = readings("speed", k)
            if len(who) > 1:
                rows[k + " · mph"] = own
            count = total(v for units in by_commodity for label, v in units.items() if kind(label) == k)
            mph = total(own, True)
            fallback = mph is None and system is not None
            if fallback:
                mph = system
            operations[k] = (mph, count, fallback)
        rows["Cars on line"] = [self.series[w]["online"]["Total"][i] for w in who]
        rows["Held per day"] = [total(held.values()) for held in by_type]
        rows["Originated"] = [total(units.values()) for units in by_commodity]
        terminals = {}
        for name in self.terminals[road]:
            found = [(x[i], w) for w in who for label, x in self.series[w]["dwell"].items()
                     if normalize(name) == normalize(label) and x[i] is not None]
            terminals[name] = found[0] if found else (None, "System dwell used" if dwell is not None else "No applicable dwell")
        return dict(reporters=who, rows=rows, speed=system, dwell=dwell, online=total(rows["Cars on line"]),
                    held=total(v for h in by_type for v in h.values()), origins=total(rows["Originated"]),
                    detail=dict(held=by_type, origins=by_commodity), ops=operations, terminals=terminals)

    def chart(self, road, i, row, check):
        parts, series, xys = [], [], []
        for j, iso in enumerate(self.dates):
            who = self.reporters(road, j)
            values = {w: next(a[j] for k, a in self.series[w]["speed"].items() if k.startswith("System")) for w in who}
            measured = " + ".join(w for w, v in values.items() if v is not None)
            series.append((measured, total(values.values(), True)))
            if measured:
                if not parts or parts[-1][0] != measured or parts[-1][1][-1]+1 != j:
                    parts.append((measured, []))
                parts[-1][1].append(j)
        values = [v for _, v in series if v is not None]
        low, high = math.floor(min(values)), math.ceil(max(values))
        check("axis", [str(high), str(low)], row["axis"])
        for j, (_, v) in enumerate(series):
            x = 26 + j*267/(len(series)-1)
            y = None if v is None else 82 - (v-low)*74/(high-low)
            xys.append((x, y))
        check("paths", [p for p, _ in parts], [p for p, _ in row["paths"]])
        for (p, indices), (_, path) in zip(parts, row["paths"]):
            coords = re.findall(r"[ML]([\d.]+) ([\d.]+)", path)
            check("path " + p + " length", len(indices), len(coords))
            check("single move", 1, path.count("M"))
            for j, (cx, cy) in zip(indices, coords):
                x, y = xys[j]
                # Chart serializes to hundredths of a viewBox unit.
                if abs(float(cx)-x) > .005000001 or abs(float(cy)-y) > .005000001:
                    check(self.dates[j] + " graph point", [x, y], [float(cx), float(cy)])
                    break
        x, y = xys[i]
        check("cursor", True, abs(float(row["cursor"])-x) <= .005000001)
        if y is None:
            check("missing marker", None, row["marker"])
        else:
            stamp, cx, cy = row["marker"]
            check("marker", self.dates[i], stamp)
            check("position", True, abs(float(cx)-x) <= .005000001 and abs(float(cy)-y) <= .005000001)
        def label(name):
            return name + " mean" if "+" in name else name or "No reading"
        periods = [(0, 424), (424, 505)] if road == "CPKC" else [(0, 505)]
        legend = []
        for start, end in periods:
            name = " + ".join(self.reporters(road, start))
            count = sum(bool(r) for r, _ in series[start:end])
            extra = "".join(pretty(self.dates[j]) + " uses " + series[j][0] + " only" for j in range(start, end)
                            if series[j][0] and series[j][0] != name)
            legend.append(f"{label(name)} · {count}/{end-start} weeks{pretty(self.dates[start])} to {pretty(self.dates[end-1])}{extra}")
        check("coverage", legend, row["legend"])
        group, speed = series[i]
        for key in ("title", "alternative", "caption"):
            check(key, f"{pretty(self.dates[i])} · {label(group)} · {fmt(speed, 1)} mph", row[key])

    def census(self, i, replay=False, now=OPENING_MS):
        """Count solved routes independently from their repetitions at the paused clock."""
        reports = {r: self.weekly(r, i) for r in ROADS}
        active, events, running, held = Counter(), 0, Counter(), Counter()
        requests, samples = {}, {}
        day = pretty(self.dates[i])
        for road, source in reports.items():
            routes = [(a, b, path) for (r, a, b), path in self.links.items() if r == road]
            waits = {}
            for name, (dwell, _) in source["terminals"].items():
                hours = source["dwell"] if dwell is None else dwell
                if hours is not None:
                    waits[name] = math.floor(hours*3600000+.5)
            for ordinal, (k, cars) in enumerate(CARS.items()):
                mph, units, _ = source["ops"][k]
                if not mph or mph <= 0 or not units or units <= 0:
                    continue
                pace = math.floor(mph*1000+.5)
                interval = 604800000 / (units / cars / len(routes))
                for j, (src, dst, links) in enumerate(routes):
                    if src not in waits or dst not in waits:
                        continue
                    active[road, k] += 1
                    count = 6*len(links)
                    events += count
                    mm = sum(link["mm"] for link in links)
                    leg = -(-((mm + cars*20000)*3600000000)//(pace*1609344))
                    phase = ((j*.6180339887 % 1 + ordinal*.137) % 1) * interval
                    # Counts in half-open intervals. A rear clearing now is already at the terminal.
                    def departures(t):
                        return math.floor((t-phase)/interval)
                    running[road] += departures(now) - departures(now-leg)
                    held[road, dst] += departures(now-leg) - departures(now-leg-waits[dst])
                    if replay:
                        ref = f"{road} {k.lower()} train, {src} to {dst}, week of {day}"
                        doc = dict(schema="frr.structural-cycle/v1", reference=ref, links=links, cars=cars,
                                   length_mm=20000, tare_kg=30000, payload_kg=90000, milli_mph=pace,
                                   destination_ms=waits[dst], origin_ms=waits[src],
                                   expected_cycle_ms=2*leg+waits[dst]+waits[src])
                        raw = encode(doc)
                        key = digest(encode([ARGS, {"trip.json": raw.decode()}]))
                        require(key not in requests, "duplicate trip " + ref)
                        requests[key] = count
                        name = road + "-" + k.lower()
                        if i == len(self.dates)-1 and (name not in samples or
                                (-len(links), raw) < (-samples[name][0], samples[name][1])):
                            samples[name] = len(links), raw, key
        result = dict(now=now, events=events, trips=active.total(), active=active, running=running, held=held,
                      inputs=requests, samples=samples, reports=reports)
        if i in (0, 504):
            require((active.total(), events, len(active)) == ((3080, 8850300, 30) if not i else (2990, 8572212, 29)),
                    "pinned census changed")
        return result


def native(folder, inputs, trip, pairs, check):
    """Independently compare each longest real group against the identified native command."""
    check("sample roster", sorted(inputs), sorted(trip["samples"]))
    plan = read(folder.parent / "plan.json")["breakdown"]
    runner = executable(plan["basis"]["native"])
    b3sum = executable("b3sum")
    require(runner == Path(BASIS["native"]) and runner.is_file(), "unexpected native program")
    def verify_programs():
        for path in (runner, b3sum):
            require(sha(path) == plan["sha256"][str(path)], "program changed since plan " + str(path))
    verify_programs()
    commands = []
    for name, (n, raw, key) in sorted(inputs.items()):
        sample = folder / name
        require((sample / "trip.json").read_bytes() == raw, "changed scenario " + name)
        args = [str(runner), *ARGS]
        began = time.monotonic_ns()
        result = subprocess.run(args, cwd=sample, capture_output=True, timeout=360)
        elapsed = (time.monotonic_ns()-began)//1000000
        for label, payload in (("stdout", result.stdout), ("stderr", result.stderr)):
            with (sample / ("native." + label)).open("xb") as stream:
                stream.write(payload)
        require(result.returncode == 0 and not result.stderr, "native failure " + name)
        actual = trip["samples"][name]
        check(name + ".exit", result.returncode, actual["code"])
        check(name + ".scenario", digest(raw), actual["input"])
        check(name + ".stdout", digest(result.stdout), actual["output"])
        check(name + ".bytes", True, result.stdout == (sample / "wasm.stdout").read_bytes()
              and result.stderr == (sample / "wasm.stderr").read_bytes())
        check(name + ".pair", digest(encode([0, result.stdout.decode(), "", {}])), pairs[key])
        doc, out = read(sample / "trip.json"), read(sample / "native.stdout")
        b3 = subprocess.check_output([str(b3sum), "--no-names", "trip.json"], cwd=sample,
                                     text=True, timeout=30).strip()
        check(name + ".input", b3, out["input"])
        check(name + ".reference", doc["reference"], out["reference"])
        check(name + ".schema", "frr.corridor-replay/v1", out["schema"])
        check(name + ".scope", "hypothetical movement with supplied proxy speed and terminal times", out["scope"])
        check(name + ".reality", "no-claim", out["reality"])
        check(name + ".cycle", doc["expected_cycle_ms"], out["cycle_ms"])
        mm = sum(link["mm"] for link in doc["links"])
        cars = doc["cars"]
        transit = (doc["expected_cycle_ms"]-doc["origin_ms"]-doc["destination_ms"])//2
        for leg, start, end, gross in (("loaded", 0, doc["links"][-1]["to"], 120000),
                                      ("empty", transit+doc["destination_ms"], doc["links"][0]["from"], 30000)):
            item = out[leg]
            arcs = [l["arc"] for l in doc["links"]]
            want = dict(arcs=arcs if leg == "loaded" else arcs[::-1], terminal=end, start_ms=start,
                        rear_clear_ms=start+transit, events=3*n, distance_mm=mm, cars_arrived=cars,
                        car_mm=str(cars*mm), gross_kg_mm=str(gross*cars*mm))
            for field, value in want.items():
                check(f"{name}.{leg}.{field}", value, item[field])
            check(name + "." + leg + ".trace", True, bool(re.fullmatch(r"[0-9a-f]{64}", item["trace"])
                                                          and int(item["trace"], 16)))
        commands.append(dict(argv=args, cwd=name, exit=result.returncode, ms=elapsed, wasm_ms=actual["ms"],
                             request=key, report=sha(sample / "native.stdout")))
    verify_programs()
    save(folder / "native.json", dict(sha256=sha(runner), calls=commands))


NAMES = dict(BNSF="BNSF Railway", UP="Union Pacific", CSXT="CSX", NS="Norfolk Southern", CN="CN", CPKC="CPKC")


def weekly_table(source, row, check):
    who, numbers = source["reporters"], source["rows"]
    check("published", [["Measure", *who]] + [[label, *map(fmt, vals)] for label, vals in numbers.items()], row["raw"])
    for name, categories in source["detail"].items():
        labels = sorted({k for raw in categories for k in raw})
        check(name + " observations", [["Category", *who]] +
              [[label, *(fmt(raw.get(label)) for raw in categories)] for label in labels], row[name])
        coverage = ", ".join(f"{r} {sum(x is not None for x in raw.values())}/{len(raw)}"
                             for r, raw in zip(who, categories))
        prefix = "each train type" if name == "held" else "for the week"
        check(name + " coverage", True, prefix + " (" + coverage + ")" in row["notes"][3])
    for text in ("Total", "carloads, containers and trailers", "An n/a is missing, a zero is reported"):
        check("counts " + text, True, text in row["notes"][3])
    expected = []
    fallback = False
    for kind, (speed, count, used) in source["ops"].items():
        daily = None if count is None or not speed or speed < 0 else Decimal(str(count)) / (7 * CARS[kind])
        fallback |= used
        expected.append([kind, fmt(speed, 1) + ("*" if used else ""), fmt(count),
                         "<0.1" if daily and 0 < daily < Decimal(".05") else fmt(daily, 1)])
    check("departures", expected, row["kinds"])
    check("system fallback", fallback, "System average used" in row["notes"][4])
    check("daily basis", True, "assumed train size and seven days" in row["notes"][4])
    check("synthetic", True, "system dwell elsewhere" in row["notes"][5] and "simulated" in row["notes"][5])
    if len(who) > 1:
        def count(field):
            return sum(v is not None for v in numbers[field])
        for text in ("simple means", f"speed uses {count('Speed · mph')} of 2, dwell {count('Dwell · h')} of 2",
                     "Counts add reported values only", "A car can appear in both reports"):
            check(text, True, text in row["notes"][1])
    elif who == ["CPKC"]:
        check("change", True, "one system from May 14, 2025" in row["notes"][1])
    else:
        check("one reporter", True, "one weekly report" in row["notes"][1])


def terminals(src, census, road, row, geo, done, check):
    readings = census["reports"][road]["terminals"]
    check("yard count", sorted(readings), sorted(t[0] for t in row["terms"]))
    bars = {name: (hours, why, count) for name, hours, why, count in row["terms"]}
    for name, (hours, who) in readings.items():
        saved = fmt(hours, 1) + " h" if hours is not None else "n/a"
        actual = bars.get(name, (None, None, None))
        check(name + " dwell", [saved, who], list(actual[:2]))
        if done:
            count = census["held"][road, name]
            check(name + " trains", f"· {count} in the simulation" if count else "", actual[2])
    if not geo:
        return
    visible = {name: at for name, at in src.terminals[road].items() if at}
    check("marked terminals", sorted(visible), sorted(m[1] for m in row["marks"]))
    for carrier, name, text, radius in row["marks"]:
        h = readings[name][0]
        label = name.split(",")[0] + (" · " + fmt(h, 1) + " h" if h is not None else "")
        check(name + " label", [road, label], [carrier, text])
        check(name + " size", True, abs(float(radius) - (3 + 1.15*math.sqrt(h or 0))) <= .050000001)
    points = geo["marks"]
    check("map yards", sorted(road + "/" + name for name in visible), sorted(points))
    # Test each ordered offset independently of the fitted view centre. The SVG
    # stores tenths of a pixel and the scale bar snaps down to 1/64 CSS pixel.
    for a, u in visible.items():
        for b, v in visible.items():
            if a >= b:
                continue
            for axis, field, sign in ((0, "x", 1), (1, "y", -1)):
                miles = sign * (v[field] - u[field]) * src.header["unit"] / 1609.344
                expected = miles * geo["width"] / geo["miles"]
                observed = points[road + "/" + b][axis] - points[road + "/" + a][axis]
                if abs(observed - expected) > .101 + abs(miles)/(64*geo["miles"]):
                    check(a + "/" + b + " " + field, expected, observed)


def overview(census, row, check):
    table = [["Railroad", "mph", "Dwell · h", "Originated"]]
    for road in NAMES:
        source = census["reports"][road]
        table.append([road, fmt(source["speed"], 1), fmt(source["dwell"], 1), fmt(source["origins"])])
    check("railroads", table, row["railroads"])
    basis = ("mean of available CP and KCS" if len(census["reports"]["CPKC"]["reporters"]) > 1
             else "one system since May 14, 2025")
    check("overview basis", True, basis in row["notes"][1])
    check("reporters", True, "CSXT uses CSX. CN covers US lines." in row["notes"][1])
    check("unselected", ["The week’s reports", {}, None], [row["heading"], row["figures"], row["chart"]["marker"]])


def report(src, row, i, road, generation, census, check, geo=None, done=True):
    day = src.dates[i]
    week = "week of " + pretty(day)
    check("generation", [[str(generation), day]] * 3, row["generation"])
    check("report", [road, day, day, "Reports for the " + week, [i, week]],
          [row["road"], row["date"], row["report"], row["label"], row["slider"]])
    check("status", ["done" if done else "busy", "false" if done else "true", "false", True, False],
          [row["state"], row["busy"], row["waiting"], row["visible"], row["overflow"]])
    days, minutes = divmod(math.floor(census["now"] / 60000), 1440)
    clock = f"Day {days+1}, {minutes//60:02}:{minutes%60:02}"
    check("motion", [True, "false", clock], [row["reduced"], row["paused"], row["clock"]])
    check("paused instant", True, float(row["pausedAt"]) == census["now"])
    if done:
        check("cleared progress", "", row["pending"])
        check("completed", [fmt(census["trips"]) + " trips", fmt(census["events"]) + " kernel events"],
              row["summary"][:2])
        check("elapsed", True, len(row["summary"]) == 3 and
              bool(re.fullmatch(r"[\d,.]+ s in your browser", row["summary"][2])))
        check("trace", True, bool(re.search(r"First trace [a-f0-9]{64}$", row["trace"])))
        check("running", {r: fmt(census["running"][r]) for r in ROADS}, row["running"])
    else:
        check("pending", "", row["trace"])
    count = sum(n for (r, _), n in census["active"].items() if road == "all" or r == road)
    suffix = f" of {fmt(count)} route and train type pairs timed. Departures reuse these simulated trips."
    if done:
        check("timed", fmt(count) + suffix, row["timed"])
    else:
        check("timing", True, row["timed"].endswith(suffix) and
              0 <= int(row["timed"].split(" ")[0].replace(",", "")) <= count)
    status = row["timed"] if done else "Timing simulated trips."
    if road == "all":
        check("announcement", "All railroads, " + week + ". " + status, row["result"])
        overview(census, row, check)
        return
    source = census["reports"][road]
    check("name", NAMES[road], row["heading"])
    speed = "unavailable" if source["speed"] is None else fmt(source["speed"], 1) + " mph"
    check("announcement", f"{NAMES[road]}, {week}. System speed {speed}. {status}", row["result"])
    check("fields", ["dwell", "held", "online", "speed"], sorted(row["figures"]))
    for key, value in row["figures"].items():
        check(key, fmt(source[key], None if key == "online" else 1), value)
    names = " and ".join(source["reporters"]) + (" (US)" if road == "CN" else "")
    check("reporters", "Week of " + pretty(day) + " · " + names, row["notes"][0])
    online = "cars on line" + (" · sum" if len(source["reporters"]) > 1 else "")
    check("units", ["mph, system", "h terminal dwell", online, "trains held a day"], row["captions"])
    weekly_table(source, row, check)
    src.chart(road, i, row["chart"], check)
    terminals(src, census, road, row, geo, done, check)


def selection(src, i, generation, change, check):
    check("transition", dict(i=i, title="", status="Preparing the new week…", generation=str(generation),
          date=src.dates[i], busy="busy", label="week of " + pretty(src.dates[i]), cleared=True), change)


def chart_case(src, name, data, folder, plant, check):
    i = CHARTS[name]
    altered = name in ("one", "gap-left", "gap-right", "zero")
    sequence = list(CHARTS)
    generation = 2 + sequence.index(name) - (sequence.index("one") if altered else 0)
    check("modified readings", altered, data["changed"])
    if name == "one":
        for reporter, w, speed in (("CP", 421, None), ("CP", 422, None), ("KCS", 422, None),
                                   ("CPKC", 425, None), ("CPKC", 426, 0)):
            require(src.series[reporter]["speed"]["System"][w] != speed, "inactive fault")
            src.series[reporter]["speed"]["System"][w] = speed
    selection(src, i, generation, data["change"], check)
    layout = data["layout"]
    check("graph", True, layout["visible"] and layout["fits"] and layout["width"] > 0 and layout["height"] > 0)
    check("image", data["picture"], sha(folder / ("chart-" + name + ".png")))
    view = data["view"]
    if name == "pair" and plant == "wrong_cars":
        require(view["figures"]["online"] == DEFECT["expected"], "unexpected unplanted observation")
        view = dict(view, figures=dict(view["figures"], online=DEFECT["observed"]))
    census = src.census(i)
    report(src, view, i, "CPKC", generation, census, check, geo=data["geo"])


def dated(src, name, data, folder, check):
    i = src.dates.index(name)
    census = src.census(i, True)
    generation = 1 if name == WEEKS[-1] else 2
    report(src, data["summary"], i, "all", generation, census, check)
    check("roads", ROADS, list(data["details"]))
    for road, detail in data["details"].items():
        report(src, detail["view"], i, road, generation, census,
               lambda field, want, got: check(road + "." + field, want, got), geo=detail["geo"])
    trip = data["trip"]
    path = folder / (name + ".json")
    check("records", trip["sha256"], sha(path))
    rows = read(path)
    check("requests", [census["trips"]] * 2, [len(rows), trip["requests"]])
    check("events", census["events"], sum(n for _, _, n in rows))
    check("packet hashes", True, all(re.fullmatch(r"[0-9a-f]{64}", h) for _, h, _ in rows))
    observed = {k: n for k, _, n in rows}
    check("unique", len(rows), len(observed))
    # The key includes the date, every arc in travel order and both waits.
    # Compare all inputs, including the individual event counts.
    for key in sorted(census["inputs"].keys() | observed.keys()):
        check("input." + key, census["inputs"].get(key), observed.get(key))
    if i == len(src.dates)-1:
        native(folder, census["samples"], trip, {k: h for k, h, _ in rows}, check)
    else:
        check("no default samples", {}, trip["samples"])
    return dict(trips=census["trips"], events=census["events"], paired_requests=sha(path),
                active=len(census["active"]), native=len(census["samples"]))


def rapid(src, row, check):
    check("late error and success", {"held": 2, "released": 2, "weeks": ["Nov 25, 2026", "Mar 29, 2017"]},
          row["delays"])
    last = src.census(504)
    report(src, row["start"], 504, "CPKC", 1, last, check, done=False)
    selection(src, 0, 2, row["change"], check)
    report(src, row["middle"], 0, "CPKC", 2, src.census(0), check, done=False)
    selection(src, 504, 3, row["request"], check)
    report(src, row["end"], 504, "CPKC", 3, last, check)


def recovery(src, name, row, folder, check):
    now = OPENING_MS
    if name in ("ride-escape", "ride-back"):
        trip = row["trip"]
        interrupted = trip["interrupted"]
        check("play before boarding", "true" if name == "ride-escape" else "false", trip["playing"])
        check("interrupted ride", ["#ride", "false", "busy"],
              [interrupted["hash"], interrupted["play"], interrupted["state"]])
        if name == "ride-escape":
            now = float(interrupted["pausedAt"])
            check("advanced before boarding", True, OPENING_MS + 60000 <= now < 604800000)
        check("paused while failed", ["false", interrupted["clock"], interrupted["pausedAt"]],
              [row["before"][key] for key in ("paused", "clock", "pausedAt")])
        check("exit to retry with play disabled", ["", True, True], trip["returned"])
    census = src.census(504, now=now)
    if name.startswith("default-"):
        report(src, row["summary"], 504, "all", 1, census, check)
        report(src, row["after"], 504, "CPKC", 1, census, check)
        width = int(name.split("-")[-1])
        expected = [[w, h, tab, WEEKS[-1], "busy", "Timing trips…", True]
                    for w, h in ((320, 640), (768, 1024), (390, 844)) for tab in ("layers", "about", "roads")]
        check("visible pending trip timing", expected if width == 390 else [], row["progress"])
        if width == 390:
            turn = row["rotated"]
            check("visible map and totals after rotation", [True, True],
                  [turn["region"]["free"], turn["region"]["readable"]])
            check("centre tap", True, bool(re.fullmatch(r"\w+ \w+ train · .+ to .+", turn["tapped"])))
            check("same train from keyboard", turn["tapped"], turn["keyboard"])
        check("tab selection", ["roads", "CPKC", width, []], [row.get("focus"), row["keyboard"]["carrier"],
              row["keyboard"]["viewport"][0], targets(row["keyboard"])])
        return
    before, after = row["before"], row["after"]
    check("no stale progress", "", before["pending"])
    check("failure", ["failed", "false", False, "", [], {r: "·" for r in ROADS}],
          [before["state"], before["busy"], before["visible"], before["trace"], before["summary"], before["running"]])
    matches = {"wrong-id": "Engine reply did not match the pending request.",
               "broken-clock": "Invalid replay-corridor loaded.rear_clear_ms for ",
               "lost-reply": "Engine reply timed out.",
               "worker-error": "Could not read the engine reply."}
    fault = "broken-clock" if name in ("ride-escape", "ride-back") else name
    if fault in matches:
        if name == "lost-reply":
            check("silent worker retired", 1, row["retired"])
        if name in ("wrong-id", "worker-error"):
            check("focus after failure", [name == "worker-error", name == "wrong-id"], row["trip"]["focus"])
        check("retry returns to week selector", [True, False], row["trip"]["retry"])
        check("blocked", [True, 1, 1], [row["blocked"], row["errors"], len(row["warning"])])
        check("cause", True, len(row["warning"]) == 1 and
              row["warning"][0].startswith("National replay failed Error: " + matches[fault]))
        check("result", "Trip timing failed for the week of Nov 25, 2026. Retry trips.", before["result"])
        check("retry", "Trip timing failed. Use Retry trips above the week selector.", before["timed"])
        check("failed generation", [["1", WEEKS[-1]]] * 3, before["generation"])
        report(src, after, 504, "all", 2, census, check)
        return

    failure = row["failure"]
    if name == "stalled-report":
        check("stalled input", True, len(row["warning"]) == 1 and
              row["warning"][0].startswith("National reports unavailable Error: Weekly report download timed out."))
    if name in DAMAGE:
        # Compare the actual changed HTTP body against the matching source,
        # then require this particular defect to explain the refused load.
        altered = folder / (name + ".input")
        if name == "short-facts":
            raw = gzip.decompress((NATIONAL / "facts.bin.gz").read_bytes())
            require(gzip.decompress(altered.read_bytes()) == raw[:-10], "wrong packed truncation")
        elif name == "lost-route":
            expected = read(NATIONAL / "routes.json")
            expected["routes"].pop(0)
            require(read(altered) == expected, "wrong route changed")
        else:
            expected = read(NATIONAL / "service.json")
            expected["series"]["CN"]["speed"]["System (U.S.)"].pop()
            require(read(altered) == expected, "wrong speed changed")
        check("specific error", True, len(row["warning"]) == 1 and
              row["warning"][0].startswith("National reports unavailable Error: " + DAMAGE[name]))
    check("single failure", [1, True, True, True, False],
          [row["refused"], row["samePage"], failure["zoom"], failure["hit"], failure["train"]])
    check("retry", ["The weekly reports didn't load.", "Retry reports", "Reports unavailable", False, False, None],
          [failure["status"], failure["text"], before["label"], "report" in before, "road" in before, before["timed"]])
    check("announcement", "The weekly reports didn't load. Retry reports.", before["result"])
    check("unavailable", [[None, None]] * 3, before["generation"])
    report(src, after, 504, "CPKC", 1, census, check)
    if name.startswith("keyboard-"):
        width = int(name.split("-")[-1])
        check("keyboard image", row["image"], sha(folder / f"restored-{width}.png"))
        check("keyboard targets", [[], 0], [targets(row["keyboard"]), row["keyboard"]["scroll"]])
        check("keyboard viewport", [width, 844 if width == 390 else 900], row["keyboard"]["viewport"])
        check("zoom", True, zoomed(row["start"], row["zoom"], 1.6))
        check("fit", row["start"], row["fit"])


def compare(step, folder, data, plant):
    rows, inventory, assets = data["cases"], data["inventory"], data["assets"]
    roster = CASES[step]
    require([r["name"] for r in rows] == roster and len(set(roster)) == len(roster),
            "missing, duplicate or out-of-order case")
    events = [json.loads(s) for s in (folder / "events.jsonl").read_text().splitlines()]
    require([{"name": e["name"], "data": e["data"]} for e in events if e["name"] in roster] == rows
            and all(e["utc"].endswith("Z") for e in events), "event transcript differs")
    require(not data["external"] and not data["errors"] and data["version"], "unexpected browser traffic or errors")
    require(all(why == "net::ERR_ABORTED" for _, why in data["failures"]), "unexpected request failure")
    require(inventory["edition"] == "BDX-0109" and inventory["links"] == HOME and
            inventory["insert"] == "467a77f9f39119d14f65711cedfe3d9d676e7e0bd69d70fa11fc55a532413c2e" and
            len(inventory["images"]) == len(set(inventory["images"].values())) == 4, "public entry change")
    require(NETWORK in assets and set(inventory["data"].values()).issubset(assets), "missing map or engine")
    require(assets[inventory["data"]["frr.wasm"]] == sha(WEB / "engine/dist/frr.wasm"), "wrong replay engine")
    if step in ("check_public_entries", "reach_car_seven"):
        require("/" in assets and assets[TRAIN] == inventory["train"] != assets[NETWORK], "wrong train")
    if step == "check_public_entries":
        regenerated(folder, inventory)
    if step in ("check_public_entries", "reach_car_seven", "operate_map"):
        src = None
    else:
        src = Source()
    failures, counts = [], {}
    for row in rows:
        name, result = row["name"], row["data"]

        def check(field, want, got):
            if type(want) is not type(got) or want != got:
                failures.append(dict(first_differing_field=name + "." + field, expected=want, observed=got))

        if step in ("check_public_entries", "reach_car_seven"):
            navigation(name, result, check)
        elif step == "operate_map":
            map_controls(folder, name, result, check)
        elif name in WEEKS:
            counts[name] = dated(src, name, result, folder, check)
        elif name == "rapid-switch":
            rapid(src, result, check)
        elif step == "compare_charts":
            chart_case(src, name, result, folder, plant, check)
        elif step == "keyboard_recovery" or name == "missing-routes.json" or name in DAMAGE:
            recovery(src, name, result, folder, check)
        else:
            raise ValueError("unknown case " + name)
    return dict(checked=len(rows), violations=len(failures), first=failures[0] if failures else None,
                mismatches=failures, browser=data["version"], external=data["external"], weeks=counts)


if __name__ == "__main__":
    job = PortalRun("BDX-0127", "web_simulator_routes", "portal-browser.cjs", CASES, BASIS,
                    "wrong_cars", ("compare_charts", DEFECT), compare)
    job.names.extend(["web/scripts/ride-browser.cjs", "web/scripts/national_data.py", "web/scripts/national_routes.py",
                      "web/test/portal.test.ts", "xtask/src/public_corridor.rs", "xtask/Cargo.toml", "Cargo.lock",
                      "Cargo.toml", "rust-toolchain.toml"])
    job.main(sys.argv[1:])

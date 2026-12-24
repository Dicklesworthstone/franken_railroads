"""BDX-0128. Compare observations from a real ride to an independent ground and lifecycle oracle."""

import json
import math
from pathlib import Path
import sys

# Executed with Python isolated mode. Import just the helper next to this script.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from web_artifacts import BrowserRun, read, require, sha

CASES = {
    "load_national_ride": ["panel", "map"],
    "test_ground_coverage": ["both-missing", "recovered", "cached", "imagery-only",
                             "slope", "moved", "missing-neighbor"],
    "interrupt_and_reopen": ["above", "lineside", "cab", "chase", "pause", "seek",
                             "retry-button", "retry-escape", "retry-back", "late", "aborted"],
    "exercise_renderers": [f"{gpu}-{width}" for gpu in ("WebGPU", "WebGL2") for width in (1440, 390)],
}
# At the predeclared map time (40% into the week), the lead train near Iowa is the
# BNSF manifest on the Denver–Galesburg route. The Norfolk Southern locomotive is
# clearing Decatur. The CN through movement has enough route ahead to change windows.
IOWA = "Denver, CO to Galesburg, IL"
BASIS = dict(week="2026-11-25", width=1440, fraction=0.4, hour_for_lighting=14,
             route=IOWA, layers=["absent", "zero", "warm", "NS photo", "CN ramp",
                               "CN ramp +2850m", "UP one tile"],
             ramp="Terrarium z14: 256 m at the first pixel, +1/16 m per pixel east",
             interruptions=["button", "escape", "back", "late failure", "late success", "network abort"],
             access="loopback only, reduced motion")
FAULT = dict(first_differing_field="both-missing.feet", expected="unavailable", observed="0 ft above sea level")


def ramp_samples(lons, base):
    """Compute the continuously tiled test ramp at every five-metre station.

    This uses the prescribed PNG pixel centres, not downloaded or sampled heights.
    Mirror each end explicitly. Recompute the robust weights at each pass.
    """
    anchor = math.floor(base * 16384) * 256
    raw = [256 + (((lon + 180) / 360) * 4194304 - anchor - 0.5) / 16 for lon in lons]

    def convolve(data, sigma, weights):
        radius = sigma * 3
        kernel = [math.exp(-0.5 * (j / sigma) ** 2) for j in range(-radius, radius + 1)]
        pad = [*range(radius, 0, -1), *range(len(data)),
               *range(len(data)-2, len(data)-2-radius, -1)]
        products = [data[i] * weights[i] for i in pad]
        scale = [weights[i] for i in pad]
        out = []
        for at in range(len(data)):
            top = math.fsum(a*b for a, b in zip(kernel, products[at:at+len(kernel)]))
            bottom = math.fsum(a*b for a, b in zip(kernel, scale[at:at+len(kernel)]))
            out.append(top / bottom)
        return out

    require(len(raw) > 72, "missing station roster")
    fitted = convolve(raw, 24, [1.0] * len(raw))
    for _ in range(4):
        weights = [(1 - ((v-f) / 7) ** 2) ** 2 if abs(v-f) < 7 else 0.002 for v, f in zip(raw, fitted)]
        fitted = convolve(raw, 18, weights)
    return convolve(fitted, 8, [1.0] * len(raw))


def sample(values, station):
    index = math.floor(station / 5)
    fraction = station / 5 - index
    return values[index] * (1 - fraction) + values[index + 1] * fraction


def compare(step, folder, data, plant):
    rows, images = data["cases"], data["images"]
    failures = []
    events = [json.loads(s) for s in (folder / "events.jsonl").read_text().splitlines()]
    by_name = {row["name"]: row for row in rows}
    require([row["name"] for row in rows] == CASES[step], "missing, duplicate or out-of-order cases")
    require([e["name"] for e in events if e["name"] in by_name] == CASES[step], "missing case events")
    for name, digest in images.items():
        require(sha(folder / name) == digest, "tile fixture changed")
    for stem in ("line.", "lines.bin.", "service.", "routes.", "facts.bin.", "kits.bin.", "kits-fleet.bin."):
        require(any(p.startswith("/assets/" + stem) for p in data["assets"]), "missing browser input " + stem)
    require("/simulator/" in data["assets"] and not data["errors"], "missing page or browser errors")
    require(all(key.endswith((".blocked", ".fixture")) for key in data["external"]), "nonlocal reply")
    require(data["external"].get("local.relief.blocked", 0) > 0, "missing local relief control")
    weeks = [e["data"] for e in events if e["name"] == "week"]
    require(len(weeks) == (4 if step == "exercise_renderers" else 1)
            and all("2,990 trips8,572,212 kernel events" in w["summary"] for w in weeks), "unverified report week")
    require(data["external"].get("local.cast.blocked") == len(weeks), "missing stage fallback")
    models = [e["data"]["result"]["models"] for e in events if e["name"] == "ready"]
    require(models.count("stage") == len(weeks) and models.count("cast") >= len(weeks), "unexercised rolling stock")

    def check(field, expected, observed):
        if type(expected) is not type(observed) or expected != observed:
            failures.append(dict(first_differing_field=field, expected=expected, observed=observed))

    if step == "test_ground_coverage":
        require({"zero.png", "aerial.png", "ramp0.png"} <= images.keys(), "fixture not exercised")
        if plant == "missing_as_zero":
            row = by_name["both-missing"]
            require(row["feet"] == "unavailable", "fault must activate on the genuine missing-height case")
            row["feet"] = "0 ft above sea level"
        profile = ramp_samples(read(folder / "longitudes.json"), by_name["slope"]["base"])

    for row in rows:
        name = row["name"]

        def field(key, expected, observed):
            check(name + "." + key, expected, observed)

        for k, desired in dict(phase="showing", aborted=False, week=BASIS["week"], canvases=1, modal=True,
                               hash="#ride", paused=True, coverageVisible=True, focusInside=True,
                               barFits=True, role="status").items():
            field(k, desired, row[k])
        field("trace", True, len(row["trace"]) == 64 and int(row["trace"], 16) > 0)
        field("movement", True, row["frames"] >= 2 and row["sHead"] > 0)
        field("bounds", True, row["scroll"] <= row["width"])
        field("renderer", "WebGL2" if name.startswith("WebGL2") else "WebGPU", row["renderer"])
        field("width", 390 if name.endswith("-390") else 1440, row["width"])
        field("fit", True, "Terrain fit" in row["facts"] and "Model estimates" in row["facts"])
        field("trip", True, "Simulated trip" in row["note"])
        field("cancelled", [0, 0], [row["tiles"][k]["cancelled"] for k in ("heights", "photos")])
        if name == "map":
            field("clicked", True, row["route"] in row["target"])
        if name in ("panel", "both-missing", "recovered", "cached"):
            field("route", IOWA, row["route"])
            x, y = row["position"]
            field("Iowa", True, abs(x + 93.2402) < 0.001 and abs(y - 40.9727) < 0.001)
        if name in ("above", "lineside", "cab", "chase"):
            field("camera", name, row["mode"])
        if name in ("pause", "seek"):
            field("stopped", False, row["playing"])
            field("tail", True, row["focus"] > 1)
            if name == "seek":
                field("rewound", True, row["sHead"] < by_name["pause"]["sHead"] and row["twin"] < by_name["pause"]["twin"])
        if name == "late":
            field("newer", [row["trip"], row["trace"]], row["before"][:2])
            field("fresh", True, row["road"] == "CN" and row["before"][2] < row["frames"])
        if name == "aborted":
            field("request", "net::ERR_ABORTED", row["reason"])
        if step == "exercise_renderers":
            field("failure", True, "503" in row["message"])
            field("second", True, row["again"][0] == row["renderer"] and row["again"][1] >= 2
                  and row["again"][2] == "showing" and row["returned"] == "true")

        if step != "test_ground_coverage":
            continue
        land = row["land"]
        side = math.isqrt(land["vertices"])
        field("ground.spacing", 2, land["spacing"])
        field("ground.mesh", True, side > 1 and side * side == land["vertices"]
              and land["triangles"] == 2 * (side - 1) ** 2)
        t = row["tiles"]
        photo = name in ("recovered", "cached", "imagery-only")
        full = name in ("recovered", "cached", "slope", "moved")
        level, separator, pictures = row["status"].partition(" · ")
        field("layer", " · ", separator)
        field("photo", "Aerial photos available" if photo else "Aerial photos unavailable", pictures)
        field("image.credit", photo, "National Map imagery" in row["note"])
        field("height.credit", level in ("Elevation available", "Elevation partial"), "3DEP" in row["note"])
        if name == "missing-neighbor":
            field("neighbor", True, t["heights"]["got"] == 1 and t["heights"]["missing"] > 0
                  and row["neighbor"] is not None and level in ("Elevation partial", "Elevation unavailable"))
        else:
            field("elevation", "Elevation available" if full else "Elevation unavailable", level)
        at = row["panelAt"]
        if name in ("slope", "moved"):
            grade = (sample(profile, at["s"] + 20) - sample(profile, at["s"] - 20)) / 40
            height = sample(profile, at["s"])
            # This comparison is tighter than the displayed centipercent and whole foot.
            field("ramp.metres", round(height, 7), round(at["height"], 7))
            field("ramp.ratio", round(grade, 9), round(at["grade"], 9))
            field("feet", f"{math.floor(height / 0.3048 + 0.5):,} ft above sea level", row["feet"])
            sign = "−" if grade < -0.00005 else "+"
            field("percent", f"{sign}{abs(grade)*100:.2f}%", row["percent"])
            if name == "moved":
                field("window", True, at["s"] - by_name["slope"]["sHead"] >= 2850
                      and row["trace"] == by_name["slope"]["trace"] and row["speedUp"] == 60)
        elif full:
            field("valid.zero", [0, 0, "0 ft above sea level", "+0.00%"],
                  [at["height"], at["grade"], row["feet"], row["percent"]])
            field("same.train", by_name["both-missing"]["trace"], row["trace"])
            if name == "cached":
                field("warm", True, all(c["cached"] > 0 for c in t.values()))
        else:
            field("feet", "unavailable", row["feet"])
            field("percent", "unavailable", row["percent"])
            field("unknown", [None, None], [at["height"], at["grade"]])

    exits = [e["data"] for e in events if e["name"] == "leave"]
    check(step + ".exits", dict(load_national_ride=2, test_ground_coverage=6, interrupt_and_reopen=12,
                               exercise_renderers=12)[step], len(exits))
    if step == "interrupt_and_reopen":
        settled = [e["data"]["what"] for e in events if e["name"] == "settled"]
        check(step + ".late", ["success"] * 4 + ["failure"], settled)
    for index, departure in enumerate(exits):
        end = departure["after"]
        check(f"exit.{index}", True, not end["stale"] and end["target"] in ("panel", "map")
              and departure["before"]["length"] == end["length"]
              and all(vals == ["closed", 0, 0] for vals in end["remaining"]))
    return dict(checked=len(rows), violations=len(failures), first=failures[0] if failures else None,
                mismatches=failures, browser=data["version"], external=data["external"])


if __name__ == "__main__":
    BrowserRun("BDX-0128", "web_ride_recovery", "ride-browser.cjs", CASES, BASIS,
               "missing_as_zero", ("test_ground_coverage", FAULT), compare).main(sys.argv[1:])

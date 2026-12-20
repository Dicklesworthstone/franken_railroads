"""Offline BDX-0081 manufacturer tables and hypothetical, single-body car inputs."""
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path
import re
from urllib.parse import urlsplit

from lxml import html

import capture
import collect
import cycle

KG_PER_LB = Decimal("0.45359237")
MM_PER_INCH = Decimal("25.4")
FAMILIES = ("tank", "covered hopper", "open hopper", "gondola", "boxcar",
            "well car", "flatcar", "locomotive")


def inventory(folder):
    rows, urls = {}, set()
    for line in (folder / "sources.jsonl").read_text().splitlines():
        row = capture.decode(line, folder / "sources.jsonl")
        name = row["file"]
        if not re.fullmatch(r"[a-zA-Z0-9_-]+\.(html|webm)", name):
            raise ValueError(f"invalid source name {name}")
        if name in rows or row["url"] in urls:
            raise ValueError(f"duplicate source {name}")
        if row["accepted"] != (row["exit"] == 0 and row["status"] == "200" and row["bytes"] > 0):
            raise ValueError(f"conflicting status for {name}")
        urls.add(row["url"])
        rows[name] = row
    return rows


def read_page(folder, row):
    if not row["accepted"]:
        raise ValueError(f"unavailable {row['url']}")
    return capture.verified(folder / row["file"], row["sha256"], row["bytes"])


def document(data):
    return html.fromstring(data, parser=html.HTMLParser(encoding="utf-8", no_network=True))


def text(element):
    return " ".join(element.text_content().split())


def fields(doc):
    result = {}
    for tr in doc.xpath("//table//tr"):
        cells = tr.xpath("./td")
        if len(cells) == 2:
            label, value = map(text, cells)
            if label in result and value != result[label]:
                raise ValueError(f"conflicting values for {label}")
            result[label] = value
    return result


def length_mm(raw):
    value = raw.replace("’’", "″").replace("’", "′").replace("”", "″").replace("½", "1/2")
    match = re.fullmatch(r"(\d+)′(?:[- ](\d+(?:\.\d+)?)(?:[- ]1/2)?″)?", value)
    if not match:
        raise ValueError(f"unrecognized length {raw}")
    inches = Decimal(match[2] or 0) + (Decimal("0.5") if "1/2" in value else 0)
    if inches >= 12 or int(match[1]) == 0:
        raise ValueError(f"invalid length {raw}")
    return int(((12 * int(match[1]) + inches) * MM_PER_INCH).to_integral_value(ROUND_HALF_UP))


def pounds(raw):
    if not re.fullmatch(r"[1-9]\d{0,2}(?:,\d{3})+ lbs\.?", raw):
        raise ValueError(f"expected whole-car pounds, got {raw}")
    return int(raw.split()[0].replace(",", ""))


def dimensions(spec):
    # A well's limit is not the car's limit. Never infer a length from truck centers.
    light = pounds(spec["Light Weight"])
    loads = [pounds(spec[key]) for key in ("Load Limit", "Capacity/Load Limit", "Load Limit/Capacity")
             if key in spec]
    if len(set(loads)) != 1:
        raise ValueError("missing or conflicting load rating")
    load = loads[0]
    gross = pounds(spec["Gross Rail Load"])
    if light + load != gross:
        raise ValueError(f"light weight + load limit minus gross = {light+load-gross:+,} lb")
    bases = [k for k in ("Length, Over Couplers", "Length, Over Pulling Faces") if k in spec]
    if len(bases) != 1:
        raise ValueError("missing or ambiguous coupled length")
    basis, = bases
    return dict(light_lb=light, limit_lb=load, gross_lb=gross, length_basis=basis,
                length_mm=length_mm(spec[basis]))


def family(slug):
    for pattern, name in (("tank-car", "tank"), ("covered-hopper", "covered hopper"),
                          ("open-top-hopper|dura-max", "open hopper"), ("gondola", "gondola"),
                          ("boxcar", "boxcar"), ("(?:maxi|husky|double)-stack", "well car"),
                          ("flat-?car", "flatcar")):
        if re.search(pattern, slug):
            return name
    raise ValueError(f"unreviewed product family {slug}")


def product(data, row, manufacturer):
    doc = document(data)
    slug = Path(row["file"]).stem
    loco = manufacturer == "Wabtec"
    model, = map(text, doc.xpath("//h1"))
    spec = fields(doc)
    kind = "locomotive" if loco else family(slug)
    item = dict(id=slug, model=model, maker=manufacturer, family=kind, source=row,
                published=spec, dimensions=None)
    if loco:
        item["excluded"] = "Locomotive, no car load limit" if spec else "Locomotive, no specification table"
    elif kind == "well car" and slug.startswith("maxi-stack"):
        item["excluded"] = "Articulated set with per-well rating"
    elif kind == "well car" and not re.search(r"\bsingle[ -]unit\b", text(doc).lower()):
        item["excluded"] = "Check whether this is a single unit"
    else:
        try:
            item["dimensions"] = dimensions(spec)
        except (ValueError, KeyError) as error:
            item["excluded"] = f"Review required: {error}"
    return item


def load(root):
    items, refusals = [], []
    for group, maker in (("railcars", "Greenbrier"), ("locomotives", "Wabtec")):
        folder = root / group
        rows = inventory(folder)
        if group == "railcars":
            index = rows.pop("index.html")
            expected = set(collect.detail_urls(read_page(folder, index)))
            expected.update("https://www.gbrx.com/railcars/"+s+"/" for s in collect.EXTRA)
            if index["url"] != collect.INDEX or {r["url"] for r in rows.values()} != expected:
                raise ValueError("incomplete product inventory")
        else:
            blocked = {urlsplit(r["url"]).hostname for r in rows.values()
                       if r["url"] in collect.LOCOS.values() and r["status"] in collect.BLOCKS}
            for key, url in collect.LOCOS.items():
                if key+".html" not in rows:
                    if urlsplit(url).hostname not in blocked:
                        raise ValueError(f"missing locomotive source {key}")
                    refusals.append(dict(url=url, status="skipped after host refusal", accepted=False))
                elif rows[key+".html"]["url"] != url:
                    raise ValueError(f"unexpected locomotive URL for {key}")
            if any(Path(key).stem not in collect.LOCOS for key in rows):
                raise ValueError("unknown locomotive source")
        for name, row in sorted(rows.items()):
            if not row["accepted"]:
                refusals.append(row)
                continue
            if group == "locomotives" and not row["url"].startswith("https://www.wabteccorp.com/"):
                raise ValueError("additional locomotive manufacturer needs review")
            if name != row["url"].rstrip("/").split("/")[-1].removesuffix("-locomotive")+".html":
                raise ValueError("source URL and product name disagree")
            items.append(product(read_page(folder, row), row, maker))
    if len({i["id"] for i in items}) != len(items):
        raise ValueError("duplicate product ID")
    return items, refusals


def replay(item, route, weeks, cars, fleet, percent):
    d = item["dimensions"]
    if not d or type(percent) is not int or not 1 <= percent <= 100:
        raise ValueError("require single-body car and 1..100 percent of rated load")
    tare = int((KG_PER_LB*d["light_lb"]).to_integral_value(ROUND_HALF_UP))
    payload = min(int(KG_PER_LB*d["limit_lb"]*percent/100), int(KG_PER_LB*d["gross_lb"])-tare)
    if payload <= 0:
        raise ValueError("invalid payload")
    car = dict(tare_kg=tare, payload_kg=payload, length_mm=d["length_mm"])
    scenario = cycle.scenario(route, weeks[-1], cars, 0, car)
    scenario["reference"] += (f", {item['id']} source SHA-256 {item['source']['sha256']}, "
                              f"assume {percent}% rated payload by mass, {d['length_basis']}")
    # The existing fixed-speed proxy responds to length, not to changes in mass.
    run = cycle.simulate(weeks, route["mm"], cars, fleet, 0, car)
    result = {key: run[key] for key in ("requested", "shipped", "missed", "outstanding")}
    result.update(car=car, train_mm=cars*car["length_mm"], train_kg=cars*(tare+payload),
                  payload_kg=payload*run["shipped"], last_cycle_ms=scenario["expected_cycle_ms"])
    return scenario, result

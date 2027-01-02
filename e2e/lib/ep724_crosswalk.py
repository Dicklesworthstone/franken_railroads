"""Independent EP 724 counts and receipt checks for the BD-0049 runner."""
from collections import Counter, defaultdict
from datetime import date, timedelta
from decimal import Decimal
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
INGEST = ROOT / "fixtures/ingest"
HERE = INGEST / "ep724"
NAMES = ("expected", "comparable", "equal", "divergent", "missing", "noncomparable")
# Independent Decimal comparison of the four BNSF filing columns with the
# CSV fields. The negative run deliberately retains these clean expectations.
EXPECTED = {
    "SRC-US-042": ("Pass", (2084, 1319, 1286, 33, 765, 0)),
    "SRC-US-043": ("Divergent", (44, 44, 41, 3, 0, 0)),
    "SRC-US-044": ("Pass", (32, 32, 32, 0, 0, 0)),
    "SRC-US-045": ("Divergent", (128, 96, 89, 7, 32, 0)),
    "SRC-US-046": ("Divergent", (36, 36, 7, 29, 0, 0)),
    "SRC-US-047": ("InsufficientOverlap", (48, 0, 0, 0, 0, 48)),
    "SRC-US-048": ("Divergent", (56, 56, 48, 8, 0, 0)),
    "SRC-US-049": ("InsufficientOverlap", (272, 0, 0, 0, 88, 184)),
}
PINS = {
    "": "62538cbcf6095a59cbf0f34d760f0dd5b8fcb6f3dcbe5018abbe880a722c7226",
    "missing_yard": "b5fe819cc2a9e329344b5a06ed330cbd3a5e16732f95c6cf55cf4ac7d0e846a1",
}
# A separate acquisition of the same CSV minus all four Barstow rows.
PLANTED = "e137851c76de97005966c4bf606c310b805226e5f5a2314228cab7421ab1bec1"
COPIES = {
    "cell": (1, "Divergent", "OutsideBound", 0),
    "unit_x1000": (41, "Divergent", "OutsideBound", 0),
    "identity_rename": (4, "Missing", "Absent", 4),
    "missing_series": (4, "Missing", "Absent", 0),
    "carrier_method": (41, "Noncomparable", "Definition", 44),
}
TRANSITION = {
    "SRC-US-041/2.0/input.xlsx": "d99f4f1836e7cfa65f170ba2108215e2bc18ba1d5cee7a2bd698507fdffd528a",
    "SRC-US-041/2.0/cp-2025-05-14/input.xlsx": "4170a96f16c1adf59a347da6dc76e16cdab06c42acd15fb5ed64cef2009ecf9d",
    "ep724/cpkc.csv": "11fdc82a88bca7bb240abb6416f28b3a19bbf615ff2e442e9ddb36c4567ffe3e",
}


def check(ok, detail):
    if not ok:
        raise ValueError(detail)


def wire(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def save(path, raw):
    with path.open("xb") as out:
        out.write(raw)


FRAME = "refusal.frame_not_frozen"
BACKFILL = "refusal.backfill_divergent"
SPEC = "week0-bnsf-2026-11-18"
YARD = "SRC-US-043"


def registered_codes(rows=None):
    """Resolve both reviewed roles together. Never use a generic read refusal."""
    if rows is None:
        import tomllib
        rows = tomllib.loads((ROOT / "registries/refusals.toml").read_text())["refusal"]
    active = [r for r in rows if "BD-0033" in r["contexts"] and r["status"] == "active"]
    if not active:
        return None, None
    check(len(active) == 2 and all(r["family"] == "Evidence" and r["exit"] == 3 for r in active),
          "incomplete or incompatible BD-0033 refusal registration")
    codes = []
    for role in (r"\bframe\b", r"\b(?:backfill|substitut\w*)\b"):
        selected = [r["code"] for r in active if re.search(role, r["meaning"], re.I)]
        check(len(selected) == 1, "ambiguous BD-0033 refusal")
        codes.append(f"RC-{selected[0]:03d}")
    check(codes[0] != codes[1], "frame and backfill refusals must differ")
    return tuple(codes)


def plan(inventory, frame_refusal, backfill_refusal):
    steps = [dict(step="setup.fixtures", kind="artifact_step", required=True,
                  object="inventory.json", expected_digest="blake3:" + inventory,
                  predicate=f'child_exit == 0 && digest == "blake3:{inventory}"')]

    def cab(step, predicate, refusal=None):
        common = 'reality == "no-claim" && data.verb == "src.compare"'
        control = step in (FRAME, BACKFILL)
        if control:
            common += " && refusal.exit == 3"
        else:
            common += f' && data.served == true && data.admitted == false && data.inventory == "{inventory}"'
        steps.append(dict(step=step, kind="cab_step", required=True,
                          fixture_id="artifact:setup.fixtures", expected_exit=3 if control else 0,
                          expected_refusal=refusal, predicate=common + " && " + predicate))

    cab("xwalk.freeze_frame", "len(data.cut) == 64 && len(data.frame) == 64 && data.minimum == 4 && len(data.mirrors) == 8")
    for src, (cls, counts) in EXPECTED.items():
        fields = [f'data.mirror == "{src}"', f'data.class == "{cls}"',
                  "len(data.parity_receipt) == 64", "len(data.receipt) > 0"]
        fields += [f"data.counts.{key} == {n}" for key, n in zip(NAMES, counts, strict=True)]
        cab("xwalk." + src, " && ".join(fields))
    controls = ["data.synthetic == true", "len(data.controls) == 5"]
    for name, (lost, status, reason, extra) in COPIES.items():
        key = f"data.controls.{name}"
        controls += [f"{key}.lost_equal == {lost}", f'{key}.witness == "{status}"',
                     f'{key}.reason == "{reason}"', f"{key}.independent == {extra}",
                     f"{key}.counts.expected == 44", f"{key}.counts.equal == {41 - lost}"]
    cab("mutations.seeded", " && ".join(controls))
    cab("cpkc.period_key", " && ".join([
        "data.transition.windows.same_perimeter == true", "data.transition.windows.same_period == false",
        "data.transition.windows.left.period.days.start.day == 3",
        "data.transition.windows.right.period.days.start.day == 4",
        "len(data.transition.yards.predecessors) == 34", "len(data.transition.yards.successors) == 11",
    ]))
    cab(BACKFILL, "len(data.why) > 0", backfill_refusal)
    cab(FRAME, "len(data.why) > 0", frame_refusal)
    steps.append(dict(step="artifact.parity_receipts", kind="artifact_step", required=True,
                      object="receipts.json", predicate="child_exit == 0 && len(receipts) == 8 && keys_per_count == 6"))
    check(len(steps) == 15, "wrong denominator")
    return dict(bead="BD-0033", steps=steps, breakdown={
        "family": "KnownAnswer", "setup": "Four BNSF filings and eight public mirrors. No admission or forecast claim."})


def manifest(run, name, entries):
    path = run / (name + ".checks.json")
    report = run / (name + ".checked.json")
    save(path, wire({"schema_version": 1, "entries": [
        {"path": str(p), "digest": "blake3:" + d} for p, d in entries.items()]}))
    subprocess.run([os.environ["FRR_HARNESS_BIN"], "e2e", "check-manifest", path, report], check=True)
    result = json.loads(report.read_bytes())
    check(result["all_matched"] and result["checked_count"] == len(entries), f"{name} incomplete")


def setup(run, plant):
    pins = json.loads((HERE / "snapshots.json").read_bytes())
    ids = {p["source"]: p["snapshot"] for p in pins}
    check(len(pins) == 9 and list(ids) == ["SRC-US-041", *EXPECTED], "unexpected registrations")
    files = {HERE / (p["source"] + (".xlsx" if i == 0 else ".csv")): p["blob"] for i, p in enumerate(pins)}
    files.update({INGEST / name: digest for name, digest in TRANSITION.items()})
    if plant:
        ids["SRC-US-043"] = PLANTED
        raw = (HERE / "SRC-US-043.csv").read_bytes()
        red = b"".join(r for r in raw.splitlines(keepends=True) if b',BNSF,"Barstow, CA",' not in r)
        save(run / "missing_yard.csv", red)
        files[run / "missing_yard.csv"] = "786177b427db7b9f8665489d9b54c884b99c251cd03f56ded61ff40b8c38bc89"
    manifest(run, "sources", files)
    save(run / "inventory.json", wire(["frr.ep724.fixture-set/v1", ids]))


def envelope(run, step):
    obj = json.loads((run / "steps" / step / "envelope.json").read_bytes())
    check(obj["event"] == "frr.src.compare/1" and obj["reality"] == "no-claim", step)
    return obj["data"]


def get(run, step, key):
    value = envelope(run, step)[key]
    check(isinstance(value, str) and re.fullmatch("[0-9a-f]{64}", value), f"{step}.{key}")
    print(value)


def week(days):
    # Group by the preceding Saturday only for the four-week screen.
    # A Saturday/Sunday pair cannot earn two independent weeks.
    start = date(**days["start"])
    return start - timedelta(days=(start.weekday() - 5) % 7)


def withheld(reading):
    value = reading["value"]
    return value == "blank" or (isinstance(value, dict) and "missing" in value)


def number(reading):
    value = reading["value"]
    if value == "zero":
        return Decimal(0)
    check(isinstance(value, dict) and isinstance(value.get("value"), str),
          "compared a withheld or absent value")
    n = Decimal(value["value"])
    check(n.is_finite(), "nonfinite observation")
    return n


def summary(rows, out, label):
    statuses = Counter(row["status"].lower() for row in rows)
    n = statuses["equal"] + statuses["divergent"]
    counts = (len(rows), n, *(statuses[k] for k in NAMES[2:]))
    check(sum(counts[2:]) == len(rows), f"{label} invalid status")
    check(dict(zip(NAMES, counts, strict=True)) == out["counts"], f"{label} inconsistent totals")
    weeks = {week(r["primary"]["key"]["period"]["days"]) for r in rows
             if r["status"] in ("Equal", "Divergent") and r["primary"]["key"]["kind"] == "weekly"}
    eligible = sum(not withheld(row["primary"]) and row["primary"]["explained"]
                   and row["primary"]["definition_known"] for row in rows)
    gaps = sum(withheld(r["primary"]) or (r["mirror"] is not None and withheld(r["mirror"]))
               for r in rows)
    check(out["eligible_primary"] == eligible and out["withheld"] == gaps
          and out["discontinuities"] == counts[-1], f"{label} incomplete coverage counts")
    cls = ("NoLegacySeries" if not rows else "InsufficientOverlap" if len(weeks) < 4
           else "Pass" if 100 * counts[2] >= 95 * n else "Divergent")
    check(out["class"] == cls and out["comparable_weeks"] == len(weeks), f"{label} wrong class")
    return cls, counts


def check_missing_yard(rows):
    """A higher match rate is possible after dropping a series. Check the four keys."""
    missing = [r for r in rows if r["status"] == "Missing"]
    check(len(missing) == 4, "missing yard must remove exactly four cells")
    weeks = {}
    for row in missing:
        slot = row["slot"]["series"]
        check(slot["label"] == "BARSTOW, CA" and slot["reporter"] == "BNSF" and slot["item"] == 2
              and row["mirror"] is None and row["reason"] == "Absent", "wrong missing series")
        start = date(**row["primary"]["key"]["period"]["days"]["start"])
        weeks[start] = number(row["primary"])
    # The four unrounded cells of the registered primary, E10 and G10:J10.
    check(weeks == {date(2026, 10, 17) + timedelta(days=i * 7): Decimal(x) for i, x in
                    enumerate(("34.4", "33.700000000000003", "34.6", "37.700000000000003"))},
          "wrong Barstow dates or readings")


def receipt(src, data, frozen, ids):
    payload = data["receipt"].encode()
    version, report = json.loads(payload)
    check(version == "frr.ep724.parity/v1" and src == report["source"] == data["mirror"], src)
    for field in ("cut", "frame", "minimum"):
        check(report[field] == data[field] == frozen[field], f"{src} changed {field}")
    check(report["primary"] == frozen["primary"] and report["primary"]["snapshot"] == ids["SRC-US-041"], src)
    check(report["observed"]["snapshot"] == ids[src] == frozen["mirrors"][src], f"{src} wrong snapshot")
    rows = report["rows"]
    expected = EXPECTED[src]
    if src == YARD and ids[src] == PLANTED:
        check(frozen["inventory"] == PINS["missing_yard"] and data["synthetic"] is True,
              "an ordinary run cannot use the missing-yard comparison")
        check_missing_yard(rows)
        expected = "Pass", (44, 40, 39, 1, 4, 0)
    check(summary(rows, report["overall"], src) == expected, f"{src} diverged from control")
    check(all(data[k] == v for k, v in report["overall"].items()), f"{src} summary mismatch")
    check(data["independent"] == len(report["independent"]), f"{src} independent series mismatch")
    metrics, series = defaultdict(list), defaultdict(list)
    keys = set()
    for row in rows:
        slot = row["slot"]["series"]
        metrics[str(slot["item"])].append(row)
        series[wire(slot)].append(row)
        check(row["id"] not in keys and re.fullmatch("[0-9a-f]{64}", row["id"]), f"{src} duplicate key")
        keys.add(row["id"])
        a, b = row["primary"], row["mirror"]
        for witness in [a] + ([] if b is None else [b]):
            check("gap" in witness and "days" in witness["key"]["period"], f"{src} missing coverage")
        check(row["bound"] == {"num": 0, "den": 1}, f"{src} changed fixture tolerance")
        if row["status"] in ("Equal", "Divergent"):
            check(b is not None and a["key"]["period"] == b["key"]["period"]
                  and a["key"]["kind"] == b["key"]["kind"]
                  and a["key"]["reporter"] == b["key"]["reporter"] == slot["reporter"]
                  and a["gap"] == b["gap"] and a["unit"] == b["unit"]
                  and a["key"]["segment"] == b["key"]["segment"] == slot["segment"]
                  and a["typed_dates"] == b["typed_dates"]
                  and a["definition_known"] and b["definition_known"] and a["explained"] and b["explained"],
                  f"{src} unmatched coverage or definition")
            equal = number(a) == number(b)
            check((row["status"], row["reason"]) == (("Equal", None) if equal else
                                                      ("Divergent", "OutsideBound")),
                  f"{src} numerical disagreement at {row['id']}")
    for slot, _ in report["independent"]:
        series.setdefault(wire(slot["series"]), [])
        metrics.setdefault(str(slot["series"]["item"]), [])
    check(set(report["metrics"]) == set(metrics), f"{src} missing metric")
    for item, out in report["metrics"].items():
        summary(metrics[item], out, f"{src} item {item}")
    for key, out in report["series"]:
        summary(series.pop(wire(key)), out, f"{src} {key}")
    check(not series, f"{src} missing series")
    for status in ("equal", "divergent", "missing", "noncomparable"):
        sample = next((r["id"] for r in rows if r["status"].lower() == status), None)
        check(data[status + "_key"] == sample, f"{src} witness mismatch")
    return payload


def receipts(run, inventory):
    frozen = envelope(run, "xwalk.freeze_frame")
    check(frozen["minimum"] == 4 and frozen["inventory"] == inventory == PINS[""]
          and frozen["synthetic"] is False, "unexpected frame")
    _, ids = json.loads((run / "inventory.json").read_bytes())
    controls = envelope(run, "mutations.seeded")["controls"]
    check(len({case["table"] for case in controls.values()}) == 5, "repeated seed")
    transition = envelope(run, "cpkc.period_key")["transition"]
    check(transition["inputs"] == list(TRANSITION.values()), "CPKC input mismatch")
    windows = transition["windows"]
    check(windows["left"]["revision"] != windows["right"]["revision"], "CPKC revision lost")
    check(windows["left"]["reporter"] == windows["right"]["reporter"] == "CPKC", "wrong perimeter")
    check(Counter(y["reporter"] for y in transition["yards"]["predecessors"]) == {"CP": 20, "KCS": 14},
          "incomplete predecessor set")
    files, rows = {}, []
    for src in EXPECTED:
        data = envelope(run, "xwalk." + src)
        payload = receipt(src, data, frozen, ids)
        path = run / f"parity_{src}.json"
        save(path, payload)
        files[path] = data["parity_receipt"]
        rows.append(dict(source=src, path=path.name, digest=files[path], counts=data["counts"]))
    check(len(set(files.values())) == 8, "duplicate receipt")
    manifest(run, "parity", files)
    save(run / "receipts.json", wire({"receipts": rows, "keys_per_count": len(NAMES)}))


def main():
    plant = os.environ.get("E2E_PLANT", "")
    digest = PINS[plant]
    action, *args = sys.argv[1:]
    if action == "plan":
        print(json.dumps(plan(digest, *registered_codes())))
        return
    if action == "registered":
        if not all(registered_codes()):
            print("BD-0033 refusal codes pending. Both refusals remain unexecuted.", file=sys.stderr)
            raise SystemExit(2)
        return
    if action == "spec":
        print(SPEC + ("-missing-yard" if plant else ""))
        return
    run = Path(os.environ["E2E_RUN_DIR"])
    if action == "setup":
        setup(run, plant)
    elif action == "get":
        get(run, *args)
    elif action == "receipts":
        receipts(run, digest)
    else:
        raise ValueError("unknown crosswalk check")


if __name__ == "__main__":
    main()

"""Independent offline EP 787 replay for BDX-0129. Python 3.11+.

The CSV and dated reporting notice are the oracle. The inventory supplies
identity and the manifest supplies custody, never a row's effective status.
No acquisition, re-freeze or filing is performed.
"""
import csv
import hashlib
import io
import json
import os
from datetime import date, datetime, timedelta, timezone
from decimal import Decimal
from pathlib import Path
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parents[2]
CALLER = Path(os.getenv("W0_INPUT_DIR", os.getcwd()))
INVENTORY = CALLER / os.getenv("W0_ARCHIVE_INVENTORY", ROOT / "registries/archive/week0_inventory.toml")
MANIFEST = CALLER / os.getenv("W0_ARCHIVE_MANIFEST", ROOT / "archive/week0_manifest.jsonl")
PRIMARY = CALLER / os.getenv("W0_ARCHIVE_STORE", ROOT / "archive")
SECOND = CALLER / os.getenv("W0_SECOND_ROOT", "")
RETAINED = CALLER / os.getenv("W0_RETAINED_MANIFEST", SECOND / MANIFEST.name)
BIN = CALLER / os.getenv("FRR_ARCHIVE_BIN", ROOT / "target/debug/frr-archive")
INV_PIN = "sha256:7da9385a0d4c098ef978306460714d453f4d9aa593a5b9f3a5edb3642c816936"
FILE_PIN = "sha256:be38b1fef8aac5650a56bf0ecd4a04eb42ce17748cdc31ab5d8d90e7d3962741"
HEAD = "sha256:afa4b1b14dc6428e5e591ebb2a94f4de2d70d5e108f3a850e74ae962295bc1cf"
NOTICE = ("CSXT system outage of 2026-10-27: EP 724 and EP 787 data for the week ending "
          "2026-10-30 omit 2026-10-27 to 2026-10-29; CSX committed to restated reports if the "
          "data are recovered (STB notice of 2026-11-05). A restatement is a separate target "
          "with revision_of set.")
ROSTER = {
    "us054-uploads-stb-1145-all-carriers-csv-76a01008": 3000,
    "us054-uploads-stb-1145-bnsf-csv-4234092c": 50,
    "us054-uploads-stb-1145-cpkc-csv-3650f764": 50,
    "us054-uploads-stb-1145-csxt-csv-82573277": 50,
    "us054-uploads-stb-1145-gtc-csv-31b0507a": 50,
    "us054-uploads-stb-1145-ns-csv-4129596a": 50,
    "us054-uploads-stb-1145-up-csv-ccf628af": 50,
    "us054-uploads-stb-1251-all-carriers-csv-507a87aa": 1113,
}
OLD_CSXT = "us054-uploads-stb-1145-csxt-csv-82573277"
OLD_ALL = "us054-uploads-stb-1145-all-carriers-csv-76a01008"
NEW = "us054-uploads-stb-1251-all-carriers-csv-507a87aa"
COUNTS = dict(custody=8, historical=3300, affected=1113, effective_view=13)
FIELDS = ("target_id src class role expected_title endpoint method expected_support "
          "listing_evidence known_gap revision_of publisher_note provisional").split()
WEEK = timedelta(days=7)
INCIDENT = ("CSXT", "2026-10-24", "2026-10-30")


def sha(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def canonical(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode()


def save(path, data):
    with Path(path).open("xb") as stream:
        stream.write(canonical(data) + b"\n")


class Difference(Exception):
    """A valid report with a wrong result. Malformed output is a runner fault."""


def equal(field, got, want):
    # Python considers {"amended": False} equal to {"amended": 0}.
    # Test every leaf and report its path, even in a large matching tree.
    if type(got) is type(want):
        if isinstance(want, dict):
            equal(field + ".keys", sorted(got), sorted(want))
            for key in want:
                equal(f"{field}.{key}", got[key], want[key])
            return
        if isinstance(want, (list, tuple)):
            equal(field + ".length", len(got), len(want))
            for i, (a, b) in enumerate(zip(got, want, strict=True)):
                equal(f"{field}[{i}]", a, b)
            return
        if got == want:
            return
    raise Difference(dict(field=field, expected=want, observed=got))


def read_object(raw):
    """Reject ambiguous evidence rather than selecting a duplicate field."""
    def unique(pairs):
        result = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError("duplicate field in archive output")
        return result

    def invalid(constant):
        raise ValueError(f"non-JSON number {constant}")

    value = json.loads(raw, object_pairs_hook=unique, parse_constant=invalid)
    if not isinstance(value, dict):
        raise ValueError("expected a JSON object")
    return value


def roster():
    """Hash the exact target fields in Rust declaration order, then bind the cut."""
    inv = tomllib.loads(INVENTORY.read_text())
    equal("inventory.digest", inv["inventory"]["digest"], INV_PIN)
    body = b"".join(canonical({k: r[k] for k in FIELDS if k in r}) + b"\n"
                    for r in sorted(inv["target"], key=lambda t: t["target_id"]))
    equal("canonical inventory", sha(body), INV_PIN)
    targets = {r["target_id"]: r for r in inv["target"]
               if r["src"] == "SRC-US-054" and r["role"] == "Data"}
    equal("inventory roster", sorted(targets), sorted(ROSTER))
    primary = MANIFEST.read_bytes()
    equal("manifest", sha(primary), FILE_PIN)
    equal("retained manifest", sha(RETAINED.read_bytes()), FILE_PIN)
    equal("distinct stores", PRIMARY.stat().st_dev != SECOND.stat().st_dev, True)
    head = "sha256:" + "0" * 64
    chosen = {}
    for n, line in enumerate(primary.splitlines(), 1):
        r = json.loads(line)
        equal(f"manifest[{n}].prev", r["prev"], head)
        head = sha(line)
        key = r["target_id"]
        if key in targets and r["disposition"] != "Planned":
            chosen[key] = dict(row=r, line=n, digest=head, target=targets[key])
    equal("manifest head", head, HEAD)
    equal("manifest roster", sorted(chosen), sorted(ROSTER))
    return chosen


def raw_path(root, blob):
    return root / "store/open/raw" / blob["sha256"]


def checked_bytes(key, item):
    r = item["row"]
    for field in ("target_id", "src", "role", "expected_title", "endpoint"):
        equal(f"{key}.{field}", r[field], item["target"][field])
    equal(f"{key}.disposition", r["disposition"], {"Captured": {"pinned_cut": None}})
    equal(f"{key}.blob count", len(r["blobs"]), 1)
    blob = r["blobs"][0]
    equal(f"{key}.media", blob["media_type"], "text/csv")
    content = blob["sha256"]
    equal(f"{key}.second pointer", r["second_copy"], [
        dict(sha256=content, location=f"internal-second-copy:store/open/raw/{content}")])
    for name, root in (("primary", PRIMARY), ("second", SECOND)):
        path = raw_path(root, blob)
        equal(f"{key}.{name}.regular", path.is_file() and path.resolve() == root.resolve() / "store/open/raw" / content, True)
        data = path.read_bytes()
        equal(f"{key}.{name}.length", len(data), blob["bytes"])
        equal(f"{key}.{name}.sha256", sha(data), "sha256:" + content)
        if name == "primary":
            source = data
    return source


def reading(measure, sub, value):
    if value:
        equal("finite decimal", Decimal(value).is_finite(), True)
    return dict(measure=measure, sub_measure=sub, raw=value, kind="Number" if value else "Blank")


def parse_source(key, data):
    """Use the two source layouts and the calendar, independent of Rust's walker."""
    reader = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True)
    wide = "wide_format_line_number" in reader.fieldnames
    fields = ("railroad_aar_reporting_mark", "report_period_start_date", "report_period_end_date")
    rows = []
    for n, r in enumerate(reader, 1):
        mark, start, end = (r[f] for f in fields)
        a, b = date.fromisoformat(start), date.fromisoformat(end)
        equal(f"{key}[{n}].weekly", (a.weekday(), b.weekday(), (b - a).days), (5, 4, 6))
        equal(f"{key}[{n}].reporter", bool(mark), True)
        if wide:
            line = r["wide_format_line_number"]
            values = []
            for name, raw in r.items():
                sub, sep, suffix = name.partition("_percentage_")
                if sep:
                    values.append(reading("percentage_" + suffix, sub, raw))
        else:
            line = r["pk_compilation_line_number"]
            values = [reading(r["measure_name_abbreviation"], r["sub_measure"], r["fact_value"])]
        equal(f"{key}[{n}].readings", bool(values), True)
        amended = {None: None, "0": False, "1": True}[r.get("report_amended_boolean")]
        rows.append(dict(record=n, line=line, reporter=mark, start=start, end=end,
                         amended=amended, readings=values,
                         outage=NOTICE if (mark, start, end) == INCIDENT else None))
    equal(f"{key}.row count", len(rows), ROSTER[key])
    equal(f"{key}.unique source lines", len({r["line"] for r in rows}), len(rows))
    return rows


def periods(rows):
    return dict(first_start=min(r["start"] for r in rows), last_end=max(r["end"] for r in rows),
                rows=rows, holes=[], unresolved=[])


def coverage(p):
    text = f"{p['first_start']}..{p['last_end']} (inclusive reporting periods, {len(p['rows'])} rows)"
    hits = sum(r["outage"] is not None for r in p["rows"])
    if hits:
        text += f"; partial: {NOTICE} Affected rows: {hits} (CSXT 2026-10-24..2026-10-30)."
    return text


def snapshot(items):
    evidence = {key: sha(checked_bytes(key, item)) for key, item in items.items()}
    evidence.update(inventory=sha(INVENTORY.read_bytes()), manifest=sha(MANIFEST.read_bytes()),
                    retained_manifest=sha(RETAINED.read_bytes()))
    return evidence


def custody(report, items, data):
    evidence = snapshot(items)
    old_marks = []
    for key in ROSTER:
        r = items[key]["row"]
        rows = data[key]
        start_basis = f"{min(x['start'] for x in rows)}..{max(x['start'] for x in rows)} (report_period_start_date)"
        raw = r["observed_coverage"]
        equal(f"{key}.recorded start-date basis", raw.split("; partial: ")[0], start_basis)
        if "; partial: " in raw:
            equal(f"{key}.recorded notice", raw.split("; partial: ")[1], NOTICE)
            if max(x["end"] for x in rows) < INCIDENT[1]:
                old_marks.append(key)
        report["checked"] += 1
    equal("out-of-period raw notices", sorted(old_marks), sorted([OLD_ALL, OLD_CSXT]))
    report["contradictions"] = old_marks
    report["inputs"] = evidence
    report["periods"] = {k: sorted({(r["reporter"], r["start"], r["end"]) for r in rows})
                         for k, rows in data.items()}


def population(report, data, historical):
    first, size = (date(2024, 9, 7), 50) if historical else (date(2026, 6, 27), 21)
    weeks = {(str(first + n * WEEK), str(first + n * WEEK + timedelta(days=6))) for n in range(size)}
    equal("all rows", sum(map(len, data.values())), 4413)
    for key, rows in data.items():
        if (key != NEW) != historical:
            continue
        for reporter in sorted({r["reporter"] for r in rows}):
            seen = {(r["start"], r["end"]) for r in rows if r["reporter"] == reporter}
            equal(f"{key}.{reporter}.weeks", sorted(seen), sorted(weeks))
        report["checked"] += len(rows)
    if historical:
        equal("historical effective warnings",
              [k for k in data if k != NEW and any(r["outage"] for r in data[k])], [])
        return
    rows = data[NEW]
    hits = sorted(int(r["line"]) for r in rows if r["outage"])
    equal("affected CSXT compilation lines", hits, list(range(922, 929)))
    report["affected"] = hits
    for reporter, end, count in [("BNSF", "2026-10-30", 12), ("CSXT", "2026-10-23", 7),
                                 ("CSXT", "2026-11-06", 7)]:
        selected = [r for r in rows if r["reporter"] == reporter and r["end"] == end]
        equal(f"{reporter}.{end}.clear", [r["outage"] for r in selected], [None] * count)
    equal("amended count", sum(r["amended"] for r in rows), 260)


def child(report, label, args, status=0, form="json"):
    """Preserve producer output separately, even if decoding it fails."""
    out, err = label + ".stdout", label + ".stderr"
    with open(out, "xb") as stdout, open(err, "xb") as stderr:
        result = subprocess.run([BIN, "archive", *args], stdin=subprocess.DEVNULL,
                                stdout=stdout, stderr=stderr, timeout=180, check=False)
    raw, diagnostic = Path(out).read_bytes(), Path(err).read_bytes()
    report["replay_refs"][label] = dict(exit=result.returncode, stdout=sha(raw), stderr=sha(diagnostic))
    if form == "json":
        value = read_object(raw)
    else:
        value = raw.decode("utf-8")
    equal(f"{label}.exit", result.returncode, status)
    if status in (0, 3) or form == "json":
        equal(f"{label}.stderr", diagnostic.decode("utf-8"), "")
    return value


def test_observer(report, key, blob, p):
    answer = child(report, key, ["observe-service", raw_path(PRIMARY, blob), "--sha256", blob["sha256"]])
    equal(f"{key}.observer", answer, dict(blob=blob, periods=p, observed_coverage=coverage(p)))


def controls(report, args, source):
    # Make each control by editing an actual publisher record in scratch.
    # Neither original copy nor the manifest ever becomes a write target.
    reader = csv.DictReader(io.StringIO(source.decode("utf-8-sig"), newline=""))
    selected = {r["report_period_end_date"]: r for r in reader
                if r["railroad_aar_reporting_mark"] == "CSXT" and r["report_line_number"] == "1"}
    before, affected, after = (selected[d] for d in ("2026-10-23", "2026-10-30", "2026-11-06"))
    for label, records, rc, problem in (
        ("hole", [before, after], 3, "MissingWeek"),
        ("amendment", [dict(affected, report_amended_boolean="1")], 0, None),
        ("malformed", [dict(affected, report_period_start_date="2026-02-29")], 3, "InvalidDate"),
        ("digest", [affected], 8, "DigestMismatch"),
    ):
        path = Path(label + ".csv")
        with path.open("x", newline="", encoding="utf-8") as stream:
            writer = csv.DictWriter(stream, fieldnames=reader.fieldnames)
            writer.writeheader()
            writer.writerows(records)
        pin = sha(path.read_bytes())
        report["controls"][str(path)] = pin
        expected = pin[7:] if label != "digest" else "0" * 64
        answer = child(report, label, ["observe-service", path, "--sha256", expected], rc)
        p = answer["periods"]
        equal(f"{label}.refusal", p["unresolved"], [] if not problem else [
            dict(record=1 if label == "malformed" else None, problem=problem)])
        if label == "amendment":
            equal("amendment.flag", p["rows"][0]["amended"], True)
            equal("amendment.cause", p["rows"][0]["outage"], NOTICE)
            equal("amendment.value", p["rows"][0]["readings"][0]["raw"], affected["fact_value"])
            equal("amendment.rows", len(p["rows"]), 1)
            equal("amendment.coverage", answer["observed_coverage"], coverage(p))
        elif label == "hole":
            equal("hole.week", p["holes"], [dict(reporter="CSXT", start="2026-10-24", end="2026-10-30")])
            equal("hole.neighbors", [(r["end"], r["outage"]) for r in p["rows"]],
                  [("2026-10-23", None), ("2026-11-06", None)])
        else:
            equal(f"{label}.no supported readings", p["rows"], [])
            equal(f"{label}.no range", [p["first_start"], p["last_end"]], [None, None])
        report["checked"] += 1

    wrong = list(args)
    wrong[wrong.index(FILE_PIN)] = "sha256:" + "0" * 64
    result = child(report, "wrong-cut", wrong, 8, "text")
    equal("wrong-cut.stdout", result, "")
    equal("wrong-cut.diagnostic", Path("wrong-cut.stderr").read_text(),
          "frr-archive: manifest differs from requested cut\n")
    report["checked"] += 1


def effective_view(report, items, data):
    custody_record = json.loads(Path("custody.json").read_bytes())
    equal("bound inputs before", snapshot(items), custody_record["inputs"])
    report["binary_sha256"] = sha(BIN.read_bytes())
    report["controls"] = {}
    args = ["service-periods", INVENTORY, "--manifest", MANIFEST, "--store", PRIMARY,
            "--inventory-digest", INV_PIN, "--manifest-sha256", FILE_PIN, "--head", HEAD]
    view = child(report, "view", args)
    table = child(report, "table", args + ["--table"], form="text")
    equal("view pins", [view["inventory_digest"], view["manifest_sha256"], view["manifest_head"]],
          [INV_PIN, FILE_PIN, HEAD])
    equal("view target roster", sorted(view["targets"]), sorted(ROSTER))
    # Fault injection is after production. Preserve the original streams and
    # retain the exact modified object used by the independent comparison.
    if os.getenv("E2E_PLANT") == "historic_gap":
        bad = view["targets"][OLD_CSXT]
        bad["effective_coverage"] += "; partial: " + NOTICE
        save("historic_gap.json", bad)
        report["controls"]["historic_gap.json"] = sha(Path("historic_gap.json").read_bytes())
    for key, item in items.items():
        r, t = item["row"], item["target"]
        p = periods(data[key])
        test_observer(report, key, r["blobs"][0], p)
        historical_mark = key in (OLD_ALL, OLD_CSXT)
        expected = dict(target_revision_of=t.get("revision_of"), listing_notice=t.get("known_gap"),
                        manifest_line=item["line"], row_digest=item["digest"], revision_of=r["revision_of"],
                        capture_inventory=r["inventory_digest"], blobs=r["blobs"],
                        recorded_coverage=r["observed_coverage"],
                        comparison="OutOfPeriod" if historical_mark else "Agrees",
                        effective_coverage=coverage(p), periods=p)
        try:
            equal(f"{key}.export", view["targets"][key], expected)
        except Difference as error:
            record_difference(report, error)
        reason = ("recorded outage outside observed CSXT periods" if historical_mark
                  else "notice checked against reporter and reporting week")
        lines = [line for line in table.splitlines() if line.startswith(f"| {key} |")]
        equal(f"{key}.table rows", len(lines), 1)
        when = datetime.fromtimestamp(r["retrieved_at"] / 1000, timezone.utc).isoformat(timespec="milliseconds")
        expected_cell = f"Recorded: {r['observed_coverage']}. Effective: {coverage(p)}. {reason}. Row {item['digest']}"
        equal(f"{key}.table", lines[0].strip("| ").split(" | "),
              [key, "Ep787ServiceMetrics", "Captured", when.replace("+00:00", "Z"),
               expected_cell, r["blobs"][0]["sha256"]])
        report["checked"] += 1
    controls(report, args, checked_bytes(NEW, items[NEW]))
    equal("bound inputs after", snapshot(items), custody_record["inputs"])
    equal("binary after", sha(BIN.read_bytes()), report["binary_sha256"])


def record_difference(report, error):
    report["violations"] += 1
    if not report["first_difference"]:
        report["first_difference"] = error.args[0]


def run(step):
    report = dict(step=step, planned=COUNTS[step], checked=0, violations=0, first_difference=None,
                  inventory_digest=INV_PIN, manifest_sha256=FILE_PIN, manifest_head=HEAD,
                  replay_refs={}, roster=ROSTER)
    try:
        items = roster()
        data = {k: parse_source(k, checked_bytes(k, v)) for k, v in items.items()}
        if step == "custody":
            custody(report, items, data)
        elif step == "effective_view":
            effective_view(report, items, data)
        else:
            population(report, data, step == "historical")
    except Difference as error:
        record_difference(report, error)
    # Any parser or command launch fault above leaves no judged object. The
    # Week-0 runner then records a fault, distinct from a valid adverse check.
    save(step + ".json", report)


def verify(directory):
    """Recheck the saved outputs of either expected run without rewriting them."""
    runner = Path(__file__).with_name("week0_validate.py")
    result = subprocess.run([sys.executable, "-I", runner, "validate", directory],
                            stdout=subprocess.PIPE, timeout=60, check=False)
    plan = json.loads((directory / "plan.json").read_bytes())
    log = [json.loads(line) for line in (directory / "log.jsonl").read_bytes().splitlines()]
    summary = log[-1]
    planted = "plant" in plan
    if planted:
        equal("plant", plan["plant"], "historic_gap")
    wanted_exit = 2 if planted else 0
    equal("validator", json.loads(result.stdout),
          dict(verdict="Valid", met=not planted, exit=wanted_exit))
    equal("validator status", result.returncode, wanted_exit)
    equal("script", plan["script"], "week0_service_periods")
    equal("bead", summary["bead"], "BDX-0129")
    equal("runner", summary["runner"], "week0-minimal")
    equal("ordered steps", [p["step"] for p in plan["steps"]], list(COUNTS))
    equal("accounting", [summary[k] for k in ("denominator", "passed", "failed", "skipped",
                                              "unexecuted", "faults", "first_failing")],
          [4, 3, 1, 0, 0, 0, "effective_view"] if planted else [4, 4, 0, 0, 0, 0, None])
    # No Cab trace receipts exist in Week 0. File-level replay references
    # live in the artifact bound to the runner's effective_view digest.
    equal("Cab replay refs", summary["replay_refs"], [])
    for row, entry in zip(log[:-1], plan["steps"], strict=True):
        name = entry["step"]
        planned = COUNTS[name]
        predicate = f"violations == 0 && checked == planned && planned > 0 && planned == {planned}"
        for source in (row, entry):
            equal(f"{name}.object", source["object"], name + ".json")
            equal(f"{name}.predicate", source["predicate"], predicate)
        raw = (directory / entry["object"]).read_bytes()
        equal(f"{name}.digest", sha(raw), row["digest"])
        obj = read_object(raw)
        equal(f"{name}.identity", (row["step"], obj["step"]), (name, name))
        equal(f"{name}.pins", [obj["inventory_digest"], obj["manifest_sha256"], obj["manifest_head"]],
              [INV_PIN, FILE_PIN, HEAD])
        equal(f"{name}.roster", obj["roster"], ROSTER)
        equal(f"{name}.population", (obj["checked"], obj["planned"]), (planned, planned))
        failed = planted and name == "effective_view"
        equal(f"{name}.violations", obj["violations"], int(failed))
        if failed:
            mismatch = obj["first_difference"]
            equal("detector", mismatch["field"], f"{OLD_CSXT}.export.effective_coverage")
            equal("fault", mismatch["observed"], mismatch["expected"] + "; partial: " + NOTICE)
        else:
            equal(f"{name}.no difference", obj["first_difference"], None)
    expected = {label: 0 for label in [*ROSTER, "view", "table", "amendment"]}
    expected.update(hole=3, malformed=3, digest=8)
    expected["wrong-cut"] = 8
    refs = obj["replay_refs"]
    equal("replay roster", sorted(refs), sorted(expected))
    for label, rc in expected.items():
        equal(label + ".exit", refs[label]["exit"], rc)
        for stream in ("stdout", "stderr"):
            equal(label + "." + stream, sha((directory / f"{label}.{stream}").read_bytes()), refs[label][stream])
    controls_set = ["hole.csv", "amendment.csv", "malformed.csv", "digest.csv"]
    if planted:
        controls_set.append("historic_gap.json")
    equal("control roster", sorted(obj["controls"]), sorted(controls_set))
    for name in controls_set:
        equal(name, sha((directory / name).read_bytes()), obj["controls"][name])
    equal("binary", sha(BIN.read_bytes()), obj["binary_sha256"])
    equal("inputs", snapshot(roster()), json.loads((directory / "custody.json").read_bytes())["inputs"])
    print(f"verified {summary['run_id']} with {len(refs)} producer calls, expected runner exit {wanted_exit}")
    return wanted_exit


if __name__ == "__main__":
    if sys.argv[1] == "verify":
        try:
            sys.exit(verify(Path(sys.argv[2])))
        except (Difference, OSError, ValueError, TypeError, KeyError, IndexError,
                subprocess.TimeoutExpired) as error:
            print(f"invalid service replay: {error}", file=sys.stderr)
            sys.exit(3)
    run(sys.argv[1])

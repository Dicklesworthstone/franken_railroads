"""Independent BDX-0124 replay. Source data and transcripts stay in private custody."""
from collections import Counter
import csv
from fractions import Fraction
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tc_crossings as tc

BIND = ("package", "licence", "preamble", "dictionary", "english", "interpretation")
REPLAY = ("readback", "lineage", "points", "histograms", "availability",
          "restricted", "schema", "duplicate", "range")
PLANTS = {"wrong_clock": "availability", "restricted_field": "restricted", "schema_drift": "schema"}
ROOT = "a6994385995dd9da496f416dbecc75a2c156ba476d7ea864696f0b30c6f1fff2"
PROJECTION = "db5c27cf153e6f9b35a5fda26551b21fe8fbcd0263980b7a884dd321648c22e6"
SAMPLE = "d5920179b41b2d8e80af7b9499bfda03ea01e506b80be095051f9b49b3ea65f9"
TERMS = "Contains information licensed under the Open Government Licence – Canada. " + tc.LICENCE
PERMITTED = ("TC Number", "Access", "Jurisdiction", "Mile", "Subdivision", "Trains Daily",
             "Train Max Speed (mph)", "Tracks")
COUNTS = dict(physical_lines=24853, logical_records=24852, accepted=17955,
              ambiguous=6897, excluded=0, refused=0, duplicate_ids=0, shared_address=2189,
              valid_counts=20152, explicit_zero=318, unknown=4700, blank=0,
              unverified_count_period=24852)
FIELDS = set("""source version edition schema parser inputs terms attribution snapshot interpretation
                table projection admission output cut reconstructed role_plan cut_role frame_as_of
                count_period available recorded before at scope counts controls""".split())


def encoded(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode()


def b3(data):
    result = subprocess.run(["b3sum", "--no-names"], input=data, stdout=subprocess.PIPE, check=True)
    return bytes.fromhex(result.stdout.decode().strip())


def u64(x):
    return x.to_bytes(8, "big")


def sized(data):
    return u64(len(data)) + data


def custody(terminal, at, terms_at):
    """Reconstruct Waybill's two manifest IDs and the interpretation independently."""
    source = sized(b"SRC-CA-004")
    schema = source + u64(1) + u64(0)

    def manifest(raw, clock, day, evidence):
        body = (sized(b"frr.src.acquisition-manifest/1") + source + u64(1) + schema + u64(clock)
                + b"\0" + sized(b"frr-archive/0.1") + b"\1" + u64(200)
                + u64(len(raw)) + b"".join(map(sized, raw))
                + b"\4\0" + day * 2 + evidence + b"\0\1")
        return hashlib.sha256(body).digest()

    terms = manifest(terminal[-1:], terms_at, u64(2026) + bytes([12, 31]), b"\1")
    snapshot = manifest(terminal, at, u64(2022) + bytes([12, 5]), b"\0" + sized(terms))
    parser = b3(b"frr.ingest.tc-gci/1")
    reading = b3(sized(b"frr.src.interpretation/1") + sized(snapshot) + sized(parser)
                 + schema + sized(bytes.fromhex(ROOT)))
    return dict(terms=terms.hex(), snapshot=snapshot.hex(), parser=parser.hex(),
                interpretation=reading.hex(), inputs=[x.hex() for x in terminal])


def lineage(result, evidence):
    expected = dict(source="SRC-CA-004", version=1, edition="SRC-CA-004/2023/en/1",
                    schema=[1, 0], attribution=TERMS, scope=["Calibrate"], table=ROOT, **evidence)
    tc.check(set(result) == FIELDS, "report boundary")
    for key, value in expected.items():
        tc.check(encoded(result[key]) == encoded(value), "binding")
    for field in ("cut", "admission", "output", "projection", "role_plan"):
        tc.check(re.fullmatch(r"[0-9a-f]{64}", result[field]), "address")
    tc.check(result["cut_role"] == b3(encoded(["frr.src.role-plan.v1", result["role_plan"]])).hex(),
             "role plan binding")


def observation_time(result, at, commit):
    tc.check(result["frame_as_of"] == "2022-12-05" and result["count_period"] is None
             and result["available"] == result["at"] == at and result["recorded"] == commit
             and result["reconstructed"] is True and result["before"] == [at - 1, 250],
             "availability or vintage")


def raw_rows(data):
    reader = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True)
    tc.check(len(reader.fieldnames) == len(set(reader.fieldnames)) == 26
             and set(PERMITTED) <= set(reader.fieldnames), "source schema")
    rows = []
    for record in reader:
        tc.check(len(record) == 26 and None not in record.values(), "record structure")
        rows.append({name: record[name] for name in PERMITTED})
    rows.sort(key=lambda r: r["TC Number"])
    return reader.line_num, rows


def cell(text, parse):
    if text == "":
        value = "Blank"
    elif text == "-":
        value = "Unknown"
    else:
        value = {"Reported": parse(text)}
    return {"raw": text, "value": value}


def rational(text):
    value = Fraction(text)
    return {"num": value.numerator, "den": value.denominator}


def address(row):
    return row["Subdivision"], Fraction(row["Mile"])


def project(row, multiplicity):
    return dict(tc_number=row["TC Number"], access=cell(row["Access"], str),
                jurisdiction=cell(row["Jurisdiction"], {"F": "Federal", "P": "Provincial"}.__getitem__),
                mile=cell(row["Mile"], rational), subdivision=cell(row["Subdivision"], str),
                trains_daily=cell(row["Trains Daily"], rational),
                train_max_mph=cell(row["Train Max Speed (mph)"], int), tracks=cell(row["Tracks"], int),
                shared_address=multiplicity[address(row)] > 1)


def compare(data, table):
    """Compare every permitted cell and every typed value, in independent key order."""
    lines, rows = raw_rows(data)
    support = Counter(map(address, rows))
    ids = {row["TC Number"] for row in rows}
    n = len(rows)
    tc.check(n == len(ids) == COUNTS["logical_records"], "identifier extent")
    shared = ambiguous = 0
    samples = {"00b55fea626e": ("0", "0", "1"), "002dab5fa7bb": ("-", "-", "-"),
               "00107acb8fcf": ("15.86", "50", "1")}
    for row in rows:
        expected = project(row, support)
        tc.check(table.readline(4096) == encoded(expected) + b"\n", "point value or surface")
        shared += expected["shared_address"]
        ambiguous += expected["shared_address"] or any(s in ("", "-") for s in row.values())
        key = hashlib.sha256(row["TC Number"].encode()).hexdigest()[:12]
        if key in samples:
            tc.check(tuple(row[k] for k in PERMITTED[-3:]) == samples.pop(key), "sample")
    tc.check(not samples and not table.read(1), "sample or extent")
    daily = Counter(row["Trains Daily"] for row in rows)
    unknown = daily.pop("-", 0)
    blank = daily.pop("", 0)
    result = dict(physical_lines=lines, logical_records=n, accepted=n - ambiguous, ambiguous=ambiguous,
                  excluded=0, refused=0, duplicate_ids=n - len(ids), shared_address=shared,
                  valid_counts=sum(daily.values()), explicit_zero=sum(v for k, v in daily.items()
                                                                    if Fraction(k) == 0),
                  unknown=unknown, blank=blank, unverified_count_period=n)
    return result, {"trains_daily": dict(sorted(daily.items())), "period_unknown": n,
                    "frame_2022_12_05": n, "edition_2023": n}


def check_control(controls, name):
    expected = {"permitted": SAMPLE, "restricted": SAMPLE, "schema": "RC-275 crossing schema",
                "duplicate": "RC-275 duplicate crossing identifier", "range": "RC-275 invalid crossing field"}
    tc.check(set(controls) == set(expected) and controls["permitted"] == SAMPLE
             and controls[name] == expected[name], "wrong control outcome")


def inject(result, name):
    if name == "wrong_clock":
        result["before"][1] = 0
    elif name == "schema_drift":
        result["controls"]["schema"] = result["controls"]["permitted"]
    elif name == "restricted_field":
        result["controls"]["restricted"] = {"digest": result["controls"]["restricted"],
                                            "extra": "SYNTHETIC-DENIED"}
    else:
        raise ValueError("unknown plant")
    print("MUTANT_ACTIVATED:", name, file=sys.stderr, flush=True)


def bound_bodies(root, chain):
    keys = ("english-download", "package", "preamble-download", "dictionary-download", "licence")
    bodies = [(root / (k + ".body")).read_bytes() for k in keys]
    for name, data in zip(keys, bodies):
        tc.check(hashlib.sha256(data).hexdigest() == chain[name]["sha256"], "changed input")
    at = tc.millis(chain["english-download"]["finished"])
    terms = tc.millis(chain["licence"]["finished"])
    return bodies[0], at, terms, custody(list(map(b3, bodies)), at, terms)


def execute(binary, mode, root, directory, at, terms, commit):
    out = directory / (mode + ".stdout")
    err = directory / (mode + ".stderr")
    cmd = [binary, mode, root, directory, str(at), str(terms), str(commit)]
    with out.open("xb") as stdout, err.open("xb") as stderr:
        proc = subprocess.run(cmd, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                              check=False, timeout=300)
    tc.write(directory / (mode + ".json"), dict(exit=proc.returncode, binary=tc.sha(binary),
             stdout=tc.sha(out), stderr=tc.sha(err), at=at, terms=terms, commit=commit))
    tc.check(proc.returncode == 0 and err.stat().st_size == 0 and out.stat().st_size < 8192,
             "offline producer")
    result = tc.read(out)
    # Rust emits a single object. No opaque text or repeated members.
    tc.check(out.read_bytes() == encoded(result) + b"\n", "noncanonical report")
    return result


def evaluate(step, report):
    first = step == "bind_capture"
    plant = os.environ.get("E2E_PLANT", "")
    tc.check(not plant or plant in PLANTS, "unknown plant")
    root = tc.private(os.environ["FRR_TC_GCI"])
    binary = Path(os.environ["FRR_TC_GCI_BIN"]).resolve(strict=True)
    tc.check(binary.is_file() and os.access(binary, os.X_OK), "producer executable")
    joined = Path("bind_capture.json")
    if first:
        directory = Path(tempfile.mkdtemp(dir=root, prefix="replay-"))
        previous = None
    else:
        previous = tc.read(joined)
        ref = previous["replay"]
        tc.check(re.fullmatch(r"replay-[a-z0-9_]+", ref) and previous["checked"] == len(BIND)
                 and previous["violations"] == 0 and previous["plant"] == (plant or None),
                 "first step")
        directory = tc.private(root / ref)
        tc.check(previous["binary"] == tc.sha(binary), "changed producer")
    report.update(replay=directory.name, binary=tc.sha(binary), plant=plant or None)
    chain = tc.verify(root)
    data, at, terms, evidence = bound_bodies(root, chain)
    inventory = dict(cases={"bind_capture": BIND, "recheck_as_of": REPLAY}, hops=chain,
                     run=os.environ["E2E_RUN_ID"], binary=tc.sha(binary), checker=tc.sha(Path(__file__)),
                     capture=tc.sha(Path(tc.__file__)), plant=plant or None)
    bundle = directory / "inventory.json"
    if first:
        tc.write(bundle, inventory)
    # JSON converts tuples to arrays. Compare the canonicalized inventory.
    tc.check(tc.read(bundle) == json.loads(encoded(inventory)), "capture replay inventory")
    report["inventory"] = tc.sha(bundle)

    def checked(name):
        tc.check(report["cases"][report["checked"]] == name, "case order")
        report["checked"] += 1

    table = directory / "points.jsonl.gz"
    if first:
        for key in BIND[:-1]:
            name = key + "-download" if key in tc.RESOURCES else key
            tc.check(chain[name]["sha256"] == tc.PINS[key], "terminal digest")
            checked(key)
        commit = time.time_ns() // 1_000_000
        tc.check(commit >= at, "admission before retrieval")
        result = execute(binary, "bind", root, directory, at, terms, commit)
        lineage(result, evidence)
        tc.check(result["recorded"] == commit and result["table"] == ROOT, "sealed reading")
        report.update(seal=tc.sha(table), result=tc.sha(directory / "bind.stdout"), recorded=commit)
        checked("interpretation")
    else:
        tc.check(tc.sha(bundle) == previous["inventory"] and tc.sha(table) == previous["seal"]
                 and tc.sha(directory / "bind.stdout") == previous["result"], "retained readback")
        commit = previous["recorded"]
        result = execute(binary, "replay", root, directory, at, terms, commit)
        tc.check(tc.sha(directory / "replay.stdout") == previous["result"]
                 and tc.sha(table) == previous["seal"], "nondeterministic replay")
        checked("readback")
        lineage(result, evidence)
        checked("lineage")
        with gzip.open(table, "rb") as stream:
            raw = stream.read(11_233_180)
        tc.check(hashlib.sha256(raw).hexdigest() == PROJECTION and b3(raw).hex() == result["projection"],
                 "typed projection")
        counts, histograms = compare(data, io.BytesIO(raw))
        checked("points")
        tc.check(counts == COUNTS and encoded(dict(sorted(counts.items()))) == encoded(
            dict(sorted(result["counts"].items()))), "dispositions")
        tc.write(directory / "histograms.json", histograms)
        report.update(counts=counts, histograms=tc.sha(directory / "histograms.json"))
        checked("histograms")
        if plant:
            inject(result, plant)
        observation_time(result, at, commit)
        checked("availability")
        for name in REPLAY[5:]:
            check_control(result["controls"], name)
            checked(name)
    tc.check(tc.sha(binary) == report["binary"] and tc.verify(root) == chain, "changed replay inputs")
    report.update(table=ROOT, snapshot=evidence["snapshot"], interpretation=evidence["interpretation"],
                  cut=result["cut"], admission=result["admission"], attribution=TERMS)


def main(step):
    os.umask(0o077)
    cases = {"bind_capture": BIND, "recheck_as_of": REPLAY}[step]
    report = dict(utc=tc.utc(), cases=cases, planned=len(cases), checked=0, violations=0,
                  step=step, script="m1_tc_crossings", run_id=os.environ["E2E_RUN_ID"])
    try:
        evaluate(step, report)
        tc.check(report["checked"] == len(cases), "incomplete checks")
    except (OSError, ValueError, IndexError, KeyError, TypeError, AttributeError, EOFError,
            csv.Error, ArithmeticError, subprocess.SubprocessError) as exc:
        # Never echo a source row, untrusted key, HTTP header or exception text.
        issue = cases[report["checked"]] if report["checked"] < len(cases) else "retention"
        report.update(violations=1, first_mismatch=issue, error=type(exc).__name__)
        print("TC inventory mismatch", issue, type(exc).__name__, file=sys.stderr)
    tc.write(Path(step + ".json"), report)
    return 2 if report["violations"] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))

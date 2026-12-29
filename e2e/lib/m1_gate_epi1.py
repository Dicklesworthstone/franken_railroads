"""BD-0071. Read filed Gauge evidence. Only isolated ledgers receive decisions."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

REPO = Path(__file__).resolve().parents[2]
LEDGER = Path("docs/delivery")
REGISTRY = Path("registries/obligations.toml")
INDEX = LEDGER / "_index.jsonl"
GATE, KILL, FILER = "GATE-EPI-1", "KILL-EPI-1", "BD-0071"
SCOPE = {"Profile": "M1/Gauge", "Support": "fixed-receipts"}
POS = dict(zip(("temporal", "wall", "identity", "envelope", "nl", "provenance-use",
                "forecast-ledger"), (1, 2, 3, 4, 5, 10, 13), strict=True))
KEYS = [*POS, "mutants"]
KILL_KEY = "m1-check"
PRODUCERS = {5: ("BD-0023.1", "po_epi_05"), 10: ("BD-0023.2", "po_epi_10"),
             13: ("BD-0023.3", "po_epi_13")}
CONSUMERS = (("BD-0111", "BD-0111"), ("M1-exit", "BD-0176"))
KEY_DIR = Path("registries/gate_keys")
PLAN = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md"


class Failed(ValueError):
    """A measured failure, as distinct from absent or ineligible evidence."""


def require(ok, why):
    if not ok:
        raise ValueError(why)


def digest(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def encode(value):
    return (json.dumps(value, sort_keys=True, allow_nan=False) + "\n").encode()


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as f:
        f.write(data)


def read(root, rel):
    file = root / rel
    require(not Path(rel).is_absolute() and file.resolve() == file and file.is_relative_to(root),
            f"not a regular repository path: {rel}")
    return file.read_bytes()


def front(data):
    start, _, body = data.decode().partition("\n")
    header, end, _ = body.partition("\n+++\n")
    require(start == "+++" and end, "missing TOML front matter")
    return tomllib.loads(header)


def key_file(gate):
    return KEY_DIR / (gate + ".toml")


def declared(root, gate):
    data = read(root, key_file(gate))
    t = tomllib.loads(data.decode())
    with (REPO / PLAN).open("rb") as f:
        row = next(line for line in f if line.startswith(f"| `{gate}` |".encode()))
    active = {k: v for k, v in t["keys"].items() if "retired" not in v}
    require(t["gate"] == gate and t["owner_row"] == digest(row)
            and set(active) == (set(KEYS) if gate == GATE else {KILL_KEY})
            and all(v["filer"] == FILER and v["kind"] == "Integrity" and v["criterion"] in row.decode()
                    for v in active.values()), f"wrong keys, criterion or owner of {gate}")
    return dict(keys=sorted(active), spec=t["owner_row"], key_sha256=digest(data))


def receipt_total(value, count):
    """Compare an exact receipt count without rounding a rational through float."""
    if not isinstance(value, str):
        return False
    value = value.strip()
    if re.fullmatch(r"\+?[0-9]+\s*/\s*\+?[0-9]+", value):
        num, den = map(int, value.split("/"))
        return den > 0 and num == count * den
    return re.fullmatch(rf"\+?0*{count}(?:\.0*)?", value) is not None


class Ledger:
    def __init__(self, root):
        self.root = root
        rows = [json.loads(line) for line in read(root, INDEX).splitlines()]
        self.hashes = {v["path"]: v["sha256"] for v in rows}
        require(len(self.hashes) == len(rows), "repeated index entry")
        self.old = {v["supersedes"] for v in rows}
        self.rows = {r["id"]: r for r in tomllib.loads(read(root, REGISTRY).decode())["obligation"]}

    def indexed(self, name):
        data = read(self.root, name)
        require(name not in self.old and self.hashes.get(name) == digest(data),
                f"unindexed, superseded or digest mismatch at {name}")
        return data

    def record(self, key, expected=None):
        gate = KILL if key == KILL_KEY else GATE
        folder = LEDGER / "gates" / gate
        matches = [str(p.relative_to(self.root)) for p in (self.root / folder).glob(f"????-??-??-{key}.md")
                   if str(p.relative_to(self.root)) not in self.old]
        require(matches, f"missing {gate}/{key}")
        require(len(matches) == 1, f"ambiguous {gate}/{key}")
        name, = matches
        t = front(self.indexed(name))
        spec = declared(self.root, gate)["spec"]
        require((t["gate"], t["check"], t["kind"], t["filer"]) == (gate, key, "Integrity", FILER)
                and t["owner_row"] == t["spec"] == spec, f"wrong owner, key or spec at {name}")
        require(t["scope"] == SCOPE, f"wrong scope at {name}")
        require(re.fullmatch("[0-9a-f]{40}", t["commit"]) and (not expected or expected == t["commit"]),
                f"wrong build at {name}")
        date = datetime.date.fromisoformat(t["date"])
        require(name == str(folder / f"{date}-{key}.md"), f"wrong date at {name}")
        links = t["evidence_links"]
        require(links and len(set(links)) == len(links) and t["evidence"]["path"] in links
                and self.hashes.get(t["evidence"]["path"]) == t["evidence"]["sha256"],
                f"wrong evidence digest at {name}")
        return name, t

    def resolve(self, ref):
        paths = [p for p, h in self.hashes.items() if ref in (p, h)]
        require(len(paths) == 1 and paths[0] not in self.old, f"unresolved {ref}")
        return paths[0]

    def producers(self, key, t):
        # Each of the seven obligations must cite the same two receipts
        # that BDX-0048 replayed. A suite name alone cannot establish that.
        number = POS[key]
        po = f"PO-EPI-{number}"
        row = self.rows[po]
        bead, group = PRODUCERS.get(number, ("BD-0070", "epi_suite"))
        require(row["status"] == "evidenced" and len(row["receipts"]) == 2,
                f"{po} missing registered {bead}/{group} receipts")
        out = {}
        for ref in row["receipts"]:
            name = self.resolve(ref)
            receipt = json.loads(self.indexed(name))
            s = receipt["summary"]
            require(name == str(LEDGER / "receipts" / bead / f"{receipt['date']}-{group}.json")
                    and receipt["bead"] == bead and s["po"] == po and t["commit"] == receipt["commit"],
                    f"wrong producer, build or PO at {name}")
            require((receipt.get("basis") == "isolated-test-only") == (self.root != REPO),
                    f"wrong evidence class at {name}")
            out[name] = receipt
        require({r["lane"] for r in out.values()} == {"x86_64-linux", "aarch64-macos"},
                f"missing platform for {po}")
        return out

    def bindings(self, key, t):
        links = {}
        for k in (POS if key == "mutants" else ["wall" if key == KILL_KEY else key]):
            links.update(self.producers(k, t))
        require(links.keys() == set(t["evidence_links"]), f"different receipt set at {key}")
        # Compare the distinct resolved receipts only to counts in that
        # unit. Fixtures and mutants have different denominators.
        denominator = t["denominator"]
        if denominator["unit"] == "receipts":
            count = denominator["count"]
            require(type(count) is int and count == len(links),
                    f"wrong receipt denominator at {key}: expected {len(links)}, found {count}")
        for row in t["measured"]:
            if (row.get("unit") or row.get("name")) == "receipts":
                require(receipt_total(row["value"], len(links)),
                        f"wrong receipt measurement at {key}: expected {len(links)}, found {row['value']}")
        inputs = {self.hashes[name] for name in links}
        for receipt in links.values():
            s = receipt["summary"]
            inputs.add(s["scope_sha256"])
            inputs.update("blake3:" + d for d in s["fixtures"].values())
        require(sorted(inputs) == sorted(t["inputs"]), f"wrong receipt, scope or fixture digest at {key}")
        require(len({r["summary"]["profile"] for r in links.values()}) == 1, "mixed profiles")
        return links


def audit(ledger, commit):
    command = [os.environ["FRR_PROOF_BIN"], "audit", REPO, ledger.root, commit]
    data = json.loads(subprocess.check_output(command, timeout=180))
    report = data["report"]
    require(report["candidate"] == commit and report["total"] == len(ledger.rows)
            and report["inputs"][str(REGISTRY)] == digest(read(ledger.root, REGISTRY))
            and report["inputs"][str(INDEX)] == digest(read(ledger.root, INDEX))
            and report["inputs"]["crates/frr-harness/mutations/registry.toml"]
            == digest(read(REPO, "crates/frr-harness/mutations/registry.toml")),
            "incomplete or stale BDX-0048 report")
    require(not [e for e in report["errors"] if not e.startswith("PO-")],
            f"registry or plan drift: {report['errors']}")
    return report


def check_record(ledger, key, commit=None):
    name, t = ledger.record(key, commit)
    links = ledger.bindings(key, t)
    if key == "temporal":
        require(t.get("open_epi_1") == "open validity", "OPEN-EPI-1 default absent or changed")
    if key == "identity":
        require(t.get("native_continuation") == "BD-0206 M2 GATE-REG-2",
                "fixed receipts do not qualify native Canadian service")
    if key == "wall" and leak(links):
        raise Failed("confirmed actor leak")
    if t["verdict"] == "Fail":
        raise Failed(f"{key} failed")
    require(t["verdict"] == "Pass", f"{key} ineligible: {t['verdict']}")
    return name, t, links


def verified(ledger, key):
    name, t, links = check_record(ledger, key)
    report = audit(ledger, t["commit"])
    for k in (POS if key == "mutants" else [key]):
        po = f"PO-EPI-{POS[k]}"
        result = report["results"].get(po)
        if result != "substantiated":
            if result and ("mutant" in result or "control" in result or "incomplete run" in result):
                raise Failed(result)
            raise ValueError(f"{po}: {result} {report['errors']}")
    require(all(report["inputs"].get(p) == ledger.hashes[p] for p in links),
            f"{key} reader did not replay every linked receipt")
    out = dict(source=name, source_sha256=ledger.hashes[name], commit=t["commit"],
               evidence={p: ledger.hashes[p] for p in links}, digest_match=True, verdict=t["verdict"])
    if key == "mutants":
        for k in POS:
            check_record(ledger, k, t["commit"])
        # Substantiation includes both baselines, exact active kills and
        # case 9. Count the runs themselves, including both reference hosts.
        reports = []
        for receipt in links.values():
            artifact, = (a for a in receipt["artifacts"] if a["role"] == "mutations")
            raw = read(ledger.root, artifact["path"])
            require(report["inputs"][artifact["path"]] == digest(raw), "changed mutation report")
            reports.append(json.loads(raw)["summary"])
        out.update(killed=sum(r["killed"] for r in reports), survivors=sum(r["survived"] for r in reports),
                   invalid=sum(r["invalid_run"] for r in reports))
    return out


def leak(links):
    # Null is an explicit observation. An omitted leak check is unknown.
    confirmed = {r["summary"]["confirmed_actor_leak"] for r in links.values()} - {None}
    require(len(confirmed) <= 1 and all(isinstance(p, str) and p.strip() for p in confirmed),
            "ambiguous affected projection")
    return next(iter(confirmed), None)


def kill(ledger):
    name, t = ledger.record(KILL_KEY)
    _, wall = ledger.record("wall", t["commit"])
    links = ledger.bindings("wall", wall)
    require(links == ledger.bindings(KILL_KEY, t), "kill and wall refer to different twins")
    projection = leak(links)
    event = str(LEDGER / "events" / f"{t['date']}-kill-epi-1-fired.md")
    if projection is None:
        require(t["verdict"] == wall["verdict"] == "Pass" and event not in ledger.hashes
                and not (ledger.root / event).exists(), "unexpected kill event or unmeasured wall")
    else:
        ev = front(ledger.indexed(event))
        fallback = "delivered-report"
        require(wall["verdict"] == "Fail" and t["verdict"] == {"KillFired": {"fallback": fallback}}
                and (ev["event"], ev["gate"], ev["date"], ev["filer"]) == ("KillFired", KILL, t["date"], FILER)
                and ev["fallback"] == fallback and ev["removed_projection"] == projection
                and ev["reinstatement"] == "replacement passes twin replay"
                and set(ev["evidence_links"]) == links.keys(), "missing or inconsistent kill consequence")
    return dict(source=name, source_sha256=ledger.hashes[name], fired=projection is not None,
                event=event if projection else None, projection=projection, verdict=t["verdict"])


def fixture_index(root, names):
    """Only for a new, isolated copy. The registry checker validates this chain."""
    require(root.resolve() != REPO, "cannot index a live ledger")
    out, prev = [], "sha256:" + "0" * 64
    for name in sorted(names):
        line = encode(dict(path=name, prev=prev, sha256=digest(read(root, name)),
                           filed_at="2026-12-28T00:00:00Z", supersedes=None))
        out.append(line)
        prev = digest(line.rstrip(b"\n"))
    write(root / INDEX, b"".join(out))


def replace_field(raw, key, value):
    header, end, body = raw.partition(b"\n+++\n")
    require(end, "invalid scratch input")
    new, n = re.subn(rf"^{key}\s*=.*$", lambda _: f"{key} = {json.dumps(value)}",
                     header.decode(), count=1, flags=re.M)
    require(n == 1, f"cannot plant {key}")
    return new.encode() + end + body


def isolated(ledger, root, variant):
    """Only the eight active records and the precise CV-7s they resolve."""
    root.mkdir()
    schema = LEDGER / "_template/receipt.schema.json"
    for file in (schema, key_file(GATE)):
        write(root / file, read(ledger.root, file))
    expected, links = {}, set()
    _, anchor = ledger.record("temporal")
    for key in KEYS:
        name, t, sources = check_record(ledger, key, anchor["commit"])
        raw = ledger.indexed(name)
        if variant == "scope" and key == "identity":
            raw = replace_field(raw, "Support", "native-Canada")
            require(front(raw) == dict(t, scope=dict(SCOPE, Support="native-Canada")), "bad scope plant")
        if variant == "filer" and key == "forecast-ledger":
            raw = replace_field(raw, "filer", "BD-0023")
            require(front(raw) == dict(t, filer="BD-0023"), "bad filer plant")
        expected[key] = name
        links.update(p for p, r in sources.items() if variant != "missing" or r["bead"] != "BD-0023.3")
        write(root / name, raw)
    for name in links:
        write(root / name, ledger.indexed(name))
    fixture_index(root, links.union(expected.values()))
    return expected, anchor


def decisions(ledger, root, variant):
    records, anchor = isolated(ledger, root, variant)
    missing = {"scope": "identity", "missing": "forecast-ledger"}.get(variant)
    expected = {str(Path(path).relative_to(LEDGER)) for path in records.values()}
    selected = None
    results = {}
    for consumer, filer in CONSUMERS:
        use = root / LEDGER / "uses" / consumer / (GATE + ".md")
        fields = dict(consumer=consumer, gate=GATE, spec_revision=anchor["spec"], required_kind="Integrity",
                      required_build=anchor["commit"], trigger="M1 Gauge", required_keys=KEYS, rule="all-of",
                      permitted_dispositions=["Pass"], filer=filer)
        text = "".join(f"{k} = {json.dumps(v)}\n" for k, v in fields.items())
        axes = "".join(f"{k} = {json.dumps(v)}\n" for k, v in SCOPE.items())
        write(use, f"+++\n{text}\n[scope_selector]\n{axes}+++\n\nFixture use.\n".encode())
        out = root / (consumer + ".json")
        milestone = consumer.removesuffix("-exit")
        subprocess.run([os.environ["FRR_HARNESS_BIN"], "exit-eval", milestone,
                        "--ledger", root / LEDGER, "--report", out], check=True, timeout=120)
        report = json.loads(out.read_bytes())
        result, = report["uses"]
        decision, = front(use.read_bytes())["decision"]
        defects = []
        if variant == "missing":
            # Both the forecast row and the combined mutant row lose their
            # BD-0023.3 citation. Neither may be selected as a pass.
            defects = [dict(receipt_path=str(Path(records[k]).relative_to(LEDGER)),
                            filer=FILER, defect="UnresolvedEvidenceLink")
                       for k in ("forecast-ledger", "mutants")]
        require(report["milestone"] == milestone and result["consumer"] == consumer
                and result["gate"] == GATE
                and result["receipt_defects"] == sorted(defects, key=lambda d: d["receipt_path"]),
                f"invalid {consumer} use: {result['receipt_defects']}")
        outcome = result["decision"]
        if missing:
            problems = result["unsatisfied"]["missing"]
            require(report["verdict"] == "Unmet" and result["met"] is False
                    and {"CheckKey": missing} in problems and missing in outcome["verdict"]["NotRun"]["cause"]
                    and not outcome["selected"] and not decision["selected"]
                    and (variant != "scope" or {"Scope": "Support"} in problems),
                    f"{consumer} did not reject {missing}")
        else:
            require(report["verdict"] == "Met" and result["met"] is True and result["unsatisfied"] is None
                    and outcome["verdict"] == decision["verdict"] == "Pass"
                    and len(outcome["selected"]) == len(decision["selected"]) == len(KEYS)
                    and set(decision["selected"]) == expected
                    and len(set(decision["selected_digests"])) == len(KEYS), f"wrong selection for {consumer}")
            bindings = dict(zip(decision["selected"], decision["selected_digests"], strict=True))
            require(selected is None or bindings == selected, "consumer receipt digests disagree")
            selected = bindings
        results[consumer] = digest(out.read_bytes())
    return dict(decisions=results, selected=selected or {}, missing=missing, rejected=int(bool(missing)))


def registry(root, out):
    out.parent.mkdir(parents=True, exist_ok=True)
    run = subprocess.run([os.environ["XTASK_BIN"], "registry-check", LEDGER, "--repo", root,
                          "--out", out], timeout=180, check=False)
    data = out.read_bytes()
    result = json.loads(data)
    require(run.returncode in (0, 3, 8) and result["check"] == "ledger" and "plant" not in result
            and result["violations"] == len(result["details"])
            and bool(run.returncode) == bool(result["violations"]), "ledger checker fault")
    return dict(result, registry_sha256=digest(data))


def evaluate(ledger, step):
    if step in KEYS:
        return verified(ledger, step)
    if step in ("wrong-scope", "consumers"):
        return decisions(ledger, Path(step).resolve(), "scope" if step == "wrong-scope" else "positive")
    if step == "kill":
        return kill(ledger)
    if step in ("gate-keys", "kill-keys"):
        return declared(ledger.root, GATE if step == "gate-keys" else KILL)
    if step == "ledger":
        result = registry(ledger.root, Path(step) / "report.json")
        for key in (*KEYS, KILL_KEY):
            name, record = ledger.record(key)
            earlier = "kill" if key == KILL_KEY else key
            proof = json.loads(Path(earlier + ".json").read_bytes())
            require((name, ledger.hashes[name]) == (proof["source"], proof["source_sha256"]),
                    f"record changed during replay: {name}")
            if key != KILL_KEY:
                require({p: ledger.hashes[p] for p in record["evidence_links"]} == proof["evidence"],
                        f"producer evidence changed during replay: {name}")
        require(not result["violations"], f"ledger violations: {result['details']}")
        return result
    require(step == "wrong-filer", f"unknown step {step}")
    root = Path(step).resolve()
    records, _ = isolated(ledger, root, "filer")
    result = registry(root, root / "report.json")
    problem, = result["details"]
    require(result["wrong_filers"] == 1 and problem["rule"] == "ledger/wrong-filer"
            and problem["path"] == records["forecast-ledger"], f"wrong failure: {problem}")
    return result


def main(step):
    fixture = os.environ.get("FRR_EPI1_FIXTURE")
    root = Path(fixture).resolve() if fixture else REPO
    try:
        require(not fixture or root != REPO, "fixture cannot use live ledger")
        result = evaluate(Ledger(root), step)
        rc = 0
    except (ValueError, KeyError, TypeError, OSError, StopIteration, subprocess.SubprocessError) as e:
        print(f"{step}: {e}", file=sys.stderr)
        result = dict(verdict="Fail" if isinstance(e, Failed) else "NotRun", failure=str(e))
        rc = 2
    result.update(step=step, basis="isolated-test-only" if fixture else "ledger")
    write(Path(step + ".json"), encode(result))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))

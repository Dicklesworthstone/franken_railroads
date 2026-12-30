"""BD-0330 artifact producers. No writes to the source delivery ledger."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib

ROOT = Path(os.environ["FRR_GEN_SEAL_REPO"]).resolve(strict=True)
XTASK = os.environ["XTASK_BIN"]
HARNESS = os.environ["FRR_HARNESS_BIN"]
GATE = "GATE-GEN-SEAL"
KEY = Path(f"registries/gate_keys/{GATE}.toml")
DOCS = Path("docs/delivery")
CHECKOUT = Path("enrolled").resolve()
# Use the filer's CV-1 bead key for the scratch use. The original M1-exit
# decision and every indexed consumer are replayed independently below.
CONSUMER = "BD-0330"
WORLD = "gen:shortline/v1"
CARDS = {WORLD, "gen:shortline-mini/v1", "gen:hump-fixture/v1"}


def require(ok, why):
    if not ok:
        raise ValueError(why)


def digest(path):
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(Path(path).read_bytes())


def header(path):
    head, front, _ = path.read_text().split("+++\n", 2)
    require(not head, f"bad front matter in {path}")
    return tomllib.loads(front)


def invoke(argv, report, expected=(0,)):
    target = Path(report).absolute()
    require(not target.exists(), f"refusing to reuse {target}")
    status = subprocess.run([*argv, "--report", target], check=False, timeout=300).returncode
    require(status in expected, f"{argv[1]} returned {status}")
    return status, read(target)


def receipt():
    rows = [json.loads(line) for line in (ROOT / DOCS / "_index.jsonl").read_text().splitlines()]
    retired = {r.get("supersedes") for r in rows}
    paths = {r["path"]: r["sha256"] for r in rows if r["path"] not in retired}
    allowed = {p for p in paths if Path(p).parent == DOCS / "gates" / GATE and p.endswith("-generated.md")}
    selected = os.environ.get("FRR_GEN_SEAL_RECORD")
    key = tomllib.loads((ROOT / KEY).read_text())
    decl = key["keys"]["generated"]
    require(key["gate"] == GATE and decl["filer"] == "BD-0330" and decl["kind"] == "Integrity"
            and "retired" not in decl, "missing or inactive M1 key")
    if not selected and not allowed:
        return dict(gate=GATE, key="generated", current=False, status="unfiled")
    if not selected:
        require(len(allowed) == 1, "set FRR_GEN_SEAL_RECORD to one indexed generated record")
        selected, = allowed
    require(selected in allowed, "unregistered or withdrawn family record")
    record = ROOT / selected
    h = header(record)
    _, report = invoke([XTASK, "gate-record", GATE, "--key", "generated", "--repo", ROOT,
                        "--check", selected, "--receipts", *h["evidence_links"]], "replay.json")
    cards = h["generated"]["cards"]
    require({c["id"] for c in cards} == CARDS, "wrong family roster")
    for card in cards:
        require(card["world_card_digest"] in h["inputs"] and card["receipt"] in h["evidence_links"]
                and paths[card["receipt"]] == card["sha256"], f"unbound card {card['id']}")
    return dict(path=selected, sha256=digest(record), current=digest(record) == paths[selected],
                owner=h["spec"] == h["owner_row"] == key["owner_row"], cards=cards,
                replayed=report["record_matches"] and report["verdict"] == "pass",
                evidence=report["evidence"], verdict=h["verdict"])


def evaluate(consumer, name):
    _, result = invoke([HARNESS, "exit-eval", consumer, "--ledger", CHECKOUT / DOCS], name)
    relevant = [u for u in result["uses"] if u["gate"] == GATE and u["consumer"] == consumer]
    require(len(relevant) == 1, f"missing or ambiguous use by {consumer}")
    return relevant[0]


def enroll():
    # Add only the fixture use. Keep every original index position,
    # file digest and recorded decision.
    record = read("receipt.json")
    shutil.copytree(ROOT / DOCS, CHECKOUT / DOCS)
    shutil.copytree((ROOT / KEY).parent, (CHECKOUT / KEY).parent)
    for link in record["evidence"]:
        for artifact in read(CHECKOUT / link["path"])["artifacts"]:
            rel = Path(artifact["path"])
            require(not rel.is_absolute() and ".." not in rel.parts, "unsafe producer path")
            source = (ROOT / rel).resolve(strict=True)
            require(source.is_relative_to(ROOT) and digest(source) == artifact["sha256"],
                    f"wrong artifact {rel}")
            dest = CHECKOUT / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            if dest.exists():
                require(digest(dest) == digest(source), f"conflicting bytes at {rel}")
            else:
                shutil.copyfile(source, dest)
    use = CHECKOUT / DOCS / "uses" / CONSUMER / f"{GATE}.md"
    use.parent.mkdir(parents=True, exist_ok=True)
    spec = header(CHECKOUT / record["path"])["spec"]
    with use.open("x") as out:
        out.write(f'''+++
consumer = "{CONSUMER}"
gate = "{GATE}"
spec_revision = "{spec}"
trigger = "Fixture for the M1 sealed preflight"
required_keys = ["generated"]
permitted_dispositions = ["Pass"]
required_kind = "Integrity"
rule = "all-of"
fallback_witness = ""
filer = "BD-0330"
[scope_selector]
Profile = "generated/M1"
+++
''')
    result = evaluate(CONSUMER, "registration.json")
    require(result["met"], f"fixture use unmet: {result['unsatisfied']}")
    subprocess.run([XTASK, "registry-check", DOCS, "--repo", CHECKOUT,
                    "--index", use, "--out", "enrolled-index.json"], check=True, timeout=300)


def launch(repo, name, world=WORLD, consumer=CONSUMER):
    status, data = invoke([XTASK, "sealed-launch", "--repo", repo, "--world", world,
                           "--consumer", consumer], name, (0, 3))
    require(data["exit"] == status and data["world"] == world and data["consumer"] == consumer,
            "launch status or request mismatch")
    return data


def verify_consumers():
    receipt = read("receipt.json")
    expected = receipt["path"]
    verdict = receipt["verdict"] == "Pass"
    uses = []
    for number, path in enumerate(sorted((CHECKOUT / DOCS / "uses").glob(f"*/{GATE}.md"))):
        spec = header(path)
        if "generated" not in spec["required_keys"]:
            continue
        consumer = path.parent.name
        selected = launch(CHECKOUT, f"selection-{number}.json", consumer=consumer)
        require(selected["admitted"], f"launcher refused indexed use {consumer}")
        before = digest(path)
        result = evaluate(consumer, f"evaluation-{number}.json")
        require(before == digest(path), "exit evaluation rewrote a registered use")
        pin = selected["seal"]["selected_digest"]
        require(result["met"] == verdict and result["decision"]["selected"] == [{"receipt": pin}]
                and selected["seal"]["record"] == expected and selected["seal"]["sha256"] == receipt["sha256"],
                f"wrong selection for {consumer}")
        uses.append({"consumer": consumer, "pin": pin, "met": result["met"]})
    require(CONSUMER in {row["consumer"] for row in uses}, "missing fixture evaluation")
    return dict(selected_exactly=all(u["pin"] == uses[0]["pin"] for u in uses), uses=uses,
                selected=[expected], met=all(u["met"] for u in uses), consumers=len(uses))


def produce(step):
    if step == "receipt":
        return receipt()
    if step == "admitted":
        enroll()
        result = launch(CHECKOUT, "launch.json")
        record = read("receipt.json")
        result["same_receipt"] = (result.get("seal", {}).get("record") == record["path"]
                                  and result["seal"]["sha256"] == record["sha256"])
        return result
    if step == "withdrawn":
        rel = Path(read("receipt.json")["path"])
        other = Path("without-seal").resolve()
        shutil.copytree(CHECKOUT, other, ignore=lambda folder, _: [rel.name]
                        if Path(folder) == CHECKOUT / rel.parent else [])
        require(not (other / rel).exists(), "receipt still present")
        stale = os.environ.get("E2E_PLANT") == "launcher_skips_seal"
        # Model an admission cache keyed only by world. It returns the
        # preceding real answer without consulting the withdrawn record.
        if stale:
            print("MUTANT_ACTIVATED: launcher_skips_seal (cached world admission)", file=sys.stderr)
            result = read("launch.json")
            require(result["admitted"] and result["world"] == WORLD, "missing cached admission")
        else:
            result = launch(other, "missing.json")
        return dict(result, stale=stale)
    if step == "narn":
        return launch(CHECKOUT, "cross-family.json", world="NarnInference")
    if step == "key_file":
        table = tomllib.loads((ROOT / KEY).read_text())
        key = table["keys"]["generated"]
        return dict(path=str(KEY), sha256=digest(ROOT / KEY), active=table["gate"] == GATE
                    and "retired" not in key, filer=key["filer"], kind=key["kind"])
    if step == "ledger_check":
        report = Path("target/ledger-check/report.json")
        result = subprocess.run([XTASK, "registry-check", DOCS, "--repo", ROOT, "--out", report],
                                check=False, timeout=300)
        data = read(report)
        require("plant" not in data, "planted registry checker")
        return dict(data, exit=result.returncode)
    if step == "gate_eval":
        return verify_consumers()
    raise ValueError(f"unknown step {step}")


if __name__ == "__main__":
    name, = sys.argv[1:]
    try:
        observation = produce(name)
    except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError) as error:
        print(f"{name}: {error}", file=sys.stderr)
        observation = {"error": str(error)}
    # The runner reserves refusal_code for Cab commands. Evaluate the
    # original value on the artifact and log it under a distinct name.
    if name in ("withdrawn", "narn"):
        observation["observed_code"] = observation.get("refusal_code")
    with Path(f"{name}.json").open("x") as stream:
        json.dump(dict(observation, reality="no-claim"), stream, sort_keys=True)
        stream.write("\n")

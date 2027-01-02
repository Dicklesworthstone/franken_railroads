"""BD-0290.3. Independently verify both R-1 sources and their offline products."""
from decimal import Decimal, ROUND_HALF_EVEN
from fractions import Fraction
import json
import os
from pathlib import Path
import sys

# Also used by the shell driver under Python isolated mode.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import fetch_split as split

OPEN = split.INGEST / "SRC-US-032/1.0"
PRIVATE = split.INGEST / "SRC-US-094/1.0"
OPEN_SET = "3495da3e03c10f399b317284bdc4eccb01cdd018f582f19eb80d52fd632fcbfb"
PRIVATE_SET = "cf880a8b68c8d954e2d0874b0ff6f46306d6053d4cbfe483a6e26f0aed6ad656"
ANSWERS = "cd9a2bb88b3d681af6e209e465222a203612232c7bf63fefa7cde6385b62676c"
PROPER = "compare.no_witness"
REFUSAL = "refusal.displayed_total_shortcut"
OBJECT = "known_answers.json"
CONTROL = """
["720TOTAL"]
schedule = 720
lines = [6]
columns = "b*c"
unit = "million_gtm"
scale = 100
rounding = "half_even"
"""
need = split.need


def pins():
    for folder, source in ((PRIVATE, "bnsf2025"), (OPEN, "stb")):
        for n in (720, 755):
            manifest = (f"schedule{n}.json" if folder == PRIVATE else "snapshots.json")
            snapshot = split.digest(split.read(folder / manifest)["input"]["snapshot"])
            table = split.digest((folder / f"schedule{n}.digest").read_text().strip())
            yield f"interpret.{n}.{source}", snapshot, table


def registered_code(rows=None):
    if rows is None:
        import tomllib
        rows = tomllib.loads((split.REPO / "registries/refusals.toml").read_text())["refusal"]
    matches = [row for row in rows if "BD-0290.3" in row["contexts"] and row["status"] == "active"]
    if not matches:
        return None
    need(len(matches) == 1 and matches[0]["family"] == "Evidence" and matches[0]["exit"] == 3,
         "ambiguous or incompatible BD-0290.3 refusal")
    return f'RC-{matches[0]["code"]:03d}'


def plan(code):
    steps = []

    def cab(step, verb, pin, checks, refusal=None):
        row = dict(step=step, kind="cab_step", required=True, fixture_id="snapshot",
                   expected_digest=pin, expected_exit=3 if step == REFUSAL else 0)
        if refusal:
            row["expected_refusal"] = refusal
        row["predicate"] = " && ".join(
            ['reality == "no-claim"', f'data.verb == "{verb}"', *checks])
        steps.append(row)

    for name, snapshot, table in pins():
        checks = ["data.synthetic == false", "data.admitted == false",
                  f'data.interpretation.snapshot == "{snapshot}"',
                  f'data.interpretation.canonical == "{table}"']
        if name.endswith(".bnsf2025"):
            checks.append("data.quarantined_test_only == true")
        cab(name, "src.interpret", "sha256:" + snapshot, checks)
    cab(PROPER, "src.compare", "blake3:" + OPEN_SET, [
        'data.source == "SRC-US-032"', "data.synthetic == false", "data.admitted == false",
        'data.comparison.disposition == "ScopeDiscrepancy"',
        'data.comparison.residual_display == "-0.0016%"', "data.comparison.witness == null",
        "data.target_percent == null", "data.comparison.operands[0].million_gtm.rounded == 111987446",
        "data.comparison.operands[1].million_gtm.rounded == 1119892875"])
    checks = ["refusal.exit == 3"]
    if code:
        checks.append(f'refusal.code == "{code}"')
    cab(REFUSAL, "src.compare", "blake3:" + OPEN_SET, checks, code)
    cab(split.R1, "src.interpret", "blake3:" + PRIVATE_SET, [
        'data.scope == "r1-720-755"', "data.offline == true", "data.admitted == false",
        "len(data.artifacts) == 3", f'data.snapshot_digest == "{PRIVATE_SET}"',
        f'data.artifacts[2].digest == "{ANSWERS}"',
        *(f"data.artifacts[{i}].equal == true" for i in range(3))])
    steps.append(dict(step="artifact.known_answers", kind="artifact_step", required=True,
                      object=OBJECT, predicate='child_exit == 0 && receipt.720AD == "1119874.46"'
                      ' && receipt.755L104 == "1119892.875" && receipt.residual == "-0.0016%"'
                      ' && receipt.negative_control.720TOTAL == "1465062.78"'
                      ' && receipt.disposition == "ScopeDiscrepancy"'))
    return dict(bead="BD-0290.3", steps=steps)


def plant(directory):
    # Write a new file only in this run. The ordinary registry stays compiled in.
    text = (split.REPO / "registries/r1_operands.toml").read_text()
    with (directory / "r1_operands.toml").open("x") as out:
        out.write(text + CONTROL)


def check_operands(operands, keys):
    need(len(operands) == 2, "two operands")
    for item, key, label, amount, scale in zip(operands, keys, ("720AD", "755L104"),
                                              (111987446, 1119892875), (100, 1000)):
        value = item["million_gtm"]
        exact = value["exact"]
        need((item["snapshot"], item["table"]) == key and item["operand"] == label,
             "registered operand provenance")
        need(value["scale"] == scale and value["rounded"] == amount and
             Fraction(exact["num"], exact["den"]) == Fraction(amount, scale),
             "exact million GTM before display rounding")


def verify_workbook(opened, keys):
    """Recompute the residual independently from the two public interpretations."""
    workbook = [keys[0][0]]
    need(len(keys) == 2 and keys[1][0] == workbook[0], "one STB workbook")
    need(opened["source"] == "SRC-US-032" and opened["respondent"] == "BNSF"
         and opened["year"] == 2025 and opened["admitted"] is False
         and opened["served"] is True, "unexpected workbook or admission")
    need(opened["snapshot_set"] == workbook and opened["snapshot_digest"] == OPEN_SET
         and opened["synthetic"] is False and opened["planted"] is False, "Open comparison")
    c = opened["comparison"]
    check_operands(c["operands"], keys)
    a, b = Decimal("1119874.46"), Decimal("1119892.875")
    exact = Fraction((a - b) * 100) / Fraction(b)
    ratio = c["residual_percent"]
    need(Fraction(ratio["num"], ratio["den"]) == exact, "exact residual")
    display = ((a - b) * 100 / b).quantize(Decimal("0.0001"), rounding=ROUND_HALF_EVEN)
    need(c["residual_display"] == f"{display}%" and c["disposition"] == "ScopeDiscrepancy"
         and c["witness"] is None and opened["target_percent"] is None, "no implied parity pass")
    return c


def observation(envelope):
    need(envelope["reality"] == "no-claim" and envelope.get("claim_type") is None,
         "unexpected claim")
    need(not envelope.get("world_digest") and not envelope.get("artifact_digest"),
         "unexpected world or artifact digest")
    data = envelope["data"]
    need(not envelope.get("refusal") and data["admitted"] is False,
         "unexpected refusal or admission")
    return data


def verify_sources(captures):
    keys = []
    for step, snapshot, table in pins():
        row = observation(captures[step])
        private = step.endswith(".bnsf2025")
        need(row["synthetic"] is False and row.get("quarantined_test_only", False) is private,
             "source compartment")
        measured = row["interpretation"]
        key = measured["snapshot"], measured["canonical"]
        need(key == (snapshot, table), "table and input pin")
        keys.append(key)

    left, right = keys[0][0], keys[1][0]
    workbook = [keys[2][0]]
    need(left != right and keys[3][0] == workbook[0], "two publisher objects and one workbook")
    return keys, verify_workbook(observation(captures[PROPER]), keys[2:])


def verify_observations(captures):
    """Verify both populations and the isolated rebuild independently of the shortcut."""
    keys, c = verify_sources(captures)
    left, right = keys[0][0], keys[1][0]
    rebuilt = observation(captures[split.R1])
    need(rebuilt["snapshot_set"] == sorted((left, right)) and
         rebuilt["snapshot_digest"] == PRIVATE_SET and rebuilt["offline"] is True,
         "rebuild input set")
    artifacts = rebuilt["artifacts"]
    need(len(artifacts) == 3, "two tables and known answers")
    products = []
    for row, label, expected, inputs in zip(
            artifacts, ("r1-720", "r1-755", "r1.known_answers"),
            (keys[0][1], keys[1][1], ANSWERS), ([left], [right], [left, right])):
        detail = row["detail"]
        need(row["name"] == label and row["snapshots"] == inputs and
             row["expected"] == row["digest"] == expected and row["equal"] is True,
             "offline rebuild roots")
        need(detail["source"] == "SRC-US-094" and detail["quarantined_test_only"] is True and
             detail["synthetic"] is False, "private known answer only")
        if label != "r1.known_answers":
            products.append(dict(snapshot=inputs[0], table=expected, operand=detail["operand"],
                                 million_gtm=detail["million_gtm"]))
    check_operands(products, keys[:2])
    rebuilt_bytes = artifacts[2]["detail"]["receipt"].encode()
    need(rebuilt_bytes == (PRIVATE / OBJECT).read_bytes(), "offline receipt must be byte-identical")
    receipt = json.loads(rebuilt_bytes)
    need(receipt["tables"] == [k[1] for k in keys[:2]] and receipt["snapshots"] == [left, right]
         and receipt["disposition"] == c["disposition"] and
         receipt["residual"] == c["residual_display"], "receipt links to both measured tables")
    return dict(receipt=receipt, workbook=keys[2][0], known_answers_digest=artifacts[2]["digest"],
                comparison=captures[PROPER]["data"]["snapshot_digest"],
                quarantined_test_only=True, admitted=False)


def verify(captures, code):
    need(code, "unregistered shortcut refusal")
    result = verify_observations(captures)
    env = captures[REFUSAL]
    red = env["data"]
    need(env["reality"] == "no-claim" and env.get("claim_type") is None
         and not env.get("world_digest") and not env.get("artifact_digest")
         and red["snapshot_set"] == [result["workbook"]] and "comparison" not in red
         and env["refusal"]["code"] == code and env["refusal"]["exit"] == 3,
         "displayed total must be refused")
    return result


def check_redirect():
    """Prove the same sandbox cannot rebuild through a live publisher redirect.

    A degraded response can show that no data escaped. It cannot prove a
    dedicated refusal, and never earns a step in the eight-step run.
    """
    import subprocess
    cmd = [sys.executable, "-IB", str(Path(split.__file__).resolve()), "--robot", "src",
           "interpret", "--rebuild", "--offline", "--scope", "r1-720-755"]
    env = dict(os.environ, FRR_REBUILD_STEP=split.R1_FETCH)
    child = subprocess.run(cmd, env=env, stdout=subprocess.PIPE, check=False, timeout=90)
    need(child.returncode == 4 and child.stdout.count(b"\n") == 1, "publisher redirect must fail")
    result = json.loads(child.stdout)
    need(result["event"] == "frr.src.interpret/1" and result["refusal"]["exit"] == 4
         and result["reality"] == "no-claim" and "artifacts" not in result["data"]
         and "interpretation" not in result["data"], "redirect returned data")
    code = result["refusal"]["code"]
    live, _ = split.registered_controls()
    if live:
        need(code == live, "wrong registered fetch refusal")
    print(f"Isolated BNSF redirect returned no products ({code}, dedicated code registered={bool(live)})",
          file=sys.stderr)


def main(mode):
    if mode == "plan":
        print(split.wire(plan(registered_code())).decode())
    elif mode == "registered":
        if not registered_code():
            print("BD-0290.3 refusal pending. Shortcut and receipt remain unexecuted.", file=sys.stderr)
            raise SystemExit(2)
    elif mode == "check-redirect":
        check_redirect()
    elif mode == "selectors":
        for name, snapshot, _ in pins():
            print(name, snapshot, "r1-" + name.split(".")[1])
    elif mode == "plant":
        plant(Path(os.environ["E2E_RUN_DIR"]))
    elif mode == "receipt":
        code = registered_code()
        names = [row["step"] for row in plan(code)["steps"][:-1]]
        captures = {n: split.read(Path("steps") / n / "envelope.json") for n in names}
        split.write(Path(OBJECT), verify(captures, code))
    else:
        raise SystemExit(4)


if __name__ == "__main__":
    main(*sys.argv[1:])

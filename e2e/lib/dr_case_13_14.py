"""Step producers for e2e/m0_dr_case_13_14.sh (BD-0344, DR suite cases 13 and 14) and
e2e/m0_dr_case_15.sh (BD-0345, DR suite case 15).

Each subcommand writes one JSON step object that the runner's predicate reads; the producer's exit code is
recorded, never checked (CV-8).

  libtest <test_bin> <test_name> <out>
      run one libtest test exactly; report passed/failed counts from libtest's `test result:` line.
  mutant <mutation_report> <mutant_id> <out> [survives]
      extract one mutant row and its baseline from an `frr-mutation-report/1` report; `survives` is the
      E2E_PLANT=mutant_survives substitution (the receipt's verdict replaced by `Survived`).
  case14 <mutation_report> <xtask_bin> <repo> <workdir> <out>
      the compile-fail half (mut-dr-14-units Killed by exactly case14_compile_fail with a green baseline and
      activation) and the lint half (`xtask check-contracts --only equations` on a planted repository whose
      only equation compares dollars with car-hours through raw integers).
"""
import hashlib
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

RULE = "contracts/equation-units"
PLANT = '''schema_version = 1

[[equation]]
id = "EQ-DR14-PLANT-UNITS"
name = "dr14_planted_units"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "bool"
value_perimeter = "planted DR suite case 14: dollars compared with car-hours through raw integers"
domain_assumptions = ["planted negative (mut-dr-14-units)"]
signature = "pub fn dr14_planted_units(shadow_price: Money, delay: CarHours) -> bool"
body = """
shadow_price.minor() < delay.value()
"""
implementation = "fixture:e2e-dr14-plant"
'''


def sha(b):
    return "sha256:" + hashlib.sha256(b).hexdigest()


def write(out, obj):
    Path(out).write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def libtest(bin_path, test, out):
    p = subprocess.run([bin_path, test, "--exact", "--nocapture"], capture_output=True)
    text = p.stdout.decode(errors="replace")
    m = re.search(r"^test result: \w+\. (\d+) passed; (\d+) failed", text, re.M)
    passed, failed = (int(m.group(1)), int(m.group(2))) if m else (0, 0)
    sys.stderr.write(p.stderr.decode(errors="replace")[-4000:])
    report = {"test": test, "passed": passed, "failed": failed, "exit_code": p.returncode,
              "stdout_sha256": sha(p.stdout), "result_line_found": bool(m)}
    # `E2E_FIELD key=value` lines the test prints (e.g. the refusal code it observed); never
    # overriding the runner-derived keys above.
    for key, value in re.findall(r"^E2E_FIELD (\w+)=(.*)$", text, re.M):
        report.setdefault(key, value)
    write(out, report)


def mutant_row(report_path, mid):
    raw = Path(report_path).read_bytes()
    rep = json.loads(raw)
    row = next((m for m in rep.get("mutants", []) if m.get("id") == mid), None)
    base = None
    if row:
        base = next((b for b in rep.get("baselines", [])
                     if b.get("package") == row.get("package") and b.get("test") == row.get("test")), None)
    return rep, raw, row, base


def mutant(report_path, mid, out, plant=None):
    rep, raw, row, base = mutant_row(report_path, mid)
    if row is None:
        write(out, {"id": mid, "outcome": None, "baseline": None, "activation": None, "report_sha256": sha(raw)})
        return
    outcome = "Survived" if plant == "survives" else row.get("verdict")
    write(out, {
        "id": mid, "outcome": outcome, "planted": plant,
        "baseline": "green" if base and base.get("ok") else ("red" if base else None),
        "activation": row.get("activation") or None, "failed": row.get("failed"), "kills": row.get("kills"),
        "test": row.get("test"), "commit": rep.get("commit"), "report_sha256": sha(raw),
    })


def case14(report_path, xtask, repo, workdir, out):
    rep, raw, row, base = mutant_row(report_path, "mut-dr-14-units")
    matched = bool(row and row.get("verdict") == "Killed" and row.get("failed") == ["case14_compile_fail"]
                   and base and base.get("ok") and row.get("activation"))
    work = Path(workdir)
    src = Path(repo) / "tools/plan-check/contracts/src"
    (work / "tools/plan-check/contracts/src").mkdir(parents=True, exist_ok=True)
    for f in ("lib.rs", "generated.rs", "projections.rs"):
        shutil.copyfile(src / f, work / "tools/plan-check/contracts/src" / f)
    (work / "registries").mkdir(parents=True, exist_ok=True)
    (work / "registries/equations.toml").write_text(PLANT, encoding="utf-8")
    report = work / "contracts.json"
    p = subprocess.run([xtask, "check-contracts", "--repo", str(work), "--only", "equations",
                        "--scratch", str(work / "scratch"), "--out", str(report)], capture_output=True)
    sys.stderr.write(p.stderr.decode(errors="replace")[-4000:])
    lint = json.loads(report.read_text()) if report.is_file() else {}
    hits = [v for v in lint.get("violations", []) if v.get("rule") == RULE]
    write(out, {
        "compile_fail_matched": matched,
        "mutant": {"verdict": row.get("verdict") if row else None, "failed": row.get("failed") if row else None,
                   "activation": row.get("activation") if row else None},
        "violations": len(lint.get("violations", [])), "rule": hits[0]["rule"] if hits else None,
        "rule_hits": len(hits), "contracts_exit": p.returncode,
        "plant_sha256": sha(PLANT.encode()), "mutation_report_sha256": sha(raw),
    })


def main(argv):
    cmd = argv[1]
    if cmd == "libtest":
        libtest(*argv[2:5])
    elif cmd == "mutant":
        mutant(*argv[2:6])
    elif cmd == "case14":
        case14(*argv[2:7])
    else:
        sys.exit(f"unknown subcommand {cmd}")


if __name__ == "__main__":
    main(sys.argv)

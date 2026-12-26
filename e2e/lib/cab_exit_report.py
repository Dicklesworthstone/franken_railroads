"""Producer for e2e/m0_cab_exit.sh (BDX-0036): run cab_exit.py and record its totals as JSON.

python3 -I cab_exit_report.py <cab_exit.py> <frr> <new scratch dir> <report.json>

The report always gets written. A failed variant shows up as exit != 0 with the stderr tail,
so the step's predicate fails it (CV-4 exit 2) and the cause is kept in the run directory.
"""

import json
import re
import subprocess
import sys

script, frr, scratch, out = sys.argv[1:]
proc = subprocess.run([sys.executable, "-I", script, frr, scratch], capture_output=True, text=True)
lines = proc.stdout.splitlines()
report = {"exit": proc.returncode, "enrolled": None, "passed": None, "false_successes": None,
          "skipped": None, "variants": [], "stderr_tail": proc.stderr.splitlines()[-40:]}
for line in lines:
    if m := re.fullmatch(r"enrolled (\d+) .*", line):
        report["enrolled"] = int(m.group(1))
    elif m := re.fullmatch(r"passed (\d+) false successes (\d+), skipped (\d+)", line):
        report["passed"], report["false_successes"], report["skipped"] = map(int, m.groups())
    elif m := re.fullmatch(r"(\w+) (pass|fail|missing-capability) unchanged ([0-9a-f]{64})", line):
        report["variants"].append({"case": m.group(1), "status": m.group(2), "ledger_digest": m.group(3)})
with open(out, "w", encoding="utf-8") as stream:
    json.dump(report, stream, indent=1, sort_keys=True)
    stream.write("\n")

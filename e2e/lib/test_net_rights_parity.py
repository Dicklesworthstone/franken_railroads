"""BD-0040. Verify the archived record reads and each planted failure."""

import json
import os
from pathlib import Path
import runpy
import subprocess
import sys


HERE = Path(__file__).resolve().parent
NetCapture = runpy.run_path(str(HERE / "net_capture.py"))["NetCapture"]
STEPS = ["pins", "parity", "known", "residuals", "query", "double",
         "bound", "bound_cells", "grain", "coal", "superseded"]
FAULTS = {"duplicate_cell": "bound_cells", "wrong_traffic": "grain",
          "retained_grant": "superseded"}


def filed(data):
    return {(c["schedule"], c["area"], c["line"], c["column"]): c["filed"]
            for c in data["report"]["cells"]}


class Rights(NetCapture):
    script = "net_rights_parity"
    verb = "net.rights"
    bead = "BD-0040"

    def check_capture(self, run, plant, first, rc):
        self.assertEqual(FAULTS[plant] if plant else None, first)
        rows = self.verified_steps(run, STEPS, plant, first, rc)

        def read(step, bound=True):
            env = json.loads((run / "steps" / step / "envelope.json").read_bytes())
            data = env["data"]
            self.assertEqual(rows[step]["exit_code"], 0)
            self.assertIsNone(rows[step]["refusal_code"])
            self.assertIs(data["admitted"], bound)
            self.assertEqual(env["artifact_digest"], "blake3:" + env["data_digest"])
            if bound:
                self.assertEqual(data["support"], "BoundReleaseSet")
                self.assertEqual(data["before"], data["after"])
                self.assertEqual(env["anchor_before"], env["anchor_after"])
                self.assertEqual(env["anchor_before"], "{seq}:{root}".format(**data["before"]))
                refs = ["blake3:" + data["projection_receipt"]]
                if step == "bound":
                    refs.append("blake3:" + data["filing_admission"])
                self.assertEqual(env["receipt_refs"], refs)
                for name in ("receipt_refs", "anchor_before", "anchor_after"):
                    self.assertEqual(rows[step][name], env[name])
            else:
                self.assertNotIn("receipt_refs", env)
            return data

        excerpt = read("parity", False)
        self.assertEqual(excerpt["support"], "UnadmittedExcerpt")
        self.assertEqual(read("query", False)["support"], "SyntheticControl")
        self.assertEqual(read("double", False)["report"]["failure"], "FiledArithmetic")
        record = read("bound")
        self.assertEqual(record["report"]["verdict"], "Fail")
        self.assertEqual(record["manifest"]["verdict"], "StructuralOnly")
        self.assertEqual(record["arcs"], 18)
        self.assertEqual(len(filed(record)), 403)
        self.assertEqual(filed(record), filed(excerpt))
        for key in ("roster_digest", "source_table", "compared_table"):
            self.assertEqual(record[key], excerpt[key])
        cells = json.loads((run / "bound_cells.json").read_bytes())
        self.assertEqual(cells["invalid"], 0)
        self.assertEqual(cells["thresholds"], 32)
        self.assertIs(cells["same_filing"], True)
        self.assertIs(cells["agrees"], True)
        want = 402 if plant == "duplicate_cell" else 403
        self.assertEqual((cells["distinct"], cells["identical"]), (want, want))
        if plant == "duplicate_cell":
            return

        def service(step, commodity):
            data = read(step)
            self.assertIsNone(rows[step]["claim_type"])
            request, answer = data["service"], data["answer"]
            self.assertEqual(request["traffic"], commodity)
            self.assertEqual(request["action"], "Setout")
            self.assertEqual(request["endpoints"]["destination"], str(2**128 - 1))
            self.assertEqual((request["effective_ms"], request["end_exclusive_ms"]),
                             (1767312000000, 1767398400000))
            self.assertEqual(len(set(data["register_claims"])), 5)
            self.assertEqual(answer["physical"], [str(2**128 - 6)])
            self.assertEqual(answer["connectivity"]["state"], "Path")
            if commodity == "grain":
                self.assertEqual(answer["permission"], "Supported")
                leg, = answer["legs"]
                self.assertEqual(leg["right"], str(2**128 - 6))
                self.assertEqual(leg["endpoints"], request["endpoints"])
                self.assertIn(leg["evidence"], data["register_claims"])
                self.assertIn(leg["rule"]["determination"], data["register_claims"])
            else:
                self.assertEqual(answer["permission"], "OutsideScope")
                self.assertEqual(answer["legs"], [])
                self.assertEqual(answer["findings"][0]["predicate"], "Traffic")
            return data

        if plant == "wrong_traffic":
            service("grain", "coal")
            return
        grain, coal = service("grain", "grain"), service("coal", "coal")
        self.assertEqual({**grain["service"], "traffic": "coal"}, coal["service"])
        for key in set(grain) - {"answer", "service"}:
            self.assertEqual(grain[key], coal[key], key)
        self.assertEqual(grain["answer"]["connectivity"], coal["answer"]["connectivity"])
        self.assertNotEqual(rows["grain"]["artifact_digest"], rows["coal"]["artifact_digest"])
        if plant == "retained_grant":
            self.assertEqual(service("superseded", "grain"), grain)
            return
        revoked = json.loads((run / "steps/superseded/envelope.json").read_bytes())
        self.assertEqual(rows["superseded"]["exit_code"], 3)
        self.assertEqual(rows["superseded"]["refusal_code"], "RC-250")
        for key in ("artifact_digest", "receipt_refs", "anchor_before", "anchor_after"):
            self.assertIsNone(revoked.get(key))
        for key in ("service", "answer", "register_claims"):
            self.assertNotIn(key, revoked["data"])


if __name__ == "__main__":
    check = Rights().check_capture
    if sys.argv[1:2] == ["--check-capture"]:
        directory, fault, step, code = sys.argv[2:]
        check(Path(directory), fault, step or None, int(code))
    else:
        root = Path(os.environ["FRR_RIGHTS_VERIFY_DIR"]).resolve()
        for plant, first in [("", None), *FAULTS.items()]:
            run = root / (plant or "control")
            rc = subprocess.call(["bash", HERE.parent / "net_rights_parity.sh"],
                                 env=dict(os.environ, E2E_RUN_DIR=str(run), E2E_PLANT=plant))
            check(run, plant, first, rc)

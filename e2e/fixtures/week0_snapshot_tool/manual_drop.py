"""Drop the fixture manual acquisition for fx-blocked and write what the
manifest row must record (step.sh fixture_403_manual).
Usage: manual_drop.py <primary-root> <expected.json>"""
import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

drop = Path(sys.argv[1]) / "inbox/manual/SRC-US-041/fx-blocked"
drop.mkdir(parents=True, exist_ok=True)
payload = b"Week Ending,Railroad,Dwell\n11/7/2026,Fixture,12.5\n11/21/2026,Fixture,13.5\n"
retrieved_at = "2026-11-29T12:00:00Z"
attestation = {
    "operator_role": "fixture operator",
    "attestation": "Synthetic fixture created locally; no publisher download is claimed.",
    "retrieved_at": retrieved_at,
}
(drop / "blocked.csv").write_bytes(payload)
(drop / "attestation.json").write_text(json.dumps(attestation) + "\n")
expected = {
    "sha256": hashlib.sha256(payload).hexdigest(),
    "retrieved_at": int(datetime.strptime(retrieved_at, "%Y-%m-%dT%H:%M:%SZ")
                        .replace(tzinfo=timezone.utc).timestamp() * 1000),
    "operator_role": attestation["operator_role"],
    "attestation": attestation["attestation"],
}
Path(sys.argv[2]).write_text(json.dumps(expected) + "\n")

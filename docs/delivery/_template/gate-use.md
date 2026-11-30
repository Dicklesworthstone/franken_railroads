+++
# Registered use template (BD-0005; §40.1 rule 4). Copy to
# docs/delivery/uses/<consumer>/<GATE-ID>.md. The registration comes first;
# BD-0320 records each GateUseDecision in [[decision]] at its committed
# ledger position, with the exact receipts it selected, even when a newer
# receipt would also be eligible.

consumer = "BD-xxxx"            # a bead key, or an exit name such as "M0-exit"
gate = "GATE-XXXX-1"
spec_revision = "sha256:0000000000000000000000000000000000000000000000000000000000000000"  # the gate spec digest this use relies on
trigger = "what makes the consumer consult the gate"
required_keys = ["check-key"]   # declared keys of registries/gate_keys/<GATE-ID>.toml
rule = "all-of"                 # "all-of" | "any-of" over required_keys
permitted_dispositions = ["Pass"]   # verdict variants this use accepts, e.g. ["Pass", "FallbackExercised"]
fallback_witness = ""           # the pre-stated fallback whose exercise this use accepts ("" when none)
filer = "BD-xxxx"

[scope_selector]                # ScopeAxis = selector
Profile = "core/reference"

[[decision]]                    # GateUseDecision { use_spec, request_subject, selected, linkage, verdict }
use_spec = "sha256:0000000000000000000000000000000000000000000000000000000000000000"  # digest of the registration above
request_subject = "what was asked, at which ledger position"
selected = ["docs/delivery/gates/GATE-XXXX-1/YYYY-MM-DD-check-key.md"]
linkage = "how the selected receipts satisfy required_keys under rule"
verdict = "Pass"                # same vocabulary as a gate record's verdict
+++

# Use of <GATE-ID> by <consumer>

Why the consumer relies on this gate, in prose. The decision rows above are
the record.

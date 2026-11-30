+++
# Gate record template (BD-0005). Copy to
# docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md and fill every
# field. One TOML key per `GateReceipt` field (§40.2; the Rust types are
# BD-0320's, frr-harness::exit), plus the ledger additions marked below.

gate = "GATE-XXXX-1"            # the plan's ID verbatim; "GATE-XXXX-1 v2" after an ADR re-scope (cite the ADR in evidence_links)
spec = "sha256:0000000000000000000000000000000000000000000000000000000000000000"  # digest of the owner row's registered trigger, comparator, threshold and support
check = "check-key"             # a declared, non-retired key of registries/gate_keys/<GATE-ID>.toml; equals the file name's key
kind = "Integrity"              # KnownAnswer | Parity | Holdout | Prospective | Reconciliation | Performance | Integrity | DecisionEvidence
commit = "0000000000000000000000000000000000000000"  # the build the evidence was produced from
inputs = ["sha256:0000000000000000000000000000000000000000000000000000000000000000"]  # snapshots, world seeds, fixture digests
measured_by = "actor-id"
date = "YYYY-MM-DD"
verdict = "Pass"                # "Pass" | "Fail" | { KillFired = { fallback = "…" } } | { FallbackExercised = { fallback = "…" } }
                                # | { NotRun = { cause = "…" } } | { NotApplicable = { trigger_basis = "…" } }; never "Pending"

# Ledger additions (BD-0005):
filer = "BD-xxxx"               # the bead that files this record; equals its key table's filer (OR3-02)
reviewer = "name"               # for an oracle recapture, someone who did not write the code under test (§39.10)
owner_row = "§nn.nn GATE-XXXX-1"
evidence_links = ["docs/delivery/receipts/BD-xxxx/YYYY-MM-DD-name.json"]  # at least one; each resolves to a file or an indexed receipt digest
supersedes = ""                 # for a correction or a versioned re-scope: the earlier record's path, which stays; "" otherwise

[scope]                         # EvaluationScope: ScopeAxis = selector (Profile, Estimand, Support, Vintage, Jurisdiction, Role, Lane)
Profile = "core/reference"

[execution]                     # ExecutionReceiptRef
tool = "e2e/<script>.sh"        # exact binary or tool
config = ""                     # configuration (path or digest; "" when none)
fixture = ""                    # fixture identity ("" when none)
result = "exit 0"               # terminal result
# runner = "week0-minimal"      # optional: the e2e runner and run ID
# run_id = "…"

[evidence]                      # EvidenceArtifactRef, resolved under the consumer's authorization
path = "docs/delivery/receipts/BD-xxxx/YYYY-MM-DD-name.json"
sha256 = "sha256:0000000000000000000000000000000000000000000000000000000000000000"

[denominator]                   # with its dependence unit
unit = "targets"
count = 0
dependence_unit = "target"

[[measured]]                    # one table per measured value
name = "measurement"
value = "0"
interval = ""                   # "" when not an interval estimate
threshold = ""
comparator = ""

# [n_rule]                      # MF-18, comparative gates only
# pairs = 0
# s_delta = "…"
# half_width = "…"
# met = false
# achieved = "…"

# [host]                        # MF-4, compute gates only
# host = "…"
# scheduled_cores = 0
# load_milli = 0                # concurrent load × 1000; omit when unknown
+++

# <GATE-ID> — <check-key>, <YYYY-MM-DD>

Prose evidence summary: what was measured, against which owner-row criterion,
with what result, and where each piece of evidence is. Prose is never
evidence; every claim here points at an `evidence_links` entry.

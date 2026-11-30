# docs/delivery/

The gate ledger and the delivery log. The delivery log lives here and never in
the plan (§0.7). The milestone exit evaluator (BD-0320) parses this tree
mechanically, and `cargo xtask registry-check docs/delivery` (BD-0005.1)
rejects anything that does not fit this contract. The format is BD-0005's.

## Contract

- **Layout:** the CV-1 tree below; every gate record, use, event and
  receipt lives at its path shape, and `_template/` is never evidence.
- **Format:** TOML front matter between `+++` lines, from the templates in
  `_template/`; receipts are JSON against `_template/receipt.schema.json`.
- **Keys:** a record's `check` is a declared, non-retired key of
  `registries/gate_keys/<GATE-ID>.toml`, filed by that key's `filer`.
- **Immutability:** every filed file has a row in the hash-chained
  `_index.jsonl`; nothing indexed is edited, and a correction is a new file.
- **Check:** `cargo xtask registry-check docs/delivery` (BD-0005.1) enforces
  all four and writes `target/ledger-check/report.json`.

## Layout (CV-1, with CV-7, CV-9, CV-10, CV-11 and CV-12)

These paths bind every filer.

| Path | Holds |
|---|---|
| `gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md` | One immutable file per filed receipt, from `_template/gate-record.md`. |
| `gates/<GATE-ID>/_repeats.log` | Repeats of the same gate, key and date (see Repeats). |
| `gates/<KILL-ID>/<YYYY-MM-DD>-m<n>-exit-kill-judgment.md` | The dated kill judgment at milestone exit M<n> for a kill with no register filer (CV-10), from `_template/kill-judgment.md`. |
| `uses/<consumer>/<GATE-ID>.md` | A registered use and its `GateUseDecision`, from `_template/gate-use.md`. `<consumer>` is a bead key or an exit name such as `M0-exit`. |
| `events/<YYYY-MM-DD>-<slug>.md` | A gate event, from `_template/gate-event.md`; a fired kill is `events/<YYYY-MM-DD>-<kill-id>-fired.md`. |
| `receipts/<bead-key>/<YYYY-MM-DD>-<test-or-script>.json` | A bead's close-evidence receipt (CV-7), matching `_template/receipt.schema.json`. |
| `receipts/<bead-key>/<YYYY-MM-DD>-<fd-id>-filing.json`, `…-<fd-id>-response-<n>.json` | An upstream ask and each response (CV-12). |
| `_index.jsonl` | The append-only, hash-chained ledger index (BD-0005.1). |
| `_template/` | Templates. Never read as records: the ledger check, BD-0320's reader and plan-check skip it. |
| `registries/gate_keys/<GATE-ID>.toml` | The gate's check-key declaration (CV-9), from `_template/gate-keys.toml`. |

Naming:
- `<GATE-ID>` is the plan's gate or kill ID verbatim, upper case, hyphens kept: `gates/GATE-EPI-7/`, never `gates/gate-epi-7/`.
- `<check-key>` and `<slug>` are lower-case kebab-case.
- `<bead-key>` is the bead that ships the test or script. When a child bead owns it, that is the child's key, never the parent's (CV-11): the BD-0007.2 snapshot tool's receipt lives under `receipts/BD-0007.2/`, not `receipts/BD-0007/`.

## Check keys (CV-9; operator rulings OR3-02, OR4-06)

- Each gate has exactly one key file, `registries/gate_keys/<GATE-ID>.toml`. It holds `gate`, `owner_row` and one `[keys.<check-key>]` table per filed criterion: `filer`, `kind`, `criterion`, `since`, and optionally `retired`.
- A filing bead appends its own tables before or with its first receipt, creating the file if it files first. It never edits or removes another filer's table. Adding `retired = <date>` is the only permitted change to an existing table, and a retired key is never reused.
- A record's file-name key and its front-matter `check` are equal. Both must be a declared key that is not retired, and the record's `filer` must equal that key's `filer`.
- A milestone exit's kill judgment is declared the same way: the exit review appends `[keys.m<n>-exit-kill-judgment]` with its own bead key as `filer`. There is no implicit key.
- A bead that declares keys only in its description has its receipt rejected (OR2-09).

## Records

- Front matter is TOML between `+++` lines. It carries one key per `GateReceipt` field (§40.2, declared in code by BD-0320 in `frr-harness::exit`), plus `filer`, `reviewer`, `owner_row`, `evidence_links` and, for a correction, `supersedes`. The prose that follows summarises the evidence; it is never evidence itself.
- `verdict` is exactly one of:
  - `"Pass"`
  - `"Fail"`
  - `{ KillFired = { fallback = "…" } }`
  - `{ FallbackExercised = { fallback = "…" } }`
  - `{ NotRun = { cause = "…" } }`
  - `{ NotApplicable = { trigger_basis = "…" } }`

  There is no `Pending`.
- `kind` is one `CheckKind` variant name, rendered as its tag:
  - `KnownAnswer` [KA]
  - `Parity` [PAR]
  - `Holdout` [HOLD]
  - `Prospective` [PROS]
  - `Reconciliation` [REC]
  - `Performance` [PERF]
  - `Integrity` [INT]
  - `DecisionEvidence` [DEC]

  The first six are MF-1 claim types. [INT] and [DEC] are not realism claims. "Reconcile" is reserved for partner records and bookkeeping (ID-40).
- `example = true` appears only in `_template/worked-example.md`.

## The nine ledger rules (§40.1)

1. A pass needs an eligible receipt for the registered version, scope and artifact. A receipt from the wrong scope, vintage, jurisdiction, build or deployment is ineligible.
2. A required check with missing evidence records `NotRun` with its cause. It never counts toward that milestone's exit and is never carried as "pending". A trigger outside the milestone records `NotApplicable` with its trigger basis. Each measured failure keeps its original verdict.
3. A scoped failure and its fallback satisfy a delivery requirement only if the gate row specified that fallback in advance and it was exercised (`FallbackExercised`).
4. Consumer uses are registered under `(consumer, gate, spec revision, scope selector)`. The registration names the trigger, the required check keys and their all-of or any-of rule, the permitted dispositions and any fallback witness. The `GateUseDecision { use_spec, request_subject, selected, linkage, verdict }` is recorded with its exact selected receipts at its committed ledger position, even when a newer receipt would also be eligible.
5. One check kind per measurement. A gate with several measurements gives each a stable check key under the same gate ID. The bead that files under a key declares it (CV-9), in `registries/gate_keys/<GATE-ID>.toml`, before or with the first receipt under it. The ledger check rejects a receipt under an undeclared key, and one whose `filer` is not that key's declared filer (OR3-02).
6. Records are immutable: a correction is a new record that supersedes the old, and both stay. Every record, use, event and receipt is listed in `_index.jsonl` with its sha256; a changed file fails the ledger check.
7. A threshold, denominator or support changed after results needs an ADR in `docs/adr/` (CV-2: `docs/adr/ADR-nn-<slug>.md`, or `ADR-TBA-<slug>.md` until numbered) and a new gate version, for example `GATE-YC-HOLD-01 v2`. The old result is reported beside the new.
8. A kill that fires executes its pre-stated consequence and is logged as a decision event (`events/<YYYY-MM-DD>-<kill-id>-fired.md`).
9. A missed date is recorded as a gate event and is never silently rescheduled (§43.14). A revived cut idea is a gate event citing its condition (App. C).

## Repeats (OR1-18)

- Two distinct check keys on the same date give two files.
- A repeat of the same gate, key and date never creates a second record. The first evaluation is the record. Each repeat appends one JSON line to `gates/<GATE-ID>/_repeats.log`: `{ts_utc, key, date, verdict, execution, evidence_digest, reason}`.

## Receipts (CV-7, CV-11, CV-12)

- A receipt is one JSON object that matches `_template/receipt.schema.json`. It is evidence only through its digests: its `commit`, `run_dir_digest` and `artifacts[].sha256`. Prose in it is never evidence.
- Its `bead` equals its folder's `<bead-key>`.
- `run_dir_digest` is the sha256 of the run's `log.jsonl`; the run's other
  files (`plan.json`, planted runs' logs) go in `artifacts`.
- A receipt filed before this schema existed is corrected by a new,
  conforming receipt whose index line names it in `supersedes`. The old one
  stays indexed and unchanged and is held only to the `bead` rule. The
  receipts named `<date>-<suite>-r2.json` are such transcriptions; their
  `note` says that no test was re-run.

## Index (BD-0005.1)

- `_index.jsonl` is append-only and hash-chained: `{path, sha256, filed_at, supersedes, prev}`, one line per record, use, event and receipt.
- `cargo xtask registry-check docs/delivery --index <path> [--supersedes <indexed path>]` appends the line for a newly filed file. Nothing rewrites a line.
- In CI, the merge base's index must be a prefix of the head's.

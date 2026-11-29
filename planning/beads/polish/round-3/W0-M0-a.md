# Polish round 3 — scope W0-M0-a

Actor `polish-r3-W0-M0-a`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush`. After each batch, `br dep cycles` reported no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings (final run: 1,074 issues). Each description was rebuilt from the live database just before its `br update`, either as a full scratch file or as exact-string patches over the current text. No title and no plan-bead `acceptance_criteria` field was changed. No child was created, and nothing was deleted, closed or synced.

## Round size

- Scope: 95 issues.
- (a) Material change: 16 (BD-0002, BD-0005, BD-0005.1, BD-0011, BD-0033, BD-0034, BD-0035, BD-0042, BD-0052, BD-0053, BD-0054, BD-0055, BD-0056, BD-0059, BD-0064, BD-0327). BD-0005 and BD-0005.1 were added under OR3-02.
- (b) Editorial change only: 8 (BD-0001, BD-0032.1, BD-0036, BD-0063, BD-0333, WP-07, WP-08, WP-11).
- (c) Read and left unchanged: 71.
  - All 71 went through the scans: failure meanings, multi-verb steps, the summary `bead` field, pointers, W0 Cab steps, "Not applicable" e2e, gate key files, net-schema naming, the CV-14 declaration scan and the hand-off audit.
  - About fifteen were also read in full.
- Edges added: 26 (the 26th is BD-0005.1 → BD-0007.3, qualification, under OR3-02). Children created: 0. Comments: 2 (BD-0052, BD-0059).

## Changes

| Key | Tracker ID | What | Why |
|---|---|---|---|
| BD-0052 | frr-98u.1 | **Owner-proposed rows.** The requested verbs are now HYPOTHESIS rows with provenance `{origin, owner, label}`, a `[[consolidated]]` map of 14 rows (never dispatched, never an alias), the subcommand (`op`) rule, `Registry::consolidated`, and a "Not registered" list (`gate.eval`; `src.kills.evaluate` pending the operator; the xtask harness commands, which belong in BD-0001's table). `net` and `src` hold seven verbs each.<br>**E2E.** Its own artifact-only `e2e/m0_verbs_registry.sh` (7 steps, `verbs-report`); the old step 7 is now an artifact step over `registries/verbs.toml`.<br>**Types.** `TokenBudget`, `Anchor` and the other shared ids are imported from their declarers. `Cursor`, `TypedArgs`, `Preconditions` and the opaque ids are declared here. `Mode` and `Target` are flagged as declared only at M1.<br>**Tests.** 15–18 added, plus two new mutants. | OR2-35, OR2-08, C-03, CV-13, CV-14. Its e2e cited BD-0056's steps, but BD-0056 waits on this bead, so the bead could never close on that evidence. |
| BD-0053 | frr-98u.2 | **New contracts.** `frr verbs [--cluster]` and the usage hint for consolidated spellings (exit 2 with a typed `next_actions`). Doctor renders BD-0320's unmet-use predicate.<br>**E2E.** Its own `e2e/m0_cab_cli.sh`: 15 steps, owning the `frr verbs` listing check. Each step runs one verb (`doctor plan` and `doctor apply` are now separate steps). Planted `wrong_refusal` run.<br>**Tests.** 18 unit tests with failure meanings, plus mutants.<br>**Close evidence.** Its own CV-7 receipts.<br>**Other.** BD-0064's files are named by path only, so this bead does not wait on BD-0064. | OR2-08, OR2-35. The bead was untouched in round 2. Its close evidence was BD-0056's log, which closes after it (a close-order defect). Its tests had no failure meanings. |
| BD-0054 | frr-98u.3 | **Types.** `IdemKey`, `RetryDisposition`, `RequestRef` and `RetryClass` are imported, shown as OR3-01-marked quotes.<br>**Disposition bytes.** `DurableDisposition` has a canonical byte encoding (`frr.idem.disposition/1`). That encoding is what BD-0024.1 stores in `IdemRow.disposition`.<br>**Tests.** 17–18 (strict decode, golden vectors), plus the `disposition-tag-reordered` mutant.<br>**Name clash.** Noted against BD-0024.1's `IdemStore`. | C-04, CV-14, OR3-01 |
| BD-0055 | frr-98u.4 | Direct dependencies on BD-0052, BD-0014 and BDX-0010. The e2e assertions now cite BD-0053's upstream `e2e/m0_cab_cli.sh` steps; BD-0056 is later confirmation, not close evidence. | CV-13; close order |
| BD-0056 | frr-98u.5 | Failure meanings for the four unit tests, plus test 5 `examples_cover_registry`. A step 7 note (OR2-08). Edge to BD-0052. | Round-2 leftover; CV-13 |
| WP-11 | frr-98u | Lists the three e2e scripts. Updates the `net` row names. Adds an owner-proposed-rows paragraph. | OR2-08, OR2-35 |
| BD-0011 | frr-35w.5 | Its e2e was "Not applicable". It is now the artifact-only `e2e/w0_gate_ep724_archive.sh` (6 steps) on BD-0007.3's Week-0 runner and validator: the key file, the record, counts against evidence, the ledger check, the uses files, and a planted undeclared key. Planted `lost_unlisted` run; CV-7 e2e receipt. BD-0068 and BDX-0002 do the M0 checks, which do not block this bead. | CV-15 (OR2-12, OR2-13). A W0 bead may not wait on BD-0048 or BD-0049. |
| BD-0035 | frr-880.4 | Its e2e was "Not applicable". It is now the artifact-only `e2e/m0_gate_ep724_xwalk.sh` (7 steps, including BD-0320's evaluator over the uses files). The key file is named in scope and close evidence. Edges to BD-0005 and BD-0320. | CV-15, CV-9 (OR2-09), CV-13 |
| BD-0042 | frr-ur0.7 | **Key files.** The five key files are named in scope (item 5) and close evidence.<br>**E2E.** Steps 8–11 added (key files, ledger check, BD-0320 uses, planted undeclared key); denominator 7 → 11; planted `records_filed_verdict` run.<br>**Uses path.** Corrected from `uses/BD-0068/` to `uses/M0-exit/`, which is what BD-0068 and BD-0320 write.<br>**Edges.** BD-0040, BD-0005, BD-0320. "Needs no direct edge" was replaced. | CV-9, CV-15, CV-13. The uses path was a hand-off defect. |
| BD-0059 | frr-0ln.3 | **`cargo xtask gate-record` is homed here at M0:** the framework, the shared evidence checks, the `(GATE-KERN-1, m0-spike)` rule, a report format and an exit table. BD-0120 and BD-0184 add their rules to it.<br>**Tests.** 3 new unit tests.<br>**E2E.** Artifact-only `e2e/m0_gate_kern1.sh` (7 steps).<br>**Evidence.** Key file and CV-7 receipts in close evidence. Edges to BD-0005 and BD-0320 (BD-0320 was not reached before). | The M0 gate used a checker built only by BD-0120 at M1 (a milestone defect raised by M1's round-3 log). CV-15, CV-9. |
| BD-0001 | frr-6sf.1 | Dispatcher examples gain `gate-record` and the D-23 harness commands (`bench t-net-9`, `net party-resolve`, `net pt-snap`, `net border-census`, `e-net run`). | D-23; BD-0052's "Not registered" list |
| BD-0002 | frr-6sf.2 | **Layer table.** A `net-schema` row: it may use core, claim contracts and store contracts, and never `net`, `ingest`, `infer`, `src` or an App. J reader. `net` and `net-sa` use `net-schema`.<br>**New rule.** A "schema-only consumers" DESIGN paragraph with the `layer/world/kernel-net` rule (HYPOTHESIS name). The BD-0327 plant is renamed to `frr-net-schema`. | OR2-01, consumer side. `check-deps` is the package-level enforcer that BD-0327 names. |
| BD-0333 | frr-6sf.7 | Notes the `frr-net-schema` package. Marks the §34.4 type block as reproduced from BD-0333.4. | OR2-01; OR3-01 |
| BD-0327 | frr-ur0.15 | Cites BD-0013.3 for `RecordStamp` and BD-0012.5 for `EvidenceCutId` and `AnchorRef` (direct edges). Adds BD-0019.2 as the declarer of the `frr-claim` types the schema names. | C-01; CV-13 and CV-14. **BD-0327 compiled against `frr-claim` types without reaching their declarer.** Rule 34 was checked before the edge was added. |
| BD-0036 | frr-ur0.1 | `net.rail_profile` → `net.rail-profile`; `net.milepost` → `net.query --milepost`. | OR2-35 consolidation |
| WP-08 | frr-ur0 | The same renames, plus the registration note. | OR2-35 |
| BD-0033 | frr-880.2 | `frr src xwalk` → `frr src compare --mirror/--freeze-frame/--substitute`, in scope item 8, test 21 and e2e steps 2–10. | OR2-35. The old spelling is now a usage error, so the e2e would have failed. |
| BD-0034 | frr-880.3 | `frr src rebuild` → `frr src interpret --rebuild --offline --scope`, in scope item 3 and e2e steps 3–4. | OR2-35. Same reason as BD-0033. |
| WP-07 | frr-880 | The crosswalk verb name. | OR2-35 |
| BD-0063 | frr-kao.1 | Failure meanings for six unit tests. | Round-2 leftover |
| BD-0064 | frr-kao.2 | Failure meanings for seven unit tests. Edges to BD-0014 (RC-306/307/308; not reached before) and BD-0003.3. Notes the BD-0053 Cab edge. Marks the `PolicyMatrix` block as reproduced from BD-0122 (an M1 declarer, so no edge). | Leftover; CV-13; OR3-01 |
| BD-0032.1 | frr-880.1.1 | Marks the §11.4 parser-contract block as reproduced from BD-0025 and BD-0025.2. | OR3-01 |

**OR3-02 (applied after the ruling arrived; each issue was re-read in br before its update; both checks run afterwards):**

| Key | Tracker ID | What |
|---|---|---|
| BD-0005.1 | frr-6sf.5.1 | **Key-file schema.** One file per gate (`gate`, `owner_row`) with one `[keys.<check-key>] { filer, kind, criterion, since, retired? }` table per key, append-only per filer.<br>**New rules.** `ledger/wrong-filer`: the receipt's `filer` is missing or is not the key's filer. `ledger/key-table-mutated`: an existing table was changed or removed against the merge base. Report counters `wrong_filers` and `key_table_mutations`.<br>**Tests.** Case 3 restated in the new shape. New case 17 `wrong_filer_rejected` and case 18 `key_table_append_only`, each with a failure meaning. Three mutants.<br>**E2E.** "Not applicable" replaced by `e2e/w0_ledger_check.sh` on the Week-0 runner: 5 artifact steps, with the planted undeclared-key, wrong-filer and table-edit steps. Planted `filer_check_off` run. CV-7 receipt.<br>**Edge.** New edge to BD-0007.3 (W0 to W0). |
| BD-0005 | frr-6sf.5 | Key-file paragraph in the new shape. The record template gains `filer`. Ledger rule 5 now names the filer check. Case 1 now expects `filer`. |
| BD-0011, BD-0035, BD-0042, BD-0059 | (as above) | **Key files.** Each key file is now `[keys.<k>]` with `filer = "<own key>"`.<br>**Records.** Each record's front matter carries `filer`.<br>**E2E and acceptance.** The key-file steps and acceptance items check `filer`, not `declared_by`.<br>**BD-0059.** BD-0120 appends its own `[keys.m1-floor]` (`filer = "BD-0120"`) and never edits `[keys.m0-spike]`. `xtask gate-record`'s shared check includes the filer. |

Open point for the operator: the CV-10 implicit kill-judgment key has no key table, so BD-0005.1 checks only that its `filer` is present (DESIGN, HYPOTHESIS). Out-of-scope gate beads that still describe `declared_by` or `[[key]]` need the same reshaping (for example BD-0120, BD-0293 and BDX-0007).

**Acceptance edits.** I changed no `acceptance_criteria` field. Only the derived description checklists changed, and the verbatim plan quotes were kept:

- BD-0042: "e2e summary 7/7" → "11/11", plus a key-file item.
- BD-0011, BD-0035, BD-0053 and BD-0059 gained e2e and key-file items.

**OR3-01 handling.** After the clarification arrived, I restored the quoted declarations I had turned into imports in BD-0052 (`TokenBudget`, `Anchor`) and BD-0054 (`IdemKey`, `RetryDisposition`, `RetryClass`). Each is now a marked quote whose text matches its producer's current text. I deleted no quoted block. In the scope beads that declare a type, the scan found the other beads' copies code-identical, with no drift. Those copies are out of scope, so their markers are listed under the proposals.

## Edges added (all with metadata `{"plan":"polish round 3","purpose":…,"why":…}`)

| From | To | Purpose |
|---|---|---|
| BD-0052 | BD-0012.5 | build |
| BD-0052 | BD-0012.1 | build |
| BD-0052 | BD-0013.1 | build |
| BD-0053 | BD-0014 | contract |
| BD-0053 | BD-0047 | contract |
| BD-0053 | BD-0320 | contract (not reached before) |
| BD-0054 | BD-0012.5 | build |
| BD-0054 | BD-0014 | build |
| BD-0055 | BD-0052 | contract |
| BD-0055 | BD-0014 | contract |
| BD-0055 | BDX-0010 | contract |
| BD-0056 | BD-0052 | contract |
| BD-0011 | BD-0005.1 | contract |
| BD-0035 | BD-0005 | contract |
| BD-0035 | BD-0320 | contract |
| BD-0042 | BD-0040 | contract |
| BD-0042 | BD-0005 | contract |
| BD-0042 | BD-0320 | contract |
| BD-0059 | BD-0005 | contract |
| BD-0059 | BD-0320 | contract (not reached before) |
| BD-0327 | BD-0013.3 | contract |
| BD-0327 | BD-0012.5 | contract |
| BD-0327 | BD-0019.2 | build (not reached before; rule 34 checked first) |
| BD-0064 | BD-0014 | contract (not reached before) |
| BD-0064 | BD-0003.3 | contract |

Before each edge was added, I checked that it formed no cycle and kept milestone order. I also checked that the six rule-34 roots stay parser-free.

Not added, under CV-5 (runner and Cab edges belong to the operator's batch): BD-0049 and BD-0048 for the gate beads, which already reach them, and BD-0064 → BD-0053 (proposal 1).

## Hand-off audit

**Operator and earlier-round edges.** Every round-2 and operator edge out of a scope bead is named in its source's text, except BD-0006 → BD-0049 and BD-0333 → BD-0049. Both are CV-5 runner edges, which are satisfied by reach and need no text. BD-0063 → BD-0049 is an operator edge, although BD-0063 ships no script. It is harmless and was left in place.

**Producers named in Dependencies without a direct edge.** These are reached, the bead deliberately takes no edge (for example BD-0007's M0 contract reference and BD-0003.4's optional `lifts.toml`), or the named bead is downstream.

**Fixed in this round:**

- BD-0327 → `frr-claim` (BD-0019.2), BD-0064 → BD-0014, BD-0059 → BD-0320 and BD-0053 → BD-0320. None of these producers was reached before.
- BD-0042's uses path.
- BD-0053's and BD-0052's close order.

## Proposals (outside this scope, or the operator's)

1. **Operator, CV-5:** add the Cab edge BD-0064 → BD-0053 (its steps 1–3 run `frr doctor`). The `apply_rulings.py` `cab_rule` pattern `^\s*\d+\.\s*`cab_step`` misses the "- Step 1 `cab_step`" format, so other scripts in that format may also be missing their Cab edge.
2. **Operator:** `src.kills.evaluate` is not registered, by analogy with OR2-13. If the operator rules it a product verb, the fallback is `src.admit` with `op = kills`.
3. **Operator or W0-M0-b:** give `Mode` and `Target` an M0 home in `frr-core` (BD-0012.5). Today only BD-0122 (M1) declares them, and BD-0052 (M0) imports them.
4. **Operator, CV-14 single declarer:** `BlobStore` is declared by both BD-0024.1 (`frr-store`) and BD-0025.2 (`frr-src`). The lowest layer is `frr-store`, so BD-0025.2 and BD-0032.1 would import it.
5. **BD-0024.1:**
   - Rename its `frr-store` `IdemStore` row trait. It clashes with BD-0054's `IdemStore`, which `frrd` implements over it.
   - State that `IdemRow.disposition` holds BD-0054's canonical `frr.idem.disposition/1` bytes, opaque to the store (C-04, the store's half; no edge, since that would invert the layers).
6. **BD-0164.5:**
   - Its text says `IdemKey`, `RetryDisposition` and `RequestRef` are BD-0054's. Their declarers are BD-0012.5 (`IdemKey`) and BD-0052 (`RetryDisposition`, `RequestRef`).
   - Mark its copies of `DurableDisposition` (from BD-0054) and `RetryDisposition` (from BD-0052) as OR3-01 quotes.
7. **OR3-01 markers on out-of-scope copies.** All are code-identical to the declarer; each needs only the quote marker.
   - BD-0320, BD-0071 and BD-0292: `GateReceipt`, and BD-0320's `CheckKind`, `Denominator`, `HostAllocation`, `SampleRule` and `ScopeAxis` (all from BD-0005).
   - BD-0062 and BD-0347: the admission types (from BD-0333.4).
   - BD-0166: `Envelope`, `EffectField` and `HardFalseFlags` (from BD-0052).
   - BD-0165: `SweepLimits` (from BD-0043.3).
   - BD-0260.1: `BuildClosure` and the related types (from BD-0002). BD-0260 already says so in prose.
8. **BD-0184:** name BD-0059 as the builder of `xtask gate-record` (BD-0184 adds its rules). This resolves the M1 scope's round-3 proposal to home the tool at M0.
9. **BD-0320:** confirm the CLI `frr-harness exit-eval M0` and a decision report that lets a gate bead check one thing: that no `GateUseDecision` is unmet because of a defect in its own receipt (parse, undeclared key, unresolved link). BD-0035, BD-0042 and BD-0059 step on that report (HYPOTHESIS).
10. **BDX-0002:** optionally rerun BD-0011's `e2e/w0_gate_ep724_archive.sh` on the shared runner at M0, with `reruns: BD-0011` (CV-11).
11. **Consumers of consolidated spellings** (BD-0052's map) must change them:
    - BD-0222, BD-0222.4, WP-52: `net.query --milepost`.
    - BD-0305, BDX-0022: `net.rail-profile`.
    - BD-0026: `src.register --adopt-week0`.
    - BD-0027: `--holdouts`.
    - BD-0290.3: `src.interpret --rebuild`.
    - BD-0025.5, BD-0029, BD-0029.5: `src.admit --promote`.
    - BD-0072, BD-0072.3: `src.query --reviews`.
    - BD-0361, BD-0361.1: `--candidates`.
    - BD-0362: `src.candidate` with `op = admit`.
    - BD-0161, BD-0162, BD-0219, BD-0220: `infer run`.
    - BD-0162: `infer export`.
    - BD-0374.3: `decide.atlas` with `op = inspect`.
    - BD-0245: `eval compare --h2h`.
    - BD-0200.5: `frr card.build` → `frr card build` (C-51).
12. **D-23 owners** (BD-0075, BD-0076, BD-0077, BDX-0004): their harness commands are now rows in BD-0001's xtask table. Any e2e that logs them must use an `artifact_step` (CV-8), never a `cab_step`.

## Process slips (honest record)

- One empty heredoc was piped into `python3 -I -B -`. It created no file.
- One inline `python3 -c` re-ran `scan.py` through an import. It wrote nothing.
- One Bash call held an unused shell function containing a `>` redirect into the scratch folder. The dcg hook blocked it before it ran, so no file was created. The batch was re-run without it.
- The first `br update` batch passed its flags as one quoted variable. br refused every call, so nothing changed.
- No other writes: every scratch file was created with Write in `r3-W0-M0-a/`, and the only project file written is this log. `python3 -I -B` was used throughout, so no `__pycache__` was created.

## Steady-state signal

- (a) 16 beads with a material change, (b) 8 with editorial changes only, (c) 71 read and left unchanged.
- **Judgment:** a fourth round over this scope would probably find a handful of material defects (about 3–5), not more.
  - Most of this round's material finds came from conventions applied here for the first time (CV-13, CV-14, CV-15, OR2-35) and from the hand-off audit, and those sweeps are now complete for the scope.
  - The likeliest remaining defects are in beads checked only by scan, not read in full: the WP-08 test children BD-0041.x, BD-0043.x, BD-0046.x and BD-0032.x.

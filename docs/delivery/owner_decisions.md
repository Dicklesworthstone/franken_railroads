# Owner Decisions and External Dependencies Calendar (OD-01…OD-11)

**Plan anchors:** §42.1–§42.2, §43.2, §43.14, §0.1 rules 3 and 6, Appendix L (`MF-14`, `ID-15`, `ID-49`, `ID-50`, `ERR-3`, `ERR-5`) · **Owner bead:** `BD-0063` (WP-14)

This file is the dated owner-decision calendar in the `docs/delivery/` ledger. Exit reviews (`BD-0068`, `BD-0176`, `BD-0224`, `BD-0242`, `BD-0249`, `BD-0256`) and dated filers (`BD-0275`, `BD-0292`, `BDX-0005`) read and cite this calendar by digest, and `cargo xtask registry-check` validates both tables on every CI run.

## Decision Rule (§42.1, DESIGN)

Every OPEN item and every owner decision (OD) has an **owner** who can decide it; a **deadline**, given as the milestone or gate it blocks; a **fail-closed default** that governs until it is decided; and the **evidence** that would decide it. **Nothing is decided by silence.** An item past its deadline is escalated to the program review. Its default stays in force, and the record states that the default, not a decision, is governing.

**Deadline codes:**
- `W0` = by `2026-12-31`
- `M0`…`M6` = by that milestone's exit (`M0`: `2027-02-28`, `M1`: `2027-05-31`, `M2`: `2027-11-30`, `M3`: `2028-05-31`, `M4`: `2028-11-30`, `M5`: `2029-05-31`, `M6`: `2029-11-30`; month 0 = December 2026)
- `M-P` = before the partner branch opens
- `trigger` = before the event named in **Blocks**

A deadline naming only a milestone means that milestone's exit review, which files the owner's decision or records that the default applies. `OD-02` and `OD-03` keep the "before the milestone starts" dates their owners set (`before 2028-12-01` and `before 2029-06-01`), so they are filed by the exit review of the milestone before (`BD-0249` at M4 exit and `BD-0256` at M5 exit).

**A missed date is a gate event:** every missed commit-by date (owner decision or §43.14 external dependency) is recorded as a gate event in `docs/delivery/events/<YYYY-MM-DD>-<slug>.md` (conversion convention CV-1), never silently rescheduled.

## Closing an Item (§42.1, DESIGN — all five conditions must hold)

1. The evidence named in the decision rule exists as a receipt, a pinned snapshot or a cited primary source (a secondary summary does not close it).
2. The owner records the decision as an ADR naming the item, the evidence and the date (CV-2: `docs/adr/ADR-TBA-<slug>.md` until numbered).
3. Every gate, PO and default the item blocks is updated in the same change, and the gate register is regenerated.
4. A closure that loosens a fail-closed default (wider publication, a higher rung, a new licence use) needs the program owner.
5. The ID keeps status `Closed` with a pointer to the ADR; it is never renumbered or reused. An exact alias (`OD-05 = OPEN-YC-10`, `OD-09 = OPEN-NET-2`) inherits the primary's closure at the matching scope.

## Owner Decisions Calendar (OD-01…OD-11, §43.14)

| ID | Owning plan section | Who decides | Commit-by date | Blocks | Default (fail-closed) | Decision rule | If missed | Status | Filing bead | Record reference |
|---|---|---|---|---|---|---|---|---|---|---|
| OD-01 licence rider, provider lanes (was B3 OPEN-B3-01; = U04) | §28.10, §37.3 | Owner | Before M2 (2027-05-31); before use, and by M1 for the CLI and native check | GATE-ARENA-4; OPEN-AGENT-1, OPEN-DEC-2, OPEN-SEC-1; any third-party or public benchmark | Provider identity is a manifest field (`ArtifactManifest.provider_lane`); results segregated by lane; `registries/licence_positions.toml` read at session admission and before every outbound transfer; `blocked`, missing or `undecided` refused with RC-306 (ID-50) | One-paragraph owner position (permit with written scope, forbid, or internal runs only) recorded as an ADR and as the registry's `adr_ref` | The affected provider use is refused (RC-306) under the exact use, executor and recipient evaluation; access is withheld wherever the exact grant cannot be resolved; an owner-local deterministic or scripted run stays available under its recorded position | Default governing | BD-0176 (M1 exit, 2027-05-31) files the disposition; BD-0224 (M2) re-checks it before any third-party or public benchmark run | — |
| OD-02 real-world authority envelope (was B3 OPEN-B3-02; = U03) | §29 | Owner | Before M5 starts: before 2028-12-01 | GATE-AUTH-4; M6 real R4 | `envelope_real = R3`; R4–R5 in the sandbox only | Two-option card: (a) the default; (b) the default plus offering safety-case evidence packs (OPEN-AUTH-1) | Default R3 drafts only | Default governing | BD-0249 (M4 exit, 2028-11-30) | — |
| OD-03 EC-3 standing exception | §29 | Owner | M6, before 2029-06-01 | Any EC-3 standing release | Not permitted (R5 EC-3 standing refused, ID-15) | An explicit policy change with a bounded-exposure model and matching POs (PO-AUTH-12) | Not permitted | Default governing | BD-0256 (M5 exit, 2029-05-31) | — |
| OD-04 ShareAlike micro twin | §11, §12 | Owner | By the M3 exit (2028-05-31) | GATE-NET-OSM use | Built, internal, never exported (LIC-10 scenario families; `frr-net-sa` has no export path) | Cost of the two-twin build, measured after GATE-NET-OSM (M3), against the micro projections that gate admits | The owner sections' default applies (§11.2, §12.8 LIC-10) | Default governing | BD-0242 (M3 exit) | — |
| OD-05 density disclosure (= OPEN-YC-10) | §21 | Owner with Gauge | By the M2 exit (2027-11-30) | Density products | Publish eligible density classes at segment support without operator splits; continuous inferred segment densities stay internal under gate | Apply or amend OD-05 before releasing inferred density products; resolve remaining ODbL questions with Waybill under OD-04/OD-09 | The owner row's default applies | Default governing | BD-0224 (M2 exit) | — |
| OD-06 vulnerability self-limit (ERR-3) | §11, §37 | Owner | By the M0 exit (2027-02-28) | OPEN-REG-10; OPEN-SRC-5 `Rank` | Broad self-limit: output deny class `X-VULN-RANK`; NTAD hazard-exposure layer quarantined (SRC-US-009); a `ProjectPolicy` basis labelled as an owner default | Owner decision (owner choice, not a legal minimum) | The owner sections' default applies (§11.7 X-VULN-RANK) | Default governing | BD-0068 (M0 exit) | — |
| OD-07 scorecard weights | §28 | Owner | By the M3 exit (2028-05-31) | First campaign | Requirements gate; discounted cash ranks; service priced through demand (labelled as a default, MF-14); nonfinancial columns shown beside value with no composite weight | None stated by the owner row | The owner row's default applies | Default governing | BD-0242 (M3 exit) | — |
| OD-08 AREMA/AAR private corpus | §19 | Owner | By the M2 exit (2027-11-30) | OPEN-MAT-5 | Not purchased; `Licence::PartnerDua` and the Private lane accept it if bought | Whether any corpus is available for sealed use, with granted rights and intended outputs documented | The owner paragraph's default applies | Default governing | BD-0224 (M2 exit) | — |
| OD-09 OSM operating-tag quarantine (= OPEN-NET-2) | §12 | Owner | By the M3 exit (2028-05-31) | GATE-NET-OSM | Quarantined (LIC-9 at the OSM-SA parser) | Owner decision on the tag rights, informed by BDX-0005's T-NET-10 provenance census | The owner row's default applies | Default governing | BD-0242 (M3 exit); BDX-0005 (M2) updates the row with the census or an ADR | — |
| OD-10 case-author defaults (ERR-5) | §0.1, §4 | Owner | By the M0 exit (2027-02-28) | §4 product ranking | §0.1 rules 3 and 6: the loss ranking and "free data only unless a partner appears" are labelled case-author defaults; "no real-time control of any real train" is governed by legal floors (NONGOAL-01, MF-13) and OD-10 cannot lift it | Owner decision | The owner rule's default applies | Default governing | BD-0068 (M0 exit) | — |
| OD-11 design partner and data steward (= U05) | §1, §21 | Owner | Any time; KILL-AUTH-SHADOW evaluated at 2028-05-31 (BD-0292, ID-49) | M-P; GATE-SEC-1; GATE-YC-PARTNER scoring | No partner: the Private lane holds no partner data until a signed agreement and a named data steward exist | A signed agreement plus a named data steward | Partner work stops at stubs | Default governing | BD-0292 (dated, 2028-05-31); BD-0242 records status | — |

## External Dependencies (§43.14)

These external dependencies share the "a missed date is a gate event" rule (`docs/delivery/events/<YYYY-MM-DD>-<slug>.md`, CV-1).

| Dependency | Needed by | Commit-by | If missed | Filed by |
|---|---|---|---|---|
| Executive or ex-executive panel for GATE-DEC-2 (A-DEC-3) | M2 | Named by the M1 exit (2027-05-31) | GATE-DEC-2 cannot run; Train Order makes no product claim | BD-0176 |
| Named reviewers for NS-3's adjudicated prospecting sample | M2 | Named by the M1 exit (2027-05-31) | Prospecting ships without a precision TARGET | BD-0176 |
| FD-FA-RAIL-1 (MXN unit) | GATE-FA-3 | Month-12 check (KILL-FA-2, 2027-11-30) | Mexico stays in decision economics only | BD-0275 (dated) |
| Schotsman et al. coupon traces (specimens 1–4), metadata and a rights decision (OPEN-MAT-7, BD-0286, SRC-NA-005) | GATE-MAT-2's independent held-out check (WP-45) | Request sent by the M1 exit (2027-05-31); traces and rights by the M2 exit (2027-11-30) | The independent stage stays open; BD-0178's reproduction stands alone and WP-45 advances the alternate candidate without counting R4 as delivered | Request: BD-0176; traces and rights: BD-0224 |

## Worked M0 Exit Record Shape (Illustrative — OD-06 and OD-10)

`OD-06` and `OD-10` fall due at the M0 exit (`2027-02-28`). When an exit review (`BD-0068`) records that the fail-closed default governs without a superseding owner ADR, the ledger record takes the following shape:

```text
OD-06 · due 2027-02-28 (M0 exit) · status: Default governing · default: broad self-limit, X-VULN-RANK, SRC-US-009 quarantined · basis: no owner ADR at the cutoff · filed by BD-0068 · record: docs/delivery/uses/M0-exit/OD-06.md · consequence: OPEN-REG-10 and OPEN-SRC-5 proceed under the default
```

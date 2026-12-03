# Revisions to the comprehensive plan from the Gemini deep research

**Date:** 2026-12-03 · **Source:** `deep-research-results-gemini.md` (Gemini deep research; research cutoff 2026-11-28; 528 content lines, 231 references, 39 embedded images) · **Applied by:** FoggySpring, through `br` only · **Tracker:** 4 beads revised, 4 beads created

This file summarises how the Gemini research changed the beads. The beads are the record. Every change below is in the tracker, and each changed bead cites the research by line.

## How the research was used

- **Citation form.** `GR:n` is line n of `deep-research-results-gemini.md`. It is the counterpart of `DR:n` for `deep-research-results-chatgpt.md`, and the two are never interchanged.
- **Epistemic label.** The research is a secondary source.
  - Its figures enter as **FACT[U]** until read in a primary source. ID-3 applies: a primary read wins, and both are recorded with their observation dates.
  - About 80 of its claims cite its own unresolved reference 3 (`unknown_url`). These are mostly its modelled numbers: break-even distances, project IRRs, HHI calculations and illustrative contract prices. Where such a figure matters, it is treated as **HYPOTHESIS**, and none was adopted as a fact.
- **Method.**
  1. Read the whole document.
  2. Scanned about 60 of its themes against the plan (647k words) and all 1,077 beads, to separate real gaps from material the plan already holds.
  3. Read every target bead in full before editing it.
  4. Inserted text into the existing sections only, removing nothing.
  5. Wrote new beads in the full 13-heading template, with origin-tagged edges.
- **Validation after applying.**
  - `planning/beads/check_tracker.py`: 1,081 issues, the same 37 errors as before (all pre-existing "closed during planning" rows from implementation), 0 warnings. The new beads pass the template, edge-metadata and milestone-order checks.
  - `br dep cycles`: none.
  - `tools/plan-check`: 0 violations.

## Beads revised

| Bead | What changed | GR lines |
|---|---|---|
| BD-0203 `frr-bf5.1` Tariff and regulatory intelligence | Five FACT[U] register candidates, each inert until a primary read promotes it: (1) **FORR (EP 755) vacated** by the Eighth Circuit on 2024-08-20 and removed effective 2025-06-06, which the plan never mentioned; (2) the November 2026 private-car demurrage decision ("track, not land"), OPEN until its docket is identified; (3) Mexican freight-exclusivity expiries in 2027–2028, with KCSM's extended to 2037; (4) the 2024-10-30 Article 28 reform allowing state passenger assignments over freight rights-of-way; (5) FD 36873 procedural dates after 2026-11-18. Also: SRC-US-050 car-supply bids render as an indicator, never as a tariff. Tests 4–6 and a `mut-gr-candidate-operative` mutant. | 4, 79, 80, 131, 141, 340, 349, 379, 550, 555 |
| BD-0324.6 `frr-6w3.10.6` M2 holdout observation models | **PUWS masking is informative.** The three-FSAC rule blanks geography on about 50–55% of rows, concentrated on captive lanes. `PuwsLane` reports the masked share per stratum, keeps a `Masked` support cell and never imputes masked rows as missing at random. Tests 11–12 and a `mut-puws-mar-impute` mutant. | 59, 377, 415 |
| BD-0076 `frr-ur0.9` Party and alias resolution | **Joint terminal ownership.** Dated exact-fraction `CoOwnership` rows for BRC, IHB and TRRA (UP 3/7; BNSF, CN, CSX and NS 1/7 each). Unstated shares stay unknown, and control is computed through parent edges. Tests 9–10 and a `mut-control-direct-only` mutant. | 45, 46, 47 |
| BD-0360 `frr-rv4.9` Mexican composed profile rows | Risk note on the two-person crew rule: the Eleventh Circuit case (No. 24-11076) and the en banc petition of 2026-09-24. The 49 CFR 218.123 row's status must be read from the docket before close. | 251, 344 |

## Beads created

| Bead | Title (short) | Milestone, WP | Why |
|---|---|---|---|
| BDX-0032 `frr-pi4.5` | Mexican security disturbances: SRC-MX-003 security-table interpreter and the `mx-security/v1` family | M4, WP-55 | The plan registers ATTRAPI's accidents, blockades and theft tables, but BD-0324.5 interprets only the operator and O-D series, and no bead models deliberate disturbances. Blockades become `ExoEvent::Infra` unavailability; angle-cock closures become `ExoEvent::Emergency` stops with crew time accruing. Rates are calibrated per state and quarter. No new event types. |
| BDX-0033 `frr-880.8` | SRC-US-050 AgTransport secondary railcar auction bids interpreter | M2, WP-07 | Archived at Week 0 with a Cal role, but never interpreted or consumed. It is the only public high-frequency equipment spot-market signal (+$263 per car above tariff in Feb 2026, below tariff in Nov 2026). |
| BDX-0034 `frr-rka.10` | UP–NS (FD 36873) regime path: three branches with structured conditions | M2, WP-39 | §22.7 requires this regime path (plan line 13753), but no bead carried it. Branches are frozen register deltas: TRRA control computed as 4/7, or 3/7 with the divestiture; responsive trackage grants; gateway-pricing commitments. Weighting is support-only by default, and the path collapses when the Board decides. |
| BDX-0035 `frr-pi4.6` | Physical border passage: crew change, inline inspection service and directional windows | M4, WP-55 | §16.9 leaves operating detail as one HYPOTHESIS line. Physical passage is modelled as resources that never touch a `CustomsHold`. A two-span counterfactual (Laredo, February 2025) is tested by ordering only. This bead also records an owner gap: the kernel event `BorderPassage` (plan line 6170) has no declaring bead. |

All new edges carry `{"plan": "gemini deep research (GR) 2026-12-03", "rule": "CV-13 direct use", …}`.

**WP-22 owner edge.** BDX-0032 also depends on the WP-22 epic as a whole, as the owner of the kernel event types. This is a recorded CV-13 owner gap, to be narrowed when the declaring bead is named.

## Checked and already covered

The plan is current on most of the research's 2026 material. These candidates were checked in the plan and beads, and left unchanged:

| Theme in the research | Where the plan already has it |
|---|---|
| Reciprocal switching (Part 1145) vacated, 7th Cir. 2025-07-08; Part 1144 in force | Register rows (plan lines 3804, 14749); BD-0087.1, BD-0040 |
| Bill C-39 and Prairie interswitching (30 km, 160 km) | BD-0203, BD-0203.4 (hypothetical branch only, no royal assent) |
| UP–NS FD 36873 as pending; two-person crew rule upheld | Plan lines 559, 9869 (FACT[U], DR:26, DR:268). The regime path itself is now BDX-0034 |
| ATTRAPI replacing ARTF | 87 plan mentions, and the SRC-MX-001 and -003 interpreters |
| CSXT outage of 2026-10-27 and lost EP 724 weeks | Plan line 3047: typed `Lost{…}` gap, never backfilled |
| EP 724 workbook discontinued after 2026-12-31; opendata.stb.gov | E086; BD-0009, OPEN-SRC-1 probe |
| Cross-carrier dwell methodology (CN through dwell vs classified dwell) | BD-0185 carrier-method dwell; BDX-0020 run-through-car known answer |
| KPI traps (fuel surcharge inflating OR, TEU and platform units, double counting) | BD-0147.4 `KpiDef` registry (`frr-9t0.1.4`) |
| FSC lag, RCAF, AII-LF, demurrage tiers | `frr-econ::pricing` (BD-0277); Part 1333 and EP 661 rows (BD-0302) |
| Private cars, pools and car hire | `frr-interchange` (BD-0143, BD-0228) |
| Form 54 multi-railroad deduplication; NARN pitfalls (BNDRY nodes, a single centerline for multiple tracks, the Yards layer being a polyline) | WP-36 interpreters; BD-0032 parsers |
| Kingman queueing near 75–80% utilization | `frr-macro` T0 screens (BD-0182.4) |
| Car-cycle fleet sizing, hump cutoffs, crew HOS outlawing | Trip Plan and Extra Board beads (140+ beads on cutoffs) |
| Canadian MRE, URCS and R/VC, FAF5 vs FAF6 | BD-0203, BD-0277 and the BD-0361 VersionBridge (ID-4) |
| ML pathologies (censoring, leakage, regime shift) | Test Track and Gauge (58 plan mentions) |
| K-EV gaming by an OR-only policy | BD-0268 K-EV foil-immunity test (`frr-49y.8`) |

## Considered and not adopted

- **Joining PHMSA Form 5800.1 shipper addresses to the network for captivity intelligence (GR:374, GR:480).** Rejected. It conflicts with the plan's security posture: SRC-US-083 is quarantined from capacity and criticality joins (OD-06), and hazmat route data are excluded (E093).
- **Modelled figures cited to reference 3:** the five intermodal break-even regimes (447–2,147 miles), the five capital-project IRRs, the continental HHI calculations and the contract-vs-tariff example. Not adopted as data. If a card ever needs them, they are HYPOTHESIS inputs with their own sensitivity.
- **The AI product roadmap and the 20-use-case table (Part IV).** This is commercial strategy for an independent team, outside the gym's scope. Most use cases already map to desks or task families (Dispatcher, Extra Board, Hump, Trip Plan, TASK-BILLING-AUDIT in BD-0205, public products). Wayside computer vision has no counterpart because the simulation has no imagery.
- **Class I–III revenue thresholds (EP 748), the §45G short-line credit, GATX fleet facts, L4 trucking.** These have no current consumer in the tracker. They become register rows or card inputs when a bead needs them.

## Conflicts with facts the plan already records

| Topic | Gemini | Plan | Ruling |
|---|---|---|---|
| NRWN vintage | Modified May 2021; Geo.ca record May 2024 (GR:380) | Files dated 2019-07-25 (R5, read 2026-11-27) | ID-3: R5 wins. A catalog-page date is not a file date. Record both. |
| FAF | FAF 6.0 is the benchmark (GR:378) | FAF5.7 pinned where a study names it; FAF6 is a candidate vintage | ID-4 already rules on this |

## Primary reads now owed

These are recorded in the beads' Risks sections, and each promotes a FACT[U] row only when read:
- the Eighth Circuit FORR opinion and the Board's removal notice;
- the docket of the November 2026 private-car demurrage decision;
- the DOF records of Mexican concession exclusivity (Ferromex, Ferrosur, KCSM);
- the Article 28 reform;
- the TRRA, IHB and BRC ownership filings;
- the Eleventh Circuit docket for the two-person crew rule (rehearing petition);
- the FD 36873 procedural orders;
- the ATTRAPI security CSVs and the AgTransport SRC-US-050 data dictionary.

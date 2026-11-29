# Slice notes: D-roadbed-tt (WP-08 Roadbed v0, WP-52 Roadbed v1, WP-15 Test Track)

These are proposals and findings only. No beads were created for any of them; the operator decides.

## Plan defects found

1. **The E-NET flat-arm experiment has no bead.** §12.11 asks for a flat-table control arm, an estimated ~8 agent-days of work. KILL-NET-1 ("ledger cost > 2× a flat table and no deliverable needs cross-release identity") cannot be judged on evidence without that arm. BD-0079 files the KILL-NET-1 disposition, and the effort estimate it cites is labelled.
2. **No bead owns the T-NET-10 census run or the OD-09 decision.** OPEN-NET-2 (= OD-09) is listed as open, but no bead runs the census and files the decision.
3. **No bead builds the Open synthetic micro projection.** This is the A8/A9 fallback used when GATE-NET-OSM fails. GATE-NET-OSM's on-fail row requires it, yet neither BD-0237 nor BD-0238 names its producer. It is placed in BD-0237.2 and labelled HYPOTHESIS.
4. **BD-0065 has no edge to BD-0025**, which supplies `SourceEntry` and `SchemaContract`. The mirror operators render against registered `SchemaContract` rows. HYPOTHESIS: those rows arrive as checked-in WP-06 registry data, which §44.4 rule 34 allows, rather than through a build edge.
5. **The movement generator has no named bead.** §14.4 "Seeds, sealing and rotation" step 4 and the T-YC-5 movement truth need one. It is placed in BD-0066.
6. **The `RailProfile`/`StructureInterval` types are placed in BD-0327**, even though BD-0327's plan acceptance omits them. BD-0305, the producer, sits outside the rule-34 closure, so the types must live in the pure schema for the generated family to name them.
7. **The LinkId v2 mint function's home is unstated.** It is placed in `frr-net::schema` as a pure function.
8. **Party minting is split across two beads.** A4 steps 1–4 are in BD-0040 (M0) and step 5, the per-state resolution, is in BD-0076 (M1). The plan text reads as a single step.
9. **The dated traversal projection is built at M0 in BD-0036**, but the plan mentions it first in the M1 context. BD-0066 needs it at M0.
10. **The GATE-SUITE-5 owner row is generic.** It names CRS and quantity controls but gives no independent geodesic reference. BD-0042 registers one, labelled HYPOTHESIS.
11. **PO-GEN-3 parser parity conflicts with §44.4 rule 34.** PO-GEN-3 says disclosures are checked "through ordinary ingestion", which means BD-0032's parsers. BD-0083, however, sits in BD-0330's closure, which rule 34 keeps free of WP-07 parser beads. BD-0083 therefore runs parity through the registered `SchemaContract` canonical-row decoder and files the real-parser rerun as a separate qualification receipt, which any operator-naming claim must cite. The plan should say which reading it intends.
12. **The BD-0273 wall-clock cap is required but has no value.** The plan requires the per-address cap to be frozen before intake but gives no number. BD-0273 commits a value measured under MF-4 and labels it HYPOTHESIS.
13. **The BD-0321 extra-board baseline is unspecified.** T-CREW-1 varies the terminal extra board by ±2, but the plan gives no baseline size.

## Beads proposed as missing (proposal only)

- **P-1:** an E-NET flat-arm cost experiment for KILL-NET-1 at WP-08, M1. It would feed BD-0079.
- **P-2:** a T-NET-10 census run with an OD-09 decision record at WP-08, M1.
- **P-3:** a builder for the Open synthetic micro projection at WP-52, M3, if the operator prefers a standalone bead to BD-0237.2.
- **P-4:** a movement generator for T-YC-5 movement truth at WP-15, M0, if the operator prefers a standalone bead to BD-0066.
- **P-5:** a qualification rerun of PO-GEN-3 on real parsers (WP-15, M1), consuming BD-0032 and BD-0083. This keeps BD-0083 inside the rule-34 closure.

## HYPOTHESIS labels used

| File | What is assumed |
|---|---|
| BD-0327 | `frr-net::schema` is a module of `frr-net`, not a separate crate |
| BD-0038 / BD-0041 | Iowa F-LIN-3 M0 sample size |
| BD-0039 | Definition of "in scope" for Mexican coverage |
| BD-0039 | Canadian straight-line radius |
| BD-0042 | Independent geodesic reference for GATE-SUITE-5 |
| BD-0305 | Defaults for `alignment_tol_mm` and `smoothing_m` |
| BD-0075 | Whether the 10 GB scope includes ShareAlike stores |
| BD-0076 | Legal-party audit sample size |
| BD-0077 | Amended Iowa ambiguity threshold (≥ 0.4%) |
| BD-0078.1 | Which quantity kinds are extensive |
| BD-0325.1 | Qualifier rule for `source*` |
| BD-0325.2 | NRWN field mapping |
| BD-0222.1 | LRS epoch rule |
| BD-0222.2 | 20% rounding rule for T-NET-7 |
| BD-0237.1 | OSM 90% length-share rule |
| BD-0237.2 | Placement of the synthetic Open micro fallback |
| BD-0237.4 | 10-subdivision stratification |
| BD-0237.6 | GATE-SUITE-8 improvement threshold |
| BD-0328 | Topology grammar rules |
| BD-0066 | Placement of the movement generator |
| BD-0067 | Training-corpus fixture |
| BD-0082.1 / BD-0291.4 / BD-0321.3 | Hazard anchor rates a_k, unadmitted until Waybill admits them |
| BD-0082.4 | Family name `gen:hump-fixture/v1` and its arrival schedule |
| BD-0083 | Parser parity via the `SchemaContract` decoder plus a separate qualification receipt |
| BD-0273 | Per-address wall-clock cap value |
| BD-0291.1 | Default routing: through trains run on M and divert to F only when M is unavailable |
| BD-0321 / BD-0321.1 | Baseline size of the terminal extra board |

## Checker WARN explanations

All warnings found during writing were fixed:
- Wildcard and truncated IDs: in BD-0036, "PO-NET-*" was reworded. In BD-0237, "OPEN-INF" became OPEN-INF-1. In BD-0082.4, "PO-YARD" became PO-YARD-1…7.
- A duplicate Split marker in BD-0223 was removed.

The only remaining warning was that this file was missing, which writing it resolves.

## Other edits

BD-0223's downstream-consumer line originally named BD-0224 as a WP-52 bead. It was corrected to WP-46, the M2 exit review.

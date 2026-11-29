# Coverage sweep x4: plan IDs → beads (2026-11-28)

**Input.** `planning/beads/coverage_missing_r7c.md` lists 87 IDs that are not yet in any bead.

**Result.** All 87 are placed:
- Each ID's full content (statement, epistemic label as the plan gives it, numbers, test or retirement condition, OPEN owner and due date, FD ask with its upstream crate and fallback, kill rule verbatim) is in one **primary** bead file.
- Other beads the ID bears on carry a one-line mention that names the primary.

**Checks.**
- `check_elab.py --all`: 0 errors in all 12 slices. Warnings are at baseline (B-gauge-gov 5 and C-waybill 5, unchanged; every other slice 0).
- A local scan with `coverage_check.py`'s token regex finds 87/87 IDs in slice files.
- The tracker-side check (`coverage_check.py` over `.beads/issues.jsonl`) turns green only after `apply_elab.py` re-applies the touched slices: all twelve.

**Paths and abbreviations.** Paths are relative to `planning/beads/elab/`. Slice abbreviations: A = A-substrate, B = B-gauge-gov, C = C-waybill, D = D-roadbed-tt, E = E-yardcheck, F = F-kernel, G = G-ops, H = H-assets, I = I-commercial, J = J-commercial2, K = K-gym-agent, L = L-expansions. Section names are the template headings: Risks = "Risks and open items", PGK = "Proof obligations, gates and kills".

## Mapping

| ID | Primary bead file | Section | One-line mentions |
|---|---|---|---|
| A-CREW-4 | G-ops/BD-0092.5.md | Risks | G-ops/BD-0092.1.md |
| A-GEN-1 | D-roadbed-tt/BD-0066.md | Risks | D-roadbed-tt/BD-0067.md |
| A-GEN-2 | D-roadbed-tt/BD-0065.md | Risks | D-roadbed-tt/BD-0065.1.md, D-roadbed-tt/BD-0082.md |
| A-GEN-3 | D-roadbed-tt/BD-0083.2.md | Risks | H-assets/BD-0240.md |
| A-GEN-4 | D-roadbed-tt/BD-0065.2.md | Risks | D-roadbed-tt/BD-0065.md, D-roadbed-tt/BD-0065.3.md |
| A-GEN-5 | D-roadbed-tt/BD-0082.md | Risks | D-roadbed-tt/BD-0273.md, B-gauge-gov/BD-0169.md, B-gauge-gov/BD-0175.md |
| A-GEN-6 | D-roadbed-tt/BD-0083.2.md | Risks | D-roadbed-tt/BD-0065.1.md |
| A-INF-3 | C-waybill/BD-0161.2.md | Risks | C-waybill/BD-0161.3.md |
| A-INF-6 | C-waybill/BD-0161.3.md | Risks | — |
| A-INF-7 | C-waybill/BD-0161.md | Risks | D-roadbed-tt/BD-0036.md |
| A-KERN-7 | F-kernel/BD-0118.md | Risks; Design detail (gym decision target) | K-gym-agent/BD-0134.md |
| A-KERN-9 | F-kernel/BD-0279.md | Risks | F-kernel/BD-0085.3.md |
| A-MAT-2 | H-assets/BD-0179.md | Risks | H-assets/BD-0299.2.md |
| A-MAT-3 | H-assets/BD-0240.2.md | Risks | H-assets/BD-0240.3.md |
| A-MAT-4 | H-assets/BD-0177.md | Risks | H-assets/BD-0181.md |
| A-MAT-6 | H-assets/BD-0286.md | Risks | H-assets/BD-0178.md, H-assets/BD-0177.md |
| A-MOW-4 | H-assets/BD-0230.1.md | Risks | H-assets/BD-0230.md, H-assets/BD-0231.4.md |
| A-YC-5 | E-yardcheck/BD-0157.md | Risks | E-yardcheck/BD-0153.4.md, C-waybill/BD-0161.md |
| FD-FA-RAIL-3 | J-commercial2/BD-0209.md | Dependencies (upstream) | J-commercial2/BD-0311.md, K-gym-agent/BD-0252.md |
| FD-FA-RAIL-4 | I-commercial/BD-0147.3.md | Risks | I-commercial/BD-0147.4.md, I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-5 | I-commercial/BD-0147.2.md | Risks | I-commercial/BD-0147.3.md, I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-6 | I-commercial/BD-0147.2.md | Risks | I-commercial/BD-0147.3.md, I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-7 | I-commercial/BD-0277.1.md | Dependencies (upstream) | J-commercial2/BD-0311.md |
| FD-FA-RAIL-10 | I-commercial/BD-0147.2.md | Risks | I-commercial/BD-0147.3.md, I-commercial/BD-0147.md, J-commercial2/BD-0199.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-11 | I-commercial/BD-0147.2.md | Risks | I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-12 | J-commercial2/BD-0203.3.md | Dependencies (upstream) | J-commercial2/BD-0208.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-13 | I-commercial/BD-0147.3.md | Risks | I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-14 | I-commercial/BD-0147.2.md | Risks | I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FA-RAIL-15 | J-commercial2/BD-0209.md | Dependencies (upstream, with the OPEN-FA-5 rule) | J-commercial2/BD-0311.md |
| FD-FA-RAIL-16 | I-commercial/BD-0147.3.md | Risks | I-commercial/BD-0147.2.md, I-commercial/BD-0147.md, J-commercial2/BD-0311.md |
| FD-FSIM-RAIL-03 | H-assets/BD-0299.1.md | Dependencies (upstream) | H-assets/BD-0179.md, H-assets/BD-0239.md |
| FD-FSIM-RAIL-07 | H-assets/BD-0299.1.md | Dependencies (upstream) | H-assets/BD-0178.md, H-assets/BD-0239.md |
| FD-FSIM-RAIL-08 | H-assets/BD-0179.md | Dependencies (upstream) | H-assets/BD-0239.md |
| FD-FSIM-RAIL-09 | H-assets/BD-0230.1.md | Dependencies (upstream) | H-assets/BD-0239.md |
| FD-FSIM-RAIL-11 | H-assets/BD-0177.md | Dependencies (upstream) | H-assets/BD-0239.md, A-substrate/BD-0012.md |
| FD-FSIM-RAIL-12 | H-assets/BD-0177.md | Dependencies (upstream) | H-assets/BD-0239.md |
| FD-FSIM-RAIL-14 | F-kernel/BD-0278.md | Dependencies (upstream) | F-kernel/BD-0278.1.md, H-assets/BD-0239.md |
| FX-01 | K-gym-agent/BD-0138.3.md | Design detail; Tests (unit 11, e2e step 12) | K-gym-agent/BD-0138.md, K-gym-agent/BD-0138.children.json, K-gym-agent/BD-0135.4.md |
| FX-02 | K-gym-agent/BD-0138.3.md | Design detail; Tests (unit 12, e2e step 13) | K-gym-agent/BD-0138.md, K-gym-agent/BD-0138.children.json, G-ops/BD-0194.3.md |
| FX-03 | K-gym-agent/BD-0138.3.md | Design detail; Tests (unit 13, e2e step 14) | K-gym-agent/BD-0138.md, K-gym-agent/BD-0138.children.json, G-ops/BD-0194.3.md |
| FX-04 | K-gym-agent/BD-0138.3.md | Design detail; Tests (unit 14, e2e step 15) | K-gym-agent/BD-0138.md, K-gym-agent/BD-0138.children.json |
| GB-AGENT-2 | G-ops/BD-0194.3.md | Design detail; Risks (falsifier) | G-ops/BD-0194.4.md |
| GB-AGENT-3 | G-ops/BD-0197.1.md | Design detail; Tests; Risks | G-ops/BD-0194.2.md |
| GB-DET-1 | F-kernel/BD-0279.2.md | Design detail; Tests; Risks | F-kernel/BD-0279.md, F-kernel/BD-0266.md |
| GB-ECON-3 | I-commercial/BD-0140.1.md | Design detail; Tests (#7); Risks | I-commercial/BD-0147.4.md, J-commercial2/BD-0199.md |
| GB-EPI-2 | E-yardcheck/BD-0153.md | Design detail | B-gauge-gov/BD-0069.md |
| GB-EPI-4 | E-yardcheck/BD-0288.md | Design detail | B-gauge-gov/BD-0019.2.md, J-commercial2/BD-0202.md |
| GB-EPI-5 | E-yardcheck/BD-0187.md | Design detail | E-yardcheck/BD-0187.3.md, B-gauge-gov/BD-0022.md |
| GB-FA-2 | J-commercial2/BD-0210.3.md | Design detail; Tests (#12) | I-commercial/BD-0147.1.md, J-commercial2/BD-0209.2.md, J-commercial2/BD-0209.md |
| GB-GEN-1 | D-roadbed-tt/BD-0065.md | Design detail | E-yardcheck/BD-0153.md |
| GB-GEN-2 | D-roadbed-tt/BD-0065.2.md | Design detail | D-roadbed-tt/BD-0065.md, E-yardcheck/BD-0288.md |
| GB-INF-4 | C-waybill/BD-0162.3.md | Design detail (F-ID-1, δ(Y) = 0.9704) | C-waybill/BD-0161.4.md, E-yardcheck/BD-0157.md, A-substrate/BD-0047.3.md |
| GB-KERN-1 | F-kernel/BD-0182.4.md | Design detail; Tests; Risks | F-kernel/BD-0183.2.md, G-ops/BD-0101.md |
| GB-MAT-1 | H-assets/BD-0240.3.md | Design detail; Tests | L-expansions/BD-0383.md |
| GB-MAT-3 | H-assets/BD-0240.2.md | Design detail; Tests | — |
| GB-MOW-1 | H-assets/BD-0230.5.md | Design detail; Tests | H-assets/BD-0230.2.md, H-assets/BD-0230.md |
| GB-MOW-2 | H-assets/BD-0230.5.md | Design detail; Tests | H-assets/BD-0230.md, J-commercial2/BD-0199.md |
| GB-MOW-3 | H-assets/BD-0230.5.md | Design detail; Tests | H-assets/BD-0230.1.md, H-assets/BD-0230.md |
| GB-REG-1 | J-commercial2/BD-0206.2.md | Design detail; Tests (#9, #10) | J-commercial2/BD-0203.3.md, J-commercial2/BD-0208.md |
| GB-REG-2 | J-commercial2/BD-0206.1.md | Design detail; Tests (#6) | J-commercial2/BD-0208.md |
| GB-YC-1 | E-yardcheck/BD-0154.md | Design detail; Tests | E-yardcheck/BD-0189.3.md |
| GB-YC-2 | E-yardcheck/BD-0288.md | Design detail; Risks | E-yardcheck/BD-0157.md |
| GB-YC-3 | E-yardcheck/BD-0155.md | Design detail; Tests | — |
| KILL-CREW-FATIGUE | G-ops/BD-0092.md | PGK (rule verbatim); Design detail | G-ops/WP-20.md, I-commercial/BD-0149.md |
| KILL-EPI-4 | B-gauge-gov/BD-0019.2.md | PGK (rule verbatim) | I-commercial/BD-0149.md |
| KILL-EPI-6 | E-yardcheck/BD-0156.md | PGK (rule verbatim) | E-yardcheck/BD-0190.md, B-gauge-gov/BD-0022.md, C-waybill/BD-0035.md |
| KILL-GYM-FA | K-gym-agent/BD-0227.md | PGK (trigger and fallback verbatim; register row; when judged) | K-gym-agent/BD-0135.5.md, K-gym-agent/BD-0276.md, J-commercial2/BD-0212.md |
| KILL-MAT-1 | H-assets/BD-0181.md | PGK (rule verbatim, register row); Tests | H-assets/BD-0177.md, H-assets/BD-0230.1.md, H-assets/BD-0239.md |
| OPEN-CAP-4 | J-commercial2/BD-0199.md | Risks | J-commercial2/BD-0247.md, B-gauge-gov/BD-0242.md |
| OPEN-CREW-2 | G-ops/BD-0092.md | Risks (alias of OPEN-REG-8) | G-ops/WP-20.md, J-commercial2/BD-0233.md |
| OPEN-GYM-1 | K-gym-agent/BD-0227.md | Risks (closed by ADR-01; full gate placement) | K-gym-agent/BD-0134.md |
| OPEN-INF-5 | C-waybill/BD-0161.md | Risks | C-waybill/BD-0163.md |
| OPEN-INF-6 | C-waybill/BD-0220.md | Risks | E-yardcheck/BD-0189.md |
| OPEN-INF-7 | D-roadbed-tt/BD-0237.4.md | Risks | D-roadbed-tt/BD-0238.md, C-waybill/BD-0161.2.md |
| OPEN-INF-8 | C-waybill/BD-0161.3.md | Risks | C-waybill/BD-0220.2.md, E-yardcheck/BD-0189.3.md |
| OPEN-INF-10 | D-roadbed-tt/BD-0305.md | Risks | D-roadbed-tt/BD-0238.md, C-waybill/BD-0162.5.md, C-waybill/BD-0032.8.md |
| OPEN-INF-11 | C-waybill/BD-0219.2.md | Risks | C-waybill/BD-0220.md, C-waybill/BD-0307.md |
| OPEN-KERN-3 | F-kernel/BD-0108.md | Risks | C-waybill/BD-0163.md |
| OPEN-NET-5 | D-roadbed-tt/BD-0237.3.md | Risks (alias of OPEN-INF-1) | C-waybill/BD-0161.md, E-yardcheck/BD-0189.md |
| OPEN-SRC-7 | C-waybill/BD-0026.md | Risks | C-waybill/BD-0030.md |
| OPEN-YC-1 | E-yardcheck/BD-0189.3.md | Risks (umbrella of OPEN-SRC-2, OPEN-INF-2, OPEN-INF-8) | E-yardcheck/BD-0153.4.md |
| OPEN-YC-3 | E-yardcheck/BD-0189.5.md | Risks | E-yardcheck/BD-0324.1.md |
| OPEN-YC-4 | E-yardcheck/BD-0324.4.md | Risks (alias of OPEN-SRC-3 and OPEN-INF-1) | E-yardcheck/BD-0316.md, E-yardcheck/BD-0189.6.md, E-yardcheck/BD-0185.2.md, C-waybill/BD-0031.md |
| T-ECON-9 | J-commercial2/BD-0209.3.md | Design detail; Tests; Risks | J-commercial2/BD-0209.md, J-commercial2/BD-0212.1.md, I-commercial/BD-0147.md |
| T-YC-4 | E-yardcheck/BD-0189.3.md | Tests | E-yardcheck/BD-0185.2.md |
| T-YC-6 | E-yardcheck/BD-0189.4.md | Tests | E-yardcheck/BD-0185.2.md |
| T-YC-7 | E-yardcheck/BD-0185.2.md | Tests (with the holdout-split purpose) | E-yardcheck/BD-0324.4.md |

## Placement choices for the operator

None of these needed a new bead. Each is a DESIGN placement made during the conversion.

**Kills whose register row names no filer bead.** These are placed with the bead that already guards the line:
- KILL-GYM-FA is judged at each GATE-ARENA-3 sizing record and at campaign close (BD-0227).
- KILL-MAT-1 is judged with each GATE-MAT-1 pack record (BD-0181).
- KILL-EPI-4 sits on the `UuTerm` constructors (BD-0019.2).
- KILL-EPI-6 sits on the EP 724 enrollment campaign (BD-0156).
- KILL-CREW-FATIGUE sits on the `frr-crew` schema (BD-0092).

**Primaries the operator may prefer to move.** Each has a one-line mention at the alternative location:
- OPEN-KERN-3: the plan owner is Fieldbook, and it resolves at GATE-INF-RULES (C-waybill BD-0163). The primary is F-kernel's BD-0108, the authority model that reads the `Estimated` default.
- OPEN-CREW-2: Rule Book leads, and it resolves at GATE-CREW-4 (J-commercial2 BD-0233). The primary is G-ops' BD-0092, the HOS branch code.
- OPEN-YC-4: it is due M0 at GATE-SRC-HOLDOUT (C-waybill BD-0031). The primary is E-yardcheck's BD-0324.4, the interpreter that holds the `Unresolved` default.

**FD-FA-RAIL asks.** These go to the bead that implements each ask's interim posture, not to BD-0311, whose plan scope is FD-FA-RAIL-1 and FD-FA-RAIL-9 only. BD-0311 carries a one-line map from every other ask to its owner bead.

**FX-01, FX-02, FX-03 and FX-04.** These are the §28.9 arena known-answer fixtures. They were added to BD-0138.3, the WP-25 fixture runner:
- four unit tests;
- four e2e steps (denominator 11 → 15);
- one children-JSON acceptance clause.

FX-02's objective and the illustrative FX-03 and FX-04 parameters are HYPOTHESIS, because the plan gives only the known-answer form.

## Gaps found (proposals only; no beads created)

- **GB-EPI-4 and GB-YC-2** belong to `frr-recon::ident` step 6 and §9.4's probe ranking, which no bead owns. BD-0288 holds them as the closest fit. E-yardcheck's `_slice_notes.md` already proposes a step-6 bead.
- **T-ECON-9** is scheduled as "M1 spike; M2 gate", but no M1 bead runs the spike. The proposal is in J-commercial2's `_slice_notes.md`.
- **Upstream filing of the FD-FA-RAIL asks.** No bead files any ask other than FD-FA-RAIL-1 and FD-FA-RAIL-9 upstream. The proposal is in J-commercial2's `_slice_notes.md`.
- **The full `frr-track` Winkler/Pasternak support-and-settlement generator** has no bead. FD-FSIM-RAIL-08's fallback is recorded against BD-0179's linear beam-on-foundation probe.
- **GB-DET-1** gives neither a "certified interval" nor a threshold for "material" regret change. BD-0279.2 reads them as the class's TA-1 tolerance and the 1% TA-1D bound, both marked HYPOTHESIS.

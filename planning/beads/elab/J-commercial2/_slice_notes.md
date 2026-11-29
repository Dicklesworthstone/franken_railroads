# J-commercial2 — slice notes

Slice: WP-39 Tariff and AFE cards, WP-40 Public products, WP-41 Paymaster certification, WP-50 Rule Book v1, WP-57 Capital on the public network, WP-61 MXN certification. 25 outline beads: 21 split (62 children), 4 atomic (BD-0207, BD-0211, BD-0255, BD-0311).

## 1. Plan defects

Ordered by consequence.

1. **GATE-FA-4 evidence has no producer edge (WP-41).** BD-0212 files GATE-FA-1, -2, -4, -5 and -6 and depends only on BD-0211. GATE-FA-4's owner row reads the T-ECON-7 foil suite and PO-FA-7, which BD-0268 (WP-32, "K-EV foil immunity on the truth ledger") proves. BD-0212 has no direct edge to BD-0268. The elaboration cites BD-0268's receipt in BD-0212.2. Proposed fix: add the edge BD-0268 → BD-0212.
2. **§25.8 branch-line real options and T-ECON-5 have no owner bead (WP-39).** No bead builds `BranchLineOption`, `LsmResult` or GB-CAP-3. No bead runs the §25.12 T-ECON-5 interaction-magnitude study (M2), yet KILL-CAP-1 and criterion (a) of the `AdditivityVerdict` both read it. See the proposals in section 2.
3. **PO-CAP-3's verification text is garbled (WP-39).** Plan line 14518 says "a path with the order evidence removed cannot qualify or deferred". The bead acceptance at line 22340 says "cannot qualify". BD-0201 and BD-0202 use "cannot qualify".
4. **The BD-0202 "economics fallback" has no owner-row text (WP-39).** DR P-13 acceptance 1 is the only source. §22.15 has no fallback text, and GATE-ECON-1's owner row has no budget-exhaustion clause. Under §40.1 a fallback counts only if the owner row names it in advance. BD-0202 therefore files the fallback as a disposition, not a pass.
5. **Two different business-calendar examples (WP-50).**
   - BD-0304's acceptance: an emergency ending on a Thursday is reported by the end of the following Tuesday.
   - §20.4's fixture: an emergency ending Friday 14:00 is reported by the end of Wednesday, or the end of Thursday if Monday is a holiday.
   - Both follow s.7.10's "3 business days", but they are different cases. Both are run: BD-0304.2 case 1 and BD-0287.2 case 7.
6. **The base-clause lists differ on s.5 and ss.7.2–7.3 (WP-50).**
   - §20.4 "Base clauses before extensions" (line 10061) lists ss.3.1, 7.1, 7.4, 7.11, 8.1–8.4, 9.1–9.3 and 10.1.
   - BD-0304's r5 acceptance adds TC s.5 and ss.7.2–7.3.
   - GATE-CREW-4's r5 base-clause list omits s.5.
   - The elaboration encodes s.5 in BD-0304.1. BD-0233.2 counts s.5 under "BD-0304's base-clause rows".
7. **The WP-50 row understates its dependencies.** §44.2 (line 21707) lists only WP-17 and WP-46. BD-0304 and BD-0287 depend on BD-0092 and BD-0093 (WP-20), whose pinned-rule-data interface they implement. This holds only transitively through WP-46. WP-50.md lists WP-20 as consumed through bead edges.
8. **GATE-CREW-4 denominators are reached only transitively.** BD-0233 depends on 0091, 0224, 0284 and 0287. Its denominators include BD-0115's Canadian cross-border cases and the §20.3/§20.5 crossing-crew split and certification fixture, which ran at M1 on a synthetic CA-shaped regime. BD-0233 has no direct edge to either producer and reaches them only through BD-0224. A direct edge BD-0115 → BD-0233 would make the hand-off explicit.
9. **GATE-PLAN-3's scope is ambiguous (WP-57).**
   - §43.9 lists GATE-PLAN-3 with GATE-CAP-1…3 as M4 exit gates "on the labelled real network".
   - GATE-PLAN-3's owner row (line 8085) specifies registered synthetic Class I-scale blocking and locomotive instances.
   - BD-0248.2 files it on the synthetic instances, as the owner row says. BD-0247.3's step 5 runs one registered instance end to end.
10. **BD-0247's plan acceptance is one phrase.** It reads "Every output scoped and labelled". The children's content comes from §43.9, §25.4 (R006/ID-48), §25.15 (G-CAP-8, GATE-CAP-4) and §16.5 (ID-57 decomposition, flow certificate).

## 2. Missing beads (proposals only; the operator decides)

- **WP-39 (M2): §25.8 branch-line LSM valuation.** Covers `BranchLineOption`, `LsmResult`, `by_party` and the Rule Book exit steps, with GB-CAP-3 as the known answer.
- **WP-39 (M2): T-ECON-5 interaction-magnitude run.** Uses 10 synthetic corridors, each with a planted complementary pair and a planted substitute pair. It is the input to `AdditivityVerdict` criterion (a) and to KILL-CAP-1.
- **Optional, WP-50: an edge rather than a bead.** BD-0115 → BD-0233 and BD-0268 → BD-0212, as in defects 1 and 8.
- **Coverage sweep x4 (2026-11-28): T-ECON-9's M1 spike.** §23.13 schedules T-ECON-9 (FA certification throughput) as "M1 spike; M2 gate", but no M1 bead runs the spike; BD-0209.3 carries only the M2 measurement. Proposal: an M1 spike bead under WP-27 or WP-41, or an operator ruling that the M2 harness alone suffices.
- **Coverage sweep x4: filing of the other FD-FA-RAIL asks.** BD-0311 files only FD-FA-RAIL-1 and FD-FA-RAIL-9. The other asks (FD-FA-RAIL-3 through FD-FA-RAIL-16, except FD-FA-RAIL-8 and FD-FA-RAIL-9) are now carried by the beads that implement their interim postures (BD-0209, BD-0147.2, BD-0147.3, BD-0277.1, BD-0203.3), but no bead is charged with filing them upstream. Proposal: widen BD-0311 (or a sibling) to file and date every FD-FA-RAIL ask.

## 3. HYPOTHESIS labels (plan silent)

Every instance is marked "HYPOTHESIS (plan silent)" in the bead text.

- **Slice-wide.**
  - Gate records go at `docs/delivery/<milestone>/<gate id>.md` in BD-0005 format.
  - The audit record is `docs/delivery/M3/RULEBOOK-V1-AUDIT.md`.
  - The ask-tracking record is `docs/delivery/upstream/FD-FA-RAIL.md`.
- **e2e script names and expectation files.**
  - Scripts: `e2e/m2_tariff_afe_cards.sh` (BD-0200.5) and `e2e/m4_capital_public_network.sh` (BD-0247.3).
  - Expectation files: `e2e/expect/m2_public_products.json` (BD-0207) and `e2e/expect/m2_interchange_month_fa.json` (BD-0211).
- **WP-39 modules and fixtures.**
  - `frr-capital::{model, overlay, cluster, oracle, program, select, afe}` and `frr-decide::cards::{tariff, afe, retro, voi}`.
  - Test paths under `frr-capital/tests/`, plus `frr-decide/tests/card_guards.rs` and `frr-econ/studies/t_econ_2`.
  - The TASK-CAPITAL world family: a `gen:shortline/v1` overlay at `tasks/capital/TASK-CAPITAL.frtask` (BD-0283.1).
  - The desk test `frr-gym/tests/capital_desk_gcap10.rs`.
  - The labelled public case for GATE-DEC-3: the BD-0207 NS-10 corridor quote plus a labelled model-conditional case (BD-0200).
- **WP-40 modules and fixtures.**
  - Modules: `frr-econ` tariff example registry `fixtures/tariff_examples/registry.toml`; `frr-regime::ca::mre_inputs`; `frr-ingest::interpret::{ntad_tofc_cofc, erdc_transload}`; `frr-arena::scorers::bill_audit`; `frr-gen::overlay::billing_leak`; `frr-regime::audit::register`.
  - Fixtures and records: `fixtures/interswitching/`; `studies/prospect_label_audit/registration.toml`; the test file names in `frr-regime/tests/` and `frr-interchange/tests/`.
  - The Yard Check answer verb name, taken from WP-36 (BD-0207 step 3).
  - The CTA straight-line radius, which the plan itself already labels HYPOTHESIS.
- **WP-41 and WP-61 modules.**
  - `frr-fa-bridge::{transport, slot, outbox, pair, topology::mx, chart::import, fx, pin}`.
  - Test and bench paths under `frr-fa-bridge/`.
  - The re-pin runbook `docs/runbooks/fa-repin.md`.
- **WP-50.**
  - The test paths `frr-crew/tests/ca_base.rs` and `frr-crew/tests/ca_extensions.rs`.
  - The exact clause numbers of the CA winter-count and MX special-inspection rows. These are pinned from D6 §18.5 at authoring (BD-0284.3).
- **WP-57.** The `frr-capital::public` module (BD-0247.1).

## 4. DESIGN readings carried as such (not HYPOTHESIS, but worth review)

- "Business day" is undefined in the Canadian rules. s.7.10 uses the `BusinessCalendarRef` DESIGN reading row (§26.9).
- s.7.9 (further safety extension) states no length. BD-0287 bounds it only by s.7.8's rest and the fatigue-plan mitigation evidence.

## 5. Checker warnings

- Final run: 0 errors, 0 warnings.
- Earlier warnings were all fixed in the bead text, not just explained. Each bare ID prefix was replaced with full IDs:
  - KILL-CAP, GB-CAP, PO-REG, GATE-REG and PO-FA;
  - FX-MOW, now FX-MOW-1…6;
  - OPEN-CAP, now OPEN-CAP-1 and OPEN-CAP-2.

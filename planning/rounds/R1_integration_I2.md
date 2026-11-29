# Round 1 integration log: integrator I2

- **Date:** 2026-11-27.
- **Assignment:** `INT1_I2.md`.
- **Files edited:** only these two, with the Edit tool and exact-match replacement scripts:
  - `planning/drafts/D3_waybill_roadbed_fieldbook.md`: Part III intro, §11 Waybill, §12 Roadbed, §13 Fieldbook, Appendix J and the drafter notes;
  - `planning/drafts/D4_testtrack_yardcheck.md`: §14 Test Track, §21 Yard Check and the drafter notes.
- **Reviews in scope:**
  - `R1_review_B.md`: all 16 items.
  - `R1_review_D.md`: items 7 and 13 (§21). Its §22–§26 items belong to I4.
  - `R1_review_F.md`: items 4 and 14, Appendix J parts. This includes F-4's "apply the same contract to §11.5 and §21.4", and F-14's paso/arrastre change to the §12 rights fixture and its SRC-US-011 change.
- **Binding context read:**
  - `PLAN_SPINE.md`;
  - B8;
  - `MOR_FOLD_IN.md` (MF-1…MF-18);
  - `INTEGRATION_DECISIONS.md` (ID-1…ID-49).
- **Nothing was deleted:** no section and no file.
  - Superseded wording is kept as "(was …)" provenance wherever a name or rule changed.
  - Duplicate registrations became pointer or alias rows rather than being removed.
- **Section references:** all references are to sections and IDs, because the line numbers have moved.
- **Labels:** FACT, DESIGN, HYPOTHESIS, TARGET and OPEN kept throughout.
  - **[V] (R1)** marks a source I loaded during this integration. It is added to the Appendix J verification key.

## 1. Review items in scope

Counts: **15 wholeheartedly agree, 5 somewhat agree, 0 disagree.**

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| B | 1 Principal-specific evidence cuts in the Waybill schema | Wholeheartedly agree | **D3 §11.3:** `Snapshot.retrieved_at` is a custody event only. Availability is resolved by §6.3's visibility relation.<br>**D3 §11.4:** step 6 is "Serve (evidence cut, MF-2)", with backfill availability evidence.<br>**D3 §11.12:**<br>• new PO-SRC-10 Evidence cut;<br>• GATE-SRC-FREEZE lists the visibility relation and the evidence-cut contract.<br>**D3 §12.5:** `FirstKnown.retrieved_at` is custody metadata only.<br>**D4 §21.4 step 1:** freezes the §6.3/§11 visibility cut per principal and per baseline. A cell published before an anchor but delivered after it is ineligible. | MF-2. D10a §40.6 row 6. Without it, a hindcast leaks labels that the principal could not yet see. |
| B | 2 Physical connectivity vs carrier identity vs service rights | Wholeheartedly agree | **D3 §12.1:** rights doctrine, with the NARN dictionary FACT. RROWNER1–3 cover "dispatching (operational control), maintenance responsibility, and/or property ownership".<br>**D3 §12.2:** ERR-4 row. Operative prescribed instruments (a §11102(c) order, the operative Part 1144 version) create rights. Pending, vacated or hypothetical regimes create none.<br>**D3 §12.5:**<br>• `RoleSet` maps RROWNER to AnyOf{Own, Maintain, Dispatch};<br>• `RightKind` comments: *derecho de paso* (LRSF art. 2 fr. III, art. 36) and *derecho de arrastre* (art. 2 fr. II, art. 35);<br>• `Interchange.status: HandoffStatus`.<br>**D3 §12.7:**<br>• rights table rewritten (Canada s.127/s.129 FACT, Mexico LRSF FACT);<br>• new "Rights query result" paragraph;<br>• new PO-NET-17.<br>**D3 App. J:**<br>• SRC-NA-001 caveat;<br>• J.7 ownership and rights rows;<br>• new SRC-MX-009 (LRSF and Reglamento).<br>**D3 drafter note o:** R1 resolution added. | All new legal facts verified (see §5). Consistent with ID-27 and ID-5 (Part 1144 in force, EP 788 a proposed repeal, Part 1145 vacated), so this is not a reversal. I did not adopt the reviewer's "straight-line distance" reading of the CTA radius: the Act's text says "radius" and I could not load the CTA guidance. |
| B | 3 Evidence for both ends of valid-time intervals | Wholeheartedly agree | **D3 §12.1:** valid-time doctrine separates an enclosing lag limit from a statistical lag.<br>**D3 §12.5:**<br>• `ValidBasis` is `Instrument / LagBounded{old,new,lag} / AssertedCurrent / Unknown`;<br>• new `ObsWitness`;<br>• `LagBound{bound_days, assurance}` with `LagAssurance::{Enclosing, StatisticalEstimate}`.<br>**D3 §12.6 A3:** rewritten. Metadata alone gives `Open`. `NotAfter` needs a dated witness. Adds a counterexample, a lag study, a historical cut, and the lifecycle on two axes.<br>**D3 §12.14 / §12.15:** PO-NET-7, A-NET-9 and OPEN-NET-15.<br>**D3 drafter note r:** R1 addition. | C-B1-01, plus §6.3's constructors. A fitted quantile cannot certify an enclosure. |
| B | 4 Mexican identity from a two-way census; facility linkage | Wholeheartedly agree | **D3 §12.6 A7:** rewritten. The MF-16 two-way NARN/ATTRAPI census runs first, at the M1 gate, with verified RFN facts and T-NET-11.<br>**D3 §12.14:** GATE-NET-BORDER rewritten.<br>**D3 §12.1, §12.9:** Mexican provisional identities.<br>**D3 App. J:** SRC-MX-001 layers listed, dated 2026-11-05, with estructuras and O-D as separate slices. | MF-16. D10a §40.6 row 13. |
| B | 5 Staged releases, atomic admission through frozen readers | Wholeheartedly agree | **D3 §11.3:**<br>• `Snapshot` / `Interpretation` / `AdmissionReceipt` split;<br>• `store/staging/<acquisition-id>/` and `store/admissions.jsonl`.<br>**D3 §11.4:**<br>• fetch step adds the verified Esri FACT and the DESIGN for ID-chunked pinned reads;<br>• step 3 is staged;<br>• step 5 "Check and admit" is atomic, with the frozen-reader rule.<br>**D3 §11.12:** new PO-SRC-11 Atomic admission. | MOR R001 / C076 (ID-48). Esri behavior verified. The existing 2,000-record FACT and the ≤ 5% row-delta check are kept. |
| B | 6 Form 71 field semantics; Form 55 support boundary | Somewhat agree | **D3 §11.2:** Form 55 row adds MF-6.<br>**D3 §11.4 step 4:** field-level flags; RC-213 refuses a *use* of a flagged field.<br>**D3 §11.11:** GB-SRC-2 intuition.<br>**D3 §12.6 A5** and GATE-NET-PT.<br>**D3 §13.3:** speed row gives II.3.A semantics.<br>**D3 §13.4:** vintage row with three dates.<br>**D3 §13.14 / §13.15:** PO-INF-7 and OPEN-INF-4.<br>**D3 §11.13:** OPEN-SRC-2.<br>**D3 App. J:** SRC-US-021, -022, -024 (instructions pinned) and -028.<br>**D4 §14.4:** Form 71 operator row (count year, II.3.A, II.3.B, verification without a count change, a no-traffic zero and 1 mph as valid values); Form 55 operator row (multi-label fixture, MF-6).<br>**D4 §21.4:** three dates kept apart; OPEN-YC-1. | All facts verified in the FRA instructions (§5). "Somewhat" because I did not replace text wholesale. I kept the HQ-county FACT and the Iowa 0/1 counts (as a probe), and I kept the Form 55 support guard alongside MF-6. |
| B | 7 Jurisdiction-compiled Fieldbook rule packs | Somewhat agree | **D3 §13.1:** rules doctrine.<br>**D3 §13.5:**<br>• intro with the verified TC TSR and NOM-003-ARTF-2023 facts;<br>• new FACT quoting §236.0(c)(2), (d)(2), §213.4 and §213.9(b);<br>• HC-1, HC-2, HC-3 and HC-5 rewritten;<br>• `Exception236d2{instrument}` required.<br>**D3 App. J:**<br>• SRC-US-070 caveat;<br>• new SRC-CA-019 (TC Track Safety Rules) and SRC-MX-010 (NOM-003);<br>• J.7 track-class row.<br>**D3 drafter note k:** R1 addition.<br>**D4 §21.4:** points to the §13.5 clause text. | Verified. "Somewhat" for two reasons:<br>• The reviewer's NOM-003 link (DOF code 5727455) is the 2024-05-07 comment-response notice. The standard is code 5728410, DOF 2024-05-24.<br>• I kept the §213.9(a) numeric table, added "Excepted 10/–", and recorded Canada's Class 5 passenger speed of 95 mph (100 for LRC) against the US 90. |
| B | 8 Certify identification separately from sampler feasibility | Wholeheartedly agree | **D3 §13.7:**<br>• intro (verdicts include Unresolved; §7.3 crosswalk);<br>• steps 1–2 (contraction is a diagnostic; certified identification on §21.4's compatible set);<br>• step 3;<br>• F-ID-3 is now "shifted sidings" with a positive control.<br>**D3 §13.8:** `IdClass::II{…, cert}`, `EnsembleStatus`, `SamplingReceipt`.<br>**D3 §13.9:** step 4.<br>**D3 §13.14:** PO-INF-4.<br>**D3 §13.2:** H-003 verdict row. | Matches C-B4-01 and D2 §7.3. |
| B | 9 Promotion depends on what the holdout can observe | Wholeheartedly agree | **D3 §11.3:** RolePlan rule (frozen over observation keys, lineage, group and buffer closure; same claim campaign).<br>**D3 §11.11:** GB-SRC-3.<br>**D3 §13.8:** `admission: Option<ScopedAdmissionRef>` (was `record_eligible`).<br>**D3 §13.11:** rule, regret, spending and on-fail.<br>**D3 §13.14:** GATE-INF-H2H and KILL-INF-1. | A visible-geometry pass cannot license hidden attributes. |
| B | 10 Versioned span coordinates; coverage per source arc | Wholeheartedly agree | **D3 §12.5:**<br>• `Footprint.source_range`;<br>• `LinkVersionRef`, used in `SpanRef` and `PointRef`;<br>• `CarrierCoverage` as an interval union.<br>**D3 §12.6:** A1 step 7 and A2 step 6.<br>**D3 §12.14:**<br>• PO-NET-4, -9 and -10;<br>• GATE-NET-IDFREEZE gets an independent audit plus the binomial FACT. | Arithmetic verified: 1 − 0.05^{1/n} is 1.49% at n = 200, and under 1% from n = 299. |
| B | 11 Licence custody vs refusal basis vs publication policy | Wholeheartedly agree | **D3 §11.3:**<br>• `NoExplicitLicence` is Quarantined(TermsUnchecked) until documented;<br>• new `RefusalBasis {Legal, Contractual, Proprietary, ProjectPolicy}` and `RefusalRecord`;<br>• `SourceEntry.refusals`.<br>**D3 §11.6:** LIC-3 and LIC-9.<br>**D3 §11.7:**<br>• every reason typed;<br>• the real-time row split. Movement authority is a legal floor (MF-13). Other real-time roles are `ProjectPolicy` OD-10 defaults (MF-14).<br>**D3 §11.12:** new PO-SRC-12.<br>**D3 App. J:**<br>• licence key and status ladder;<br>• SRC-US-058 and SRC-CA-010;<br>• J.8 typed-basis note;<br>• X-VULN-RANK is decided at export (§37). | MOR R008 / MF-15 (ID-48). D10b H.2.3 row 27. The OD-06 self-limit stays separate from source refusal. |
| B | 12 R-1 mileage parity over equivalent scopes | Wholeheartedly agree | **D3 §12.7:** "R-1 mileage parity (was "Reconciliation to R-1 702/700")". It adds the scope-matched method and residual classes, with EV-018 as a FACT. Whether the check runs per class is a HYPOTHESIS.<br>**D3 §12.14:** PO-NET-16 "Rights parity" and GATE-NET-RIGHTS.<br>**D3 §12.11:** E-NET. | ID-40. D10a §40.6 rows 2 and 29. EV-018 verified (B4 line 11 "Total 1 and 1J", miles of road). |
| B | 13 Auditable EP 724 archive, usable by cell | Wholeheartedly agree | **D3 §11.5:**<br>• FACT bullets (STB notice, CSXT gap, EP 787 rule);<br>• DESIGN: inventory, second copy, restore, re-enumerate;<br>• EP 787 target row;<br>• `Lost{expected_title, reason, last_attempt, expected_support}`;<br>• only SRC-US-043…049 enter EP 724 denominators.<br>**D3 §11.12:** GATE-SRC-EP724-ARCHIVE and -XWALK rewritten.<br>**D3 §11.9:** E-SRC step 5.<br>**D3 App. J.9:** rows. | A source-wide 95% can hide one yard's missing series, so the check is per cell. |
| B | 14 Close synthetic qualification loopholes | Wholeheartedly agree | **D4 §14.4 seeds:**<br>• step 3: seed-derivation and roster commitments, candidate-visible progress held constant, retired-audit verification;<br>• step 4: lineage-grouped clustering, with denominators reported separately.<br>**D4 §14.5:** frozen evaluator-side replacement rule.<br>**D4 §14.6:**<br>• issuance and usefulness criteria;<br>• the selective-issuance illustration (18 of 20 issued intervals covered is 90% conditional, but only 9% of 200 eligible worlds);<br>• fix cycle on an untouched batch.<br>**D4 §14.9:**<br>• PO-GEN-6 fixtures;<br>• GATE-GEN-COVERAGE (nominal 90%);<br>• KILL-YC-2 row in §21.9 updated. | Conditional coverage alone rewards abstention. The §21 nominal-80% diagnostic (GATE-YC-SYN-01) is kept. |
| B | 15 Implementable dependency and topology contracts | Somewhat agree | **D3 Part III:**<br>• table rows: Timetable is §15.13; Yard Check is `frr-flow`, `frr-recon`;<br>• cross-section rules 1–2 rewritten.<br>**D3 §12.6 A8:** Open synthetic micro lineage.<br>**D3 §12.10 and §13.10:** interface rows.<br>**D4 §14.3:**<br>• `TopologySpec` lineage comment;<br>• `DrawAddress` retired for §15.10 `DrawKey` (ID-46), with the WorldAddress role kept;<br>• forward renderer (§14) vs inverse `ObservationModel` (§21);<br>• mechanism-independence paragraph.<br>**D4 §14.4 seeds step 1:** cites `DrawKey`. | §15.13 verified. ID-46 and ID-36 applied. "Somewhat" because the reviewer's §13.10 replacement would have dropped the CF-04 circularity guard and B4's misspecification variants. I kept both and added the reviewer's lineage-crossing rule. The BET-6, §35 and §43.5 changes belong to other owners (§4). |
| B | 16 Budget Roadbed builds; render disclosures at report cadence | Wholeheartedly agree | **D3 §12.3:**<br>• projection shard cache, dirty rebuild, cold-rebuild equivalence;<br>• 13 MB is a planning estimate;<br>• ~166 core-seconds per 100-member batch (HYPOTHESIS).<br>**D3 §12.13:** GB-NET-2.<br>**D3 §12.12:** A-NET-5 is about 142 core-seconds.<br>**D3 §12.14:** GATE-NET-BUILD, with a scheduled allocation, core-seconds and T-KERN-1.<br>**D4 §14.4:** report-cadence rendering DESIGN.<br>**D4 §14.9:** **KILL-GEN-2 (was B5 KILL-MIRROR-1; ID-26)** restored with B5's 30% rule. | ID-44 and ID-26. D10a §40.6 row 7. The arithmetic checks: 8.3×10⁵ × 100 × 2 µs = 166 s. |
| D | 7 Yard Check evidence types enforced at the claim boundary | Wholeheartedly agree | **D4 §21.1:** doctrine bullets 3–4 (fit extensive quantities to identities; partner reconciliation only).<br>**D4 §21.3:**<br>• intro (`frr-flow` per ID-36; §39.2 `ClaimType`; §8 admission);<br>• **`YardCheckReport` (was `ReconciliationReport`)** with `qualification: Vec<YardCheckRow>`;<br>• new `YardCheckRow{claim_type, functional, receipt}` and `YardCheckEvidence` (one constructor per kind);<br>• claim-boundary DESIGN paragraph.<br>**D4 §21.4:**<br>• heading "As-of fit, balance checks and observation models";<br>• step 4;<br>• fit levels **F0–F3 (was R0–R3)**, with "F1 Linear balance fit";<br>• L2 typed Holdout validation, L3 typed Prospective scoring;<br>• "Yard Check reports" heading, with the stated Touchstone deviation;<br>• forecast paragraph uses the §10.2 cutoff.<br>**D4 §21.5:** interface row.<br>**D4 §21.6:** F0.<br>**D4 §21.9:**<br>• PO-YC-1 mislabel fixture (typed construction and wire decode);<br>• HOLD-01/02, PROSP-01 and NEI claim types. | ID-40, ID-12, MF-1, §39.2. `ClaimType` is imported from §39.2, not redefined. |
| D | 13 Coverage the agent gets; prospective eligibility | Wholeheartedly agree | **D4 §21.3:** `HoldoutManifest.rule` comment.<br>**D4 §21.4:**<br>• step 1 visibility cut;<br>• fallback and abstention loss on the full enrolled support, with coverage floors;<br>• registration before the target period (§10.2), and a nowcast scope otherwise;<br>• seasonal-naive as the one comparator, persistence reported;<br>• new MF-11 dependence-adjusted-count paragraph;<br>• EP 724 step 3 adds series continuity receipts.<br>**D4 §21.9:**<br>• PO-YC-5 (late-delivered label) and PO-YC-6 (dropped worst corridor, replicated carrier-week);<br>• HOLD-01/02 coverage floors and fallback loss;<br>• PROSP-01 confirmatory status needs the dependence-adjusted count and GATE-EPI-6;<br>• the "Scored evidence" report row. | MF-2, MF-11, D2 §10.2 and §10.5. D10a §40.6 rows 11 and 22. |
| F | 4 EP 724 history; successor series qualified individually (App. J; also §11.5 and §21.4) | Somewhat agree | **D3 App. J:**<br>• SRC-US-041 and SRC-US-054 rows (F-4 text, with verified dates and the CSXT gap);<br>• SRC-US-043…049 denominators note;<br>• J.7 service-metrics row;<br>• J.9 EP 724 row and a new EP 787 row.<br>**D3 §11.5 and §11.12:** as in B-13.<br>**D4 §21.4 EP 724:**<br>• FACT (STB notice, CSXT outage);<br>• step 1 (inventory, re-enumeration, `Lost{…}`);<br>• step 2 (denominators);<br>• step 3 is the canonical gate pointer, with per-series counts.<br>**D4 §21.9:** GATE-YC-EP724-XWALK is now an alias row. | Verified on the STB page and in FR 2026-09189. "Somewhat" because the reviewer calls the CSXT event "an actual missed reporting period". It is a three-day partial week (10-27 to 10-29 of the week ending 10-30), with a restatement promised. The text says so. |
| F | 14 Cross-border semantics and source coverage (App. J and the §12 rights fixture) | Somewhat agree | **D3 App. J:**<br>• SRC-US-011 is a "Structural parity candidate (was "Reconciliation only"; ID-40)";<br>• SRC-US-027 is Form 57 (title verified), kept distinct from 54 and 55a;<br>• SRC-MX-005 is SNIF, with the publisher URL and the verified definitions (no 2019 edition);<br>• SRC-MX-001 has separate slices;<br>• J.7 rows for authorized speed, O-D demand and rights;<br>• licence key and the five-state status ladder (listed, acquired, schema verified, rights cleared, admitted for the use).<br>**D3 §12.5 / §12.7:** paso/arrastre in `RightKind` and in the rights-query fixture (the swap must fail). | Verified. "Somewhat" for three reasons:<br>• I kept US-032's Schedule 720 mean speed-limit bins as a system-support partial input. The reviewer dropped them.<br>• The reviewer's `ordenjuridico` link did not load, and the CTA guidance pages failed on a certificate error, so "straight line" stays unverified.<br>• Appendix A, §38 and Appendix E belong to other owners. |

## 2. Cross-draft defect tables: rows fixed in D3/D4

### D10a §40.6 "Cross-draft consistency findings"

| Row | Fix applied |
|---|---|
| 1 | **D4 §21.4:** L2 is Holdout validation and L3 is Prospective scoring. **D4 §21.9:** GATE-YC-HOLD-01/02 are Holdout validation and PROSP-01 is Prospective scoring. "Reconciliation" remains only on L5 Partner and GATE-YC-PARTNER. D2:653 belongs to I1. |
| 2 | **D3 §12.7:** "R-1 mileage parity". **D3 §12.14:** "PO-NET-16 Rights parity". The residual ledger is kept. |
| 3 | **D4:** `YardCheckReport` with a claim type per row; §21.1 "fit … to their identities"; §21.4 heading and step 4; levels F0–F3 (was R0–R3) and the note below them. |
| 6 | **D3 §11.12:** GATE-SRC-FREEZE lists the visibility relation and the evidence-cut contract (MF-2). New PO-SRC-10. |
| 7 | **D3:** GATE-NET-BUILD, A-NET-5, GB-NET-2 and §12.3 are in core-seconds on a scheduled allocation. Wall times are HYPOTHESIS until T-KERN-1 (ID-44). No dedicated "36-core host" remains. |
| 10 | **D4 §21.4:** baseline paragraph gets the MF-6 restriction, plus the "losing to the proportional baseline" sentence. **D4 §21.6:** comparison. **D4 §21.9:** KILL-YC-1. |
| 11 | **D4 §21.9:** GATE-YC-PROSP-01 needs the dependence-adjusted count and GATE-EPI-6. **D4 §21.4:** new MF-11 paragraph. |
| 13 | **D3 §12.6 A7 / GATE-NET-BORDER:** the census runs first (MF-16). |
| 21 | **D3 §13.9 J coupling and the Part III table:** cite `frr-flow` (ID-36). **D3 drafter note p:** resolution recorded. **D4 §21.3:** intro. |
| 22 | **D4 §21.4 and GATE-YC-PROSP-01:** seasonal-naive is the one comparator and persistence is reported. GATE-YARD-3 (D5) is I3's. |
| 25 | **D4 §14.9:** KILL-PHYS-GYM is a pointer row carrying the BET-7 falsifier wording. It is owned by §18.11. |
| 26 | **D4 §21.9:** GATE-YC-EP724-XWALK is an alias of the GATE-SRC-EP724-* pair. KILL-YC-7 is an alias of KILL-INF-1. |
| 29 | **D3 and D4:** every bare B-file test ID is re-keyed (ID-23). D3 gets T-NET-1, -2, -3, -4, -5, -7, -8, -9, -10, -11 and T-YC-3, -8, -9, -10, -12, -13, -14. D4 gets T-YC-2, -5, the range T-YC-3…T-YC-7, -11, -12, -14, -15. All carry "(was B1/B4 T-0nn)". |
| 31 | **D3 §12.13:** the GB-NET-4 title adds "(not B1's GB-NET-4, which is GB-INF-1)". |

### D10a §40.5 collisions touching D3/D4

| # | Fix applied |
|---|---|
| 1 | KILL-YC-7 is an alias row. KILL-INF-1 is canonical at M4. |
| 2 | GATE-YC-EP724-XWALK is an alias row. The two SRC gates are canonical. |
| 3 | KILL-PHYS-GYM in §14 is a pointer to §18.11 carrying the BET-7 trigger. §14 supplies the families. |
| 4 | KILL-YC-2 in §14.9 is a pointer. The §21.9 row is canonical. |
| 7 | GATE-NET-IDENT has one row, owned by §12. The §13.14 entry is a pointer. |
| 8 | GATE-SRC-EP724-ARCHIVE has one gate row (§11.12). The §11.5 heading names it but is not a second registration. |
| 15 | Split kept: GATE-INF-SYN and GATE-YC-SYN-01. |

### D10b App. H.2.3 "Conflicts to fix"

| Row | Fix applied |
|---|---|
| 2, 3 | D4 L2 and L3 retyped (see D10a row 1). |
| 4, 5 | D4 HOLD-01/02 and PROSP-01 retyped. |
| 6 | GATE-YC-NEI is "Parity for proxy admission; holdout validation for the county transfer". |
| 7 | `YardCheckReport`. The Touchstone deviation is stated in §21.4 "Yard Check reports". |
| 8 | Levels renamed F0–F3. F1 is "Linear balance fit". |
| 10 | D3 §12.7 uses parity wording. The spine §9 M0 wording "reconciled to R-1 702/700" is the operator's file (§3). |
| 17 | D3 §11.2: Form 55 support is MF-6 (system × month only). |
| 24 | D4 PROSP-01 and the MF-11 paragraph (see D10a row 11). |
| 27 | D3 §11.7: the real-time control row is split. Movement authority is a legal floor (MF-13). Other real-time roles are OD-10 owner defaults (MF-14). |
| 31 | D3 §13.9 uses `frr-flow`. |
| 45 | D4 §21.3: an `IdentifiabilityVerdict` comment points to, and summarizes, the §7.3 crosswalk owned by D2. |
| Near-conflict D4:906 | D4 §21.4 baseline paragraph: a length-proportional baseline only at system support or with a verified spatial marginal (MF-6). |

### ID-48 MOR items assigned to my sections

- **R001 → §12.** Crossing and yard linkage counts, plus the frozen-reader admission rule (C076). Added in:
  - D3 §12.5 `LinkageDenominators`, and `ProjectionReceipt.linkage`;
  - D3 §12.6 A4 step 5 (separate denominators) and the A5 linkage DESIGN bullet;
  - new **PO-NET-18 Linkage denominators**;
  - GATE-NET-PARTY (separate denominators) and GATE-NET-PT;
  - the frozen-reader admission in D3 §11.4 step 5 and **PO-SRC-11**.
- **R008 / MF-15 → §11, plus the §31 registry.** The typed refusal basis is in:
  - D3 §11.3 `RefusalBasis` and `RefusalRecord`;
  - D3 §11.7 typed reason column;
  - **PO-SRC-12**;
  - Appendix J.8 (typed bases; X-VULN-RANK is a `ProjectPolicy` decided at export).
  - The numeric codes and the shared schema stay with §31 Cab (ID-42).

### MF and ID violations fixed without a reviewer request

- **D4 §14.3 Traffic row:** "reconcile on their native supports" now reads "balance … (ledger bookkeeping, ID-40 case b)".
- **D4 Shortline-1 Treasury row:** cash reconciliation annotated as ID-40 case b.
- **D4 §21.2:** "scope reconciliation with R-1" now reads "scope parity" (ID-40), with MF-6 added.
- **D4 §14.3:** `DrawAddress` retired (ID-46).
- **D4 §14.9:** KILL-GEN-2 restored (ID-26).
- **D3 App. J:** SRC-US-011 relabelled (ID-40).
- **D3 App. J:** "none stated → Private(Internal)" fixed in the licence key, SRC-US-058 and SRC-CA-010 (LIC-1, quarantine until terms are documented).

## 3. Proposed changes to binding decisions

**None.** I reversed no binding decision. Two points the operator may want to confirm:

1. **B-2's operative-prescription wording.** D3 §12.2 and §12.5 now allow a `ReciprocalSwitching` right from an operative prescribed instrument (a §11102(c) order, the operative Part 1144). This is consistent with ID-27 and ID-5, which say Part 1144 is in force, EP 788 is a proposed repeal and Part 1145 is vacated. I log it because round-0 drafter note o had limited the variant to contractual or historical instruments.
2. **PLAN_SPINE §9 M0 still says "Roadbed rights graph reconciled to R-1 702/700".** Under ID-40 and MF-1 this should read "R-1 702/700 mileage parity". The spine is not my file. H.2.3 row 10 already records it.

## 4. Notes for other integrators and owners (not edited by me)

- **D10a §40.3.4:** GATE-GEN-COVERAGE uses **nominal 90%** intervals (§14.6). §21's nominal-80% GATE-YC-SYN-01 diagnostic is separate (B-14).
- **D10a App. B.5:**
  - **Registration needed.** These new re-keyed test IDs are absent from D10a: T-NET-1, T-NET-3, T-YC-2, T-YC-3, T-YC-4, T-YC-5, T-YC-6, T-YC-7, T-YC-8 and T-YC-10.
  - **Collision.** D10a's GATE-INF-RULES / B.5 row maps the rules test to T-NET-10. B4's T-010 is T-YC-10, which D3 now uses. T-NET-10 is B1's T-010, the NARN/RFN census.
- **New IDs to register (D3):**
  - obligations: PO-SRC-10, -11, -12 and PO-NET-17, -18;
  - sources: SRC-CA-019, SRC-MX-009, SRC-MX-010;
  - types: `Interpretation`, `AdmissionReceipt`, `RefusalBasis`, `RefusalRecord`, `LinkVersionRef`, `ObsWitness`, `LagAssurance`, `GroupRollup`, `HandoffStatus`, `LinkageDenominators`, `TopologyLineage`, `ScopedAdmissionRef`, `EnsembleStatus`, `SamplingReceipt` and `IdentCertRef`.
- **New IDs to register (D4):**
  - KILL-GEN-2 (was B5 KILL-MIRROR-1);
  - `YardCheckRow` and `YardCheckEvidence`;
  - fit levels F0–F3.
- **D1 BET-6:** sync cross-family ranking as a robustness diagnostic, with CF-04 eligibility explicit (B-15).
- **D1 App. A:** paso/arrastre and deadhead (F-14), owned by I1. Note that s.127(2) of the Canada Transportation Act carries the "within a radius of 30 km" eligibility; s.127(3) repeats the radius in the transfer rule.
- **D9 §35:** register `frr-flow` (ID-36) with no runtime edge.
- **D10b §43.5:** the forward observation renderer is owned by §14. §21 owns the inverse `ObservationModel`. Keep the two dependencies distinct.
- **§31 Cab:** owns the refusal-code numbers and the shared `RefusalRecord` registry (ID-42). RC-213 now refuses a flagged *use*, not a whole row.
- **§37:** applies the OD-06 publication self-limit at export, separately from source refusal (MF-15).
- **D2 §10.5, §17 and BD-0190:** align with D-13's receipt and thresholds (owned elsewhere).
- **F-11 courtesy:** the GB-INF-1 note was applied in D3 (equal-pair correlation caveat and the serial n_eff formula), because the card is mine.

## 5. Verification record and unverified items

### Verified on 2026-11-27, used in the text

- **FRA Form 71 instructions** (Crossing Inventory Guide, read through the Wayback copy because FRA returns 403; GCIS Electronic Submission Instructions v3.2.0):
  - Item II.2 is the year counts were "collected or last verified".
  - II.3.A is the highest maximum timetable speed for any movement.
  - II.3.B is a separate typical range.
  - The valid range is 1–150 mph. 0 is allowed only with "No Train Traffic".
- **NARN dictionary:** RROWNER1 definition; TRKRGHTS fields carry no type, date or instrument.
- **EP 787** (FR 2026-09189):
  - effective 2026-06-07, initial reporting 2026-07-08, weekly;
  - OETA is a system share of manifest shipments delivered within 24 h of the OETA;
  - ISP is reported by operating division and system.
- **STB Rail Service Data page:**
  - the consolidated spreadsheet is discontinued after 2026-12-31;
  - the CSXT 2026-10-27 outage left 10-27 to 10-29 missing for EP 724/787, with a restatement promised.
- **FRA datasets:** `7wn6-i5b9` title and form F 6180.57; the F 6180.55a continuation sheet.
- **49 CFR** (govinfo 2025-10-01 edition):
  - §213.9(a) classes and speeds, plus Excepted;
  - §213.4;
  - §213.9(b);
  - §236.0(c)(2) (on and after 2012-01-17) and (d)(2) (on and after 2015-12-31).
- **Esri REST:** returnIdsOnly with object-ID chunking; resultRecordCount ≤ maxRecordCount; historicMoment only on archive-enabled layers.
- **Mexico law:**
  - LRSF art. 2 fr. II and III, arts. 35, 36 and 40;
  - DOF 2025-07-16 amendments; latest reform 2025-11-14 (art. 5 only);
  - Reglamento art. 106 (2016).
- **NOM-003-ARTF-2023:** DOF 2024-05-24, in force 2024-11-20, scope §1.2.
- **Canada:**
  - CTA s.127(2) radius, s.127(4) deeming and s.129 (Act current to 2026-11-12);
  - the s.127(2.1) 160 km pilot, from the archived point-in-time text;
  - TC Rules Respecting Track Safety (2022 version, in effect 2023-05-31), Class 5 at 80/95 mph.
- **SNIF:** editions 2018 and 2020–2025; the 2025 definitions of *velocidad media de recorrido* and *tiempo de espera en estaciones*.
- **RFN dataset:** CC BY 4.0; updated 2026-11-05; 2025 SHP layers.
- **Local:** B4 EV-018; D5 §15.13 Timetable; D1 BET-7 falsifier; B5 KILL-MIRROR-1 30% rule; D10a §39.2 `ClaimType`; D2 §7.3 crosswalk, §10.2 and GATE-EPI-6.

### Not verified or corrected (labelled accordingly or rejected)

- **CTA "straight-line distance"** (B-2, F-14). Not adopted. The Act's text says "within a radius of 30 km". The CTA guidance pages failed with a certificate error. Recorded as unverified in SRC-CA-014.
- **Reviewer's NOM-003 link** (DOF code 5727455). It is the comment-response notice, not the standard. Corrected to code 5728410.
- **Reviewer's `ordenjuridico.gob.mx` LRSF link.** Did not load. The Cámara de Diputados PDF was used instead.
- **"An actual missed reporting period"** (F-4). Partly wrong: it is a three-day partial CSXT week. Corrected in the text.
- **Reviewer's FRA instructions URL** (the `files/2025-08/` copy). Not used. I cited the `safetydata.fra.dot.gov` GCIS v3.2.0 path that I read.
- **R-1 Schedule 700 ownership-class split.** Remains a HYPOTHESIS, checked at GATE-NET-RIGHTS.
- **Runtime estimates.** A-NET-5 (about 142 core-seconds), GB-NET-2 (166 core-seconds) and the 13 MB realization size remain HYPOTHESIS or planning estimates until measured (ID-44, T-KERN-1).
- **The illustrative n_eff formula** in D4 §21.4 is the standard sample-mean variance inflation for one stationary series. It is labelled illustrative, and the registered dependence contract governs (GATE-EPI-6).
- **RFN file-level contents.** Listing verified only. The zip host returns 403, so file-level qualification is still required (SRC-MX-001).

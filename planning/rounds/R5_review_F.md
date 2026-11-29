# Review round 5, slice F: Part V (substrate), Part VI (verification, gate register, risks, open questions), Part VII (milestones, work packages, seed beads) and Appendices A–K

| # | Title | Kind | Impact | Plan lines affected |
|---|---|---|---|---|
| 1 | Prove Week-0 archive completeness and restore | correctness | high | 17445–17446, 17986–17988 |
| 2 | File the shadow cutoff independently of M3 exit | consistency | high | 16851, 17604, 17620, 17738, 17744, 17811, 18258, 18270, 18284–18286 |
| 3 | File M2 public-product evidence before testing admission | architecture | high | 16819, 16836, 17540, 17724, 18201–18205, 18221; companion at 12252 |
| 4 | Bind reconciliation receipts to the admitted partner scope | correctness | high | 16588, 16612–16613, 16624–16633 |
| 5 | Make the week-one harness gate executable | test | high | 16426–16439, 16498, 16705, 17463, 17471–17472, 17687, 17694, 17990, 18025 |
| 6 | Give each two-book fault its correct recovery oracle | test | high | 16358, 18207 |
| 7 | Freeze the runtime budget before asking a bead to meet it | consistency | medium | 15580, 18148, 18151 |
| 8 | Bind socket admission to credentials the OS can verify | architecture | medium | 16084–16090, 16106–16108, 16122 |
| 9 | Correct EP 787 and traffic-density support in the appendices | domain | medium | 18438, 19435, 19556, 19656 |
| 10 | Make Appendix E use the registered selection-family ledger | consistency | medium | 19068–19071, 19083 |

I read the assigned range and used the owner sections to check the handoffs. The patches preserve the binding rulings and leave the listed round-4 carryover to its assigned owners. Line numbers refer to the assembled round-4 plan. The diff headers identify the drafts to edit. Revision 3 includes a one-row companion change for the §26 owner.

I checked the proposed dependency changes together in a read-only graph pass. The resulting graph has 292 beads, 616 bead blocker edges and 201 blocking work-package edges, plus the existing advisory edge. It is acyclic, retains the existing root and terminals, and has no cross-package ancestry violations or unrepresented blocking work-package edges. Regenerate §44.3 and the current graph facts and checker results when integrating. This check covered dependency structure. The proposed runner and admission fixtures remain implementation work.

## 1. Prove Week-0 archive completeness and restore

§11.5 requires the separate EP 787 weekly OETA and ISP files, their rule and carrier methodologies, and a verified restore from a second authorized copy. The milestone’s enumerated deliverables omit SRC-US-054. The seed graph then schedules EP 724 workbooks, the portal, mirrors and lower-urgency sources. BD-0010 can rehash every file it was given and turn green even when an entire source is missing, or when the only readable copy is the primary. BD-0011 has to judge the owner predicate from that narrower evidence.

Use the frozen inventory as the verification denominator. An entry per expected target also covers revisions and reported gaps. For each captured target, verify both the primary bytes and a restore from the secondary copy against the independently retained manifest. Keep `Lost` as a filed, visible disposition and apply §11’s existing failure path. The archive still starts on day one, and EP 787 remains outside the EP 724 comparison cohort. The STB publishes the collections separately and identifies the impending end of the consolidated EP 724 workbook. [STB Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/)

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ §43.4 Week 0 @@
-  - The §11.5 archive targets (D3:331–336): every EP 724 workbook listed on the STB page (SRC-US-041), every EP 724-derived portal series after the OPEN-SRC-1 probe (SRC-US-042), the ten AgTransport rail mirrors (SRC-US-043…052), and the same-week lower-urgency snapshots (Form 55 six-year view, current NARN service, Form 71 current and history).
-  - A minimal manifest per file (sha256, retrieval time, listed title). If the schema has not frozen, fields are added at GATE-SRC-FREEZE and bytes are never altered (D3:328).
+  - Every §11.5 archive target: EP 724 workbooks, dated listing, migration notice and metric definitions (SRC-US-041); the separate EP 787 weekly OETA and ISP files, final rule and carrier methodologies (SRC-US-054); the EP 724-derived portal series after OPEN-SRC-1 (SRC-US-042); SRC-US-043…052; and the same-week Form 55, NARN and Form 71 snapshots.
+  - Per captured target, retain a manifest entry with sha256, retrieval time and listed title, plus a verified restore from the second authorized copy against the independently retained manifest. Attach the later schema interpretation at GATE-SRC-FREEZE to the immutable acquisition and bytes (§11.5).
@@ §45.3 Week-0 archive beads @@
-| BD-0008 | Archive every SRC-US-041 EP 724 workbook | WP-02 | task | P0 | 0007 | Every listed workbook has bytes and a manifest row, or a `Lost` row, before 2026-12-31 |
+| BD-0008 | Archive the STB EP 724 and EP 787 files and documentation in §11.5 | WP-02 | task | P0 | 0007 | Each inventoried SRC-US-041 and SRC-US-054 target has bytes and a manifest row, or a `Lost` row, before 2026-12-31. Preserve the independent EP 787 series and methodology revisions |
 | BD-0009 | Archive the portal series (after the OPEN-SRC-1 probe), AgTransport SRC-US-043…052, Form 55 six-year view, NARN service, Form 71 | WP-02 | task | P0 | 0007 | Every target has a manifest row or a `Lost` row |
-| BD-0010 | e2e: `e2e/week0_archive_verify.sh` | WP-02 | test | P0 | 0008, 0009 | Proves PO-SRC-4 (Week-0 archive part; BD-0029 proves the registry part). Re-hashes every file, logs one line per file (path, expected and actual sha256, status), prints the summary, exits non-zero on any mismatch |
+| BD-0010 | e2e: `e2e/week0_archive_verify.sh` | WP-02 | test | P0 | 0008, 0009 | Proves PO-SRC-4 (Week-0 archive part; BD-0029 proves the registry part). Join the frozen inventory to all dispositions. For each capture, hash the primary and independently restore and hash the second authorized copy against the retained manifest. Log one line per target with expected and actual hashes and status, or the complete `Lost` disposition; summarize the inventory denominator and exit non-zero on any failed completeness or restore predicate. A missing target and an unreadable second copy each fail with the primary hashes intact |
```

## 2. File the shadow cutoff independently of M3 exit

KILL-AUTH-SHADOW has a fixed cutoff under ID-49. The §29.16 owner requires operating data, a signed agreement and a named data steward. The §43.11 summary mentions only operating data, and the seed plan files the check in BD-0242, which also waits on the actual company campaign and other M3 work. Rule 13 checks the earliest registered availability of each predecessor. An undated predecessor can be eligible in the same milestone window and still finish after the cutoff. If the campaign slips into June, the May decision still needs a timely record.

Follow the pattern already used for the month-9 partner disposition and the month-12 MXN cutoff. The new bead files against the evidence eligible by May 31 and receives only the gate-ledger dependency. BD-0242 cites that record and may separately cite later evidence. The actual campaign remains required for its M3 purpose. The dated record sits on the main ladder and can be filed when M-P never opens. A late agreement fixture makes the cutoff distinction observable.

```diff
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ §40.3 timed dispositions @@
-| KILL-AUTH-SHADOW (was B3 KILL-SHADOW) — **date fixed by integrator; DESIGN default kept by ID-49, §29 confirms** | §29 | **M3 exit (month 18, 2028-05-31)**; early signal: the GATE-YC-PARTNER month-9 disposition | — | INT | owner row |
+| KILL-AUTH-SHADOW (was B3 KILL-SHADOW) — **date fixed by integrator; DESIGN default kept by ID-49, §29 confirms** | §29 | **File by 2028-05-31 (month 18)**; early signal: the GATE-YC-PARTNER month-9 disposition | BD-0292 | INT | §29.16 owner predicate; BD-0242 cites the dated disposition at M3 exit |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ §43.10 M5 dependencies @@
-- **Dependencies.** M4 exit for the main ladder. WP-60 requires M-P. OD-02's R3 default governs until the owner changes it. KILL-AUTH-SHADOW is recorded separately if it has fired (BD-0242, 2028-05-31). KILL-FA-2 preserves the analytical MXN close while certification is unavailable. Round 0 read "without a partner, M5 exits on GATE-FA-3 alone"; GATE-FA-3 now waits on a sibling (FD-FA-RAIL-1), so it is conditional too.
+- **Dependencies.** M4 exit for the main ladder. WP-60 requires M-P. OD-02's R3 default governs until the owner changes it. Cite the original KILL-AUTH-SHADOW disposition (BD-0292, 2028-05-31) and date any later evidence separately. KILL-FA-2 preserves the analytical MXN close while certification is unavailable. Round 0 read "without a partner, M5 exits on GATE-FA-3 alone"; GATE-FA-3 now waits on a sibling (FD-FA-RAIL-1), so it is conditional too.
@@ §43.11 partner cutoff @@
-- **Kill.** KILL-AUTH-SHADOW (date a DESIGN default under ID-49; §29 confirms it): if no design partner with operating data exists by **2028-05-31 (end of month 18, M3 exit)**, R2+ real-mode code stops at interface stubs and sandbox tests, and effort moves to R1 public replay and the gym (D8:1451).
+- **Kill.** BD-0292 files KILL-AUTH-SHADOW by **2028-05-31 (end of month 18, ID-49)** using §29.16's operating-data, signed-agreement and named-steward predicate at that cutoff. On its trigger, R2+ real-mode code stops at interface stubs and sandbox tests, and effort moves to R1 public replay and the gym (D8:1451). The M3 exit review cites this record, even if the review occurs later.
@@ §44.2 WP-54 and WP-60 @@
-| WP-54 | M3 exit review | File the M3 gate records and the program-gate record; report the independent Rail Mill claim checkpoint (WP-53) as its own disposition | — | M3 | WP-47…WP-52 | M3 exit (§43.8) | S |
+| WP-54 | M3 exit review | File the month-18 shadow cutoff independently (BD-0292); at exit, file M3 and program-gate records and report WP-53's independent Rail Mill disposition | — | M3 | WP-47…WP-52 (exit review only) | Dated KILL-AUTH-SHADOW; M3 exit (§43.8) | S |
@@
-| WP-60 | Partner shadow and recommend (M-P branch terminal) | R2 shadow, then R3 drafts to named reviewers; identification pilot | (extends `frr-authz`, `frr-release`) | M4–M5 | WP-51, WP-54, WP-59 | GATE-AUTH-4 for admitted partner evidence; the timed KILL-AUTH-SHADOW record is owned by BD-0242 | L |
+| WP-60 | Partner shadow and recommend (M-P branch terminal) | R2 shadow, then R3 drafts to named reviewers; identification pilot | (extends `frr-authz`, `frr-release`) | M4–M5 | WP-51, WP-54, WP-59 | GATE-AUTH-4 for admitted partner evidence; cite BD-0292's dated KILL-AUTH-SHADOW record | L |
@@ §44.4 rule 13, after the rule table @@
+For the calendar decisions with an owner-defined missing-evidence or kill branch, readiness of evidence at the cutoff is an input to the disposition. An undated delivery or exit bead cannot block filing that disposition, even within the same milestone window. Plant BD-0292 waiting on BD-0276 and require the dated-filer check to reject that dependency.
@@ §45.6 M3 and M-P beads @@
-| BD-0242 | gate: M3 exit review and GATE-PROGRAM-M3 | WP-54 | gate | P0 | 0229, 0232, 0233, 0236, 0238, 0276 | Evaluate §43.8 from the actual program-gate arms. The per-BET record includes KILL-AGENT-LLMOPS, KILL-ECON-3 and the dated KILL-AUTH-SHADOW check (2028-05-31, ID-49); BD-0241 status is recorded. A planted green readiness record and a promoted gain fixture without a company receipt leave arm (c) unmet (R4 review F item 1; was "§43.8 evaluated", with BD-0227 as a direct dependency, now reached through BD-0276) |
+| BD-0242 | gate: M3 exit review and GATE-PROGRAM-M3 | WP-54 | gate | P0 | 0229, 0232, 0233, 0236, 0238, 0276, 0292 | Evaluate §43.8 from the actual program-gate arms. The per-BET record includes KILL-AGENT-LLMOPS, KILL-ECON-3, BD-0292's dated KILL-AUTH-SHADOW disposition and BD-0241's status. A planted green readiness record and a promoted gain fixture without a company receipt leave arm (c) unmet (R4 review F item 1) |
@@
-| BD-0254 | gate: GATE-AUTH-4 for the admitted partner evidence | WP-60 | gate | P2 | 0253 | The scoped receipt states pass or fail against GATE-AUTH-4's owner row; the timed KILL-AUTH-SHADOW disposition (2028-05-31) is owned by BD-0242 |
+| BD-0254 | gate: GATE-AUTH-4 for the admitted partner evidence | WP-60 | gate | P2 | 0253 | The scoped receipt states pass or fail against GATE-AUTH-4's owner row; cite the original KILL-AUTH-SHADOW disposition from BD-0292 |
@@ §45.6 end of the outline table @@
 | BD-0287 | Canadian ss.7.6–7.10 duty-extension rows and their guard and verifier branches | WP-50 | task | P1 | 0092, 0093, 0224 | Implements §20.4's r4 DESIGN through WP-20's pinned-rule-data interface: each extension checks activity, clause and evidence in both `plan::deadline` and `verify`; a waiting or deadhead extension gives no additional operating margin; the rest start uses the release or accommodation facts and the 08:00 boundary under the pinned interpretation and civil clock; gross duty and the cumulative contribution are kept independently of the rest adjustment. Runs §20.4's extension fixture, where exactly 4 h does not trigger s.7.7 and a generic 16 h cap must fail. BD-0233 files GATE-CREW-4 from it (r4; CO4-I3-3) |
+| BD-0292 | gate: month-18 KILL-AUTH-SHADOW cutoff | WP-54 | gate | P0 | 0005 | File by 2028-05-31. Evaluate §29.16 on eligible evidence available at the cutoff, cite its authorized scope and record whether the kill fired, which prerequisite was missing where applicable, and the named fallback on fire. Run the no-partner case and a case where the agreement first becomes eligible after cutoff; later evidence receives a separate dated record. BD-0242 cites the original disposition |
```

Update the addition-history caption at line 18286 to include BD-0292 after assigning its final seed ID.

## 3. File M2 public-product evidence before testing admission

The WP-40 sequence runs `m2_public_products.sh`, then files the receipts needed to admit its outputs. In that order a production-path test can exercise the fallback, or it can be given an artificial admission state and miss the actual receipt wiring. The plan also registers GATE-ECON-10 without a filer, although GATE-ECON-6 explicitly depends on it. A similar dating conflict affects GATE-REG-1. §26.14 says “Before M2,” while the complete gate runner depends on the M2 implementation. BD-0089 only proves that the audit skeleton catches a planted status.

Keep the earlier skeleton and run the full audit before the first affected M2 regulatory output, using the same register revision the output cites. This explicitly changes the timing in one §26 design row. WP-40 then has a build, a receipt-producing step and a production-path consumer of those receipts. Run an authorized decision study where evidence is available and use the owner-defined disposition where it is missing. A missing decision study still leaves an admitted evidence pack useful to a short-line agent. The e2e control should demonstrate that a Canadian rule scope held by its own receipt cannot poison a clean Mexican instrument pack, and that removing a prospecting lift receipt leaves the evidence and next action usable.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §26.14 GATE-REG-1, companion change @@
-| GATE-REG-1 (was B5 GATE-REG-01; pass condition defined in round 3, review D item 8) | T-ECON-11 files one disposition per enrolled row; every released current-use predicate satisfies G-REG-1; and both mutants are caught (the planted stale status is flagged, and unchanged text with an unresolved stay suspends current use). The receipt reports the blocked scopes and the stale-rate denominator for KILL-REG-1. **Pass:** Rule Book versions are admitted. **Fail:** no regulatory output that cites a blocked scope; independently admitted rows and evidence packs stay releasable at their declared scope (MF-10, G-ECON-9; r4 scoped the held register text "No regulatory output" to the receipt's blocked scopes) | Before M2 |
+| GATE-REG-1 (was B5 GATE-REG-01; pass condition defined in round 3, review D item 8) | T-ECON-11 files one disposition per enrolled row; every released current-use predicate satisfies G-REG-1; and both mutants are caught (the planted stale status is flagged, and unchanged text with an unresolved stay suspends current use). The receipt reports the blocked scopes and the stale-rate denominator for KILL-REG-1. **Pass:** Rule Book versions are admitted. **Fail:** no regulatory output that cites a blocked scope; independently admitted rows and evidence packs stay releasable at their declared scope (MF-10, G-ECON-9; r4 scoped the held register text "No regulatory output" to the receipt's blocked scopes) | Before first affected M2 regulatory output, on its cited register revision |
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ §40.3 economic and regulatory gate index @@
-| GATE-ECON-10 (added by integrator; MF-10) | §22 | Before any prospecting lift claim (M2) | — | HOLD | owner row |
+| GATE-ECON-10 (added by integrator; MF-10) | §22 | Before GATE-ECON-6 scoring and any prospecting lift claim (M2) | BD-0208 | HOLD | §22.15 owner row; BD-0204 supplies the frozen cohort and label audit |
@@
-| GATE-REG-1 (was B5 GATE-REG-01) | §26 | Before M2 (filed in WP-40 by BD-0208; input: the BD-0089 register audit) | BD-0208 | INT | owner row (§26.14; adopted r4 with the fail scoped to regulatory output that cites a blocked scope, so independently admitted rows stay releasable (MF-10); the owner text governs, CO3-12) |
+| GATE-REG-1 (was B5 GATE-REG-01) | §26 | Before first affected M2 regulatory output, on its cited register revision | BD-0208 | INT | §26.14 owner row; BD-0206 runs T-ECON-11 using the BD-0089 audit skeleton |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ §43.7 M2 exit gates @@
-  - Commercial and capital: GATE-ECON-1, -5, -6, -8, -9 (§22), GATE-CAP-1…3 (§25), GATE-DEC-2, GATE-DEC-3 (§24), GATE-REG-1 (before M2) and GATE-REG-2 (§26), GATE-PLAN-5 (§16), GATE-CREW-3 (§20).
+  - Commercial and capital: GATE-ECON-1, -5, -6, -8, -9 and the GATE-ECON-10 label-audit disposition (§22), GATE-CAP-1…3 (§25), GATE-DEC-2, GATE-DEC-3 (§24), GATE-REG-1 and GATE-REG-2 (§26), GATE-PLAN-5 (§16), GATE-CREW-3 (§20). File the applicable public-product dispositions before admission; show each output or its exercised §22.10 fallback through BD-0207.
@@ §44.2 WP-40 @@
-| WP-40 | Public products | Tariff and regulatory intelligence, industrial prospecting with the MF-10 label audit, TASK-BILLING-AUDIT | `frr-demand::prospect` (extends `frr-econ`, `frr-regime`) | M2 | WP-08, WP-17, WP-26, WP-28, WP-34 | File GATE-ECON-5, -6, -9 and GATE-REG-1, -2 dispositions, GATE-REG-1 and -2 before any regulatory output. Admit each output on its own material receipts under §22.10; preserve the independent evidence-pack path (CO3-14, R3 review D) | L |
+| WP-40 | Public products | Tariff and regulatory intelligence, industrial prospecting with the MF-10 label audit, TASK-BILLING-AUDIT | `frr-demand::prospect` (extends `frr-econ`, `frr-regime`) | M2 | WP-08, WP-17, WP-26, WP-28, WP-34 | File GATE-ECON-5, -6, -9, -10 and GATE-REG-1, -2 dispositions. Verify each shipped output or fallback on its own material receipts under §22.10; preserve the independent evidence-pack path (CO3-14, R3 review D) | L |
@@ §45.5 WP-40 public products @@
-| BD-0204 | Industrial prospecting with the time-cut label audit (MF-10); evidence-pack-only fallback | WP-40 | task | P0 | 0079, 0176 | No lift claim without verified transitions |
+| BD-0204 | Industrial prospecting with the time-cut label audit (MF-10); evidence-pack-only fallback | WP-40 | task | P0 | 0079, 0176 | Freeze the cohort, feature cut, facility identity basis, verified-transition minimum and decision-study conditions before review. File the eligible, verified and unresolved label counts and independently witnessed later transitions for BD-0208. Exercise a stale or unresolved apparent match that cannot count as a verified transition |
@@
-| BD-0207 | e2e: `e2e/m2_public_products.sh` (NS-3, NS-7, NS-10) | WP-40 | test | P0 | 0049, 0203, 0204 | Proves PO-EPI-8: every answer has a claim projection; logs support, vintage and role per answer |
-| BD-0208 | gate: GATE-ECON-5, -6, -9, GATE-REG-1, GATE-REG-2 | WP-40 | gate | P0 | 0205, 0206, 0207 | Each gate states pass or fail against its owner row (GATE-REG-1's fail is scoped to output that cites a blocked scope, D7 §26.14); KILL-ECON-3 inputs recorded for M3 |
+| BD-0207 | e2e: `e2e/m2_public_products.sh` (NS-3, NS-7, NS-10) | WP-40 | test | P0 | 0049, 0203, 0204, 0208 | Through the shipped actor projection, prove PO-EPI-8 and exercise §22.10 admission from the filed dispositions. Log authorized support, vintage, role and receipt or fallback per answer. A held regulatory scope refuses the affected claim and leaves an independently admitted Mexican instrument pack available. With a missing lift receipt, deliver the admitted prospect pack and next action with lift unqualified |
+| BD-0208 | gate: GATE-ECON-5, -6, -9, -10, GATE-REG-1, GATE-REG-2 | WP-40 | gate | P0 | 0204, 0205, 0206 | File the scoped owner-row dispositions from the authorized audit, fixtures and any eligible decision study before actor-path acceptance. Evaluate GATE-ECON-10 before GATE-ECON-6 scoring. Record decision evidence independently of engine and source admission; use the applicable missing-evidence disposition and fallback where a check cannot run. Record GATE-REG-1 blocked scopes and the KILL-ECON-3 inputs for M3 |
@@ §45.5 M2 exit review @@
-| BD-0224 | gate: M2 exit review | WP-46 | gate | P0 | 0176, 0190, 0193, 0198, 0202, 0208, 0212, 0215, 0218, 0221, 0223, 0266, 0274, 0275, 0288 | Every M2 gate of §43.7 filed; cite the two dated dispositions (BD-0274, BD-0275) and their original cutoffs, and BD-0288's T-YC-12 receipt with its own date. Record any later evidence with its own date (R4 review F item 2; was "the GATE-YC-PARTNER month-9 decision recorded", after its August checkpoint) |
+| BD-0224 | gate: M2 exit review | WP-46 | gate | P0 | 0176, 0190, 0193, 0198, 0202, 0207, 0212, 0215, 0218, 0221, 0223, 0266, 0274, 0275, 0288 | Every M2 gate of §43.7 filed; check BD-0207's delivered outputs or exercised owner-defined fallbacks against BD-0208's dispositions. Cite the two dated dispositions (BD-0274, BD-0275) at their original cutoffs and BD-0288's T-YC-12 receipt with its own date. Record any later evidence with its own date |
```

## 4. Bind reconciliation receipts to the admitted partner scope

§8.3’s output type is `ClaimType::Reconciliation { partner: PartnerId }`. §40.2’s input is the unit variant `CheckKind::Reconciliation`, and its scope sketch provides role and lane selectors only. The adapter is therefore asked to construct a typed partner claim from a verified receipt with no specified source for the partner field or witness of its operating-data admission. Two partners can have the same task, lane, data type and reporting support. General work on receipt subject and run-root joins does not supply this missing field.

Keep the existing `CheckKind` enum and provide the typed binding in `EvaluationScope`. Resolve its admission record under the consumer’s authority, then match its partner, compartment and agreement revision to the verified execution inputs and requested use. Use the existing harness to plant two authentic same-shape receipts with different partner scopes. This also gives the agent a determinate answer when a month-9 intent artifact or a synthetic partner-shaped fixture is the strongest available evidence.

```diff
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ §40.2 GateReceipt and scope @@
-    pub scope: EvaluationScope,         // profile, estimand, support, vintage, jurisdiction, role and lane as applicable
+    pub scope: EvaluationScope,         // applicable selectors and any admitted partner operating-data binding
@@
-pub struct EvaluationScope { pub selectors: BTreeMap<ScopeAxis, String> } // only the axes that apply
+pub struct EvaluationScope {
+    pub selectors: BTreeMap<ScopeAxis, String>, // only the axes that apply
+    pub partner_operating: Option<PartnerOperatingScope>,
+}
+pub struct PartnerOperatingScope {
+    pub partner: PartnerId,
+    pub compartment: CompartmentId,
+    pub admission: EvidenceArtifactRef, // §43.11 admission record with the agreement revision and authorized witnessed operating data
+}
 pub enum ScopeAxis { Profile, Estimand, Support, Vintage, Jurisdiction, Role, Lane }
@@ §40.2 ResolvedCheck adapter @@
-- `kind` from `kind` through the mapping above;
+- `kind` from `kind` through the mapping above. Resolve `Reconciliation { partner }` only when the verified execution manifest binds the scoped admission record and the operating inputs it authorizes. Match the partner, compartment and agreement revision to the admission and to the authorized use;
@@
-A receipt whose execution manifest cannot be verified yields no `ResolvedCheck`, and the claim stays unopened (rule 1).
+A receipt whose execution manifest cannot be verified yields no `ResolvedCheck`, and the claim stays unopened (rule 1). For reconciliation the same rule applies to a missing or mismatched operating-data binding. Resolve and project that binding in its authorized custody. BD-0050 exercises a same-selector, same-subject receipt for another partner, a wrong agreement revision and an intent-only record; each leaves reconciliation unopened. The correctly bound control resolves. Synthetic copies retain their own evidence kind.
```

## 5. Make the week-one harness gate executable

§39.9 and the owner gate require every acceptance script to fail. That rejects a valid control when its subject already exists, such as a Week-0 archive check exercised on existing captures. The opposite shortcut also satisfies the literal shape. A stub can always emit “missing,” alongside a list of planned cases. The register names no filer, and the core substrate can start from BD-0004 independently of the purported gate.

Require a runnable case per criterion. CI verifies presence using the registered subject and expects a named missing-capability result only when that subject is absent. The week-one integrity lane must go green on a known pass and reject a planted unexpected pass or unrelated failure. This minimal checker can run before the structured e2e logger and before Cab. BD-0047 files the result, and the initial core bead uses it as a blocker. Week-0 acquisition and the dependency spike keep their independent schedules.

```diff
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ §39.9 week-one acceptance @@
 **The acceptance harness, red in CI in week 1 (DESIGN; B8 §5, P02-F15).** In week 1 of M0, `frr-harness` contains:
-- an end-to-end script for every M0 and M1 acceptance criterion in §43, each failing with a named missing capability;
-- every PO from §6–§38 registered in `registries/obligations.toml` with status `pending`;
+- one runnable acceptance case per M0 and M1 criterion in §43, with a registered subject and expected outcome. A present subject runs its actual check. An absent subject produces its named missing-capability result;
+- every PO from §6–§38 registered in `registries/obligations.toml`, initially `pending` and advanced only on its required evidence;
 - the §39.5 fixtures as data with their expected outcomes;
 - the claim lint and the implemented checker, both running.
 
-Red is the expected state. A test that passes before its subject exists is a vacuous test and a harness defect (GATE-HARN-1).
-M0 exits when every M0 obligation is green; M1 obligations stay red until M1.
+The week-one acceptance run is red for the registered missing capabilities. An already present subject can earn a real pass. A pass with no subject or no executed assertion is a harness defect. M0 exit applies the M0 obligations; an M1 marker is retired when its capability is delivered.
 
-**DESIGN (expected-red markers).** The week-one acceptance lane stays visibly red only for named missing capabilities: each
-expected-red case carries a marker naming the capability. The harness integrity checks (registry load, fixture data, claim lint,
-implemented checker) have their own green requirement on every merge. When a capability lands, its exact marker is removed in the
-same change. A new failure under an old marker, an unexpected failure and a vacuous pass are all rejected (GATE-HARN-1,
-GATE-HARN-4). So per-merge CI neither requires unfinished criteria to pass nor tolerates arbitrary red.
+**DESIGN (expected-red markers).** Each marker names the absent capability and the exact expected failure. The week-one checker runs independently of Cab and §45.2's later structured runner. Its green integrity lane checks criterion coverage, registry load, fixture data, claim lint and the implemented checker. It exercises a present-subject pass and rejects a vacuous pass or a different failure under an existing marker. Remove the marker in the change that delivers its capability (GATE-HARN-1, GATE-HARN-4). BD-0048 and BD-0049 add the structured logs and runner used by the later acceptance tests.
@@ §39.12 GATE-HARN-1 owner row @@
-| GATE-HARN-1 (added by integrator; B8 §5, P02-F15) | End of week 1 of M0 | `frr-harness` holds an end-to-end script per M0 and M1 acceptance criterion, each failing with a named missing capability; every PO registered `pending`; §39.5 fixtures stored as data; claim lint and implemented checker running; zero vacuous passes | Harness inventory and CI run [INT] | M0 feature work proceeds against red tests | No feature work starts until the harness exists; the shortfall is the top bead |
+| GATE-HARN-1 (added by integrator; B8 §5, P02-F15) | End of week 1 of M0 | §39.9 criterion inventory complete; present-subject assertions execute; absent subjects return their registered missing-capability failures; PO registry, fixtures, lint and checker pass integrity checks; zero vacuous passes | BD-0047 harness inventory and CI run [INT] | Production feature work proceeds against the checked acceptance harness | Block production feature work at BD-0012 and prioritize the shortfall. Week-0 acquisition and independent workspace or dependency-spike setup continue |
@@ §40.3 GATE-HARN-1 index @@
-| GATE-HARN-1 (added by integrator; B8 §5, P02-F15) | §39 (§39.12 table) | End of week 1 of M0 | — | INT | owner row (§39.12; r3 moved) |
+| GATE-HARN-1 (added by integrator; B8 §5, P02-F15) | §39 (§39.12 table) | End of week 1 of M0 | BD-0047 | INT | owner row (§39.12) |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ §43.5 M0 Geometry Car and exit @@
-  - **Geometry Car** (`frr-harness`; WP-10): the acceptance harness, red in CI in week 1 with named missing capabilities, plus the structured e2e logging framework that every later e2e script uses.
+  - **Geometry Car** (`frr-harness`; WP-10): the week-one acceptance inventory, actual checks for present subjects, named expected-red cases for missing capabilities, and the structured e2e logging framework that later scripts use.
@@
 - **Exit gates.**
+  - Cite the GATE-HARN-1 week-one record (BD-0047); its production-work trigger is evaluated in week one.
   - GATE-SRC-FREEZE and GATE-SRC-HOLDOUT (§11; "M0 does not exit" on failure).
@@ §44.2 WP-03 and WP-10 @@
-| WP-03 | Core substrate | Units, money, ticks and clocks, CRS, typed IDs, the refusal registry and keyed draws | `frr-core` (`::time`, `::rng`, `::refusal`) | M0 | WP-01 | Fixtures and registry evidence only (GATE-DET-INPUTS closed in WP-22; GATE-CAB-3 closed in WP-31) | L |
+| WP-03 | Core substrate | Units, money, ticks and clocks, CRS, typed IDs, the refusal registry and keyed draws | `frr-core` (`::time`, `::rng`, `::refusal`) | M0 | WP-01, WP-10 (GATE-HARN-1 only) | Fixtures and registry evidence only (GATE-DET-INPUTS closed in WP-22; GATE-CAB-3 closed in WP-31) | L |
@@
-| WP-10 | Geometry Car | Acceptance harness red in CI in week 1; structured e2e logging; TA tier runner | `frr-harness` (`::tier`) | M0 (week 1) | WP-01 | Harness-red record (spine §9) | M |
+| WP-10 | Geometry Car | Week-one acceptance harness and expected-red checks; structured e2e logging; TA tier runner | `frr-harness` (`::tier`) | M0 (week 1 gate) | WP-01 | GATE-HARN-1 (BD-0047); later structured runner and potency evidence | M |
@@ §45.3 initial substrate bead @@
-| BD-0012 | `frr-core` quantities, money (`i128` minor units; USD, CAD, MXN; FX only through a named law), CRS and typed IDs | WP-03 | task | P0 | 0004 | No implicit cross-currency or cross-unit arithmetic compiles; an unsupported CRS takes its refusal. `ExactSpeed` (§32.2): equality and ±0.00001 km/h around an illustrative 15 km/h threshold, against its exact mph-side equivalent 15 × 15625/25146 = 234375/25146, which the constructor reduces to 78125/8382. 60.12345 mph compares against same- and mixed-unit controls without a narrow intermediate. Planted input rounding before the comparison, and upward rounding of an executable cap, must fail. The expected rationals are pinned independently of the production conversion (PO-DET-1, PO-DET-5 fixtures; R3 review F item 10) |
+| BD-0012 | `frr-core` quantities, money (`i128` minor units; USD, CAD, MXN; FX only through a named law), CRS and typed IDs | WP-03 | task | P0 | 0004, 0047 | Require the GATE-HARN-1 pass. No implicit cross-currency or cross-unit arithmetic compiles; an unsupported CRS takes its refusal. `ExactSpeed` (§32.2): equality and ±0.00001 km/h around an illustrative 15 km/h threshold, against its exact mph-side equivalent 15 × 15625/25146 = 234375/25146, which the constructor reduces to 78125/8382. 60.12345 mph compares against same- and mixed-unit controls without a narrow intermediate. Planted input rounding before the comparison, and upward rounding of an executable cap, must fail. The expected rationals are pinned independently of the production conversion (PO-DET-1, PO-DET-5 fixtures; R3 review F item 10) |
@@ §45.3 week-one harness bead @@
-| BD-0047 | `frr-harness` acceptance harness, red in CI with named missing capabilities | WP-10 | task | P0 | 0004 | Week-1 CI shows red with a capability list: one expected-red marker per missing capability, harness integrity checks green, and unexpected failures or vacuous passes rejected (§39.9) |
+| BD-0047 | gate: GATE-HARN-1 week-one acceptance harness | WP-10 | gate | P0 | 0004 | File the §39.12 disposition at the end of week one. Execute the §39.9 inventory and integrity controls with the minimal checker. A genuine pass for a present subject is accepted; skipped assertions and unrelated failures under a missing-capability marker are rejected |
```

## 6. Give each two-book fault its correct recovery oracle

The permanent §39.5 fixture expects every sequence to end `CompensationRequired`. §23.6 and FA-RAIL-ACC-18 require `Indeterminate` while a submission could still commit. A timeout and empty lookup can occur after FA has committed a posting and before the receipt has arrived. An implementation that follows the permanent fixture could pass that fixture by collapsing the distinction the owner requires. The fixture also treats “no certificate” as a terminal answer for a delayed receipt that can legitimately complete settlement after verification.

Assert the transitions at named checkpoints. A verified commitment with a definitively failed opposite disposition can reach the compensation path under §23.6. A potentially in-flight part stays unresolved, with its published siblings preserved. Once verified evidence resolves the slot, the pair reducer decides the resulting state. Compare recovered state against the same admitted receipt set and stable identities. Use BD-0210 for the full battery on the pinned FA bridge. BD-0211 continues to demonstrate the second-book refusal to an e2e reader.

```diff
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ §39.5 permanent fault fixtures @@
-| **Two-book half-commit** (FA-RAIL-ACC-14 for both directions; FA-RAIL-ACC-18 for the interrupted multipart side and the ambiguous outcomes) | Commit side A of an interline settlement; refuse or interrupt side B; resume by key. Repeat with B committing while A is unavailable, a kill after the FA commit before the receipt, an interrupted multipart side, a retry racing compensation and a receipt delayed past the deadline (§23.13) | The pair ends `CompensationRequired`, no certificate issues, resume restores the same state; with the pending-pair state disabled the test must fail | GATE-FA-6, GATE-FA-5 | C-B5-03; D7:661, :844 |
+| **Two-book half-commit** (FA-RAIL-ACC-14 and FA-RAIL-ACC-18) | Commit A and refuse B; commit B while A is unavailable; kill after FA commits before a receipt is read; retry through the fallback; interrupt a multipart side; race retry with compensation; deliver a delayed receipt after the deadline. Resume each case by its original manifest keys (§23.13) | Apply the §23.6 transition oracle at each cut. A verified committed side and definitively failed opposite submission take the applicable compensation path. A potentially in-flight slot remains `Indeterminate`, including after a timeout and empty lookup. Preserve each published part exactly once. Under the same admitted receipts, restart reproduces state and lineage. A late verified receipt goes through the same reducer. A settlement certificate requires `Settled`; unresolved or voided pairs cannot certify a settlement. Disable pending-pair state, treat timeout as absence or drop a published sibling; each mutant fails | GATE-FA-6, GATE-FA-5 | C-B5-03; D7:661, :844 |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ §45.5 FA bridge test bead @@
-| BD-0210 | test: trial balance to the cent, exactly-once, outbox replay, pair states, gate independence | WP-41 | test | P0 | 0209 | Proves PO-FA-1, PO-FA-2, PO-FA-3, PO-FA-4 (in full, under the pinned FA validator; FA-RAIL-ACC-15), PO-FA-5, PO-FA-6. PO-FA-1 also runs BD-0148's fuel acquisition–issue–payment fixture against FA, where a payable-on-burn mutant must fail (CO3-14 (c), R3 review D item 3), and §23.4.1's fuel partition control under the validator: the month holding the last unit gets the cent, and a per-event rounding or a double expense on retry must fail (r4; BD-0148 runs the pure part) |
+| BD-0210 | test: trial balance to the cent, exactly-once, outbox replay, pair states, gate independence | WP-41 | test | P0 | 0209 | Proves PO-FA-1, PO-FA-2, PO-FA-3, PO-FA-4 (in full, under the pinned FA validator; FA-RAIL-ACC-15), PO-FA-5, PO-FA-6. Run the full §39.5 two-book battery (FA-RAIL-ACC-14 and -18) on the pinned FA revision, recording verified parts, ambiguity, recovery and certificate eligibility at each named cut. PO-FA-1 also runs BD-0148's fuel acquisition–issue–payment fixture against FA, where a payable-on-burn mutant must fail (CO3-14 (c), R3 review D item 3), and §23.4.1's fuel partition control under the validator: the month holding the last unit gets the cent, and a per-event rounding or a double expense on retry must fail (r4; BD-0148 runs the pure part) |
```

## 7. Freeze the runtime budget before asking a bead to meet it

BD-0165 currently closes when “Interactive p99 holds under a sweep.” OPEN-RT-2 permits the numeric budget to arrive any time before BD-0168 starts. BD-0168 waits on BD-0165. A fresh implementer can pick a private provisional threshold, wait for a later step that cannot start, or reuse one favorable run to choose and prove the budget. The §33.5 workload and nearest-rank oracle already specify the measurement well.

Give BD-0165 ownership of the frozen workload and budget record. Make the wiring test about admission and retained charges under concurrency. Have the actual daemon run in BD-0168 consume the frozen digest and decide the latency predicates once. Ballast and Cab still choose the numeric interactive target with a measured T-KERN-1 workload and representative sessions. The registered 50 ms drain default, per-stratum probe rules and shared run remain in place. A missing interactive budget produces its existing `NotRun` with cause and leaves affected admission unmet.

```diff
--- a/planning/drafts/D9_partV_substrate.md
+++ b/planning/drafts/D9_partV_substrate.md
@@ §33.5 OPEN-RT-2 @@
-| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | Ballast and Cab publish the numeric interactive budget and the T-KERN-17 workload manifest, derived from T-KERN-1 (was the spine's T-001, ID-23) and representative dispatcher and agent sessions, before BD-0168 starts and before `GATE-RT-1` is claimed. The registered default is 50 ms p99 cancel-to-drain per GATE-KERN-5. An unspecified interactive threshold yields `NotRun` for its check (§40.1). A later budget change versions both gate uses. Deadline M1; blocks GATE-RT-1. |
+| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | In BD-0165, Ballast and Cab file the numeric interactive budget and frozen T-KERN-17 workload manifest from the measured T-KERN-1 reference (ID-23) and representative dispatcher and agent sessions, before the qualification run. Pin the profile, allocation, strata, probe counts and thresholds. The registered default is 50 ms p99 cancel-to-drain per GATE-KERN-5. If the interactive threshold remains open, record that in the manifest and file the interactive check as `NotRun` with cause (§40.1). A later budget change versions both gate uses and requires a new run. Deadline M1; blocks GATE-RT-1. |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ §45.4 runtime admission and measurement @@
-| BD-0165 | Sweeps admitted through the runtime budgets | WP-31 | task | P0 | 0080, 0164 | Interactive p99 holds under a sweep |
+| BD-0165 | Wire sweep admission and freeze its qualification workload and budgets | WP-31 | task | P0 | 0080, 0118, 0164 | Exercise configured admission, rejection and charged drain through the sweep path. File the OPEN-RT-2 manifest, including any unresolved interactive threshold, before the qualification run. BD-0168 measures p99 on the actual daemon against that frozen manifest |
@@
-| BD-0168 | gate: GATE-CAB-1 (T-GYM-6 ≥ 18 of 20), GATE-CAB-3, GATE-EPI-3, GATE-KERN-5 and GATE-RT-1/2, and the GATE-GYM-7 CLI projection receipt | WP-31 | gate | P0 | 0018, 0056, 0081, 0134, 0165, 0167 | Use the actual daemon build. Freeze the §33.5 T-KERN-17 manifest, strata and numeric budgets before execution (OPEN-RT-2). File the T-KERN-17 socket-to-disposition saturation receipt from one shared run (GATE-KERN-5 and GATE-RT-1), with separate interactive, drain and resource-cap measurements. A planted omission of unretired probes must turn the verdict to fail. File the restart and protocol receipts (GATE-RT-2) and the Cab receipts independently. Also file the M1 CLI projection receipt for GATE-GYM-7 against the actual daemon (the §27.6 planted cases through the CLI), which BD-0175 cites (round 3, I5 companion edit). GATE-CAB-1's receipt includes BD-0167's PO-CAB-9 session-scope battery on the actual daemon (r4; CO4-I5-2 (c)), and this bead runs T-GYM-6 for it on the M1 CLI: 20 scripted tasks with `frr robot-docs` as the only documentation, passing at ≥ 18 of 20 with no authority write or access-class breach (D1 BET falsifier; r4, §44.4 rule 10) |
+| BD-0168 | gate: GATE-CAB-1 (T-GYM-6 ≥ 18 of 20), GATE-CAB-3, GATE-EPI-3, GATE-KERN-5 and GATE-RT-1/2, and the GATE-GYM-7 CLI projection receipt | WP-31 | gate | P0 | 0018, 0056, 0081, 0134, 0165, 0167 | Use the actual daemon build and bind the receipt to BD-0165's frozen §33.5 T-KERN-17 manifest. File the socket-to-disposition saturation receipt from one shared run (GATE-KERN-5 and GATE-RT-1), with separate interactive, drain and resource-cap checks. An unresolved interactive threshold yields `NotRun` for that check. Plant an omission of unretired probes and a threshold revision after execution; the first fails potency and the second cannot earn the revised gate use. File the restart and protocol receipts (GATE-RT-2) and Cab receipts independently. File the M1 GATE-GYM-7 CLI projection receipt against the actual daemon (§27.6 planted cases), which BD-0175 cites. GATE-CAB-1 includes BD-0167's PO-CAB-9 session-scope battery and T-GYM-6 on the M1 CLI: 20 scripted tasks with `frr robot-docs` as the only documentation, passing at ≥ 18 of 20 with no authority write or access-class breach (D1 BET falsifier; §44.4 rule 10) |
```

## 8. Bind socket admission to credentials the OS can verify

The deployment sketch says `allowed_peers` is checked by `getpeereid` or `SO_PEERCRED`, then includes a `ServiceId` in the peer identity. macOS exposes the peer’s effective user and group identities through `getpeereid`. Linux exposes kernel peer credentials through `SO_PEERCRED`. The plan supplies `ServiceId` itself. If two entries share the same observable credentials, the socket check cannot distinguish those entries as different trust classes. A passing “unregistered peer” test with a different uid would miss the ambiguity. [Apple `getpeereid(3)`](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man3/getpeereid.3.html), [Linux `unix(7)`](https://man7.org/linux/man-pages/man7/unix.7.html)

Put the credential predicate and receiving endpoint in the manifest and explicitly bind the launcher grant to that endpoint, the permitted peer class and its existing scope. Use distinct observable predicates or independently verified isolation for mutually untrusted classes. The trusted one-operator profile can still distinguish agents’ logical principals through grants. This tightens the existing production boundary and adds one control to the existing deployment battery.

```diff
--- a/planning/drafts/D9_partV_substrate.md
+++ b/planning/drafts/D9_partV_substrate.md
@@ §37.4 deployment manifest @@
 pub struct ServiceBoundary {
     service: ServiceId,
     socket: SocketPolicy,
-    allowed_peers: Vec<PeerIdentity>,       // checked by getpeereid or SO_PEERCRED before any envelope is parsed
+    allowed_peers: Vec<PeerIdentity>,       // check the OS credential predicate before parsing an envelope
 }
 pub struct SocketPolicy { path: String, owner_uid: u32, mode: u16 } // development profile: directory 0700, socket 0600
-pub struct PeerIdentity { uid: u32, gid: Option<u32>, service: ServiceId }
+pub struct PeerIdentity { uid: u32, gid: Option<u32>, registered_service: ServiceId }
@@ §37.4 peer and grant enforcement @@
-- **DESIGN.** Peer identities authenticate a process boundary only. Principal and compartment come from the provisioned bootstrap grant (D8 §31.4), never from a uid, so two agents run by one user stay separate. A connection from an unregistered peer closes before any envelope is parsed.
+- **DESIGN.** Compare the OS-observed uid and any required gid to the receiving endpoint's pinned peer predicates before parsing an envelope. `registered_service` identifies the manifest entry. Mutually untrusted service classes require disjoint observable predicates or an independently admitted §31.4 isolation control for that actual boundary. Bind the provisioned bootstrap grant to the receiving service endpoint, admitted peer class, principal and compartment. Two logical agents in the trusted single-operator profile still receive separate scoped grants. A connection outside the allowed predicates closes before envelope parsing.
@@
-- **DESIGN.** `frr doctor` fails when a running binary's socket, peer set, launcher digest, authenticator or key-store reference differs from the pinned revision, or when any binary's graph holds more than one asupersync package id. PO-SEC-3 adds an unregistered-peer connection, a grant passed in argv and a token under a retired key id; each must be refused.
+- **DESIGN.** `frr doctor` fails when a running binary's socket, peer set, launcher digest, authenticator or key-store reference differs from the pinned revision, when mutually untrusted manifest entries have overlapping credential predicates without admitted isolation proof, or when any binary's graph holds more than one asupersync package id. PO-SEC-3 exercises these admission checks and the grant's endpoint binding.
@@ §37 verification, PO-SEC-3 @@
-| PO-SEC-3 | Authority cannot expand on a child region, stale token or retry. | Matrix enumeration, wrong audience, missing caveat, expiry, nonce replay, revocation and overlapping pending-cap fixtures. Mutate commit and release order. Deployment manifest (§37.4; r4): an unregistered peer, a bootstrap grant passed in argv and a token under a retired key id are each refused. |
+| PO-SEC-3 | Authority cannot expand on a child region, stale token or retry. | Matrix enumeration, wrong audience, missing caveat, expiry, nonce replay, revocation and overlapping pending-cap fixtures. Mutate commit and release order. Deployment manifest (§37.4): refuse an unregistered peer, an argv grant, a grant for a different endpoint and a token under a retired key id. Reject two mutually untrusted entries with overlapping credential predicates and no admitted isolation control; exercise the trusted single-operator control with separate principal grants. |
```

## 9. Correct EP 787 and traffic-density support in the appendices

The §17.8 owner gives the codified EP 787 semantics. The glossary, research digest and data catalog use “within 24 h of” or describe the week’s delivered shipments, which leaves implementers free to choose a symmetric window or a completed-only cohort. The OETA deadline is one-sided, and the denominator is eligible domestic manifest shipments that moved during the reporting week. For a synthetic check with three eligible shipments that moved, a delivery 30 hours early and one exactly 24 hours late are both on time. A third shipment still open after its deadline stays in the denominator, yielding 2/3. A cross-border shipment lies outside the cohort. For ISP, the codified customer-caused-miss treatment should be copied from §17.8 with its applicable attempt and cancellation rules. [STB EP 787 final rule, 49 CFR §§1251.1–1251.2](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm)

The same support problem appears in Appendix J’s “Segment traffic density” row. A crossing count is a point observation. A county proxy and an operator-level tonne-km marginal have different spatial supports again. The Mexican operator totals and selected O-D pairs are valuable constraints on scenarios, while the catalog identifies no direct segment observation from that source. State the support in the table that a fresh agent uses to pick inputs. This preserves each source and keeps the three-country evidence pack useful when a segment value must be projected or withheld.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ Appendix A, EP 787 @@
-| EP 787 | STB Ex Parte 787, *Updating Class I Rail Carrier Reporting Requirements*: a weekly collection in its own docket and a new 49 CFR part 1251, distinct from the EP 724 series (final rule effective 2026-06-07; initial reporting 2026-07-08). Original Estimated Time of Arrival (OETA) is the system-wide share of the week's manifest shipments delivered within 24 h after their OETA. Industry Spot and Pull (ISP) is a per-car measure of cars spotted or pulled in planned service windows against cars requested by the cut-off, reported system-wide and by carrier-defined operating division. OETA excludes unit-train, intermodal, bad-order and cross-border traffic. ISP excludes unit and intermodal trains, shipper-caused misses and cars bad-ordered after arrival at the serving yard, and counts a carrier-cancelled window as a failure. They are published aggregates and supply no shipment-level event history. Carrier methodology and vintages stay OPEN-YARD-3 (FACT: [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm), retrieved 2026-11-27; ID-32). | §11, §21 |
+| EP 787 | STB Ex Parte 787, *Updating Class I Rail Carrier Reporting Requirements*: a separate weekly Class I collection under 49 CFR part 1251 (effective 2026-06-07; initial reporting 2026-07-08). Original Estimated Time of Arrival (OETA) is the system-wide share of eligible domestic manifest shipments that moved in the week and were delivered no later than 24 h after OETA, including early deliveries. Industry Spot and Pull (ISP) measures eligible scheduled car spots and pulls completed within their windows, for the system and each carrier-defined operating division. Eligibility, cutoff, bad-order and cancellation rules, and the treatment of customer-caused misses, follow §17.8. These aggregates supply no shipment-level event history. Carrier methodology and vintages stay OPEN-YARD-3 (FACT: [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm); ID-32). | §11, §17.8, §21 |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ Appendix I, research corrections @@
-| EP 724 modernization adds OETA and spot-and-pull (DR:156) | EP 787 is a separate collection (R5:194). **FACT** (STB final rule, EP 787, Federal Register 2026-05-08; checked 2026-11-27): effective 2026-06-07, initial reporting 2026-07-08, weekly; OETA is a system-level share of manifest shipments delivered within 24 h of the original ETA; industry spot-and-pull is the share of requested spots and pulls completed in planned service windows, at system and operating-division level. The aggregates give no shipment-level event histories; OPEN-YARD-3 keeps carrier methodology and vintages | ID-32; OPEN-YARD-3; D5:1435 |
+| EP 724 modernization adds OETA and spot-and-pull (DR:156) | EP 787 is a separate weekly collection (R5:194), effective 2026-06-07 with initial reporting 2026-07-08. Use §17.8's codified reporting operators: system-level OETA over eligible shipments that moved in the week, with a one-sided 24 h deadline, and eligible scheduled car spots and pulls by division and system. The aggregates give no shipment-level histories; OPEN-YARD-3 keeps carrier methodology and vintages | ID-32; OPEN-YARD-3; §17.8 |
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ Appendix J, SRC-US-054 @@
-| SRC-US-054 | STB EP 787 service metrics | STB | [EP 787 final rule, FR 2026-09189](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm); STB Rail Service Data | PD | Effective 2026-06-07; initial reporting 2026-07-08; weekly ([V] (R1)) | Class I system OETA; operating-division and system industry spot-and-pull | Manifest OETA attainment (share of manifest shipments delivered within 24 h of the original ETA) and industry spot-and-pull performance | Mon | [V] | Separate collection, outside EP 724 overlap denominators. Pin carrier methodology, denominator, notice and revision cut (OPEN-YARD-3, ID-32). Shipment-level ETA and placement event histories require independent evidence |
+| SRC-US-054 | STB EP 787 service metrics | STB | [EP 787 final rule, FR 2026-09189](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm); STB Rail Service Data | PD | Effective 2026-06-07; initial reporting 2026-07-08; weekly ([V] (R1)) | Class I system OETA; operating-division and system industry spot-and-pull | §17.8 OETA attainment over eligible domestic manifest shipments that moved during the week, with delivery no later than OETA + 24 h; eligible scheduled car spot and pull performance | Mon | [V] | Separate collection, outside EP 724 overlap denominators. Pin carrier methodology, denominator, notice and revision cut (OPEN-YARD-3, ID-32). Shipment-level ETA and placement event histories require independent evidence |
@@ Appendix J, field-support table @@
-| Segment traffic density | partial: US-021 points, US-069 county proxy, US-013 tiers (WA), US-071 EIS; MGT **excluded** | partial: CA-004 `Trains Daily` (2023) | partial: MX-003 operator tonne-km and O-D |
+| Segment traffic density | Partial at segment support: US-013 WA tonnage tiers and localized US-071 EIS anchors where supported. US-021 is crossing-point evidence and US-069 a county proxy. MGT **excluded** | CA-004 `Trains Daily` (2023 content) is crossing-point evidence. Segment use requires a separately admitted mapping and projection | MX-003 operator tonnes and tonne-km and selected O-D pairs constrain their own aggregates. No direct segment density observation from this source |
```

## 10. Make Appendix E use the registered selection-family ledger

Appendix E.7 gives the spending formula but leaves public selection across campaigns at “register how.” Its worked example then reads “α = 0.05 per campaign.” The binding value is 0.05 under ID-49. The adopted §28.8 implementation resolves a registered selection family, checks any parent allocation and reserves the index and clusters atomically. Reading the appendix as an implementation specification could mint a fresh budget on a new campaign label or spend an index for a precommit refusal. Either change would make the formula’s guarantee refer to a different selection process than the one the evaluator actually ran.

Keep the arithmetic and the engineering-threshold example. Point their accounting back to the §28.8 owner. One sentence distinguishing a refusal after commitment from a precommit refusal saves an implementer from inferring the transaction boundary from the phrase “every request.”

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ Appendix E.7 spending rule @@
-- **Rule.** Request i gets `α_i = α/[i(i+1)]`, so `Σ_{i≤n} α_i = α·n/(n+1) < α`. The index advances on every committed request, including inconclusive and refused ones. Each request gets fresh sealed clusters, and the cluster is the unit of inference.
-  - Persist the index, level, candidate and cluster reservation atomically. A transport retry returns the same index and disposition (§33.3 item 5).
-  - Freeze the error-budget scope and the campaign-renewal rule before scoring. A successor campaign for the same claim draws from its registered budget, so the claim cannot reset its budget under a new `CampaignId`. Each request's test must be conditionally valid given the prior receipt history.
-  - For a public claim chosen across several campaigns, register how that selection is handled.
+- **Rule (§28.8 step 2).** Resolve the registered selection family and any parent allocation before committing a request. Its i-th committed request gets `α_i = α/[i(i+1)]`, so `Σ_{i≤n} α_i = α·n/(n+1) < α`. Atomically persist the index, level, candidate and fresh sealed cluster reservation. The cluster is the inference unit and the test must be conditionally valid given prior receipts.
+  - An inconclusive or refused request after commitment consumes its index. A refusal before commitment consumes no index. A transport retry returns the original index and disposition (§33.3 item 5). Successor campaigns and public selection across campaigns use §28.8's registered family and parent allocations.
@@ Appendix E.7 worked values @@
-- **(derived) Campaign α.** α₁ = 0.025 implies α = 0.05. Then 123 ≈ 2,000 × 0.05 plus 2.4 binomial standard deviations. The drafts never state α. **DESIGN (D10b; kept as a DESIGN default by ID-49): α = 0.05 per campaign**; §28 confirms it (H.2.3 row 51).
+- **Campaign α (DESIGN default, ID-49).** With the §28.8 default α = 0.05 applied through the registered selection-family ledger, α₁ = 0.025. The engineering cutoff 123 is approximately 2,000 × 0.05 plus 2.4 binomial standard deviations at level 0.05. Use the registered family level and any parent allocation for a qualification decision.
```
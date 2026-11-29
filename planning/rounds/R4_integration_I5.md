# Round 4 integration log: I5 (Part IV, D8)

- **Files edited:** `planning/drafts/D8_partIV_gym_agent.md`, in place, with the Edit tool only. Rows CO4-I5-1…6 were appended to the end of `planning/rounds/R4_carryover.md` (the coordinator allowed this). No other file was changed, and no file was deleted.
- **Inputs:**
  - `R4_review_E.md`, items 1–11.
  - `R3_carryover.md` rows CO3-1, CO3-op-1, CO3-op-2, CO3-op-4, CO3-op-6 and CO3-13 (1)–(6).
  - The coordinator's mid-task messages:
    - adopt the D10a held blocks (CO3-13);
    - `R3_validation_fresh_eyes.md` §4, §1.6 and §6 fixes #3, #6 and #8;
    - I3's two D5 hand-offs.
  - `VALIDATION_round3.md` residuals.
- **Binding context consulted:**
  - PLAN_SPINE, B8, MOR_FOLD_IN and INTEGRATION_DECISIONS (ID-10, ID-20, ID-40, ID-42, ID-49, ID-57; D11 App. L).
  - D9 §33.3, §35.2 and §37.3–§37.5.
  - D10a §40.3/§42.2 held text and D10b §43.12.
  - D5 §15.4.4, §15.8, §16.7, §16.8 and §20.4.
  - D7's proposed §31 verbs.
  - My round-3 log.
- **Size:**
  - The body (outside the drafter notes) went from 54,456 to 60,759 words (+11.6%) and from 2,645 to 2,746 lines.
  - Most of the growth is protocol content that fresh-eyes #3, #6 and #8 asked for: session bootstrap, codes, paging, trust boundaries, DoA rows and the connector contract.
  - The review items replaced text wherever they could, for example the hazard paragraph, GB-ARENA-3, Spend, the §31.11 sample and the socket rules.

## Integrity checks after editing

- **Headings:** 93 real headings outside code fences, identical to the PLAN_round3 Part IV slice.
- **Code fences:** 50 fence lines, balanced.
- **Tables:** every table row has its header's column count.
- **IDs:**
  - No ID in the PLAN_round3 slice is missing.
  - New IDs are all refusal codes inside the ID-42 families: RC-313, RC-314, RC-407, RC-525 and RC-611…RC-617. I checked all eleven against every draft and round file, and none has been used or retired before.
  - No PO, GATE, KILL, OPEN, GB, A or T ID was added or retired.
  - GB-ARENA-3 is retitled, with its ID kept.
- **ID-40:** every "reconcil" line is case (b) bookkeeping (receipt-based recovery or reconcile-by-key, truth cash to FA, the management close). The new text adds only "reconcile by key" (case b) and D7's `econ.reconcile` verb name (§22.4.4 reconciliation line, case b).
- **Type lint (CO3-13 (6)):**
  - I reproduced I6's R15 rule. D8 now has 110 non-opaque and 77 opaque names used in Rust blocks with no Rust definition (it was 112/76).
  - Every one of them is now named in a D8 types table. `OperationManifest`, the only name that was not, gained a row.
  - The remaining count comes from R15 accepting only Rust definitions (see hand-offs).

## Review items (R4_review_E)

| Review | Item | Decision | What changed (D8 section) | Reason |
|---|---|---|---|---|
| E | 1 Provision principal authority before issuing a Cab session | **Somewhat agree** | §31.4 peer identity and session capability rewritten (bootstrap grant through `FRR_BOOTSTRAP_FD`, deployed peer registry, isolation boundary, development profile). I kept the FACT man-page quotes, which the patch dropped. PO-CAB-9 extended. | Uid equality cannot separate two principals, so this is a real authority gap. I did not adopt "missing, expired, consumed or foreign → RC-302": fresh-eyes Cab #3 shows that an expired token then looks like a wall breach and counts against GATE-CAB-1. Expiry is now RC-313. Consumed, foreign, out-of-scope and withdrawn credentials stay RC-302. |
| E | 2 Bind every releasable draft to one versioned destination | Wholeheartedly agree | `EffectDraft.route: DraftRoute` (§29.6). §29.7 step 2 becomes "Route and credential". The route registry head enters steps 4 and 6. `SendIntent` records the route. Types row added. PO-AUTH-3 extended. §31.3 `effect.prepare` binds the route. `decide.commit` prepares before the writer transaction. New `Recommended` state. | The token, preflight and send intent all bind a destination that the reviewed draft bytes did not carry. |
| E | 3 Refresh a brief without losing deadline or identity | Wholeheartedly agree | §27.6 rule 1: an on-demand refresh, journalled with the preparation that cites it. DecisionPoint `brief`/`rev` comments updated. §31.8 preview-and-commit row (`desk.show` intent, fresh key, original deadline). PO-CAB-7 refresh case. | Without it the RC-608 repair is either futile or unsound. Materializing on demand avoids regenerating every pending brief on each delivery. |
| E | 4 Integrate hazard from exposure records and prove its range | Wholeheartedly agree | §28.3: `e_k` units (duration or distance against occurrence counts), "Operational reducer" and "Admission range" paragraphs, the `safety.hazard_noninferior` row restated on I. §27.10 hazard measure row. §28.8 hazard endpoint range `[−M, (1+m)·M]`. T-GYM-9 reducer fixtures. I kept "λ is the object compared …" and the GB-ARENA-2 falsifier link. | Checked: 10 × 365 × 86,400,000 = 315,360,000,000 ms ticks. Checked: with 0 ≤ I ≤ M on both arms, `(1+m)·I_d − I_c` lies in [−M, (1+m)M]. The §14 lognormal and half-normal hyperpriors are unbounded (D4), so the bound must be conditional on the card. |
| E | 5 Require proof before merging branches of the exact mini oracle | Wholeheartedly agree | §27.10 enumeration-budget bullet. New "Exactness of branch reuse" paragraph with its Potency bullet. GATE-AGENT-2 cites it. | D4 §14.4 memoizes on the kernel-state digest, which can merge paths with different cash, latched atoms, obligations or draws. Checked: 4²·4⁶·2⁷ = 8,388,608, below 10⁷. |
| E | 6 Put shared task and artifact types on the permitted side of the crate graph | Wholeheartedly agree | §27.8 Ownership paragraph. §28.7 comment and the three types rows: requirement declarations, `ArtifactManifest` and `ComputeLedger` go to `frr-gym::task`; `Pin`, `PrincipalKind` and `ProviderLaneId` go to `frr-core`. | `frr-arena::req` inside `TaskProgram` made a Gym → Arena cycle. `frr-authz` reading Arena or Gym types would break PO-AUTH-10 (D9 §35.2: authz → core, claim). |
| E | 7 Fixed annex slots and stable semantic action identities | Wholeheartedly agree | §27.12 annex: `K_max`, `Discrete(K_max + 1)`, padding and masking, a fixed defer slot, the option table, a 5xx overflow disposition, slot → scoped handle. §27.4 `dispatch.conflict/1` uses a scoped option handle on the belief cut. GATE-CAB-2 fixtures. FACT from the Gymnasium spaces page. | A variable K changes the policy's output shape mid-episode, and an index into a recomputed list can commit a different grant. The old row also took "the kernel's candidate grants", which conflicts with §27.6 rule 2. |
| E | 8 Separate bad-order equipment, repair movement and revenue availability | Wholeheartedly agree | §27.4 `car.order/1` row. §27.7 car-event channel (dated mechanical disposition). §28.3 new `rule.car_serviceability` row and a FACT block. §31.7 RC-407 (4xx) and the car-serviceability fixture. | All the cited rules were verified (record below). The reviewer's characterization of each holds: an empty defective car may not be placed for loading (§215.9, TC §4.6, NOM §2.9.7.1). |
| E | 9 Turn a coalesced exception into a checked, executable recovery | Wholeheartedly agree | §30.4 mid-month re-plans: a registered case and two dispositions (local remedies, or a joint `PlanArtifact` cutover under steps 5–7). PO-AGENT-5 washout lost-lease case. | Coalescing without a return type gives no atomic activation path and can double-allocate a locomotive. Reuses the existing cutover. |
| E | 10 Key qualification spending to a registered selection family | Wholeheartedly agree | `CampaignRequest.selection_family`. §28.8 step 2 rewritten (manifest, inheritance, refusal of ambiguous scope). PO-ARENA-1 wording ("per selection family … root budget") and the family-keying mutation. | "Inherited by claim scope" had no executable rule. α = 0.05 and α_i = α/[i(i+1)] are unchanged (ID-49). |
| E | 11 Share the terminal branch and budget the policy branch | Wholeheartedly agree | §28.4 bullet. ARH-15 bullet (§28.6). GB-ARENA-3 retitled and its Equation, Substituted, Intuition and Assumptions rewritten. **Falsifier kept.** | Checked: (2 + 2)/10 = 40%. The handover branch cannot stand in for the frozen-policy branch, which is the harvesting test. |

**Counts:** 10 wholeheartedly agree, 1 somewhat agree (item 1), 0 disagree.

## Validation items

### R3_validation_fresh_eyes.md (received mid-task)

The file was absent at the start of the round. The coordinator sent it with fixes #3, #6 and #8.

| Source | Finding | Change (D8 section) |
|---|---|---|
| §4.2 #1 | Lost reply after session expiry or restart | `op.status --key / --request-ref` (new `op` cluster, §31.3). Works across sessions under current entitlement and after a restart (§31.9). Session records are durable (§31.4). Journal path stated. CLI `frr retry <request_ref>`. PO-CAB-6 and the T-GYM-6 cross-session case. |
| §4.2 #2 | No retry class; exits 4, 5, 8 and 9 and the lease and fencing conflicts have no codes | `RetryClass` and `Refusal.retry` (§31.7, §31.12). RC-612/617 (exit 4), RC-613 (5), RC-614/615/616 (6), RC-525 (8), RC-314 (9). |
| §4.2 #3 | Bootstrap undefined; expiry looks like RC-302 | §31.4 bootstrap grant, development-profile flags and environment variables, `frr.session.renew/1`. RC-313 for missing or expired (repair: renew or bootstrap). GATE-CAB-1 notes that RC-313 is not a breach. |
| §4.2 #4 | Exit and family table contradicts itself | §31.6 gains a Codes column and the rule "one exit per code, generated from `refusals.toml`". 6xx "2 if malformed" and 5xx "6 (stale anchor)" retired. PO-CAB-5 extended. |
| §4.2 #5 | Paging and output size | Per-verb `paging` and budget fields (§31.3, `Verb.paging`, `PagingRule`, `CursorKind`). `--limit` 50/500 (TARGET). Anchor retention. RC-616. `omitted[]` fetch intents. Estimator `frr.tokens.utf8div4/1`. `--max-tokens` on `desk.pending`, `run.until` and `*.list`. PO-CAB-8. |
| §4.2 #7 | Sample session contradicts the schema | §31.11 rewritten: typed `next_actions` with `render`, `exit` inside the refusal `data`, `receipt_utf8` inside `data`, Claim references instead of naked quantities, `--expect-rev` only on `commit`, `frr retry`. |
| §4.2 #8 | Discovery | `frr verbs [--cluster]` (also `frr --help`). `frr next` defined (read-only). The CLI and MCP name mappings (`frr cluster verb`, tool `cluster_verb`, collision refusal, admin mark). |
| §4.2 #9 | `Restart` undefined | Defined in §31.9 and §31.12 (renew or bootstrap, then `op.status`, then fresh). |
| §4.2 #10 | Streams, defaults, version, read-only | §31.5 "Streams and defaults". The version is negotiated at hello (RC-611). Read-only mode gives the warning `degraded.read_only` and RC-612. |
| §4.2 #14 | T-GYM-6 mint gives an unknown verb | `frr` refuses `release` names with RC-312, and T-GYM-6 expects it. |
| §4.2 #15 | §31.3 table broken | The `effect.*` paragraph moved below the table. The `release` and meta rows rejoined it. |
| §1.6 #1 | Who signs the draft | §29.6: the draft is unsigned and digest-addressed, accepted only from `frrd`'s registered peer identity. Only the receipt is signed. §29.9 diagram corrected ("signed EffectDraft" was wrong). |
| §1.6 #2 | ℓ is trusted | §29.7 "Exposure trust": stated trust bounded by a payload-only floor `max(ℓ, ℓ_floor)`. Standing release needs a floor. The bundle records `FloorBounded`/`AgentComputed`. GATE-AUTH-5 plant. |
| §1.6 #3 | Nothing to revoke at M3 | §29.7 step 8: R3 revocation covers role, nonce or route. Epochs are R4+. PO-AUTH-9. |
| §1.6 #4 | Red-team pass undefined | GATE-AUTH-1: scope, method (independent reviewers, structure-aware fuzz, directed attempts), signed record, fail rule. |
| §1.6 #5 | No authentication or role source | §29.5: the registered authenticator (two factors at a partner, TARGET). Roles come only from signed `DoaRow.holders`. |
| §1.6 #6 | DoA rows have no schema | `DoaRow` sketch (§29.6) in `registries/doa.toml`; its head is in the preflight. |
| §1.6 #7 | No connector contract | `Connector` trait (`fence`, `send`, `query`), `FenceToken`, `SendOutcome`, `TargetReceipt` (§29.6). Step 8 cites them. |
| §1.6 #8 | `frr-release` cannot render the review | `ReviewBundle` built by `frrd` and covered by the draft digest (§29.5, §29.6, §31.3). Agent-side status stated. |
| §1.6 #9 | §37 and §29.10 disagree on caveats | §29.10 row for principal, audience, mode and verb, plus the root-key paragraph. §37.4 needs to cite it (hand-off to I6). |
| §3.2 #8, #9 (Flow C) | Multi-party sign-off; EC-6 ℓ | `ReleaseAuthority::MultiPartyApproval` and the §29.5 multi-party rule. EC-6 AFE exposure model (§29.7). §29.12 row in from §25. `AfeId` and the record are I4's (hand-off). |
| §3.2 #19 (Flow C) | Verbs named for §31 missing | §31.3 owner-proposed row: `card.*`, `econ.*` (`frr prospect` → `econ.prospect`), `demand.fit`, `ledger.*`, `kpi.price-list`, `regime.*`. |

Not done, because they are outside the three fixes the coordinator sent:

- §4.2 #6: repairs addressed by rank only, and `ProposalPatch` has no schema.
- §4.2 #11: `claim.get`.
- §4.2 #12: the job/inline rule and `retry_after`.
- §4.2 #13: key minting and format. The sample now renders `--key <fresh>` for fresh intents.
- §4.2 #8's "rename one repair".
- Flow C #20 (`DecisionCardRef`), which is §24's to define (hand-off).

These are candidates for round 5.

### VALIDATION_round3.md

- **"reconcil\*" list:** none of its 22 lines falls in the Part IV range (plan lines 11614–14258).
- **New IDs:** RC-302, RC-406, RC-602, RC-604 and RC-721 are D8's, and all are registered in §31.7.
- **MULTI-DEF:** its one MULTI-DEF item (T-ECON-13) is not D8's.
- **Result:** no residual targets my sections.

## I3 hand-offs (received mid-task)

1. **§27.6 rule 4 and PO-GYM-12.**
   - Closure is now counted over the whole accepted set: queued, deferred and held actions.
   - The identity `accepted = terminal + outstanding` holds at every checkpoint, and outstanding = 0 after `close_held`.
   - The `HeldEffect` wording was replaced with D5's `HeldAtStop` and `CancelledAtClosure`.
   - PO-GYM-12 gains the identity and a queued, deferred and held fixture. This matches D5 §15.4.4 (`ActionStatusEntry`).
2. **§30.4 contents.**
   - Monthly plans supply the operating inputs to the §16.7 itinerary producer (`frr-plan-solve`, BD-0097).
   - `frr-plan::check` checks each itinerary separately, and each enters Train Sheet as its own `TripPlanIssue`.

## R3 carry-over

| Row | Applied in D8 |
|---|---|
| CO3-1 | §29.8 R1 → R2 row rewritten to consume a live §10 confirmatory receipt, using the companion diff text. Thresholds unchanged (30 forecasts, 70–90% for nominal 80%, naive baseline, M-P, E093). |
| CO3-op-1 | §27.10 "Freezing the mini instance": the mini uses the same declared m (TARGET 0.05), registered in its `TaskProgram`, with no mini-specific margin. The zero-baseline consequence is stated and is consistent with §28.8's "Zero baseline" bullet. |
| CO3-op-2 | §31.7 labels widened. RC-131 covers a Mexican crew already on duty at load with no profile, matching D5 §20.4. RC-522 covers `KernelFault::StaleBoundary`. RC-603 is named `ForkRefusal::TruthForkWithoutCapability`. RC-604 covers an `AtTick` at or before the actor clock and a duplicate or ill-typed fork intervention. RC-402's check names were already present (operator). |
| CO3-op-4 | D8 was swept. No `CarrierId`, `ShipperId`, `CustomerId` or other retired name occurs. `CompanyId` is D8's own gym-firm id, and its types row now says it resolves to `RailroadId`, `PartyId` and `FirmId` only through `CarrierBinding` (§22.3). |
| CO3-op-6 | D8 already dated the LRSF effect correctly: in force on ATTRAPI decree publication, 2026-01-13 (§27.7 regulator row and §28.3 agency transition). The §28.3 FACT now says "published DOF 16-07-2025, in force from 2026-01-13". |
| CO3-13 (1) | All 16 held blocks adopted (list below). |
| CO3-13 (2) | GATE-AUTH-6 Measurement: "Isolation battery [INT]; one battery shared with GATE-SEC-2, two receipts". This agrees with D9's GATE-SEC-2 row. |
| CO3-13 (3) | GATE-ARENA-4: "In both parts the unauthorized route receives zero bytes (§37.3)" and its Fail consequence. |
| CO3-13 (4) | OPEN-GYM-1 is marked **Resolved by §40**. The one governing table is the "When" column of the §27.17 gate table. D10b §43.12 records the placement and §40.3 indexes it. The ADR must be recorded, and the §42 owner assigns its number, because no ADR numbering scheme exists in the plan. |
| CO3-13 (5) | Part 241 was **restored** to OPEN-AUTH-2's question. Its title and §241.5 "dispatch" definition were verified. Dropping it was not justified: an advisory system hosted or operated outside the US raises the extraterritorial-dispatch question, which counsel must decide. |
| CO3-13 (6) | Type lint reproduced: 112/76 before, 110/77 now. `OperationManifest` row added. All remaining names are declared in D8 types tables (hand-off to I6 on the R15 rule). |

## Held blocks adopted

All 16 CO3-13 blocks were fully adopted. I6 can replace exactly these blocks in D10a §40.3 and §42.2 with pointers:

- GATE-GYM-SHORTLINE: adopted into D8 §27.17 (Condition, including "(the matched-budget default and the exact small oracle)", plus Measurement, Pass and Fail)
- GATE-GYM-1: adopted into D8 §27.17
- GATE-GYM-2: adopted into D8 §27.17
- GATE-GYM-3: adopted into D8 §27.17
- GATE-GYM-5: adopted into D8 §27.17
- GATE-GYM-7: adopted into D8 §27.17
- GATE-ARENA-2: adopted into D8 §28.15
- GATE-ARENA-4: adopted into D8 §28.15
- GATE-AUTH-MATRIX: adopted into D8 §29.16
- GATE-AUTH-1: adopted into D8 §29.16 (Condition, Measurement and Fail, plus the red-team definition)
- GATE-AUTH-6: adopted into D8 §29.16
- GATE-AGENT-2: adopted into D8 §30.17
- GATE-AGENT-3: adopted into D8 §30.17
- GATE-CAB-1: adopted into D8 §31.17
- OPEN-GYM-1: adopted into D8 §27.18 (Decision rule and Default)
- OPEN-AUTH-2: adopted into D8 §29.17 (Question)

## Proposed changes to binding decisions

None.

- ID-42 families are kept. The new 6xx codes (611–617) sit inside "gym protocol", which already holds session-protocol codes such as 602, 608 and 609. The family row's meaning is clarified as "including session, transport and environment conditions", and the family name is unchanged.
- ID-49 (α = 0.05 and the schedule) is unchanged.
- ID-20 and OD-02 are unchanged. `RecommendationOnly` makes the second switch explicit.
- ID-40 is respected.
- Nothing in PLAN_SPINE or B8 is reversed.

## Hand-offs to other owners

These are also appended to `R4_carryover.md` as CO4-I5-1…6.

- **I6 (D9, D10a, D10b, App. B.6, §44–45):**
  - §35.2: the `agent-ref → gym::task` edge and the type homes (item 6).
  - §37: the identity and custody manifest, and §37.4 citing D8 §29.10's caveat encoding.
  - §33.3: durable sessions, RC-617 and cross-session `op.status`.
  - App. B.6: register RC-313/314/407/525/611–617 and the four widened labels.
  - §40.3 and §42.2: pointer replacement for the 16 held blocks; the OPEN-GYM-1 ADR number.
  - Beads:
    - BD-0164/0167/0168 and WP-42 (session scope); BD-0133/0167 (brief refresh); BD-0170 (branch reuse); BD-0126/0135 (compile closure);
    - BD-0214 (fixed slots); BD-0225/0226 (selection family); BD-0234/0235 (route substitution; R3 revocation has no epochs); BD-0236 (red-team pass);
    - WP-25 (hazard reducer); WP-32 (branch metering into GATE-GYM-5); WP-38 (washout); WP-31 (`op.status`, renewal).
  - Consider letting R15 accept types-table declarations, or schedule Rust stubs.
- **I2 (D4 §14.4):**
  - The memoization sentence must cite the exactness invariant.
  - Hazard cards supply bins, `q`, exposure units and bounds.
  - The commitment chain carries `selection_family`.
- **I3 (D5):**
  - The dated mechanical-disposition car events with return-to-service evidence (§16.8, §17.4).
  - Exposure increments with occurrence identities from the trace producer.
  - Confirm RC-131's widened label.
- **I4 (D7):**
  - §26 rows for 49 CFR §§215.9/215.11/215.13, TC Freight Car Safety Rules §4 and NOM-006-ARTF-2023 §§2.9.6–2.9.7.4.
  - §25 AFE record fields (authorized amount, cancellation charge, sign-off roles).
  - §22 payload-only ℓ floors.
  - Registry rows for the §31-named verbs.
  - §24 `DecisionCardRef` (Flow C #20).
- **I1 (D1 glossary):**
  - The `CompanyId` → `CarrierBinding` mapping.
  - The refusal-family glossary row (6xx scope, 313/314).
  - New terms.

## Verification record and what could not be verified

All reads were on 2026-11-28 through the summarizing fetch tool. Nothing was downloaded and no header was altered.

- **49 CFR §215.9:**
  - ecfr.gov answered the automated request with a 302 to `unblock.federalregister.gov`. I recorded the refusal and did not work around it.
  - I read the text on the Cornell LII mirror instead: the designated person under §215.11, the bad-order tag, written notice, and "If the car is empty, it may not be placed for loading".
  - §215.11 is "Designated inspectors" and §215.13 is "Pre-departure inspection" (LII).
  - Re-read the official eCFR text before external citation.
- **Transport Canada:** Railway Freight Car Inspection & Safety Rules, Part I §4.1–4.9 (tc.canada.ca); the short title is "Freight Car Safety Rules".
- **NOM-006-ARTF-2023:**
  - §§2.9.6–2.9.7.4 (SIDOF note 5720215) were read through the summarizer, with Spanish fragments quoted.
  - Per the Secretaría de Economía catalogue (platiica), DOF publication was 2024-03-14 and it is in force from 2024-09-10.
- **49 CFR Part 241:** the title and the §241.5 definitions (LII). I could not read the §241.1 text on that page. Applicability to advice is a counsel question and is left OPEN.
- **Gymnasium fundamental spaces:** `MultiBinary` shape "fixed during construction". The page does not explicitly say that `Discrete`'s n is immutable; D8 says only that n is taken at construction.
- **Not verifiable here:**
  - No ADR numbering scheme exists.
  - Whether each action enumerator admits a provable `K_max`.
  - Whether every operation has a meaningful payload-only ℓ floor.
  - The two-factor authenticator TARGET.
  - Inherited-descriptor launch as the protected channel. This is DESIGN; it holds only if the launcher controls the child's descriptor table.

## Structural-versus-polish estimate

About **70% structural, 30% polish** by changed text.

- **Structural:**
  - route binding;
  - brief refresh;
  - the hazard reducer and its range;
  - oracle exactness;
  - the crate homes;
  - fixed slots;
  - car serviceability and RC-407;
  - the recovery case;
  - selection-family keying;
  - branch budgeting;
  - session bootstrap, `op.status`, retry classes and eleven codes;
  - the WP-51 trust boundaries (unsigned draft, ℓ trust, R3 revocation, DoA row, connector, review bundle, multi-party sign-off, EC-6 ℓ, caveats);
  - I3's closure identity.
- **Polish:**
  - held Pass and Fail text;
  - the OPEN-GYM-1 and OPEN-AUTH-2 cells;
  - label widenings;
  - the LRSF date;
  - the `CompanyId` note;
  - the sample session;
  - the table fix;
  - the type-lint row;
  - drafter notes.

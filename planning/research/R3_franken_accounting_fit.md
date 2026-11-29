# R3 — franken_accounting fit for railroads

> Provenance: subagent survey run 2026-11-27 during the franken_railroads planning session (study phase, before any planning skill). Verbatim hand-back kept as research evidence. Claims inside are the surveying agent's; they were spot-checked, not independently audited, unless the plan cites them with an audit ID.

  I wrote nothing to disk. Labels: **[CODE]** means I checked it in source or registries at HEAD. **[DOC]** is a claim in the README or plan. **[DK]** is my own railroad domain knowledge. **[U]** marks a fact I'm not sure of.
  
  **Revisions.** franken_accounting (FA) HEAD is **`86f817fa`** (2026-11-27, "fix(auth,fa): close 5 Doctrine-8 CLI/kernel bypasses…"), with 3,401 commits. franken_mining HEAD is `1d9159a9`. Mining pins FA at `41363acb` in `franken_mining/franken-stack.lock:35`, and FA has 1,117 commits since that pin. Mining's research note R4 read FA at `53c6e953`.
  
  ---
  
  ## 1. franken_accounting
  
  ### 1.1 Thesis
  FA is "a universal, evidence-native, double-entry accounting system of record" built on FrankenGraphDB (fgdb) plus asupersync. It rests on six bets (plan §0, lines 7–31):
  - **A1:** there are no balance rows. Every balance is a certified fold over an immutable entry stream.
  - **A2:** time is bitemporal. Each entry has an effective civil date and a recorded `CommitSeq`, and the period law is enforced at commit.
  - **A3:** every entry carries its evidence, and outsiders can verify it offline.
  - **A4:** the ledger is an REA (resource–event–agent) property graph.
  - **A5:** all arithmetic is exact. Amounts are `i128` mantissas, and every rounding, allocation or FX conversion names a registered law.
  - **A6:** agents are first-class users, and drafts and scenarios are branches.
  
  **The judgment boundary is load-bearing (§0.2, line 43).** FA is "the mechanical layer". It never picks an account, never applies a GAAP treatment and never auto-balances. Judgments such as "the five-step revenue-recognition analysis" or "whether a reserve is adequate" belong to skills and humans that act on FA.
  
  **Anti-goals (§0.3).** FA is not an ERP: no procurement, inventory, payroll or HR, though those subledgers can post into it as books. It is also not a tax engine, not a GAAP interpreter and not a SaaS.
  
  ### 1.2 Architecture and crates
  Layers are enforced by `registries/workspace_topology.toml` (plan §18.1, line 1175). There are about 1.17M lines of Rust across 31 crates [CODE].
  
  | Layer | Present crates (approx. LOC) |
  |---|---|
  | Foundation | `fa-money` (Abacus: exact money, 9.9K), `fa-time` (Almanac: calendars, 3.7K), `fa-registry` (18.7K) |
  | Model | `fa-model` (14.7K) |
  | Laws | `fa-canon` (5.1K), `fa-policy` (10.8K), `fa-intents` (2.5K) |
  | Kernel | `fa-journal` (Folio posting kernel, 202K), `fa-registers` (53.5K), `fa-escrow`, `fa-palimpsest` |
  | Evidence | `fa-docket`, `fa-notary` (30.5K) |
  | Analytics | `fa-statements` (16.8K; Concordat is the module `concordat.rs`), `fa-lantern` (48.7K), `fa-query` |
  | Governance | `fa-steward` (107 lines, a stub) |
  | Interop | `fa-formats` (ADS, SAF-T, XBRL, BAI2/CAMT/OFX/MT940, Beancount, TigerBeetle, Part 370, load files) |
  | Surface | `fa` (embedded facade, 217K), `fa-cli` (234K), `fad` (daemon), `fa-mcp` (22K), `fa-verbs`, `fa-demo` |
  | Verification | `fa-reference`, `fa-oracles`, `fa-gen`, `fa-bench`, `fa-conformance`, `fa-fuzz`, `fa-verify` (std-only, 150K) |
  
  Five crates are marked `planned = true` and do not exist: `fa-types`, `fa-claim`, `fa-sim-harness`, **`fa-concordat`**, `fa-sim` [CODE].
  
  ### 1.3 Ledger and journal model
  - **Entries (§4.2, lines 306–351).** An `Entry` is one vertex holding its legs inline, with `entry_digest` computed by BLAKE3. Its fields include class, `effective_date`, `effective_period`, `document_date`, `unit_totals`, an optional `base_totals` with FX law and residual, `idempotency_key`, origin (Intent, Rule, Migration or System), `proposal_digest`, approvals, evidence and supersession.
  - **Identity and recorded time.** `vid = H(book ‖ principal_scope ‖ idempotency_key)`, so duplicate posts become point conflicts. Recorded time is always the commit stream's `CommitSeq` and is never supplied by the user.
  - **Entry classes** (`registries/entry_classes.toml`) [CODE]: Original, Pending, Resolution, Reversal, Replacement, Reclassification, Adjusting, Closing, Allocation, Revaluation, Elimination, Migration, Revision, Restatement, PriorPeriodAdjustment.
  - **Periods.** States are `Future/Open/SoftClosed/Closed/Locked`, governed by the Appendix C admissibility matrix.
  - **Calendars** [CODE `fa-time/src/calendar.rs:35`]: `Monthly12`, 4-4-5-style `Weeks`, and 13×4-week. A book has exactly one calendar (§7.2).
  - **Coordinates.** Every read and write names `(book, branch, known_at, effective)`. Reads support `AS KNOWN AT`, `AS ORIGINALLY REPORTED`, `AS ISSUED TO` and `AS REPORTED IN <certificate>`.
  
  ### 1.4 Chart of accounts and dimensions
  - **Account types** (`registries/account_types.toml`) are flat [CODE]: Asset, Liability, Equity, Revenue, Expense, Memo, Statistical, OffBalance. The plan's richer `Equity(sub: AOCI | NCI | …)` and `Revenue(stmt: PL | OCI)` are not in the registry.
  - **Chart structure.** Accounts form a leaf/summary forest with `unit_policy`, `dimension_requirements` and `control_of`. Closing routes (`closes_to`) exist [CODE `fa-journal/src/closing.rs:58`].
  - **Chart templates.** Three are embedded in the binary: `us-gaap-smb`, `ifrs-sme` and `us-bank-call-report`.
  - **Account roles** [CODE `registries/account_roles.toml`]: `fixed_asset`, `inventory`, `intercompany*`, `investment_in_subsidiary`, `noncontrolling_interest`, `retained_earnings`, and others.
  - **Dimensions are a fixed set of 8 kinds** [CODE `fa-model/src/ids.rs:444`]: `cost_center`, `department`, `project`, `product`, `region`, `fund`, `grant`, `segment`. `legal_entity` (balancing) and `party` come on top. The plan's `Custom` kind is not implemented.
  - **Dimension values and hierarchies** are journaled data (`fa dimension add`), with valid time and required-dimension refusal FA-REF-005.
  - **`fund` has kernel closing semantics** (`closing.rs:869–928`). I found no `"grant"` special-casing in the kernel, registers or statements [CODE], so mining's "never use `grant`" warning may be over-cautious.
  
  ### 1.5 Fixed assets and depreciation
  **Only per-acquisition, straight-line, finite-life depreciation exists** [CODE `fa-model/src/asset_cost.rs:1–70`, `fa-money/src/straight_line.rs`, `fa-journal/src/asset_cost.rs`].
  - How it works: an `AssetScheduleSpec` names one acquisition leg, a first period, `useful_life_periods` (at most 1,200), salvage, expense and accumulated-depreciation accounts, and a rounding law. The kernel then derives the cumulative charge itself. Callers cannot supply cost or amount.
  - Supporting pieces: `AssetCostKind` is Depreciation or Amortization. CLI verbs are `fa schedule asset`, `depreciate`, `amortize` and an `asset_register` read [CODE `registries/verbs.toml` ~7778–7906]. Lot-based disposal exists for inventory and securities (`fa/src/disposal.rs`). The `fixed_asset` role feeds the Lantern `expense.capitalization` detector (`procedures.toml:1542`).
  - What is missing [CODE, by absence]:
    - group or composite depreciation;
    - units-of-production or usage-based methods;
    - componentization;
    - impairment;
    - retirement-to-reserve mechanics;
    - an `InstrumentKind::FixedAsset`. The enum at `rea.rs:99` is BankAccount, CreditFacility, Card, Security, Loan, Lease, Contract, CustodyWallet, Deposit.
  - Status: V37 is PARTIAL (plan line 2501).
  
  ### 1.6 Leases
  There is no ASC 842 or IFRS 16 lessee or lessor accounting: no right-of-use asset, no liability schedule, no remeasurement. I found no lessee/lessor/ROU code [CODE]. Almost every "lease" hit is FA's own *writer lease* on a book (FA-REF-018). `InstrumentKind::Lease` is only a GL-mirror instrument.
  
  ### 1.7 Multi-entity, multi-currency and consolidation
  - **One functional currency per book** (§0.4 decision 1, plan line 55). An entity with a different functional currency needs its own book. Reporting-currency amounts exist only as `Translation` outputs in a consolidation book.
  - **Multi-entity books.** `legal_entity` is a mandatory balancing dimension, and the balance law holds per `(unit, entity)`.
  - **Consolidation is single-book only** [CODE `fa/src/consolidation.rs:1–20`]. It covers entities that share the book's functional unit, uses `OWNS` edges and account roles, and computes eliminations and NCI. It now handles single-parent ownership forests with partly-owned intermediates (tiered NCI within one book). It posts nothing.
  - **Not yet built:** cross-book consolidation, translation and CTA posting, and commit-time intercompany pairing. All are open under bead `fa-76hy` (V27, line 2491).
  - **FX laws** [CODE `fx_laws.toml`]: SpotClose, PeriodEndRevaluation, PeriodAverage, TranslationCurrentRate, RemeasurementTemporal, RemeasurementIas29Hyperinflation, settlement and realized-FX variants.
  - **Translation and remeasurement are review calculations only.** `fa/src/fx_translation.rs:1–17` says they "publish nothing", and kernel admission for those classes stays gated. `fa revalue` does post.
  - **Rate documents are currency-only** [CODE `fa/src/fx.rs:49` `currency_units`].
  - **Units** [CODE `registries/units.toml`, 13 rows]: USD, EUR, GBP, JPY, CHF, CAD, AUD, KWD, BTC, ETH, SHARE, HOUR (single-sided), EACH (single-sided). **There is no MXN.** Only `fa unit list` exists; there is no `fa unit add`.
  - **Allocation laws now include `Tiered` and `ByUnitsThenValue`** [CODE `allocation_laws.toml:40,63`]. Mining's ask FD-FA-11 is therefore satisfied.
  
  ### 1.8 Revenue recognition
  There is no ASC 606 / IFRS 15 machinery [CODE, by absence]. The available tools are `Accrue`/`Defer` with scheduled reversal, `fa invoice`, receivables and payables subledgers with open items, `settles` applications, and `settlement_group` (several applications in one entry; `fa/src/settlement_group.rs:1–8`). This is by design: revenue recognition is judgment (§0.2).
  
  ### 1.9 Close orchestration
  - **Plan (§7.5, line 589):** a `CloseRun` is a DAG of `CloseTask`s, always rehearsed on a branch first.
  - **Implemented [CODE `fa/src/close_run.rs`; README 933ff]:**
    - `fa close start --tasks close-tasks.json` with `depends_on`;
    - each task is a certified `close dry-run --draft --certify` review or a period transition;
    - atomic task-plus-receipt publication, restart and resume, and idempotent retry;
    - `close status|run|step`, and `fa close year-end` with incremental reclose.
  - **Still open:** automatic task generation, a global execution-certificate gate and statement packages (`fa-4o0`). V07 is UNPROVEN (line 2471).
  - Mining's statement that the CloseRun DAG is "NOT_STARTED" is out of date.
  
  ### 1.10 Audit trail, evidence and proofs
  - **Documents and evidence.** Documents are content-addressed, with `ImportReceipt` and `Connector{name, version}` provenance. Document kinds are a **closed** list of 22 [CODE `evidence_policy.toml`]: Invoice, Bill, Receipt, Contract, BankStatement, Check, WireConfirmation, Remittance, PurchaseOrder, ReceivingReport, Rate, Confirmation, Representation, BoardMinutes, CourtOrder, Memo, Email, Spreadsheet, Image, Disclosure, Workpaper, Other.
  - **Grades and minimums.** Provenance grades are ThirdPartySigned, Connector, HumanUpload, AgentUpload and Generated. Each entry class has a registered evidence minimum.
  - **Agent posting restrictions.** If an entry cites only self-sourced evidence, an Agent may commit it only on a draft. Promotion requires a human `Reviewed` attestation.
  - **Access log.** `AccessEvent` (who read what) is recorded before a bound session reads the book.
  - **Proofs.** Signed checkpoints, inclusion/consistency/prefix/balance proofs and `.fab` bundles are all checked by the std-only `fa-verify`. Witness cosigning exists.
  - **Certificates.** Reports retain certificates, and `fa replay` reproduces them byte for byte.
  - **Approvals.** Approvals can now carry Ed25519 principal signatures (`fa principal key add`, verbs.toml:191) [CODE]. V19 (authenticated SoD) is still PARTIAL.
  
  ### 1.11 Regulatory and statutory templates
  - **The regulatory form is a closed enum** [CODE `fa-statements/src/regulatory.rs:31`]: `Ffiec031 | Ffiec041 | FrY9C`. Validity edits are versioned data in `registries/regulatory_edits/` (`FFIEC041@2026Q1.toml`, `FRY9C@2026Q1.toml`).
  - **Other outputs:** XBRL export with its own calculation linkbase, ADS, SAF-T and FDIC Part 370.
  - **Custom statements.** Journaled custom `StatementDefinition`s are available now (`fa/src/custom_statement.rs`), and the mapping must partition the leaf accounts.
  - There is nothing for STB/R-1, FERC, NAIC or any transport regime.
  
  ### 1.12 Domain packs and extension points
  **FA has no plugin or domain-pack concept** [CODE: no matches for "domain pack"; DOC R4 §3].
  
  Extension points that are journaled data, so a consumer can add them without changing FA:
  - chart accounts;
  - dimension values;
  - parties, instruments and ownership edges;
  - Canon `RuleVersion`s (activated under dual control);
  - custom `StatementDefinition`s;
  - policies.
  
  Extension points that are compiled registries, so they need an upstream change:
  - units;
  - laws;
  - dimension kinds;
  - REA event kinds (closed enum of 8 at `rea.rs:707`: Sale, Purchase, Receipt, Payment, Shipment, Return, Accrual, Depreciation);
  - document kinds;
  - party kinds (closed enum of 8 at `rea.rs:49`);
  - instrument kinds;
  - reason codes;
  - procedures;
  - regulatory forms.
  
  **Canon (the posting-rule language) is limited** [CODE `fa-canon/src/ir.rs:60–85,185`]:
  - Nodes are only `Literal | Resource | Input | Slot | Add | Sub | Scale(×num/den constant)`.
  - It has no variable×variable multiplication, no division by an input and no tables.
  - Rules produce only `Original | Adjusting`.
  
  **Upstream freeze.** FA policy (plan line 2230) proposes no new verbs, MCP tools or Lantern procedures until truth, operability and authority hold. That makes registry-row asks easier to land than new verbs.
  
  ### 1.13 Consumer contract and agent surfaces
  - **Three postures (§1 constraint 9):**
    - the embedded `fa::Book`/`AsyncBook` (`Book::create_memory` at `fa/src/book.rs:740`);
    - the `fa` CLI in robot mode;
    - `fa-mcp`, hosted by `fad`, which also owns the single-writer lease.
  - **Robot envelope (Appendix D, line 2858).** Each NDJSON line is `{"v":1,"event","book","coordinate","data","certificate","warnings","next_actions"}`. Every non-zero exit emits exactly one `error` event with `refusal_id`, `exit` and `class`.
  - **Exit codes** [CODE `exit_codes.toml`]: 0 ok · 2 usage · 3 accounting refusal · 4 environment · 5 foundation/I-O · 6 conflict · 7 safety block · 8 verification. Exit 1 is never emitted. This set is a strict superset of `fgdb`'s.
  - **Registry counts** [CODE]: 159 refusals, each carrying a `fix`; 89 CLI verbs; 304 robot events; **138 MCP tools in 34 clusters**; 38 MCP exclusions.
  - **Agent workflow.** Commands include `fa triage|next|doctor|robot-docs` and `--dry-run --plan-out` then `fa commit --plan`. Agent-profile writes are confined to drafts (FA-REF-013).
  
  ### 1.14 Maturity
  - The README status line (line 16) reads "**RED**" at `46e48c36102d` (2026-11-23).
  - The scoreboard (`docs/VISION_AND_GATE_SCOREBOARD.md`) shows 33/33 sample workflow steps working. Gate G0 is met; Genesis and G1–G4 are unmet (55 clauses: 36 works, 2 refused, 17 absent).
  - The plan's V-table (lines 2456–2502) marks almost everything PARTIAL or UNPROVEN. Notable rows: V07 close DAG UNPROVEN, V13 FA-INV-12 dormant, V19 SoD PARTIAL, V21 Canon PARTIAL, V27 consolidation PARTIAL, V34 performance UNPROVEN.
  - **Per-post cost grows with book size.** The vertex scan went from 4,174 to 40,473 rows between 1,000 and 10,000 entries (README status, `docs/NEGATIVE_EVIDENCE.md`).
  
  ---
  
  ## 2. How franken_mining consumes FA
  
  **Sources:** `planning/research/R4_accounting_fit.md` and the mining plan §21, "Bullion", at `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:4260–4540`.
  
  **Doctrine (§21.1).**
  - FA is the only book of record, and mining never computes an authoritative balance.
  - Mining owns operational truth and estimates. Every estimate that moves money enters FA as a certified `Workpaper` on the entry it supports.
  - There is no second posting universe.
  - Each policy choice is a named, versioned mining policy object with an approver.
  - Agents prepare and humans authorize.
  
  **The bridge, `fmine-fa-bridge`, is the only FA client (§21.3, line ~4305).**
  - **Transport.** `fad` hosts each book, and the bridge shells out to `fa --json` robot verbs. The fallback is a **signed intent outbox**: identical intent bytes and keys, fed to `fa post --dry-run` then `fa commit --plan`. Agents use `fa-mcp` on drafts.
  - **No FA crates in the build.** Embedded `fa::Book` appears only in conformance tooling. The lock file records "zero FA crates in Cargo graph (L-4)" (`franken-stack.lock:38`).
  - **Book topology.** One book per (functional-currency group × basis), with `legal_entity` balancing. Secondary-basis books are full books until `AdjustmentLayer` is surfaced, plus a management book. Each JV gets its own book, and partners receive `.fab` bundles. `registries/books.toml` maps (site, entity) to books.
  - **Granularity.** One external-subledger summary per (site, flow family, month, book). Truck-, assay- and shift-level postings are prohibited (G-BULL-5).
  - **Merkle-folded detail.** Each detail row's `source_digest` is the MMR root of the mining ledger slice behind it. Detail is capped at 128 rows per summary (FA's `MAX_EXTERNAL_DETAIL_ROWS`, [CODE `fa-journal/src/external_subledger.rs:38`]).
  - **Idempotency keys.** Grammar: `fmine1:<book>:<slot_kind>:<site>:<family>:<period>:g<gen>`.
  - **Posting-slot automaton.** Planned → Prepared → Imported → Reviewed → Planned@FA → Committed. Side paths handle Refused (exit 3/7), Replan (exit 6), Indeterminate and Drift; drift is corrected by Replace or by an Adjusting `EstimateChange`.
  - **Evidence triple.** Every summary cites (1) the `Generated` Workpaper, (2) at least one non-self-sourced document and (3) an independent human `Reviewed` attestation.
  - **Interim postures.** Each is correct before and after the matching upstream ask lands: money-only legs, a chart-leaf encoding for missing dimensions, `PostEntry` for unsupported event kinds, and a mining-side JV/NCI engine.
  - **Acceptance suite FA-ACC-01…13 (gate `INT-FA-001`).**
    - Envelope and exit codes.
    - Idempotency replay and conflict.
    - The 128- and 129-row detail cases.
    - Agent evidence refusal.
    - Period-law refusal.
    - Replay, and bundle tamper detection.
    - Scale: p99 ≤ 2 s per post at 10⁵ entries.
    - Lease contention.
    - A daemon kill across 1,000 LabRuntime seeds.
  - **KILL-1 fallback.** Post monthly. If FA still lacks metal units or still fails at scale by month 15, run a mining-local certified ledger with FA as a draft adapter. "Never fork FA, never build a GL."
  
  **The 17 parts of the mining domain pack, `fmine-acctpack` (§21.5, line ~4439; R4 §8, line 760).** Mining owns all of them.
  1. Metal and inventory subledger, with survey true-ups and NRV.
  2. Production cost engine: absorption, by-product vs co-product, relative-sales-value drivers.
  3. Deferred stripping (IFRIC 20 vs US GAAP).
  4. Mineral property register and DD&A (units of production, prospective revisions).
  5. E&E policy (IFRS 6 vs expense).
  6. Closure/ARO: accretion and revisions.
  7. Impairment: CGUs, FVLCD/VIU, ASC 360.
  8. Concentrate and bullion sales: TC/RC, quotational period, MTM, provisional and final invoices.
  9. Streams and royalties.
  10. Hedge accounting.
  11. Mining taxes and government royalties.
  12. JV and joint arrangements: IFRS 11, operator billing.
  13. Capital project accounting: AFE/CIP, sustaining vs growth.
  14. Non-GAAP metrics: AISC, AIC, C1, attributable.
  15. Reserves and resources register.
  16. Chart spec, dimension map, Canon account-determination rules, StatementDefinitions.
  17. Mining close orchestrator and control procedures.
  
  Each row lists what mining computes and the FA path it records through (`PostEntry`, `Adjusting`, `Reclass`, `Allocate`, `RecordEvent`, external-subledger summary).
  
  **The metric engine, `fmine-metrics` (§21.6, line ~4473).**
  - FA owns actual costs as certified rows. Mining owns drivers and metric definitions.
  - One `aisc(rules_version, inputs)` function runs on both plan and actuals (PO-PUSH-9).
  - Variants are named adjustment layers with reason codes. A reported gap that cannot be decomposed into named layers is a refusal (G-BULL-3).
  - Variance waterfalls use LMDI, which is exact and order-independent (PO-PUSH-10).
  
  **Close order (§21.7, line ~4680).** A 16-step manual order, from bank reconciliation through to non-GAAP metrics. The writer-and-reviewer queueing math says the binding constraint is the human reviewer, not FA's writer.
  
  **Implementation reality [CODE].** No `fmine-fa-bridge` or `fmine-acctpack` crate exists yet. The only FA-touching code is a synthetic generator, `crates/fmine-gen/src/fa_book.rs`, and `fmine-verify/CONTRACT.md:69` defers detail verification until WP-13 lands.
  
  **Mining's FA facts are dated.** Since its pin, Tiered and ByUnitsThenValue allocation laws have landed, the close-run DAG partly exists, signed approvals exist, straight-line asset schedules exist, and single-book consolidation handles tiered ownership.
  
  ---
  
  ## 3. Fit analysis for a freight-railroad domain pack
  
  ### 3.1 Book topology for a US/Canada/Mexico group
  For a CPKC-like (Canadian Pacific Kansas City) group:
  - **Per functional currency:** a CAD book (Canadian entities), a USD book (US entities), and either an MXN book or folding the Mexican entities into the USD book. My understanding is that KCSM's US-GAAP functional currency is USD [U].
  - **Per basis:** a US GAAP primary book (CN and CPKC report US GAAP [DK]), an IFRS book (Ferromex/GMXT style [DK]), and an **STB-USOA regulatory book** as a future `AdjustmentLayer` of GAAP. Note that R-1 is carrier-basis and uses the equity method for affiliates [DK/U].
  - **Blockers:** MXN is not a registered unit (P0 ask), and cross-book translation and CTA are not built (`fa-76hy`). Until then, the pack has to compute consolidated USD/CAD figures itself and cite FA certificates, as mining does.
  
  ### 3.2 Chart and dimensions
  - **Chart.** Ship the USOA chart as data through `fa chart open`. My recollection [DK/U on exact numbering]:
    - balance-sheet accounts 701–798, e.g. 712 materials and supplies, 731 road and equipment property, 735 accumulated depreciation, 752 traffic and car-service balances;
    - income accounts 501–590;
    - operating revenue accounts: 101 freight, 106 demurrage, 110 incidental, joint-facility credits and debits;
    - operating-expense accounts that encode a **function × object** matrix. Functions are Way & Structures, Equipment (locomotives, freight cars, other), Transportation (train, yard, train & yard common, specialized services, administrative support) and G&A. Objects are salaries and wages; material, tools, supplies, fuels and lubricants; purchased services; general; depreciation; and rents.
  - **Dimension pressure is worse than mining's.** The railroad needs function, object, commodity (STCC), lane/O-D, subdivision/terminal, train type, car type, carrier/car owner, state/country and AFE.
  - **Interim mapping:**
    - `region` = network hierarchy (country > division > subdivision > yard);
    - `product` = commodity group or business unit;
    - `segment` = reporting segment;
    - `cost_center` = USOA function;
    - `department` = USOA object, or encode the object in chart leaves the way the USOA does;
    - `project` = AFE or track program;
    - `party` = shippers, connecting carriers, car owners and lessors;
    - `grant` is possibly usable for CRISI or NTCF grants, but verify that first (§1.4).
  - **The real fix is the `Custom` dimension kind ask.** Mining also needs it (FD-FA-03), so a joint ask carries more weight.
  
  ### 3.3 Statistical quantities
  R-1 Schedules 700/710/720–726/750/755 and URCS inputs need car-miles, gross and net ton-miles, train-miles, locomotive unit-miles, switch-engine hours, carloads, gallons, track-miles, ties and rail laid, and MGT (million gross tons). FA supports `Statistical` accounts with single-sided units [CODE], but only HOUR and EACH are registered. **Ask:** registry rows for these units, or a journaled `fa unit add`. This is the same ask as mining's FD-FA-01.
  
  ### 3.4 Topic-by-topic fit
  
  | Topic | FA today | Pack owns | Upstream ask |
  |---|---|---|---|
  | **Group/composite depreciation**, rates approved through STB-reviewed depreciation studies (practice: equipment about every 3 years, road about every 6 [DK/U as rule]); rail life in MGT on dense corridors (UP disclosure [DK]); no gain or loss on ordinary retirement; reserve true-ups | Straight-line per acquisition only [CODE] | Group engine: rate × average gross plant per property account and vintage; retirements as Dr reserve / Cr property at original cost; net salvage and cost of removal; study rates as versioned policy documents; posts one Adjusting summary per property account per month | Canon var×var and table inputs (`fa-c34`) so rate×balance can live in Canon; a group-asset schedule family; `InstrumentKind::FixedAsset` (shared with mining FD-FA-09) |
  | **Componentization** (IAS 16 for an IFRS book) | None | Component leaves and a policy object | None |
  | **Track capitalization** (rail, ties, ballast, OTM, surfacing; "units of property"; historically the 1983 switch away from betterment accounting [DK/U]) | `fixed_asset` role; `expense.capitalization` detector [CODE]; `project` dimension | Units-of-property policy, labor and overhead loading from track gangs, CIP → in-service | None |
  | **Freight revenue over time** (relative transit time, in-transit estimate), volume incentives | Generic Accrue/Defer and invoices | ASC 606 engine; month-end in-transit Workpaper; variable-consideration constraint | None (judgment stays outside FA) |
  | **Interline settlement and revenue divisions** (Railinc ISS, Rule 11 vs through rates [DK]) | Party AR/AP subledgers, `settles`, `settlement_group` [CODE]; clearing policies | Division calculator (prorates, agreements); principal-vs-agent policy; ISS file reconciliation | Party kind `Carrier`; document kinds `Waybill` and `InterlineSettlement` |
  | **Car hire, per diem and mileage** (Railinc CHDE; private-car mileage allowance [DK]) | Same as above | Car-hour and car-mile aggregation per owner per month; net settlement | Document kind `CarHireStatement`; statistical units |
  | **Demurrage and accessorials** (49 CFR 1333 billing rules [DK/U]) | Invoices, open items | Car-event (CLM/AEI) based billing; dispute and waiver allowance | Document kinds `CarEventRecord` and `DemurrageInvoice` |
  | **Fuel surcharge** (index-linked; STB Ex Parte 661 requires a link to fuel consumption [DK]) | Revenue leaves | Per-shipment surcharge, index lag, true-up | **Non-currency `Rate`/index documents** (`fx.rs:49` is currency-only; shared with mining FD-FA-06) |
  | **URCS inputs** (Phases I–III; Schedule 410 + 755 + 352B, cost of capital, waybill sample [DK]) | Custom statements and statistical accounts | URCS Phase II/III calculator and variable cost per movement; revenue-adequacy (Ex Parte 552) metric engine, the railroad analog of AISC | Units (§3.3) |
  | **STB Form R-1, quarterly CBS/RE&I/QCS, Wage Forms A/B** [DK] | `RegulatoryForm` closed enum with FFIEC/FR Y-9C only [CODE]; custom StatementDefinitions work now | R-1 schedule definitions (Schedule 410 matrix, property schedules 330/332/335, statistics 700–755) as journaled custom statements; edits as pack data | Generalize `RegulatoryForm` and edits into registry data (`STB_R1@<year>`), or accept custom statements as the permanent path |
  | **Canada CTA Maximum Revenue Entitlement** (western grain; crop year Aug 1–Jul 31; excess plus about 5% penalty paid to the Western Grains Research Foundation [DK/U on rate]) | One calendar per book (§7.2) | Running crop-year cap accrual as a revenue reduction; uses VRCPI (volume-related composite price index) and tonnage × haul | A secondary measurement-window calendar or selector; for now use `EFFECTIVE BETWEEN` ranges |
  | **Mexican concession** (KCSM/Ferromex 50-year concessions; concession duty roughly 0.5% then 1.25% of revenue [U]; IFRIC 12 applicability debatable because grantor price control is weak, so IAS 16/38 may apply instead [U]); PTU 10% profit sharing [DK] | Generic accruals; RemeasurementTemporal law [CODE] | Concession intangible/PP&E policy per basis; duty and PTU accruals | **MXN unit** (P0) |
  | **Leases** (locomotives and railcars, ASC 842/IFRS 16, lessee and lessor) | None [CODE] | Lease engine (ROU, interest, remeasurement, short-term car hire carve-out); monthly Adjusting summaries | Optional schedule family later |
  | **Casualty reserves** (FELA self-insured actuarial/IBNR, occupational, environmental/CERCLA, derailment) | Accrue, Adjusting `EstimateChange`, Workpapers | Actuarial and environmental engines | Document kind `ActuarialReport` (or use Workpaper) |
  | **Pension, OPEB and RRTA** (Tier I/II payroll tax; Tier II about 13.1% employer / 4.9% employee [U]; RUIA) | No OCI statement class; closing routes can target an AOCI equity leaf [inferred]; payroll out of scope (§0.3) | Payroll and RRTA summaries; ASC 715 valuations | First-class OCI/AOCI account subtypes as in plan §4.1 |
  | **Joint facilities and affiliates** (TTX, terminal railroads; equity method) | Single-book consolidation and NCI [CODE] | Joint-facility billing; equity pick-ups | Same as mining FD-FA-13 |
  | **Materials and supplies** (rail and ties in stock, scrap) | Lots: FIFO/LIFO/SpecificId/WeightedAverage [CODE] | Inventory subledger as external-subledger summaries | None |
  | **Close** | CloseRun DAG of certified draft tasks [CODE, UNPROVEN] | About 20 tasks: bank → in-transit revenue → interline/ISS → car hire → demurrage → fuel → M&S → CIP → group depreciation → leases → casualty → payroll/RRTA → MRE → Mexican duty/PTU → intercompany → revaluation → consolidation → statements, R-1/URCS extract → OR metrics | Automatic task generation (`fa-4o0`) |
  
  ### 3.5 Proposed railroad pack parts (mirroring mining's 17)
  1. Chart, dimension map, Canon account-determination rules, StatementDefinitions (USOA and GAAP/IFRS).
  2. Freight revenue and in-transit engine (ASC 606).
  3. Interline divisions and ISS settlement.
  4. Car hire (per diem and mileage, CHDE).
  5. Demurrage and accessorials.
  6. Fuel surcharge and fuel inventory.
  7. Customer contracts: incentives, rebates, minimum-volume penalties.
  8. Group depreciation and depreciation-study register.
  9. Capital programs and track capitalization (units of property, AFE/CIP).
  10. Leases (locomotives and railcars).
  11. Casualty reserves (FELA, environmental).
  12. Labor: payroll, RRTA/RUIA, pension/OPEB.
  13. Joint facilities, affiliates and TTX-style pools.
  14. Canadian regulatory: MRE.
  15. Mexican concession, duty, PTU and remeasurement.
  16. STB regulatory reporting: R-1, CBS/RE&I/QCS, wage forms.
  17. URCS and revenue adequacy.
  18. Railroad metric engine: OR (operating ratio), adjusted OR, cost per GTM, fuel per 1,000 GTM, revenue per carload or RTM.
  19. Railroad close orchestrator and control procedures: interline breaks, car-hire variance, capitalization tests.
  
  ### 3.6 Upstream asks, ranked (* = shared with mining, which strengthens the case)
  - **P0:**
    - an MXN unit row;
    - railroad statistical units or a journaled `fa unit add`*;
    - `Custom` dimension kinds*;
    - cross-book consolidation with translation and CTA (`fa-76hy`)*;
    - authenticated SoD for production (V19)*.
  - **P1:**
    - Canon var×var, division and table inputs (`fa-c34`)*;
    - non-currency index/Rate documents*;
    - a group-depreciation schedule family plus `InstrumentKind::FixedAsset`*;
    - `RegulatoryForm` as registry data (an STB R-1 form family);
    - custom REA event kinds* (e.g. `CarMovement`, `Interchange`, `Placement`);
    - railroad document kinds: Waybill, CarEventRecord, InterlineSettlement, CarHireStatement, DemurrageInvoice, ActuarialReport;
    - party kind `Carrier`;
    - surfaced AdjustmentLayer and `recon.book_to_book`*;
    - first-class OCI/AOCI account subtypes;
    - automatic CloseRun task generation.
  - **P2:** a secondary measurement-window calendar (crop year); a lease schedule family.
  
  ### 3.7 Gym-specific implications
  - **Throughput.** Per-post cost grows O(n) and each book has one writer [DOC/CODE], so the gym needs one book per episode and company, with daily or monthly summaries only.
  - **Embedded books for simulation.** `Book::create_memory` [CODE] is the plausible in-process option for simulation and training. Using it means adopting FA's nightly toolchain and pins, so mining's subprocess-plus-outbox posture should stay the production seam.
  - **Counterfactuals and rewards.** `fa scenario fork|run|diff --certify` supports counterfactuals. Certified trial-balance and statement certificates, plus exit codes 3/6/7 and refusal IDs, make deterministic reward and penalty signals.
  - **Pinning.** Pin an FA rev and keep a FA-ACC-style acceptance suite, because FA moves fast (1,117 commits since mining's pin).
  
  ### 3.8 Facts to check before the plan cites them [U]
  - the USOA account and R-1 schedule numbers;
  - whether STB depreciation-study cadence is mandated or just practice;
  - the size of the MRE penalty;
  - the Mexican concession-duty rates;
  - KCSM's functional currency;
  - whether IFRIC 12 applies to Mexican rail concessions;
  - current RRTA Tier II rates;
  - the details of the 49 CFR 1333 billing rules.
agentId: a99211568810241e2 (use SendMessage with to: 'a99211568810241e2', summary: '<5-10 word recap>' to continue this agent)
<usage>subagent_tokens: 238373
tool_uses: 69
duration_ms: 551130</usage>
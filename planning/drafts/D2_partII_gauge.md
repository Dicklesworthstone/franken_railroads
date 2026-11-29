# PART II — THE EPISTEMIC CORE (Gauge)
<!-- Drafter D2 · 2026-11-27 · Sources: _DRAFTER_BRIEF, PLAN_SPINE, B1, B3, B4, B7, B8, MOR_CASE including Errata, and FrankenMining Part II. Supporting anchors checked in B2, B5, B6 and R5. Round 1 (integrator I1, 2026-11-27): Review A items 1–4, 5 (§9), 8, 9 (§6.4, §10.2) and 13 (§8.3, §10.5), §40.6 row 1, H.2.3 rows 1, 24 and 45, and MOR_FOLD_IN / INTEGRATION_DECISIONS fixes applied; log in planning/rounds/R1_integration_I1.md. Round 2 (integrator I1, 2026-11-27): Review A items 1–6 (§6.3, §8.2–§8.6, §9.3–§9.4, §10.2–§10.5) and the fresh-eyes validation items for this Part (type index §8.6, `EvidenceColour` name, `UtcMillis`) applied; log in planning/rounds/R2_integration_I1.md. Round 3 (integrator I1, 2026-11-28): Review A items 1–9 (§6.3–§6.6, §8.2–§8.6, §9.3–§9.4, §10.2–§10.5), the R2 fresh-eyes bloat items B3 and the flag duplication (round-history notes compressed to "was …" provenance), log in planning/rounds/R3_integration_I1.md. -->

## 6. Gauge: the semantic truth model

### 6.1 Doctrine and Brenner verdicts

- **DESIGN** Gauge (`frr-claim`) defines what a result says, which inputs support it, and where it may be used. It is a pure Rust core. Storage, fetching, effect release and policy execution belong to their respective subsystems.
- **DESIGN** Every railroad object has a home layer. Every claim about an object belongs to a plane, has a defined support and is evaluated at a pinned vintage. A cross-layer reference grants neither access nor evidentiary standing.
- **DESIGN** A decision is replayed using the information delivered to that principal at its decision point. A later correction can improve a reconstruction of the past while leaving that decision replay intact.
- **DESIGN** Shortline-1 exercises the whole company in M1, and the M2 continental scenario covers the United States, Canada and Mexico at declared aggregate supports. Test Track can fill gaps with scenario realizations. Qualification remains local to the question and support tested (E001–E006, B8 §4).

| Brenner anchor | Final verdict and consequence |
|---|---|
| B1 H-003, B8 §1.1, C-B1-01 | **DESIGN** Confirmed-provisional, amended. Roadbed regenerates projections from a claim ledger and carrier. Release differences date reporting transitions. Valid-time bounds need an effective instrument or bounded-lag observation evidence. |
| B1 H-012, B8 §1.1 and DR-1, CF-01 | **DESIGN** Confirmed-provisional for internal identity. External identity freeze waits for another release-pair replay with independently measured false joins. |
| B3:359–399, B8 §1.3, CF-02 | **DESIGN** Confirmed-provisional. The sealed world and belief twin have different interfaces. Private actuation validation and the actor proposal API have distinct inputs and outputs. |
| B8 CF-03, CF-05, DR-3 | **DESIGN** The scenario epoch and millisecond tick are common. Reality attaches to individual claims. Real-effect release has its own process and capability domain. |

### 6.2 The four planes

| Plane | Writer and contents | Outbound paths |
|---|---|---|
| **Truth** | **DESIGN** Test Track (§14) initializes a sealed simulated world. Train Sheet (§15) commits realized transitions. The world contains hidden state such as car positions, asset condition and shipper reservation prices. | Modelled report generators emit lagged, masked and sometimes erroneous observations. Capability-scoped channels serve the critic, trainer and evaluator. Private actuation receipts remain private until a declared report authorizes delivery. |
| **Belief** | **DESIGN** Roundhouse (§27) rebuilds estimates from delivered reports. Roadbed, Fieldbook and Yard Check supply versioned claims, models and corrections. Public and admissible partner feeds enter through the same estimation interface used by synthetic reports. | Principal-scoped views, belief forks and DecisionCards go to Actor. A proposal can enter a simulator or release workflow through its typed boundary. Its estimated consequences remain Belief claims. |
| **Actor** | **DESIGN** A firm or desk receives an authorized projection of Belief plus delivered public, firm or bilateral reports. An actor produces proposals, watches and attributed assertions using that view. | Proposals go through Roundhouse and Interlocking. Report-derived watches can raise decision points. Review, acknowledgement and authorization each have their own receipts. |
| **Record** | **DESIGN** Waybill preserves what an admitted source release says. Paymaster (§23) projects the simulated truth economic event stream (`TruthEconomicEvent`, §23.4.1; r7, DR §9 item 2; was "truth cash stream") into an explicitly synthetic report and uses franken_accounting (FA) as the book of record for accounting claims and real entities. | Published filings, delivered report rows and authorized book views feed Belief with their own lag and access scope. Corrections are new records with supersession links. |

**DESIGN** The simulator applies accepted proposals through an actuator model and Train Sheet's committed frontier. Decision-originated effects enter at the next round or tick. Private validation may reach a different result from the proposal validator. The actor sees the scheduled report of that outcome, using the same delivery rules as the rest of its channel (B3:477–487, B7 C-B2-01 and CF-02, B8 §1.2).

**DESIGN** In real modes there is no Truth plane instance for the carrier. A certified book posting is evidence about a book and an admitted operating report is evidence at its own support. The effect workflow consumes the draft and its references under §29. A draft, acceptance for review or reported outcome supplies no movement authority.

**DESIGN Why.** Separate data types for inferred, visible and realized state let Geometry Car (§39) hold delivered information constant while changing hidden state. A filter attached to a shared state object would still leave refusal timing, result counts, episode status and provenance digests available as indirect signals (B3:634–645, B7 CF-02).

### 6.3 The four clocks

| Clock | Meaning | Query consequence |
|---|---|---|
| Valid | **DESIGN** When the condition, right, observation target or event held. Bounds can be exact, one-sided, interval-censored or open, with explicit basis. | Period reconstruction uses this clock and names the record anchor at which validity was assessed. |
| First-known / record | **DESIGN** When the twin first admitted the claim, with a durable ledger position and anchor. Each correction has its own commit. | `AsKnown` uses a historical anchor. Later publication metadata or a reissued record cannot backdate a commit. |
| Publication | **DESIGN** When a source released a particular vintage, if established. The upstream release, the mirror retrieval and principal delivery have distinct provenance. | Public hindcasts require proof the exact vintage was available by the cutoff. A catalog edit date by itself is insufficient. |
| Simulation tick | **DESIGN** Signed `i64` milliseconds from the fixed epoch of one scenario (CF-03). The tick is meaningful in its world. | Replay checks the scenario, frontier and delivery cursor. Matching two numbers across worlds or to a civil timestamp supplies no identity or real chronology. |

**DESIGN** An observation interval, count vintage, reporting period, retrieval timestamp and principal delivery receipt are explicit metadata where applicable. The observed interval supports the valid-time argument. The delivery receipt selects the principal's information set. Neither replaces the four clocks. Civil period boundaries use the registered calendar and time zone (§32).

**DESIGN** C-B1-01 is a constructor rule for both ends of validity. Use the effective instrument for the applicable act, party, span and version. Otherwise use dated state observations with an empirically supported maximum lag and explicit event assumptions. For an old-state observation window beginning at \(a\), with certified maximum lag \(L\), and a new-state observation window ending at \(b\), a single persistent transition can be bounded by \([a-L,b]\) if the observation semantics establish those witnesses. Record the lag evidence and assumptions. Reversible or repeated transitions require separate evidence to identify which transition occurred. Where witnesses are missing, preserve an open bound or `Unknown`.

**DESIGN** In C-B1-01's illustrative delayed update, a right is effective January 1, the March extract still carries the old holder and the September extract first shows the new holder. March–September brackets the reporting change. The effective instrument dates the right retrospectively once admitted. A March decision replay retains the earlier information set. With the instrument and bounded-lag evidence removed, the valid onset remains open.

**DESIGN** Gauge exposes three query meanings. `AsKnown` intersects committed inputs with an explicit evidence cut (`InformationCut`), never with an implied one. Twin replay uses the historical admission anchor (`TwinRecord`). Actor replay binds the principal and the pinned §11 visibility relation (`Actor`). For `VisibilityBasis::Cursor`, require the cursor witnessed by that relation for the same principal and, for simulated delivery, the same world and generation as the requested replay. For `VisibilityBasis::Dated`, require a non-simulation cut with no cursor, and admit each committed dependency only when its dated visibility to that principal resolves by the cutoff. A missing or mismatched basis establishes no actor eligibility (r6, R6 review A item 2; was "also requires … the committed delivery cursor", which left §11.3's dated relation and §24.8's retrospective cards unrepresentable). A reconstructed public hindcast (`PublicHindcast`) pins an archive anchor and proves that the exact inputs were publicly available by the historical cutoff, and it identifies itself as a reconstructed public cut (§11's `reconstructed_first_known`); it is never presented as the history of what this project admitted or what a desk received. For a date-only release, eligibility requires the witnessed release interval to end by the cutoff; a release interval that crosses the cutoff leaves eligibility unresolved. `ValidAt` asks what held at a specified time using a named knowledge anchor and preserves censored bounds as uncertainty. `SourceRelease` reproduces immutable source content at its release digest. A simulation query also pins the world and frontier. Authorized historical replay survives later corrections, and current permission to retrieve each replay is checked independently of the cut it reproduces.

**DESIGN** Validity membership (r5, R5 review A item 3). A state or right holds on the half-open window `start ≤ t < end`. A compatible window is an endpoint pair that satisfies both `TimeBound`s (§8.6) at the pinned knowledge anchor. `ValidAt` affirms an instant only if at least one compatible window exists and every compatible window contains it. It returns inactive only when every compatible window excludes it. A traversal `[a, b)` uses the same test for coverage of the whole leg. It is supported only when every compatible window covers it, and it is unsupported on temporal grounds when no compatible window does. Mixed membership stays `Unresolved`. An empty compatible set, from inconsistent bounds, yields `Conflicted`. An unknown end (`Open`) supplies no perpetual authority. A witnessed unbounded end (`Unbounded`) applies only at the named knowledge anchor and in its witnessed scope. Example: if a right ends exactly at 10:00 and its successor begins at 10:00, the successor alone holds at 10:00. If the old end is known only to fall between 10:00 and 11:00, a 10:30 lookup is unresolved, and a leg crossing that interval needs a witness covering all of it. Roadbed's dated operating-leg witness (§12.7) consumes this rule (`PO-EPI-1`).

**DESIGN** Before the M0 schema freeze, Waybill and Roundhouse pin the visibility relation that MF-2 requires. It binds the exact datum or immutable report version to an allowed principal or audience, the evidence and basis of visibility, and a delivery position where delivery is modelled. A sparse relation over deliveries and access scopes is sufficient, and common public eligibility is represented once and shared across principals. An absent visibility witness leaves actor eligibility unproved, so the datum is excluded from that actor's cut. Equal timestamps are ordered by the committed delivery position, never by arrival order or a wall clock. §11 persists the relation and its evidence-cut contract (`GATE-SRC-FREEZE`, `PO-SRC-10`), and §27 owns the delivery cursor and the actor projection.

**DESIGN** A cutoff applies transitively to every information-bearing dependency of a result, not only to its source bytes: learned features, fitted parameters, curation and identity crosswalks, human corrections and effective regime inputs. Each dependency carries a version eligible at the cutoff, or a recipe that rebuilds it solely from eligible evidence. An authentic historical yard report joined through a modern crosswalk that resolves a terminal rename from later data fails the cutoff, and so does a partly fitted feature normalizer or a hand-curated training label made with hindsight. A deterministic re-reader may decode archived bytes today under a pinned recipe. When the method itself was selected after the origin, the result is labelled a reconstructed hindcast and records its method-selection cut; outcomes from the tested period that were used to choose the method make that period discovery evidence (§7.2). A frozen method can still be measured on an honest rolling-origin study, labelled separately from a reconstruction of an original decision. A historical replay of an original prediction or decision requires its original artifact and committed inputs (§24.8). §21.4's as-of fitting consumes this rule, and the input cutoff stays a separate check from the forecast commitment deadline of §10.2.

```rust
// AnchorRef and WorldId are foundation references, and UtcMillis is §32.4's UTC instant (§8.6 type index).
// Civil dates and local times use §32.4's CivilDate and LocalDateTime.
struct RecordStamp {
    first_known_at: UtcMillis,
    committed_at: AnchorRef,
}

enum Validity {
    Effective { window: ValidWindow, instrument: ClaimId },
    Observed { window: ValidWindow, lag_witness: ClaimId },
    Simulated { window: TickWindow },
    Unknown,
}

struct TickWindow {
    world: WorldId,
    epoch: ScenarioEpochId,
    start_ms: Tick,                 // frr-core::time `Tick` (§32.2), the one definition; half-open [start_ms, end_ms)
    end_ms: Tick,                   // (r5: was bare i64, which §32.2 forbids for a tick)
}

struct ClockStamp {
    valid: Validity,
    record: RecordStamp,
    publication: Option<ReleaseStamp>,
    simulation: Option<SimCursor>,   // World, epoch, tick and committed frontier from §15
}

struct AsOf {
    anchor: AnchorRef,
    cutoff: UtcMillis,                  // §32.4 owns UtcMillis (was the undefined UtcInstant)
    information: InformationCut,       // was an optional actor_delivery field
    simulation: Option<SimCursor>,
}

// The evidence cut. A caller cannot build an actor replay from an anchor and a cutoff alone.
enum InformationCut {
    TwinRecord,                         // Historical admission anchor of the twin
    PublicHindcast {
        archive: AnchorRef,             // Pinned archive anchor; output marked reconstructed_first_known (§11)
        availability: AvailabilityWitnessRef, // Proves public availability of the exact inputs by the cutoff
    },
    Actor {
        principal: PrincipalRef,
        visibility: VisibilityRelationRef, // §11 persists the frozen relation (MF-2)
        delivery: Option<DeliveryCursor>,  // Required for Cursor (§27); absent for Dated (§11) (r6; was required)
    },
}
```

`PrincipalRef`, `VisibilityRelationRef` and `AvailabilityWitnessRef` are opaque versioned references (§8.2). `DeliveryCursor`, `SimCursor` and `ReleaseStamp` are `frr-core` wire values defined in §8.6 (§35.2). §8.6 indexes every type that the Part II sketches name, with its definition or its owning section.

**DESIGN** Other Parts cite a resolved evidence cut by one identifier, `EvidenceCutId`. It is the content address of a `ResolvedCut`: the `AsOf` above, the licence-lane ceiling of the reader, the evidence-role plan where the consumer restricts roles, and the digest of the eligible input set that resolution produced. The cut is resolved before any input or cache read. A Roadbed projection receipt (§12.5), a world's conditioning cut and parameter evidence (§14.3), an identifiability report, fit cut or holdout manifest (§21.3), a Paymaster posting manifest (§23.4.3), a recourse information set (§24.5) and a regime version (§26.3) therefore each name exactly the evidence they could read. Equal identifiers mean equal cuts. Two cuts with the same anchor and cutoff but different `InformationCut` variants, principals, delivery positions, lanes or roles get different identifiers. An identifier proves which cut a result used. It does not grant current permission to read that cut, which is rechecked at each retrieval (§8.2). Within Gauge, `ClaimUse` (§8.2), `Provenance` (§8.2) and forecast admission (§10.2) also take the identifier, never a raw anchor plus `InformationCut`. Those are query inputs: two requests with the same anchor and cutoff can have different eligible evidence, and rebuilding the missing lane, role and eligible-input fields from defaults on a warm cache or a retry would change what a stored result means. Only the resolver consumes an unresolved `AsOf`. The identifier is a foundation wire value in `frr-core` (§35.2), so crates below Gauge can cite a cut without depending on `frr-claim`. Gauge owns its meaning and its resolution. The cut limits one query. Taint is separate: LIC-3 records the producing session's full accessible scope (§8.2).

**DESIGN** A `CivilInstant` is a valid-time instant as an instrument, report or query states it: a civil date-time in a named zone, as in Roadbed's `NetSelection::ValidAt` (§12.5). It keeps the stated wording as provenance and resolves to `UtcMillis` only through §32.4's `resolve_local` under pinned zone rules. An ambiguous local time needs a stated offset or an occurrence allowed by the applicable calendar policy, and a nonexistent local time refuses unless the versioned rule supplies its resolution (§32.4). A date-only instrument is not a `CivilInstant`. It is a civil date resolved through the operating calendar to an interval bound (`TimeBound::Between`, §8.6). The `ValidWindow` stores resolved bounds, and no rule compares two civil instants by their local fields. The type lives in `frr-core` beside §32.4's calendar types, because Roadbed and Fieldbook use it as well; §6.3 fixes its meaning.

```rust
pub struct EvidenceCutId(ContentHash);  // Content address of a canonical ResolvedCut; frr-core wire value (§35.2)

struct ResolvedCut {
    as_of: AsOf,                        // Anchor, cutoff, InformationCut and simulation cursor
    lane_ceiling: LicenceLane,          // Restriction for this query (§11), never permission to open a store
    roles: Option<RolePlanRef>,         // Evidence roles, where the consumer restricts them (§7.2, §11)
    eligible: ReadSetRef,               // Admitted inputs this resolved query may consume (§11; was could_read)
}
// Claim use and forecast admission consume EvidenceCutId. Resolve through EvidenceRead from the
// pinned register, check the resolved cut against the use context, and reject a missing or mismatched
// cut. Only the resolver consumes an unresolved AsOf.

pub struct CivilInstant {
    local: LocalDateTime,               // §32.4; the stated civil date-time
    zone: ZoneRulesId,                  // §32.4; IANA zone identifier
    zone_rules: ContentHash,            // Digest of the pinned zone-rule revision (§32.4 rule_revision)
    evidence: LocalTimeEvidence,        // §32.4; stated offset or allowed occurrence, or none when unambiguous
}
```

**DESIGN Why.** A source snapshot answers what the publisher displayed. A bounded field observation and an operative legal instrument answer different questions. B1 found changes to holder and status fields under persistent keys, and B4 found re-stamped Form 71 rows with old train counts. Using one timestamp for all three questions would pass an exact-date lint while still admitting the wrong date interval (B1:257–264, B4:320–331, B7 C-B1-01).

### 6.4 The five layers and identity across planes

| Layer | Home objects | Examples of explicit links |
|---|---|---|
| Physical | **DESIGN** Links, track spans, sidings, turnouts, bridges, yard facilities and rolling-stock assets. A siding is a track beside the main track used here for meets or passes. | An asset covers versioned spans. A yard service refers to its facility. |
| Rights | **DESIGN** Parties in legal roles, ownership, maintenance responsibility, concessions, leases, trackage rights and haulage. | A dated right joins holder and grantor to spans and restrictions. A contract can refer to that right. |
| Service | **DESIGN** Operating plans, train schedules, block plans, yard processes, crew assignments and dispatch plans. A block is a group of cars planned to travel together over one or more legs. | A train schedule uses a route and a right. A yard process consumes facility capacity. |
| Traffic | **DESIGN** Shipments, loaded and empty car flows, car trip plans, train movements and observed service outcomes. A trip plan names the sequence of planned moves and connections for a car. | A realized car movement refers to a service leg. An interchange joins two carriers' movements through an authorized exchange record. |
| Commercial | **DESIGN** Demand, customers, tariffs, contract terms, settlements, capital proposals and financial results. | A quote refers to a proposed service, a budget to asset interventions, and a settlement to delivered traffic and terms. |

**FACT** NARN `RROWNER` can refer to different operating, maintenance or ownership roles. B1's conflation notes also show why an alias or succession match cannot establish that two legal entities are the same entity (E070, B1:731–739, B7 C-B1-03).

**DESIGN** Roadbed owns immutable network identities and versioned span references. Section Gang owns stable asset identities and versioned asset-to-span mappings, including splits and renewals. Train Sheet owns world-local resource identities and versioned resource-to-span coverage. Gauge carries these references plus the versions at which they resolve. FRAARCID is a source footprint. Milepost is a derived linear query reference. Reporting marks and parent/successor relationships are dated claims. A firm alias, asset renewal, spent arena slot or coincident milepost never establishes identity (CF-01).

**DESIGN** A simulated object can refer to a base span on a real carrier topology without identifying a real train, crew, switch position or asset condition. Actor aliases are scoped to a principal and report contract. The mapping back to scenario truth stays sealed. Cross-version transfer needs a lineage witness, the target support and an explicit conservation or aggregation check. Content hashes identify versions, claims and receipts. An entity survives ordinary version changes under its minted ID.

```rust
enum RailLayer { Physical, Rights, Service, Traffic, Commercial }
enum Plane { Truth, Belief, Actor, Record }

enum SubjectRef {
    Network(NetSpanVersionRef),       // Roadbed §12
    Asset(AssetVersionRef),           // Section Gang §18
    Scenario(ScenarioObjectRef),      // Scoped to world, §§14–15
    ActorAlias(ActorObjectRef),       // Scoped to principal, §27
    Object(LayerObjectVersionRef),    // Home layer and subsystem-owned ID
    Aggregate(AggregateRef),          // Versioned member or selection basis
}
// Every variant holds an opaque versioned reference; frr-claim imports no concrete subsystem type (§8.2, §35.2).
```

**DESIGN** One physical connection can carry different legal support in each country, so a three-country known-answer fixture uses connected track with different access instruments. In the US case the registered STB switching or access proceeding determines its own predicate (§26). In the Canadian case, federal or provincial applicability for the carrier, activity and span, and the interswitching basis (the statutory radius around an interchange or a CTA deeming decision), resolve separately from connection geometry. In the Mexican case the fixture distinguishes the concession or assignment holder, contracted maintainers or operators, *derechos de paso* from *derechos de arrastre*, and separate segment tariffs from an integral through tariff (LRSF arts. 2 II–III, 7, 35–36 Ter; Appendix A). Varying the effective title or order while keeping geometry and legal entity IDs fixed must change the regime, service or commercial Claim at the witnessed scope, and never default to US semantics. Roadbed (§12) and Rule Book (§26) own the operative instrument checks; Gauge verifies the resulting Claim's support and provenance. The fixture extends `PO-EPI-3`.

**FACT** Canada's Railway Interswitching Regulations (SOR/88-41) define in s. 2 which tracks are sidings, and exclude, among others, a track the terminal carrier uses to transfer traffic between cars and a track serving a reload or distribution compound, a container terminal or another facility operated by the terminal carrier, its agent or for its own purposes. Section 3 limits their application. Section 4 requires a terminal carrier to give interswitched traffic a level of service equal to that of its own line-haul traffic. Section 5 requires the railway company for which a car is interswitched to deliver an empty car to the terminal carrier at the interchange for delivery to a siding for loading. Section 6 bars a terminal-carrier charge for delivering that empty car from the interchange to the siding, and for returning an empty car to the interchange after unloading ([Railway Interswitching Regulations](https://laws-lois.justice.gc.ca/eng/regulations/sor-88-41/FullText.html), read 2026-11-28).

**DESIGN** The Canadian arm of `PO-EPI-3` continues past eligibility at M2, through §17 service, §22 pricing and settlement, and §23's pure statement projection over the truth economic event stream (r7, DR §9 item 2; was "truth-cash projection"), because a rate-only fixture can pass while an empty leg is billed or its inventory, work and cost disappear (r6, R6 review A item 1; was "through §17 service and §§22–23 settlement" with no milestone, which `GATE-EPI-1` then required at M1 before the interswitching runner exists). At fixed geometry, vary a dedicated customer siding against the terminal carrier's own excluded reload facility: the facility cannot inherit the regulated rate from its proximity to the interchange. At the eligible siding, replay the regulated loaded movement and the qualifying empty delivery for loading. The empty event keeps its car movement, crew and track use and modeled cost, with a zero terminal-carrier interswitching charge whose recorded reason is s. 6. Report service comparability against the terminal carrier's line-haul traffic at the witnessed scope (s. 4). Plant a second loaded-rate invoice on the empty event and a mutation that drops its resource use. Both fail. Rule Book (§26) supplies the applicability receipt and its effective version, Tariff (§22) selects the charge per movement, and `frr-interchange::settle` (§22.9) checks the reason for the zero charge. Paymaster checks that the projection retains the cost-bearing activity and the separate scope of any applicable car-hire or other obligation (was "the settlement verifier (§23) checks the reason … and preserves the cost-bearing activity"). The US and Mexican access arms stay as controls against applying the Canadian rule outside its scope. This matters most to a short-line agent ranking shipper offers on real contribution.

**FACT** Ordinary regulated interswitching applies where the point of origin or destination of a continuous movement lies within a radius of 30 km of an interchange (Canada Transportation Act s. 127(2)–(3)), or at a point the Agency deems within that radius in a particular case (s. 127(4)). A long-haul interswitching order is a separate shipper application with its own eligibility (s. 129(1)) ([s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html) and [s. 129](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-129.html), current to 2026-11-12, read 2026-11-28). The Regulations measure the s. 7(2) zone distances along the terminal carrier's track, except those in s. 7(2)(d)(i) and (e) (SOR/88-41 s. 7(1), read 2026-11-28). **HYPOTHESIS** The Agency measures the ordinary 30 km radius as a straight line. The round-5 reviewer reports reading this in the Background of the CTA consultation report on interswitching rate setting, and a search-result excerpt of the CTA interswitching page says "in a straight line". Both pages failed here on 2026-11-28 (connection reset, timeout and TLS certificate errors), so the label matches §26.4 until an independent read. **DESIGN** `PO-EPI-3` consumes §26.4's existing PO-REG-5 control: a point 28 km radially from an eligible interchange whose siding lies wholly 43 km away by terminal-carrier track reaches zone 4B when the other predicates hold, and swapping the distances changes or refuses the result. The two distances establish different predicates (radial eligibility first, then the track-distance zone), and only the applicable instrument, siding and interchange witnesses complete the Canadian branch. Long-haul eligibility remains an independent §26 determination (r5, R5 review A item 6).

### 6.5 Reality and mode envelope

**DESIGN** CF-05 keys qualification by **estimand × support × vintage × evidence role**, further restricted by the receipt's regime, method version and authorized use. Two claims about terminal dwell can differ in named yard, reporting convention, vintage or role. A receipt for one never silently resolves the other. Record certification states `About::Record` with its own evidence reference. Synthetic exactness stays scoped to the sealed world. The outward real-world `reality` field defaults to `no-claim`.

**DESIGN** `calibrated{scope,evidence_ref}` identifies a qualified public or partner functional in the exact scope of its receipt. An integrated operational result needs its own qualifying outcome evidence and qualification of its binding decision inputs at their actual supports. Missing critical dependencies, unresolved sensitivity and expired or suspended receipts keep the integrated result at `no-claim`. A mixed envelope carries individual claim labels and uses `no-claim` for its aggregate unless the aggregate itself qualifies. §21 supplies evidence and §29 supplies authorization independently.

```rust
enum Reality {
    NoClaim,
    Calibrated { scope: ScopeKey, evidence_ref: QualificationRef },
}

// The internal epistemic half of the envelope. frr-claim owns these fields only.
struct GaugeEnvelope {
    mode: Mode,                       // §29: sim | replay | shadow | recommend | delegated
    anchor: AnchorRef,
    simulation: Option<SimCursor>,    // World-qualified where applicable and visible
    claims: Vec<ClaimId>,              // Authorized projection only
    reality: Reality,                 // Computed from guarded claims
    certificate: Option<CertificateRef>,
}
// Cab joins the §29 effect half after projecting the epistemic fields for the recipient (§27.6, §31.5), never inside
// frr-claim, because §35.2 allows frr-authz → frr-claim only (was an embedded `effect: EffectEnvelope`).
// Actor-visible references, including certificates and provenance links, resolve through that recipient's projection.
```

**DESIGN** Cab (§31) serializes the policy matrix's mode, the scoped reality, visible evidence and provenance references, determinism class, warnings and permitted next actions, all from the recipient's projection (§27.6 items 6–7). Nested references, certificates, provenance links, pagination and continuation handles resolve through that projection, so a commit visible only to another principal or to the evaluator changes neither an actor-visible digest nor its cursor. The four flags named in §0.4 (item 1 of its key sentences) stay hard-wired false in the generic envelope (§31; B3:787–801). A forecast of a published measure is identified by its target Claim and never sets `real_carrier_forecast`. Interlocking alone computes `effect.execution_authorized`, in the effect half that Cab composes with this envelope, from the authorized release path. R3 emits drafts with that field false. Real R4/R5 connection is subject to OD-02 and the binding matrix (B8 §1.3, §6).

### 6.6 Tests, assumptions and open decisions

| ID | Obligation, gate or kill |
|---|---|
| `PO-EPI-1` | **DESIGN** Replay the delayed-rights fixture before and after the correction, with and without the instrument and with a checked lag bound. A mutation that substitutes the publication window for either validity bound fails. Extends B1 PO-NET-7. **Evidence-cut fixtures (MF-2):** a date-only release whose witnessed interval straddles the cutoff stays unresolved; a historical vintage admitted after the cutoff is served only as a `PublicHindcast` marked reconstructed, with its availability witness; a hindcast without that witness is refused. **Membership fixtures (r5, §6.3):** a censored expiry, an exact expiry shared with a successor's start, a traversal crossing that expiry, and an open end beside an expressly unbounded end. An instant or leg covered by some but not all compatible windows stays `Unresolved`; inconsistent bounds yield `Conflicted`. |
| `PO-EPI-2` | **DESIGN** Twin A and Twin B with equal deliveries and actor-visible rules emit byte-equal canonical actor observations, timing, masks, refusals, repairs and visible metadata until authorized disclosure. Plant a truth-derived trigger, a truth-dependent code and a hidden-ref digest. Cross-reference `PO-GYM-2…5` (was B3 PO-GYM-02…05) and CF-02. **Delivery fixtures (MF-2):** same-tick ordered deliveries, and one bilateral report delivered to two principals at different delivery positions. A mutation that admits a row at publication instead of delivery, or at an equal timestamp beyond the actor's cursor, must fail. The visibility-relation fixture is also part of `GATE-SRC-FREEZE` (§11). **Dated-cut fixture (r6, §6.3; R6 review A item 2):** one correction admitted by the twin before the cutoff is dated visible to desk A before it and to desk B after it. With no cursor, A's non-simulation cut sees the correction and B's sees the earlier version. A third query with neither basis, a cursor offered with a `Dated` basis, and a cursor for another principal or generation each establish no actor eligibility. **Cut-identity fixtures:** a `TwinRecord` cut and an `Actor` cut at the same anchor and cutoff get different `EvidenceCutId`s, and so do two actors at different delivery positions; re-resolving a cut at its anchor reproduces its identifier; a `CivilInstant` in the repeated fall-back hour without offset or allowed-occurrence evidence refuses. **Recipient-projection fixture:** a hidden-only commit that changes the internal ledger head leaves the actor's result bodies, nested references, digests and continuation handles byte-equal until authorized delivery; the fixture checks the actual result bodies alongside the cut and cache assertions, and the producing session's access set (`producer_access`) still drives taint (§8.2). |
| `PO-EPI-3` | **DESIGN** A split, succession, geometry edit or scenario resource-ID reuse cannot silently retarget a Claim. Test stale span versions, unresolved links, a closed carrier component and a plausible wrong affiliate match. Roadbed verifies carrier coverage independently of mirror parity (C-B1-02/03). At M1, BD-0070 tests Gauge's scope and provenance checks on fixed synthetic receipts for all three §6.4 access arms. At M2, BD-0206 runs the Canadian continuation through the native §26, §17 and §§22–23 consumers, including the service, zero-charge and dropped-resource controls. BD-0208 consumes this continuation for the interswitching disposition of `GATE-REG-2` (r6, R6 review A item 1; was "the §6.4 three-country access fixture belongs here, including its Canadian interswitching arm through service and settlement"). |
| `PO-EPI-4` | **DESIGN** Mutate each field of the reality scope in turn. Promotion must fail for another estimand, support, vintage or role, or for an integrated result with one unqualified binding outcome. Verify envelope parity and hard-wired flags across surfaces. **Subject and specification fixtures:** an authentic same-scope receipt for a different evaluated subject (model A's prospective pass offered for model B at the same yards, vintages and role), an authentic receipt from a superseded gate specification, and a descriptive check with the same statistical target and kind as the confirmatory gate each fail promotion while still rendering at their actual scope and standing; a matched eligible control passes (§8.3). **Gate-use fixtures (r5; BD-0070 through the Gauge adapter, reusing BD-0050's cases):** passing receipts from unrelated runs offered for a registered same-run use fail promotion, and the joined-use control with matching runs passes. The pure port takes fixed `GateUseDecision` records; the production adapter resolves the actual §40.2 record. |
| `GATE-EPI-1` | **TARGET** Before M1 exit, all M1 temporal, identity, information-wall and envelope fixtures pass, and each planted mutation fails its intended check. For `PO-EPI-3`, this gate requires the Gauge checks on fixed receipts. The native Canadian continuation is required for the interswitching disposition of `GATE-REG-2` at M2 (r6). An integrity failure blocks the affected interface. |
| `KILL-EPI-1` | **DESIGN** A confirmed actor leak through a shared projection removes that projection from actor use. Serve the delivered-report materialization until the replacement passes the twin replay. |

- **HYPOTHESIS** `A-EPI-1` assumes an admissible lag bound can be established for some observation families. Test against effective-dated changes. Failed families retain open validity, with historical products scoped accordingly.
- **HYPOTHESIS** `GB-EPI-1` proposes a two-anchor replay for every dated-rights decision, showing which fact changed between the decision's information set and the revised historical reconstruction. Compare against hand-labelled delayed and corrected instruments. If the replay cannot attribute the discrepancy to a specific witnessed change, keep the two views without an automated explanation.
- **OPEN** `OPEN-EPI-1` belongs to Waybill and Roadbed. Admit a lag bound only after a versioned source-specific check against independent dated witnesses. Default to open validity and keep the release bracket as first-known evidence.

## 7. Gauge: evidence classes, knowledge states and the no-laundering rules

### 7.1 Doctrine and Brenner verdicts

- **DESIGN** Evidence class records how a claim was produced. Knowledge state answers what can be concluded. Colour records the strength and scope of a check. Their fields are independent of authority, access and licence.
- **DESIGN** Classification follows the functional. The track geometry, a report about siding presence and usable siding length can have different identifiability classes on the same span.
- **DESIGN** Prior-assisted contraction is never enough to mark a functional `Identified`. Qualification requires a check against indistinguishable configurations and, for transfer, independent evidence at the destination support.
- **DESIGN** Every role, scope and lane is fixed before use. Published aggregates, simulated analogues and model-derived outputs retain their origin through joins and rendering.

| Brenner anchor | Final verdict and consequence |
|---|---|
| B1 H-007, B1:154–162, B8 §1.1 | **DESIGN** Confirmed-provisional. Retain observed claims, constrained bounds and latent specs. Class III values enter simulations through scenario axes. |
| B4 H-003, B8 §1.4, C-B4-01 | **DESIGN** Confirmed-provisional, amended. Infer identifiable functionals on a resolution lattice. Keep the two-coordinate and swapped-segment county fixtures permanently. |
| B4 H-007, C-B4-03, B8 DR-4 | **DESIGN** Joint Fieldbook model remains ACTIVE. Rules plus empirical source-error models are the baseline until a sealed, independent, decision-relevant comparison passes. |
| B1 H-009, B8 CF-04 and OD-09 | **DESIGN** Confirmed-provisional. Attribution and taint are independent. ShareAlike has a physically separate store. Quarantine reaches excluded-source operating tags before evidence construction. |

### 7.2 Evidence classes and roles

| Class | Admission and railroad example |
|---|---|
| `Measured` | **DESIGN** Instrument observation with registered provenance, quality checks and an error model. A lidar height sample can enter at its measured support. A terrain elevation model is measured evidence of the ground surface, not of the rail. Rail grade is a `Derived` functional of Roadbed's `RailProfile` (§12.7, §13.3), which reconstructs rail elevation from terrain evidence, dated track geometry, `StructureInterval`s and compatible lidar classes. It carries that transform, its datum, support, smoothing scale, correlated error and alignment tolerance, and its unsupported intervals (E091, B1:865–870). Terrain sampled under a bridge or over a tunnel never enters as measured rail grade, so a level bridge over a valley cannot inherit the valley's slope (r7, DR OP-01; was "Grade derived from admitted samples carries that transform and its alignment tolerance", which did not separate terrain from rail support). |
| `Reported` | **DESIGN** A source made the assertion. Preserve the original scope, source kind and reporting basis. Form 71 train counts and a Form 55 system marginal are reported. An effective instrument is a typed reported source with a separately checked operative scope. |
| `Derived` | **DESIGN** Deterministic transformation with recorded inputs, units and a defined support mapping. For example, reconstruct a printed R-1 total or convert an admitted county emissions observation to inventory-allocated gallons under the documented factor. |
| `Estimated` | **DESIGN** Model-based quantity with an explicit error or uncertainty statement. A calibration receipt can change its colour within scope while its class remains `Estimated`. |
| `Imputed` | **DESIGN** A model, rule or donor supplies a missing item. Mark the missing original and method. Imputation can support a scenario or bounded sensitivity analysis under a guard. |
| `Synthetic` | **DESIGN** A designed, sampled or mechanically generated world quantity. Record the world, version and generator or event log. A file from the disclosure mirror has synthetic origin even when it is an exact copy of a report generated for that world. |
| `Assumed` | **DESIGN** A stated design or scenario input with no direct supporting observation. An assumed train mix stays inspectable and perturbable. |
| `Elicited` / `Assertion` | **DESIGN** Structured expert judgment carries its protocol and scope. Unreviewed agent or parser assertions remain candidates until checked against admitted source evidence. |

**DESIGN** Waybill owns the frozen `RolePlan`. Its key is a method version and regime paired with a frozen source slice, including release, support, selection, time cutoff and upstream dependency group. `Calibrate` can influence fitting, feature selection and tuning. `Validate` is sealed and scores a frozen artifact. `Monitor` resolves prospective targets with predictions committed in advance. Canonical mirrors of the same rows count as one evidence group. A method can train on earlier slices of the same series and score future slices as Monitor. A later role plan may admit retired observations for fitting. Receipts under the original plan retain their original roles and scope (B4:923–950, C-B4-03).

**DESIGN** In rolling-origin evaluation, freeze the refit procedure, slice boundaries and dependency rule before the campaign. At each origin, bind the actual fitted artifact and its input cut, and hold the scored outcome group out of every adaptive fitting step for that forecast; the scored target stays in `Monitor` for the forecast that predicted it. Earlier resolved groups may enter later fits under the frozen procedure, and each later forecast records its own input anchor and artifact. Role disjointness is checked per lineage group over concrete outcome slices, including the upstream closure of each mirror and revision, not per whole series, so a seasonal-naive baseline and an auditable learning curve remain possible. §21 consumes these slice-level assignments.

```rust
enum EvidenceClass {
    Measured, Reported, Derived, Estimated, Imputed,
    Synthetic, Assumed, Elicited, Assertion,
}

enum EvidenceRole { Calibrate, Validate, Monitor }

enum RoleBinding {
    Assigned { role: EvidenceRole, plan: RolePlanRef, slice: SourceSliceRef },
    NotEvidenceForFitOrScore,
}

enum About { Record, Rule, World }

enum EvidenceColour {
    Verified { witness: VerificationRef },
    Validated { receipt: QualificationRef },
    Estimated,
    Unrated,
}
```

**DESIGN** `Verified` means a certified enclosure or derivation about a record or a rule within its predicates. `Validated` means independently checked against the declared outcome, support and regime. Claims about the public world are capped at `Validated`. A point report can be replayed exactly as `About::Record` and support a noisy `About::World` claim. A validated forecast of that report is yet another estimand. Gauge owns the internal colour type and keeps frankensim types out of authority schemas (B4:699, 974–999, B8 CF-05).

**DESIGN** `EvidenceColour` is this enum and only this enum. Hump (§17) records the origin of a yard input as `YardDataBasis` (was a second `EvidenceColour` with `Synthetic | Estimated (digitized) | Partner`). Those values describe origin rather than the strength of a check, and they belong to evidence class (`Synthetic`, `Estimated`) and licence lane (Private, partner) here. The §8.6 type-index lint fails on a second definition of a Gauge type name.

### 7.3 Knowledge and identifiability

| Knowledge state | Meaning and rendering |
|---|---|
| `Identified` | **DESIGN** Admissible data distinguish the specified functional to its registered resolution and tolerance, or a direct artifact identifies its own as-recorded value. Show the measured or supported range and basis, including observation error. |
| `Bounded` | **DESIGN** The admissible feasible set supplies a meaningful enclosure. Show endpoints, open sides, and whether the basis is a rule or data. |
| `PriorAssisted` | **DESIGN** Report a permitted model-conditional interval or ensemble with contraction and sensitivity diagnostics. Decision use names the prior dependence and checks for a reversal. |
| `Unidentified` | **DESIGN** Admissible configurations induce the same joint observation law at the registered support while differing materially on the requested functional (structural observational equivalence; was "equal or indistinguishable likelihood", which a tie at the realized sample also satisfies). Preserve the equivalence witness and offer an independently supported aggregate, a bound or a refusal. Name the observation that could separate the configurations: more data of the same kind cannot. |
| `Unresolved` | **DESIGN** The available check can neither certify identification nor establish a counterexample at the requested tolerance, for example after an exhausted search budget, a sampling limitation or an unresolved model admission. Return any checked outer bound and the reason. The remedy may be a better solver, a wider model search or more time rather than new evidence (was folded into `Unidentified`). |
| `ScenarioAxis` | **DESIGN** A scenario spec can vary this coordinate using a declared range or generator. An individual draw may appear only on a synthetic path with the realization identity attached. |

**DESIGN** A separate availability status carries `Current`, `Unknown`, `Conflicted`, `Stale`, `NotObservable`, `Redacted`, or `NotApplicable`. An unidentified functional can be current as an assessment. A stale direct report can be identified as a historical record. A current operational projection shows a state instead of the stale number. The pinned historical query can still reproduce the old report. Redaction preserves the wall even in counts, explanations and repair hints.

**DESIGN** Crosswalk to §21's `IdentifiabilityVerdict` (H.2.3 row 45). §21 reports likelihood identification and prior diagnostics as separate fields; Gauge's knowledge state is the rendered conclusion. The mapping is fixed so that one field is never read where the other is meant. This crosswalk and its δ/κ definitions are the authority that §21.4 and Appendix E.6 cite.

| §21 `IdentifiabilityVerdict` | Gauge knowledge state | Note |
|---|---|---|
| `Identified` | `Identified` | Within the registered resolution and tolerance |
| `Partial` (supported but insufficient range, including a wide sample-compatible range with no structural witness) | `Bounded`, or `PriorAssisted` when a registered prior narrows the supported range | Prior contraction comes from `PriorDiagnostics`, never from the likelihood verdict. Its `variance_contraction` is δ, the variance reduction \(1-\sigma^2_{\rm post}/\sigma^2_{\rm prior}\) (§21.4 step 5). κ is the standard-deviation ratio \(\sigma_{\rm post}/\sigma_{\rm prior}=\sqrt{1-\delta}\). A threshold or rendering names which one it reads (worked values below) |
| `Unidentified` (witnessed structural ambiguity) | `Unidentified` | The `RestrictedWitnessRef` (`equivalent_pair`) is preserved |
| `Unresolved` (inadequate analysis or unfinished search) | `Unresolved` | Any checked outer bound is kept |
| — | `ScenarioAxis` | A scenario-spec choice, not an identification verdict |
| — | `Bounded` from a rule implication (§7.4) | A rule-implied enclosure carries the rule's premises, not an identification verdict |

| B1 attribute class | Gauge treatment |
|---|---|
| I — direct | **DESIGN** Admitted observations at their actual vintage and support. Direct physical evidence, a reported category and an instrument are different bases. A conflict is carried with its witnesses. |
| II — contracting | **DESIGN** Constraints and a latent spec with measured contraction where available. Render as bounded, prior-assisted or identified according to the functional certificate. A holdout and observed \(\kappa=\sigma_{\rm post}/\sigma_{\rm prior}\) describe performance without proving structural identification. |
| III — non-identifiable | **DESIGN** Constraints if available, a scenario axis for the missing coordinate and synthetic values only inside named realizations. Public block layout is a candidate example (B1:874–899, E092). |

**DESIGN** `frr-recon::ident` freezes tolerances, observation operators, error and selection models, and admissible model forms. Structural equivalence is tested against the entire observable law, not the likelihood at the realized sample. In a linear model with a fixed error and observation process, a feasible displacement in the exact null space of the operator that changes the functional by more than its tolerance certifies equivalence. In a nonlinear, discrete or censored model, verify the full equivalence witness across all admitted operators, including their masks and selection; search mark swaps, changes of reporting convention and boundary cases, and record checked optimization bounds or an exhaustive witness. A local Jacobian or near-null search only nominates candidates for that check. Separately, bound the functional and the paired decision differences over the likelihood-compatible set for the realized sample: a wide certified range is `Partial` unless a structural witness exists, and an unfinished search is `Unresolved` with its checked outer bound. That compatible set is a `SensitivityDomain` (§8.2) unless a registered `ConfidenceRegion` construction covers it, so a certified range over it states the functional's extrema on that domain and no coverage probability. Structural equivalence testing does not depend on that statistical label (r7, DR E01). Either range can support a decision interval or a coarser Claim, and a reversal across it yields the identified aggregate or decision interval. The three verdicts call for different repairs: more data of the same kind (`Partial`), a separating measurement (`Unidentified`) or more computation (`Unresolved`) (observational equivalence as defined by [Rothenberg 1971, *Econometrica* 39(3):577–591](https://www.econometricsociety.org/publications/econometrica/1971/05/01/identification-parametric-models)). Only an independent destination check can validate a transfer. These verdicts concern observational functionals. Two admissible mechanisms can induce the same observation law and still predict opposite responses to the same intervention, so an intervention effect needs its own identifying design (§10.5) (r7, DR E13).

**DESIGN** Region semantics (r7, DR E01). A certified enclosure proves the optimization result over the region it was given. It does not show that the true state lies in that region, or how often a decision certified over it is right. For an exactly specified \(Y\sim\mathrm{Normal}(\theta,1)\) the log-likelihood drop is \((\theta-Y)^2/2\). The default ε_L = 0.5 nat (D4 §21.3) therefore admits \([Y-1,Y+1]\), whose coverage is \(2\Phi(1)-1\approx0.6827\). A 95% region needs \(|\theta-Y|\le1.959964\), a drop of 1.920729 nat (half the \(\chi^2_1\) 0.95 quantile, 3.841459). At \(Y=1.1\) the 0.5-nat domain is \([0.1,2.1]\), so a sign decision is "positive over this sensitivity domain", while the 95% region \([-0.860,3.060]\) leaves the sign unresolved. At \(\theta=0\) the 0.5-nat rule calls the sign positive with probability \(1-\Phi(1)\approx0.1587\), against 0.025 for the 95% construction. The \(\chi^2\) calibration also fails off the regular case. With \(\theta\ge0\) and true \(\theta=0\), the 0.5-nat region covers with probability \(\Phi(1)\approx0.8413\). A joint two-functional 0.5-nat region covers with probability \(1-e^{-1/2}\approx0.3935\). For a discrete parameter (the `PO-EPI-6` tie) a \(\chi^2\) reference has no meaning. Fixed-drop regions therefore carry `RegionSemantics::Sensitivity` by default. A coverage claim needs a `ConfidenceRegion` whose construction is valid for its target functional or joint selection, its dependence (copy groups, §21.3) and its observation model, with the calibration receipt that shows it. A failed calibration turns the claim back into a sensitivity claim; the sensitivity analysis itself stays available. Arithmetic checked in r7.

**DESIGN Why.** In B7's jointly Gaussian counterexample, with independent Gaussian observation error, the only observation is \(X\), with error variance \(0.01\). Both prior variances are \(1\) and the prior correlation is \(0.99\). For \(Y\), the variance reduction is \(\delta=0.99^2/1.01\approx0.9704\), the posterior variance is \(1-\delta\approx0.0296\), and the posterior-to-prior standard-deviation ratio is \(\kappa=\sqrt{1-\delta}\approx0.1721\). \(\delta\) and \(\kappa\) are different fields (\(\delta\approx0.9704\) was once called "the contraction statistic" next to the standard-deviation ratio \(\kappa\)), and a rule that reads one where it expects the other draws the opposite conclusion. At fixed \(X\), moving \(Y\) leaves the likelihood unchanged. A threshold on contraction and a small shift of posterior median would both miss this. Keep \(\kappa\) and B4's variance-reduction \(\delta\) as separately named diagnostics and report the likelihood witness (B4:798–807, C-B4-01; §21.4).

### 7.4 No-laundering rules

| Rule | Normative check |
|---|---|
| `NL-1` | **DESIGN** A derivation inherits the weakest applicable colour in its required input closure, subject to its method, scope and `About` ceilings. A separate scoped qualification receipt may establish new standing for the functional it actually tested. A headline over an integrated result uses its binding inputs and outcome. |
| `NL-2` | **DESIGN** The producer operation and input evidence floor both survive composition. `Derived` records an operation. A transform over reported, imputed or estimated inputs cannot claim direct measurement. The evidence ordering is partial and depends on the target. Incomparable bases retain their tags without being coerced into a stronger class. |
| `NL-3` | **DESIGN** Attestation changes who stands behind a specified act. It cannot raise colour, turn an assertion into a measurement or enlarge support. A reviewer can create a separately sourced, independently checked Claim. |
| `NL-4` | **DESIGN** Calibration is local to the registered family, scope, method and admissible outcome record. A successful input forecast, exact derivation or similarly named category supplies no calibration to a downstream result. |
| `NL-5` | **DESIGN** Conjunction preserves required unknown, stale, conflicted and redacted dependencies. An independent observation can resolve a conflict by a new adjudicated claim. Non-observation becomes negative evidence only with a checked coverage and detection model. |
| `NL-6` | **DESIGN** A refusal is absorbing along its dependency path. A named fallback emits a new Claim with its own scope and evidence, names the refused antecedent and reruns guards. No default zero, midpoint or imputed value fills a refusal silently. |
| `NL-7` | **DESIGN** Confidentiality joins monotonically over effective read capabilities and lineage. Selection, comparison, fitted parameters, digests and human reviews inherit the restrictions of their producing session. |
| `NL-8` | **DESIGN** Calibration summaries and fallback state are computed from the resolved ledger, declared diagnostics and guard state. A caller cannot supply a passing score. Missing or ineligible evidence leaves calibration unearned. |
| `NL-9` | **DESIGN** Synthetic origin is absorbing on synthetic lineage. Disclosure-mirror rows, imitations of carrier filings, certified synthetic book samples and kernel KPIs never become `Reported` real-world data. |
| `NL-10` | **DESIGN** A publication bracket never becomes valid time. A source re-stamp with unchanged activity evidence never refreshes that activity's vintage. Apply §6.3 to both exact and censored bounds (C-B1-01, B4:1084). |
| `NL-11` | **DESIGN** ShareAlike taint never leaves its lane for Open use. Waybill joins taint from read capabilities, including comparison and training, and carries attribution separately. Open rebuilds are identical with restricted stores absent. Actual export artifacts face §11 review and OD-04. Mixed Private and ShareAlike remains internal (B1:903–919, CF-04). |
| `NL-12` | **DESIGN** NEI inventory-allocated fuel never becomes operator shares. An independently scoped scale and transfer test is needed for county GTM. The Class II/III length allocation supplies no density evidence. Shared-track operator shares require independent support and otherwise receive the registered refusal (C-B4-02). |
| `NL-13` | **DESIGN** Class I Form 55 train-miles remain system × month. A headquarters county column, a spatial join, a network allocation or agreement with R-1 cannot make the series a geographic observation (E085 with ERR-2, CF-09). |
| `NL-14` | **DESIGN** OSM operating tags sourced from employee timetables (ETTs), track charts or other excluded sources never enter as evidence. LIC-9 quarantine blocks fitting, validation, attestation, curation and export. Admitted physical tags stay ShareAlike (B1:917–919, OD-09). |
| `NL-15` | **DESIGN** Fit and confirmatory roles are disjoint within a method and regime. A mirror, rekey, copy batch or shared upstream dependency cannot become independent validation merely by appearing in a new file (C-B4-03). |

**DESIGN** A \(v\)-based rule inference must carry the applicable regime version, input speed semantics and exception predicates. Geometry Car includes the approved continuation exception in the §236.0(d)(2) fixture (C-B4-03). Rule Book (§26) supplies the versioned rule and keeps the Part 1145 vacatur in the docket history per ERR-4. A rule implication may bound an attribute. Promoting it to an observation would erase its premises.

### 7.5 Tests, assumptions and open decisions

| ID | Obligation, gate or kill |
|---|---|
| `PO-EPI-5` | **DESIGN** Property-test NL-1…15 over typed provenance graphs and every outward renderer. Mutate one required input, permission, role, observation vintage or synthetic origin at a time. Includes `PO-YC-1` and `PO-YC-5` (was B4 PO-B4-04 and PO-B4-09), with Waybill enforcing source admission. |
| `PO-EPI-6` | **DESIGN** The \(X,Y\) fixture asserts both diagnostics (\(\delta\approx0.9704\), \(\kappa\approx0.1721\)) and the invariant likelihood, and keeps \(Y\) prior-assisted at best. A direct independent observation of \(Y\) supplies a positive control at its tested tolerance. A two-segment equal-length county preserves county sum, density histogram and train counts under a tonnage swap with varying gross tons per train. If the preferred siding investment switches, retain the witness and emit a decision interval or supported aggregate. A separate truncated nonlinear search, forced to stop without a certificate or counterexample, must return `Unresolved` with its outer bounds. **Sample-tie control (BD-0157):** the observed measure is `Normal(theta, variance = 1)` with `theta` restricted to −1 or +1. At observed value 0 both values have equal likelihood and different observable laws, so with a tolerance below 2 and both values admitted by the sample rule the fixture yields `Partial`; a mutant that treats the tie as structural ambiguity fails, while the \(X,Y\) case still yields its structural witness. **Region-semantics fixture (r7, DR E01; review §6 suite case 1; BD-0157).** Exact `Normal(theta, 1)` at \(Y=1.1\): the 0.5-nat rule recovers \([0.1,2.1]\) under `RegionSemantics::Sensitivity`, with its exact coverage 0.6826894921 reported as a property of the rule, never as the claim's level. A registered 95% `ConfidenceRegion` (`ExactPivot`) recovers \(Y\pm1.959964\), and its `LikelihoodRatio` form derives the 1.920729-nat drop from level and df. The same numerical extrema under the two semantics produce different claim labels and renderer wording. The sign is "positive over the sensitivity domain" for the first and unresolved for the second. **Controls:** the boundary case \(\theta\ge0\) at \(\theta=0\) (coverage 0.841345) and the discrete tie above both refuse a `LikelihoodRatio` confidence label without a calibration receipt. A selection across two functionals consumes a `Joint` target or an explicit error allocation. **Mutants:** one labels the 0.5-nat domain "68% confidence" or "95% confidence", and one reuses a scalar profile region as a joint one; each must fail. |
| `PO-EPI-7` | **DESIGN** Withhold blocks by county or corridor with a registered buffer and source vintage. Plant a copied stale Form 71 batch across nominal split boundaries. It must fail the age/independence checks. On common held-out cases compare error against the minimum baseline error, including the \(0.20,0.30,0.40\) baseline and \(0.32\) challenger fixture from C-B4-03. |
| `GATE-EPI-2` | **TARGET** Before issuing an identified or validated `About::World` functional from public data (first at the M2 holdouts), catch all structural counterexamples (F-ID-1, F-ID-2, F-ID-3; §13) and role and lane mutations. Each issued receipt names usable holdout denominators and the regime sampled. Study gates in §21 set the per-functional thresholds. An exact public `About::Record` result can be `Identified` at its native scope on its own admission or parity witness, including the M1 R-1 cells under `GATE-YC-PARITY-01`. `PO-YC-1` rejects promotion of a World claim using that Record receipt (r6, R6 review A item 4; was "before issuing identified or validated public claims", which also blocked §7.3's direct-artifact rule and the M1 parity cells). |
| `GATE-EPI-7` | **TARGET** Adopted here from the §40 register (added by the integrator; MF-1, ID-12, ID-40). On every CI run from M0, no Claim with public support carries `ClaimType::Reconciliation` or "reconcile"/"reconciled" wording in receipts, renderer templates or generated docs. ID-40 bookkeeping uses pass. A planted public-reconciliation mislabel is caught, and the allowed bookkeeping case passes. **Receipt-resolution fixtures:** a real parity receipt presented as prospective evidence, a valid receipt for a different reporting population, and a public receipt labelled partner reconciliation each fail the corresponding promotion or rendering check, because the kind and scope come from the resolved receipt (§8.3); the ID-40 bookkeeping control still passes. Failure blocks the merge and relabels to parity, holdout validation or prospective scoring (§8.3). |
| `KILL-EPI-2` | **DESIGN** An indistinguishable counterexample invalidates identification at the affected support. Keep checked bounds or the next supported aggregate. Fieldbook retains a scenario axis and the rules-plus-error baseline where its stronger model fails. |

- **HYPOTHESIS** `A-EPI-2` assumes the registered model forms span the material observation conventions and allocation mechanisms for a functional. A held-out regime or an independently admissible counterexample expands the set and suspends the affected identification receipt.
- **HYPOTHESIS** `GB-EPI-2` proposes attaching a pair of observationally equivalent worlds to every important refusal that has a constructive witness. Compare evidence acquisition choices with and without the pair. Drop the automated probe ranking if the selected measurements fail to distinguish the pair at their advertised error.
- **OPEN** `OPEN-EPI-2` belongs to Yard Check and Fieldbook. Freeze tolerance and model-form admission on discovery worlds before opening holdouts. Default to bounds, a prior-assisted interval where defensible, or a refusal. Treat B4's contraction cutoffs as diagnostics.

## 8. Gauge: the universal Claim

### 8.1 Doctrine and Brenner verdicts

- **DESIGN** Each substantive subsystem output crossing a public or inter-subsystem boundary is a Claim or a typed artifact carrying its Claim references. The claim names a testable quantity at its actual spatial, temporal and population support.
- **DESIGN** Gauge applies the same contract to an exact calculation, a probabilistic forecast, a decision interval and a refusal. Units, evidence role, epistemic state and access remain inspectable in each rendering.
- **DESIGN** Licence, epistemic and authority gates have different witnesses. Passing one never bypasses the others.
- **DESIGN** Core arithmetic and event handling use typed local data. Claim construction occurs at declared boundaries, so an integer-millisecond event or mass-distance accumulation needs no extra per-event claim allocation.

| Brenner anchor | Final verdict and consequence |
|---|---|
| B8 CF-05 and CF-07 | **DESIGN** Scope the result and build refusals from `frr-core::refusal`. Private applied outcomes have separate exposure rules from actor-visible safety checks, evidence refusals and protocol failures. |
| B4:972–1000, B8 §1.4, C-B4-02 | **DESIGN** Evidence ceilings apply to distinct targets. County NEI fuel reconstruction precedes any GTM validation. Form 55 corrects only the system temporal marginal. |
| B8 CF-03 and CF-06 | **DESIGN** Typed events retain their detail. Exact mass-distance uses `i128` kg·mm accumulation. Paymaster owns the posting bridge and emits separate accounting certification evidence. |

### 8.2 Data model

**DESIGN** Estimand identity includes the quantity definition, unit basis, target population, statistic and source definition where the target is a report. Support identifies points, spans or an aggregate membership basis, plus the target time window. Vintage pins source releases, the knowledge anchor, activity periods, carrier/projection versions and, for simulated claims, the world and model versions. The core forbids ambient time and I/O in claim construction. Other subsystem types below are references.

**DESIGN** References to Waybill, Roadbed, Section Gang, Train Sheet, Roundhouse and Interlocking objects (`SubjectRef`, `SimCursor`, `DeliveryCursor`, `PrincipalRef`, `VisibilityRelationRef` and the like) are opaque versioned IDs or foundation wire values owned in `frr-core`. §35.2 permits `frr-claim → frr-core` and `frr-authz → frr-claim`, so `frr-claim` never imports a concrete type from an owning subsystem. It checks the references through caller-supplied evidence ports (`EvidenceRead`), and the domain crates retain the referenced objects. The combined Gauge and Interlocking envelope (§6.5) is a Cab composition; `frr-claim` owns only its epistemic fields. `PO-EPI-10` checks the actual Cargo and feature closure for reverse edges.

```rust
#![forbid(unsafe_code)]

struct ScopeKey {
    estimand: EstimandRef,           // Versioned definition, subject and About
    support: Support,
    vintage: VintageRef,             // Immutable input and effective-vintage manifest
    role: RoleBinding,
}

struct Support {
    space: SpatialSupport,
    target_period: PeriodRef,
    population: PopulationRef,       // Operators, directions and coverage mask
}

enum SpatialSupport {
    Point(SubjectRef),
    Spans(SpanSetVersionRef),
    Aggregate(AggregateRef),         // County, corridor, carrier system, O-D, named yard
}

enum Additivity {
    Extensive { measure: MeasureRef },
    Intensive { reducer: ReducerRef },
    Categorical,
    NonAdditive,
}

enum KnowledgeState {
    Identified(IdentificationRef),
    Bounded(BoundWitnessRef),
    PriorAssisted(PriorSensitivityRef),
    Unidentified(IdentificationFailureRef),
    Unresolved(IdentificationSearchRef),   // Check neither certified nor refuted (§7.3)
    ScenarioAxis(ScenarioSpecRef),
}

enum ClaimValue<Q> {
    Exact(Q),
    Interval { ends: Bounds<Q>, kind: IntervalKind },
    Quantiles(Vec<(CoverageLevel, Q)>),   // As-issued probability/value grid; no implied interpolation or tails (r5; §10.3)
    Distribution(DistributionRef),
    Ensemble { index: RealizationSpaceRef, artifact: ContentHash },
    Category(CategoryRef),
    Projected { value: Q, policy: ProjectionRuleRef, basis: ClaimId },
    StateOnly,
    Refused(Refusal),
}

enum IntervalKind {
    CertifiedEnclosure { region: RegionSemantics }, // Checked extrema over `region` only (r7, DR E01; was a bare tag)
    FeasibleSet { region: RegionSemantics },        // Attained by feasible witnesses inside `region`; outer range per §21.3 BoundStatus
    Credible(CoverageLevel),
    Predictive(CoverageLevel),
    Conformal { level: CoverageLevel, calibration: CalibrationRef },
}
// CoverageLevel was `Level`, which collides with Roadbed's resolution `Level { Macro, Meso, Micro }` (§12.5); see §8.6.

// r7 (DR E01): what a region over which extrema are computed means, kept apart from how they were computed.
// §21.3's BoundBasis and BoundStatus certify the numerical enclosure over the supplied region and nothing more.
enum RegionSemantics {
    Sensitivity(SensitivityDomain),
    Confidence(ConfidenceRegion),
    Probabilistic { law: DistributionRef, level: CoverageLevel }, // A credible or predictive set of a typed law; model-conditional
}

struct SensitivityDomain {           // Chosen by the analyst for sensitivity analysis; states no coverage of any kind
    rule: DomainRule,
    rationale: MethodCardId,         // Why this domain, for which decision (§21.3 method card)
}

enum DomainRule {
    LikelihoodDrop { max_drop_millinat: u32, profile_over: Vec<FunctionalDefinitionId> }, // §21.3 ε_L; 500 = 0.5 nat
    Registered { spec: ScenarioSpecRef },   // A declared box, scenario range or admissible-world set (§14.3)
}

struct ConfidenceRegion {            // A frequentist region with a registered coverage construction
    level: CoverageLevel,            // Nominal coverage of `target`, for example 0.95
    target: RegionTarget,            // The functional or joint selection the coverage is about
    construction: RegionConstruction,
    assumptions: Vec<AssumptionRef>, // Sampling model, dependence (copy groups), model form, regularity, boundary status
    calibration: CalibrationRef,     // Exact derivation or simulation receipt that establishes the coverage for this target
}

enum RegionTarget {
    Scalar { functional: FunctionalDefinitionId },
    Joint { functionals: Vec<FunctionalDefinitionId>, selection: SelectionScopeRef }, // Simultaneous over a selection
}

enum RegionConstruction {
    ExactPivot { method: MethodCardId },               // For example a known-variance Normal mean: Y ± z·SE
    LikelihoodRatio { drop_millinat: u32, df: u32 },   // The drop follows from level and df; never chosen freely
    Simulated { method: MethodCardId },                // Parametric bootstrap or test inversion, calibrated by simulation
}

struct Provenance {
    parents: Vec<ClaimId>,
    sources: Vec<SourceArtifactRef>, // Waybill §11: snapshot, field/row, upstream lineage
    transformation: Option<RecipeRef>,
    cut: EvidenceCutId,              // Eligibility for the actual computation (§6.3; was read_set: ReadSetRef)
    used_inputs: ReadSetRef,         // Exact information-bearing inputs used, including transform dependencies
    producer_access: ReadSetRef,     // Trusted LIC-3 capability read set of the production session (§11)
    witnesses: Vec<WitnessRef>,
}

struct LicenceScope {
    lane: LicenceLane,              // Open, ShareAlike or Private store of issue (§11.3)
    taint: Taint,                   // §11.3 lattice: ShareAlike and all applicable partner scopes (was TaintSet)
    attribution: AttributionSet,    // §37.3
}

struct Claim<Q> {
    id: ClaimId,                   // Hash of canonical body at construction; the body never changes
    scope: ScopeKey,
    plane: Plane,
    clocks: ClockStamp,
    unit: UnitRef,
    additivity: Additivity,
    class: EvidenceClass,
    colour: EvidenceColour,        // As assessed at issuance
    knowledge: KnowledgeState,
    availability: Availability,    // As assessed at issuance; use-time status is in UseAssessment
    value: ClaimValue<Q>,
    provenance: Provenance,
    licence: LicenceScope,
    access: AccessScopeRef,
    authority: AttestationRef,
    uncertainty: Option<UuTerm>,   // Required on decision-facing claims, §9
    calibration: CalibrationStatus, // As assessed at issuance
    checks: Vec<CheckReceiptRef>,  // Check receipts cited by this Claim; each kind resolves from its receipt (§8.3)
    validity_domain: ValidityDomainRef,
    guards: GuardReceiptSet,       // Issuance-time guard witnesses
    refusal_codes: Vec<RefusalCode>,
    supersedes: Option<ClaimId>,
}
```

**DESIGN** Fields are private in the authority type. An authorized source constructor makes an immutable leaf. A derivation constructor computes class, evidence floor, lane, validity and guard requirements using the complete provenance closure. An evaluator can attach a receipt to a new Claim only after matching its exact scope. A refusal is a result variant without a numeric field.

**DESIGN** `Provenance` resolves three sets at Claim issuance (was two, with the cut's could-read scope driving taint). `cut` fixes the inputs eligible for the recipe, principal, role and cutoff. `used_inputs` names the information-bearing inputs actually consumed, including inherited data and transform dependencies; it serves reproducibility and the §6.3 cutoff check, and construction fails when a claimed used input lies outside the resolved cut. `producer_access` is bound by Waybill's production adapter to the capabilities of the actual job, agent or attestation session (LIC-3, NL-7). Taint and confidentiality join that set and inherited lineage, even when the authorized query excluded those inputs or the producer did not use them, because a narrow query cut cannot show which session produced a result. An unproved producer access set cannot earn an Open claim. Current retrieval checks the resulting restrictions separately. A clean-lane alternative is recomputed by a genuinely restricted producer over admissible inherited inputs (§11). The three digests are recorded. An unused input still taints the output without becoming a purported dependency of a fitted artifact, and the smaller used set gives an agent a shorter, more relevant explanation of how a result was produced.

**DESIGN** The canonical Claim body records only issuance-time assessments and witnesses, so a historical result never changes under the same `ClaimId`. Freshness varies with the query and the instant of use, redaction with the principal, and a monitor can suspend a qualification after issuance. Use-time guards therefore return a separate `UseAssessment` that references the Claim ID and the requested evidence cut (an `EvidenceCutId`, which fixes the anchor), principal, purpose and scope. A correction or a new evidentiary assertion creates a new Claim with a `supersedes` link; a monitor alarm creates a new assessment, not a cascade of reissued Claims, and existing Claim IDs keep their historical meaning.

**DESIGN** The service resolves each Claim use into one of two contexts (`UseContext`). **Historical replay** reproduces the recorded assessment at its original evidence cut and pins the original assessment inputs. Retrieval and disclosure of that replay are still checked against current authorization, and a historical assessment is never eligible as a current decision input or effect preflight. **Current use** carries the evidence cut plus a trusted context: the authenticated principal and capability scope, the authorized purpose, the applicable delivery and permission revisions, the authorized dependency heads, the evaluation instant and the qualification-ledger position. The service resolves that context from the committed views for the request. Gauge takes it as explicit input, because the core forbids ambient time and I/O, and evaluates freshness at the supplied evaluation instant. A caller-supplied anchor or principal reference cannot select an older permission or qualification state for current use. A new effect use rechecks the current qualifying dependencies, including its exact binding qualifications, and §29.7 rechecks them, with the revisions its preflight consumed, at its send boundary.

**DESIGN** Immutable closure summaries may be cached by the canonical input DAG and transformation revision. A current-use cache key additionally binds the Claim, the full evidence cut, the authenticated principal and capability scope, the purpose, the expected scope, the requested lane, the applicable dependency-head versions, and the permission, policy, guard and qualification-ledger revisions. Each guard with a time dependency returns the stability interval that contains the evaluated instant and is bounded by the next change in either direction: report freshness, grant activation or expiry, and receipt applicability (`GuardWitness::stable_during`, §8.6). A cached successful verdict and its static witnesses are reused only inside the intersection of those intervals with an unchanged key (was: only before the earliest expiry). Refusals and guards with an unknown stability horizon run fresh at the current instant. A cache hit rebuilds the `UseAssessment` with the actual evaluation instant, so a new receipt never carries the earlier assessment time. The uncached guard is the reference for the authorized result, and historical retrieval still replays its original assessment. This bounds the work on a cache hit to a context comparison and an interval check, so a current view never forces a full graph walk. Cab exposes only the permitted projection of closure metadata (§6.5). A benchmark compares cold and warm closure checks on a shared-input report batch and reports nodes visited, time and memory (HYPOTHESIS until measured).

**DESIGN Why.** Every revision in a revision-only key (the earlier design) can stay constant while a report ages past its freshness limit, a grant reaches its stated expiry or a dated grant starts. An upper expiry bound alone also lets a success assessed after a grant starts be reused for an earlier trusted instant, and parallel requests reach the cache in either order. A key without a two-sided interval would return an answer the uncached guard would not give, and a suspension fixture that only exercises a ledger change would not catch it (`PO-EPI-10` activation and reverse-order fixtures).

**DESIGN** Dependency heads (r5, R5 review A item 4). Elapsed time is not the only way a warm answer goes stale: a required input can be corrected at the **same** evaluation instant while the permission and qualification ledgers stay unchanged, and the named cut still reproduces the old answer. Current use therefore pins the authorized dependency heads for the Claim's requested support (`CurrentUseView.dependency_heads`). A store adapter resolves them at a trusted committed anchor, under the current principal's delivery projection, so an actor-side evaluation sees only delivered changes (CF-02). The guard checks the immutable closure's required versions against those heads, reusing the same closure summary. An applicable correction, withdrawal or supersession makes the affected use `Stale` or `Conflicted`. A new vintage for another period or support leaves it eligible under the same guards. Where these heads bind a release, the resulting preflight revisions join the §29.7 send-boundary recheck. Historical replay is unaffected: it keeps its original cut and inputs. FrankenMining's INV-013 dependency index marks superseded versions stale on read in the same way. Gauge adds the principal-specific projection.

```rust
trait ClaimGuard {
    fn check(
        &self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Refusal>;
}

struct ClaimUse {
    cut: EvidenceCutId,              // Resolves to the anchor, visibility, lane and role plan of §6.3 (was anchor + InformationCut)
    principal: PrincipalRef,         // For current use, the authenticated principal from UseContext::Current
    purpose: UsePurpose,             // Render, export, decision input or effect reference
    expected_scope: ScopeKey,
    requested_lane: LicenceLane,
    context: UseContext,             // Resolved by the trusted service; never deserialized from a caller's request
}

enum UseContext {
    Historical { assessment: AssessmentRef },                     // Replays the recorded UseAssessment
    Current { view: CurrentUseViewRef, evaluated_at: UtcMillis }, // Committed permission, delivery and ledger revisions
}

// Use-time answer. It references the immutable Claim and never mutates it.
struct UseAssessment {
    claim: ClaimId,
    use_at: ClaimUse,
    freshness: Availability,              // Original assessment for replay; at evaluated_at for current use
    redaction: RedactionRef,              // Principal-specific projection
    qualification: QualificationStateRef, // Monitor and ledger position of the original assessment, or of the current view
    witnesses: Vec<GuardWitness>,         // Static evidence, reused only within the common stability interval
}

trait EmitClaims {
    fn claim_refs(&self) -> &[ClaimId];
}
```

**DESIGN Why.** An interval for a sum can be tighter than the intervals for its components. A density-class label has no additive meaning, and route gross tons and per-track gross tons have different support conventions (B4:765–776, 569–576). A `Projected` value retains the distribution it came from and the point-selection rule. This allows Paymaster to use an authorized point amount while Cab preserves the interval, and prevents aggregation of marginal medians as if they were an additive joint outcome.

**DESIGN** Fixed-shape projections (r7, DR E08). This section's variant lists are the closed vocabulary that every fixed-shape view of a Claim consumes: §27.12's Gymnasium encoder, Cab tables and any tensor export. Ordinals are stable within a schema version. A new variant bumps the version and never reuses an ordinal. §27.12 owns the concrete layout (`frr.claim.proj/1`) and its native-versus-annex parity (`PO-GYM-16`). This list is its single source, and a policy artifact whose recorded projection version does not match is refused with RC-620 (CO7-I5-5 (a)). Before r7, §27.12 used a universal `Box` of shape (3,) for point and interval, which assumed every Claim has a point and one interval meaning.

```rust
#[repr(u8)] enum ValueTag { Exact = 0, Interval = 1, Quantiles = 2, Distribution = 3, Ensemble = 4, Category = 5, Projected = 6, StateOnly = 7, Refused = 8 }
#[repr(u8)] enum KnowledgeTag { Identified = 0, Bounded = 1, PriorAssisted = 2, Unidentified = 3, Unresolved = 4, ScenarioAxis = 5 }
#[repr(u8)] enum IntervalTag { CertifiedEnclosure = 0, FeasibleSet = 1, Credible = 2, Predictive = 3, Conformal = 4 }
#[repr(u8)] enum RegionTag { Sensitivity = 0, Confidence = 1, Probabilistic = 2 }
```

A conforming projection carries the value tag, a presence mask with one bit per slot, the knowledge tag, the interval and region tags and the level where the variant has them, the age derived from `availability` and the clocks, the unit and scale, and the calibration status and guard flags. Slot rules:
- A point slot is filled only for `Exact` and `Projected`. A `Projected` value also records its `ProjectionRuleRef`.
- `Interval` fills its two ends and never gains a midpoint or mean.
- `Quantiles` fills only the as-issued levels, with no tails and no mean.
- `Distribution` and `Ensemble` summaries come only through a registered projection rule that the projection records. An unsupported summary stays absent.
- `Category` fills its registered category code and no numeric value.
- `StateOnly` and `Refused` have no numeric slot. `Refused` carries its `RefusalCode`.
- An exact zero and an absent value differ in the mask. A NaN or zero sentinel never carries meaning.

A projection may lose information only by its registered rule. Two Claims that differ in any tag never map to the same feature vector. Every learned policy artifact records the projection version it was trained and evaluated under (`PO-EPI-8`).

### 8.3 Guards and refusal families

| Guard check | Failure behavior |
|---|---|
| **DESIGN** Anchor, delivery and vintage. Resolve the full input DAG against the named anchor and actor cutoff. Check availability, staleness, effective basis and authorized projection. | Render the permitted state or refuse. Old anchors remain replayable later. Current views compute staleness from committed dependencies. |
| **DESIGN** Support and arithmetic. Match estimand, unit, calendar, reporting perimeter, convention, extent and counting basis. Each extensive reducer proves its contributions disjoint at the counted object or event (§10.2). Each ratio reducer carries a compatible numerator and denominator and divides the sums once (was: "registered weighting for intensive values"). A printed ratio can be reproduced at record support under the publisher's own formula; pooling it as a world functional needs compatible components and a positive denominator. | Refuse unproved overlap, mixed basis, mixed supports or an unsupported reduction. Keep the native-scope Claims and show the missing mapping or component. Exact conservation failures go to the owning subsystem and discrepancy register. |
| **DESIGN** Identifiability, uncertainty and applicability. Check the structural witness, regime, admissible prior use and exactly one decision-facing UU term. Evaluate the decision over the full applicable interval. | Return the supported bound, coarser function or explicit refusal. Outside the area of applicability, drop the transfer claim. |
| **DESIGN** Licensing, walls and disclosure. Check the principal, effective read set, export lane, excluded/quarantined sources and policy-constrained precision. | Refuse or compute an independent clean-lane alternative through its own inputs. OD-05 defaults to density class only for public segment density, with no operator split. OD-06 applies the broad vulnerability self-limit as project policy (ERR-3/5). |
| **DESIGN** Qualification and effect reference. Resolve the §21 qualification and, where a gate governs the promotion, the exact registered §40.1 gate use for the requested subject, scope, regime and purpose. Each selected check still needs an authorized pass of its registered specification, with its producer (the service that measured) and evaluation manifest (what was measured) resolved and verified. Promotion additionally requires the passing `GateUseDecision` (§40.2) for that use, which carries the registered receipt relationship when several checks are required (`EvidenceRead::verify_gate_use`), plus live monitors and eligible binding inputs. A parity pass on one leg therefore cannot promote a use whose other required legs are unearned, and two individually valid receipts from different runs cannot satisfy a same-run use. An artifact digest, or a frozen refit procedure with its admitted origin-level artifacts, defines the subject, so a rolling refit need not fix one parameter set for every week. Recheck at use and project only authorized receipt fields. `PO-EPI-4` holds the subject, specification and gate-use fixtures (r5, R5 review A item 1; was "an authorized passing check of the registered gate specification", with no gate-use predicate). | Emit `no-claim` or refuse the requested decision use. Each individual check can remain visible at its own scope and standing, and Cab explains which check or relationship leaves the use unmet. Release is governed separately by §29 and never follows from a successful Gauge check. |

**DESIGN** Check kinds (MF-1). When a Claim cites a check, its `CheckReceiptRef` resolves to a §39.2 `ClaimType` independently of evidence class, role and colour: the same R-1 cell can appear in a parity check and in a fitting slice. Known answer, public parity, public holdout validation, prospective scoring, partner reconciliation and performance stay independently traceable. `Reconciliation { partner }` requires admitted partner operating records (the M-P lane). "Reconcile" wording is otherwise reserved for bookkeeping between ledgers, receipts and books (ID-40). §39.2 owns the `ClaimType` registry, and `GATE-EPI-7` (§7.5) checks typed receipts and renderer wording, including a planted public-reconciliation label and an allowed bookkeeping case.

**DESIGN** One authoritative check record. §39.2 owns the semantics and wording of `ClaimType`. Its shared wire type, and the opaque `CheckReceiptRef`, live in `frr-core`, because §35.2 allows `frr-claim → frr-core` and places `frr-harness` above the pure crates, so Gauge cannot import §39.3's obligation-registry enum without a reverse edge. The §39.3 obligation registry and the §40.2 receipt use one declared mapping from §40.2's `CheckKind`: `KnownAnswer`, `Parity`, `Reconciliation` (partner only) and `Performance` map to their namesakes; `Holdout` and `Prospective` map to `ValidatedScoped(PublicLeg::Holdout)` and `ValidatedScoped(PublicLeg::Prospective)`; `Integrity` (engineering and ID-40 case (b) bookkeeping) and `DecisionEvidence` have no MF-1 claim type. Gauge resolves a reference through `EvidenceRead` to the immutable receipt identified by its digest, and the receipt, not the reference, supplies the kind, specification, producer, evaluated subject, scope and result. Receipt promotion checks all six, plus the applicable evidence role and lane; only an authorized, passing check of the expected specification and subject is eligible for promotion, while every other successful check still renders at its actual standing. A renderer derives its claim type from that verified resolution, and any display copy it carries must match it.

**DESIGN** Guarantee kinds (r7, DR EX-04). A check kind says which evidence leg a receipt belongs to. A guarantee kind says what the value guarantees about its stated object and scope. `frr-claim` derives the guarantee kind from the value variant, the interval and region semantics and the resolved receipts, by the table below. It is never a free field, for the same reason `ClaimType` is not. Renderer verbs, release claims and §40 consumers resolve to it, so an enclosure over a sensitivity domain cannot be worded as confidence, and an enforced cap cannot be worded as a loss bound.

```rust
enum GuaranteeKind {
    ExactIdentity,          // Arithmetic, bookkeeping or counted identity on a sealed or certified record (ID-40 case b)
    DeterministicEnclosure, // Checked numerical enclosure over a stated region; silent on the region's coverage (§7.3)
    StatisticalCoverage,    // A ConfidenceRegion, or a Conformal level, with its calibration receipt
    EmpiricalValidation,    // A scored §39.2 check (holdout, prospective, partner) at its evaluation scope
    ModelConditional,       // True of a declared model, prior or world family only: Credible, PriorAssisted, synthetic truth
    PolicyBound,            // An owner-selected or enforced limit (an OD cap, a reservation); not a bound on loss or outcome
}
```

| Source in the Claim | Guarantee kind | Permitted wording |
|---|---|---|
| `Exact` with an identity or count witness | `ExactIdentity` | "is" at its scope |
| `CertifiedEnclosure` over `Sensitivity` or `Registered` | `DeterministicEnclosure` | "lies within … over the stated domain", with the domain rule |
| `CertifiedEnclosure` over `Confidence`, or `Conformal` with calibration | `StatisticalCoverage` | "with level L confidence" or "at level L", with its target |
| A Claim whose standing comes from a passing §39.2 receipt | `EmpiricalValidation` | "scored" or "validated (scoped)", with the receipt scope |
| `Credible`, `Predictive` without calibration, `PriorAssisted`, or `Synthetic` origin | `ModelConditional` | "in the model" or "under the prior", with the model or world named |
| An enforced cap, reservation or owner limit | `PolicyBound` | "is capped at" or "is reserved up to", never "cannot lose more than" |

A Claim with several bases reports each, and its headline uses the weakest. **Exposure receipts (D8 §29.6 `ExposureBoundReceipt`; r7, CO7-I5-5 (e)):**
- `DeterministicBound` → `DeterministicEnclosure` over the receipt's support and horizon. A headline about realized loss also carries `ModelConditional`, and the weakest basis governs.
- `CalibratedRiskLimit` → `StatisticalCoverage` only with its calibration receipt, otherwise `ModelConditional`.
- `BudgetEstimate` → `ModelConditional`.
- The reservation itself → `PolicyBound`.

The derivation and wording fixtures are in `PO-EPI-8`. §39.2's renderer-wording lint applies this table beside its `ClaimType` wording.

**DESIGN Why.** A free `kind: ClaimType` next to the receipt digest (the earlier design) would let a correct digest travel with an incorrect relabelling of its contents, for example a parity receipt presented as prospective evidence, and only matching words in Markdown would catch it. A single wire definition also lets one resolved receipt be reused across a batch of Claims. Kind and scope alone still allow substitution: model A's prospective pass at the yards, vintages and role expected of model B, or a descriptive check with the same statistical target and kind as a confirmatory gate. `specification` and `evaluated_subject` close both.

```rust
// frr-core owns the wire type (§35.2); §39.2 owns its meaning and permitted wording.
// pub enum ClaimType { KnownAnswer, Parity, ValidatedScoped(PublicLeg), Reconciliation { partner: PartnerId }, Performance }
// pub enum PublicLeg { Holdout, Prospective }
// §40.2's CheckKind maps onto Option<ClaimType> through the one declared table above.
struct CheckReceiptRef {
    receipt: ContentHash,           // Digest of the immutable GateReceipt or check receipt (§40.2); carries no kind
}

// What EvidenceRead returns for a CheckReceiptRef. Every field comes from the receipt itself.
struct ResolvedCheck {
    receipt: ContentHash,
    kind: Option<ClaimType>,        // None for Integrity and DecisionEvidence receipts
    specification: ContentHash,     // §40.2 registered gate/spec/check tuple, or a registered non-gate check
    producer: ProducerRef,          // The receipt's measured_by and execution receipt (§40.2)
    evaluated_subject: ContentHash, // Subject from the verified evaluation manifest linked by the execution receipt
    scope: EvaluationScopeRef,      // §40.2 EvaluationScope: estimand, support, vintage, role and lane
    result: VerdictRef,             // §40.2 Verdict
}
// The §39–§40 adapter populates these fields from the original receipt and execution manifest, reusing
// §40.2's evidence links and the one ClaimType definition.
```

| `frr-core::refusal` family (ID-42; §31.7 owns the registry) | Meaning and routing |
|---|---|
| `RC-1xx` | **DESIGN** Domain law known to the actor, including conservation, incompatible quantity basis and invalid support operations. |
| `RC-2xx` | **DESIGN** Evidence or applicability, including `RC-201` for an unidentified functional or unsupported domain and `RC-202` for unsupported shared-track attribution (was B4 FRR-REF-201/202). |
| `RC-3xx` | **DESIGN** Authority and walls, including a cross-company request or missing release authority. |
| `RC-4xx` | **DESIGN** Safety-semantic checks on actor-visible state, including `RC-402` for a duty-hours check on delivered timekeeping (was B3 FRR-REF-402). Actual duty-interval compliance and private actuation outcomes stay with the kernel and authorized report path (`RC-7xx`). |
| `RC-5xx` | **DESIGN** Integrity and sequencing, including stale anchors and digest failures. |
| `RC-6xx` | **DESIGN** Gym protocol, including `RC-601` for a step on an ended world (was B3 FRR-REF-601 and B2 native 110), `RC-608` for a commit against a stale belief revision, `RC-609` for an idempotency key reused with a different payload, and `RC-610` for a fork injection before the committed frontier (App. B.6). |
| `RC-7xx` | **DESIGN** Private actuation outcomes (ID-42, §31.7), for example `RC-720` for hours of service on actual duty. They are never returned to an actor. The authorized evaluator or trainer channel receives the outcome, and the actor learns its consequences through scheduled reports (S-10). |
| `RC-8xx` | **DESIGN** Qualification, including a missing committed request, sealed evidence access or a claimed promotion without a receipt. |

**DESIGN** CF-07 makes the registry the source for normative codes, message and exit mappings, guards and surface tests (B3:565–578, B7 CF-07). Native event outcomes map through it at the authorized boundary. An indeterminate effect receipt belongs to the §29 receipt-reconciliation path (bookkeeping between receipts, ID-40 case b) and preserves its idempotency key. Refusal details and repair references derive from the same principal-visible anchor as the request. A code, candidate count, hidden Claim ID or proposed repair must not disclose private actuation state.

### 8.4 Worked Claims at railroad support

| Claim | Representation and what can pass |
|---|---|
| County GTM | **DESIGN** The source leaf identifies the released NEI county/SCC row, species and units, if admitted. Derive inventory-allocated fuel in gallons with the published factor and note the activity-pattern vintage separately from the fuel inventory year. A distinct county × year Class I gross ton-mile (GTM) estimate uses a versioned fuel-intensity scale in gal/GTM, with transfer uncertainty. It remains `Estimated` until independent evidence checks both scale and the county integral. One accident point can audit a point or a convention, and has insufficient support for the county test. A request for operator shares returns `RC-202` unless separately supported (B4:294–305, 579–594, C-B4-02). |
| Segment density class | **DESIGN** Request year × versioned segment under a registered track/route convention and bin definition. A joint ensemble may give one persistent class while its continuous tonnage varies. Demonstrate the class survives admissible track assignment and likelihood perturbations, then score against independent support in the applicable regime. If a bin edge can be crossed, render the bounded candidate classes or the supported coarser aggregate. OD-05 governs publication. R-1 Schedule 720's system histogram supplies distribution constraints (E087, B4:815–850, C-B4-01/03). |
| Siding usable length | **DESIGN** Record admitted mapped geometry, Form 71 crossing observations and any independent length observations as separate inputs. Schedule 700 supplies a system total with its own reporting basis. A class II usable-length latent can emit bounds or a prior-assisted interval with vintage and holdout. A class III latent emits a scenario axis. A sampled length in mm has `Synthetic` origin and a realization key. It cannot back a real operating clearance (B1:430–440, 874–899, E087, E092). |
| Sealed-world kernel KPI | **DESIGN** An illustrative Shortline-1 KPI counts car connections completed within the trip-plan window over one sealed episode, with the denominator of eligible connections defined at registration. Its receipt names the world, committed frontier and typed event log. A checked count can be exact for that episode, with `Synthetic` origin, evaluation access and `reality: no-claim`. An actor receives a delivered trip-plan report with its own lag. A policy comparison uses paired worlds and a separate score Claim (B2:984–989, B3:519–532, B8 §4). |

### 8.5 Interfaces, tests and open decisions

**DESIGN** Waybill emits reported and measured leaves. Roadbed writes dated identity and span claims. Fieldbook emits constrained latents and realization references. Train Sheet, Trip Plan, Hump, Section Gang, Rail Mill and Extra Board issue typed period summaries, feasibility receipts and prediction claims at their declared boundaries. Tariff, Paymaster, Train Order, AFE and Rule Book issue commercial, book, counterfactual, capital and rule claims with those inputs. Roundhouse, Interlocking and Cab preserve the references in observations, proposals, scorecards, draft and release receipts. §23 owns book commits and certification. Gauge records what the receipt establishes.

| ID | Obligation, gate or kill |
|---|---|
| `PO-EPI-8` | **DESIGN** Each registry output has a canonical claim projection or typed artifact with resolvable claim references. CLI, MCP and TUI projections preserve the same scope and authorized state. Plant a raw KPI, mismatched unit and unsupported midpoint after refusal. **Fixed-shape projection fixture (r7, DR E08; §8.2).** Encode through the registered projection: an exact zero and a missing value; a `StateOnly` and a `Refused` Claim; an interval with no point; a three-level quantile grid; and two numerically identical intervals, one `CertifiedEnclosure` over a sensitivity domain and one `Credible(0.80)`. Zero and missing stay distinct. `StateOnly` and `Refused` round-trip with no numeric slot. The interval gains no mean and the grid gains no tail or mean. The two identical intervals yield different feature vectors. **Mutants:** the r6 (3,) point-and-interval encoder, a NaN sentinel for missing, and a midpoint filler; each must fail. **Guarantee-kind fixture (r7, DR EX-04; §8.3).** An interval-only Claim coerced into a point fails. A sensitivity-domain enclosure rendered with confidence wording fails. An enforced reservation rendered as "cannot lose more than" fails (§29.7's exposure receipt owns that claim). The correctly worded controls pass. |
| `PO-EPI-9` | **DESIGN** The refusal registry exhaustively maps native results and rejects ambiguous outward mappings. Exercise protocol, visible duty check, hidden actuation outcome and unknown release receipt separately, including the CF-02 twin test. |
| `PO-EPI-10` | **DESIGN** The four worked Claim fixtures exercise provenance closure and scope mutation. Alter source support, vintage, lane, target convention or world ID. Require a refusal or scope-appropriate demotion. Warm a successful use check, then suspend its qualification and retry the same Claim ID for a new use: the new use fails, historical replay keeps its original assessment, and the cached and uncached guards agree. **Resolved-cut fixtures:** two same-anchor requests that differ only in role plan or lane ceiling produce different admissibility results on both the cold and the warm path; a claimed used input outside the resolved cut fails `Provenance` construction; an eligible, readable but unused input still taints the output. **Producer-access fixture:** identical public inputs and query cut run in an Open-only session and in a session with an additional ShareAlike capability; an unused restricted input changes taint only in the broader session, a producer that consumes a restricted input excluded by the cut fails construction in either session, and warm and cold paths give the same disposition and preserve recipient projection (§6.5). **Counting-basis fixtures (§10.2):** the EP 724 train-speed and cross-border shipment known answers, through the pure reducers. **Elapsed-time fixtures:** warm a current view immediately before a report's freshness limit or a grant's expiry, then advance the supplied evaluation instant to the boundary with no new ledger commit; cached and uncached current reads must agree on the expired disposition. Assess immediately before a grant's activation and retry at activation, and evaluate a trusted earlier instant after warming a later one; fresh and cached dispositions and their recorded assessment times must agree. A point-only guard (no stability interval) must run fresh. Repeat with a historical cut, a different purpose and a second principal on the same public evidence. An authorized auditor can still replay the original receipt, and a principal that lost retrieval rights receives only the permitted refusal. A caller-supplied `UseContext` or older anchor cannot select a superseded permission or qualification state. **Dependency-head fixture (r5, §8.2; BD-0023):** warm a current guard, then replace a required right without changing the clock or the qualification ledger. The old current decision use must fail, the authorized historical replay must survive, and the actor's projection must stay byte-equal for an unrelated or undelivered correction. A new vintage for another week leaves the use eligible. Check the actual Cargo and feature closure of `frr-claim` for reverse edges (§35.2), and check that Gauge, Geometry Car and the receipt renderer share the one `frr-core` `ClaimType` wire definition without Gauge importing `frr-harness`. |
| `GATE-EPI-3` | **TARGET** Before Cab's M1 proof, every registered substantive output in the vertical slice passes claim and refusal parity. Four worked examples pass on labelled fixtures, including both an eligible narrower result and a refused stronger request. |
| `KILL-EPI-3` | **DESIGN** Withdraw a renderer or convenience reducer when it drops evidence scope or emits a value for a refusal. Keep the canonical Claim payload and its accessible provenance. |

- **HYPOTHESIS** `A-EPI-3` assumes the Claim boundary can preserve exact semantics without hot-path allocation. Measure traced and untraced replay on the same event log. If full per-event materialization is the limiting cost, use content-addressed batches with per-item witnesses at the boundary.
- **HYPOTHESIS** `GB-EPI-3` tests whether a scope-restricted Claim graph answers “which input would change this choice?” faster than reproducing a whole study. Seed a single binding stale vintage behind many unrelated references. Fail the interface if the old input is missed or the returned explanation crosses the principal wall.
- **OPEN** `OPEN-EPI-3` belongs to Gauge and Cab. Freeze canonical encodings after cross-surface tests of interval endpoints, large integer money and mass-distance values, state-only claims and nested provenance references. Default to typed references and exact unit encodings.

### 8.6 Type index for the Part II sketches

**DESIGN** Every type name used in a Part II Rust sketch is either defined in Part II or names its owner below. Every `*Ref` and `*Id` is an opaque, versioned wire value: `frr-claim` stores and compares it, and resolves it only through `EvidenceRead`. Plan-check (§44.4) resolves each type name in a sketch to a definition or to a row of this index. A name with neither fails, and so does a second definition of a Gauge type name elsewhere (was the case for `EvidenceColour` in §17, §7.2, and `Level` in §12.5).

The Gauge-owned types that the earlier sketches named without defining:

```rust
enum Availability { Current, Unknown, Conflicted, Stale, NotObservable, Redacted, NotApplicable } // §7.3

enum UsePurpose { Render, Export, DecisionInput, EffectReference }

enum CalibrationStatus {
    Unearned,                                          // NL-8: missing or ineligible evidence
    Descriptive { scores: ScoreReceiptRef },           // Scored, with no confirmatory receipt (§10.5)
    PendingConfirmation { enrolled: ScoreReceiptRef }, // Enrolled; information or dependence contract still short
    Qualified { receipt: QualificationRef },
    Suspended { receipt: QualificationRef, alarm: ClaimId }, // A §10.4 monitor alarm, for new uses only
}

struct GuardWitness {
    guard: GuardId,                 // A registered guard: a §8.3 row or a G-<AREA>-n guard (ID-24)
    revision: GuardRevisionRef,
    outcome: ContentHash,           // Digest of the checked inputs and the result
    stable_during: Option<Bounds<UtcMillis>>, // Unbounded ends allowed; None: valid at this instant only (§8.2; was expires)
}

struct GuardReceiptSet {
    witnesses: Vec<GuardWitness>,   // Canonically ordered; the set's digest is part of the Claim body
}

struct Bounds<Q> { lower: Bound<Q>, upper: Bound<Q> }
enum Bound<Q> { Closed(Q), Open(Q), Unbounded }

struct ValidWindow { start: TimeBound, end: TimeBound }  // The valid clock of §6.3
enum TimeBound {
    Exact(UtcMillis),
    Between { not_before: UtcMillis, not_after: UtcMillis }, // Interval-censored, e.g. C-B1-01's [a-L, b]
    NotBefore(UtcMillis),                                    // One-sided
    NotAfter(UtcMillis),
    Open,                                                    // Unknown endpoint; no admissible witness
    Unbounded { witness: ClaimId },                          // An instrument proves the endpoint unbounded in its scope (r5)
}

// frr-core wire values that the §6.3 sketches name and no owner sketch defines (round 4). The comment names the
// section that owns the object each field points at; Gauge resolves them only through EvidenceRead.
struct SimCursor {
    world: WorldId,
    epoch: ScenarioEpochId,
    tick: Tick,                     // frr-core::time `Tick` (§32.2): ms since the ScenarioEpoch; wire form is its i64 (r5: was i64)
    frontier: ContentHash,          // Digest of §15's committed `Frontier` (last EventKey and tick counters)
}
struct DeliveryCursor {             // The committed delivery position of one principal (MF-2)
    principal: PrincipalRef,
    generation: Option<WorldGeneration>, // frr-core, meaning §27.8; present where the deliveries are simulated (r6; was Option<u64>)
    revision: BeliefRev,            // frr-core, meaning §27.8: rises strictly on each delivery to this principal (r6; was u64)
}
struct ReleaseStamp {               // The publication clock (§6.3): three facts with distinct provenance
    released: Option<Bounds<UtcMillis>>,       // Witnessed upstream release interval (a date-only release: its civil day, §32.4)
    retrieval: Option<SourceArtifactRef>,      // The mirror or archive retrieval that supplied the bytes (§11)
    witness: Option<AvailabilityWitnessRef>,   // Proof that the exact vintage was public by a cutoff (§11)
}

pub struct Probability { /* checked value in [0, 1]; exact canonical encoding frozen under OPEN-EPI-3 */ }
pub struct CoverageLevel { /* checked value in (0, 1); same encoding rule */ }

// The trusted service resolves this; Gauge receives it as explicit input (§8.2).
struct CurrentUseView {
    principal: PrincipalRef,                 // Authenticated
    capabilities: AccessScopeRef,
    purpose: UsePurpose,                     // Authorized purpose
    delivery: Option<DeliveryCursor>,        // Where delivery is modelled (§27)
    permissions: PermissionRevisionRef,      // §29 grants and the §11 licence-position revision (ID-50)
    dependency_heads: AnchorRef,             // Trusted current version view for this recipient and use (r5; §8.2)
    qualification_ledger: LedgerPositionRef, // §10 ledger position
}

struct CanonicalClaim { id: ClaimId, body: Vec<u8> } // Canonical encoding under OPEN-EPI-3

// The caller-supplied evidence port. Store adapters implement it; frr-claim performs no I/O itself.
trait EvidenceRead {
    fn claim(&self, id: ClaimId) -> Result<CanonicalClaim, Refusal>;
    fn resolved_cut(&self, id: EvidenceCutId) -> Result<ResolvedCut, Refusal>; // From the pinned register (§6.3)
    fn resolve_check(&self, check: &CheckReceiptRef) -> Result<ResolvedCheck, Refusal>;
    fn verify_gate_use(&self, decision: ContentHash, expected_use: ContentHash,
                       subject: ContentHash, use_at: &ClaimUse) -> Result<Vec<CheckReceiptRef>, Refusal>;
    // r5: the §40.2 adapter checks the committed GateUseDecision (use_spec, request_subject, verdict) and its
    // selected receipts against the registered use; Gauge then resolves each returned receipt with resolve_check.
    fn current_view(&self, view: CurrentUseViewRef) -> Result<CurrentUseView, Refusal>;
    fn assessment(&self, assessment: AssessmentRef) -> Result<UseAssessment, Refusal>;
}
```

| Owner | Types named in the Part II sketches | Note |
|---|---|---|
| `frr-core` foundation (§32, §35.2) | `ClaimId`, `ContentHash`, `UtcMillis`, `CivilDate`, `LocalDateTime`, `ZoneRulesId` and `LocalTimeEvidence` (§32.4), `Tick` (`frr-core::time`, §32.2: the one definition; §15.4 now uses it, CO4-I6-6 (a), was a `type Tick = i64` alias; r5, r6), `WorldId`, `ScenarioEpochId`, `UnitRef`, `PartnerId`, the `ClaimType`/`PublicLeg` wire enum (meaning owned by §39.2), `Refusal` and `RefusalCode` (`frr-core::refusal`; ID-42, §31.7); `EvidenceCutId` and `CivilInstant`, whose meaning §6.3 defines | `ClaimId` is the content address of a canonical Claim body (§8.2). §12.5 sketches it as `ClaimId(Sha256)` among Roadbed's identities; one `frr-core` definition serves both. `EvidenceCutId` is also cited by §12.5, §14.3, §21.3, §23.4.3, §24.5 and §26.3. Part II does not use `ExactSpeed`; §32.2 owns it as a typed quantity, and Fieldbook §13.5 sketches it for rule thresholds |
| frr-store commit log (§35.2); Waybill (§11) for source anchors | `AnchorRef` | A committed knowledge anchor. It is unrelated to Roadbed's network `AnchorId` (§12.5) |
| Waybill (§11) | `LicenceLane` and `Taint` (were `Lane` and `TaintSet` here), `SourceArtifactRef`, `RecipeRef`, `ReadSetRef`, `RolePlanRef`, `SourceSliceRef`, `VisibilityRelationRef`, `AvailabilityWitnessRef`, `SeriesSegmentRef` | Checked in round 5. §11.3 defines `LicenceLane`, `Taint`, `Snapshot`, `Principal::Recipe`, `ReadSet` and `RolePlan`, the objects of the first four references; `LicenceLane` and `Taint` are `frr-core::lane` wire types whose semantics §11.3 owns, so `frr-claim` needs no `claim` → `src` edge (§35.1). `SourceSliceRef` addresses a `HoldoutManifest` slice, which §11.3 names only in a comment. §11.3 now defines `VisibilityRelation`, `AvailabilityWitness` and `SeriesSegment`, the objects of the last three references, whose meanings §6.3 and §10.2 fix (r4 hand-off closed; was "no type yet"). A `SeriesSegmentRef` binds its reporting-population recipe (§10.2) |
| Licence and custody (§37.3) | `AttributionSet` | Defined there: the attribution notices that outputs must carry (was indexed under §11) |
| Roadbed (§12), Section Gang (§18), owning subsystems | `NetSpanVersionRef`, `SpanSetVersionRef`, `AssetVersionRef`, `LayerObjectVersionRef` | CF-01 identity owners. Checked in round 5: §12.5 names what three of them address, each as the content hash of canonical bytes: `NetSpanVersionRef` → one `SpanRef` (its `LinkVersionRef` pins the `LinkId` and geometry version), `SpanSetVersionRef` → one `SpanSet`, and `LayerObjectVersionRef` → a `NetObjectVersion` when the home layer is Roadbed, while other home layers define their own target (r4 hand-off closed). §18.3 now defines `AssetVersion`, the object `AssetVersionRef` addresses by the content hash of its canonical bytes: one record revision of one asset with the installation and `SpanMapping` version in force over its valid interval (r6, CO5-I3-6 (b); was "§18.3 defines `Asset` but not the object …", hand-off CO4-I1-1 (b)) |
| Train Sheet (§15), Test Track (§14), Roundhouse (§27) | `ScenarioObjectRef`, `ScenarioSpecRef`, `ActorObjectRef`; the fields of `SimCursor` and `DeliveryCursor`, which are defined in this section | §32.2 defines `Tick` (above), and §15.4 defines `EventKey` and `Frontier`. §27.8 defines `BeliefRev` and `WorldGeneration`, and §27 owns the delivery cursor (MF-2); §27.8 confirms the cursor fields above as the MF-2 delivery position and, in r6, declares `BeliefRev` and `WorldGeneration` in `frr-core`, so the cursor carries them typed (r6, CO6-I5-8; was `u64` carriers, kept while those were `frr-gym` types that the root crate cannot name, §35.2). §14.3 now defines `ScenarioSpec` and `ScenarioObject`, the objects of `ScenarioSpecRef` and `ScenarioObjectRef` (r4 hand-off closed; was "`WorldSpec` and `SealedWorld` only"). §14.3 calls `ActorObjectRef` §27's actor alias of a `ScenarioObject`, whose alias map stays sealed, and §27.8 now defines `ActorObject`, its target: one alias scoped to one principal and one report contract (r6, CO5-I5-5 (b); was "§27 has no actor-object type yet (hand-off)") |
| Interlocking (§29) | `PrincipalRef`, `AccessScopeRef`, `AttestationRef`, `Mode`, `PermissionRevisionRef`, `OwnerRef` (a registered role) | §29.6 defines `Mode` (sim, replay, shadow, recommend or delegated). §27.8 now lists `PrincipalId` as a `frr-core` typed id with registry rows in §27.4 and §31.3; §29.6 now defines `PrincipalRef`, that principal pinned to the principal-registry revision that authenticated it (was "used without defining it"), and `AccessScope`, `Attestation` and `PermissionRevision`, whose digests are `AccessScopeRef`, `AttestationRef` and `PermissionRevisionRef`; `OwnerRef` is `type OwnerRef = RoleRef` (r6, CO5-I5-5 (b); was "still have no §29 type (hand-off)") |
| Yard Check (§21, `frr-recon::ident`) | `IdentificationRef`, `BoundWitnessRef`, `PriorSensitivityRef`, `IdentificationFailureRef`, `IdentificationSearchRef`, `QualificationRef`, `ValidityDomainRef`; `MethodCardId` and `FunctionalDefinitionId` (r7, used by §8.2's region types) | §21.3 defines `Functional`, whose `definition` is a `FunctionalDefinitionId`, and uses `MethodCardId` for prior and approximation cards; §21.3's `LikelihoodTolerance.semantics` carries `RegionSemantics`, defaulting to `Sensitivity` with a 500-millinat `LikelihoodDrop`, and `PO-YC-9` proves it (r7, CO7-I1-1 answered in CO7-I2-2 (d); an uncalibrated confidence label is RC-201). Checked in round 4: §21.3 defines `IdentifiabilityReport` with its `IdentifiabilityVerdict` and `PriorDiagnostics`, which the first five references address by verdict (crosswalk, §7.3). §21.3 now defines `Qualification` and `ValidityDomain`, the objects of `QualificationRef` and `ValidityDomainRef` (r4 hand-off closed; was "no §21 type yet"). Its `gate` field is a `GateBinding` that names the admitting `GateReceipt` and the committed `GateUseDecision` digest that §8.3 verifies (r6; was "should also carry the `GateUseDecision` digest … (hand-off, r5)", closed by §21.3 in r5) |
| Geometry Car and the gate register (§39–§40), determinism (§36) | `VerificationRef`, `ProducerRef`, `EvaluationScopeRef`, `VerdictRef`, `CertificateRef` | §40.2's `GateReceipt` defines `EvaluationScope` and `Verdict`, and `ProducerRef` resolves to its `measured_by` and `execution` fields (§8.3). The `decision` digest of `EvidenceRead::verify_gate_use` addresses §40.2's `GateUseDecision`, whose `use_spec` and `request_subject` it checks (r5). `CertificateRef` is the integrated-run certificate at the weakest participating class (§36.2, CF-03) |
| Gauge (`frr-claim`) registers | `EstimandRef`, `VintageRef`, `PeriodRef` (resolved through the §32.4 calendar), `PopulationRef`, `AggregateRef`, `MeasureRef`, `ReducerRef`, `DistributionRef`, `RealizationSpaceRef`, `CategoryRef`, `ProjectionRuleRef`, `CalibrationRef`, `WitnessRef`, `RedactionRef`, `QualificationStateRef`, `AssessmentRef`, `CurrentUseViewRef`, `LedgerPositionRef`, `GuardId`, `GuardRevisionRef`; the §9 registers' `VariationRef`, `ParameterSetRef`, `HypothesisSetRef`, `HypothesisRef`, `RefClassRef`, `FamilyRef`, `FlipWitnessRef`, `RobustnessRef`, `ProbeRef`, `DispositionRef`, `InvestigationRef`; §8.2's region registers' `AssumptionRef` and `SelectionScopeRef` (r7); the §10 ledger's `ArtifactOrPrincipalRef`, `HorizonRef`, `ForecastFamilyRef`, `ResolutionContractRef`, `ScorePlanRef`, `MonitorPlanRef`, `ScoreReceiptRef`, `ScoreUnitRef`, `MissingOutcomeRef`, `ForecastRef`, `DependencyClosureRef`, `ClockWitnessRef` | Opaque, content-addressed IDs into Gauge's own registers. Their canonical encoding is frozen under `OPEN-EPI-3`. A `FlipWitnessRef` addresses one whole Train Order `FlipBoundary` record (D7 §24.3, the wire type of §9.3's flip-margin contract; r7, DR E06). Its inner `witness: Option<FlipWitness { at, world, replay }>` is the replayable reversal, absent only for an unresolved search (CO7-I4-11 (a)) |

## 9. Gauge: known knowns, known unknowns, unknown unknowns

### 9.1 Doctrine and Brenner verdicts

- **DESIGN** Known knowns are revocable and scoped. A signed document, arithmetic identity and model-conditional simulated outcome can each be certain about different objects.
- **DESIGN** Known unknowns carry a named source of variability, a parameter uncertainty or an explicit structural alternative. The decision evaluator carries their dependencies across subsystems.
- **DESIGN** Every decision-facing Claim has one admissible treatment of residual uncertainty. A probability needs an admissible basis. Flip margins are available when such a basis is missing.
- **DESIGN** An unexplained departure opens an investigation. A named failure mechanism or data defect enters the register only through a witnessed disposition.

| Brenner anchor | Final verdict and consequence |
|---|---|
| B4 H-003 and H-007, B8 §1.4 | **DESIGN** Keep identifiable functionals and separately represented model forms. A wider model ensemble is useful for sensitivity only until its decision gain is checked. |
| B8 §1.2–1.3, C-B2-01/02 and C-B3-03 | **DESIGN** Keep causal ordering, safety, feasible progress and valuation assumptions distinguishable. An opportunity to continue productive use or realize proceeds is needed for terminal value. |
| B8 §1.5–1.6, C-B5-02 and C-B6-01/02 | **DESIGN** Policy elasticity stays a sensitivity range until independently anchored. A physics advantage is a hypothesis requiring independent mechanisms. Realized inspection obligations have a separate state from modeled hazard. |

### 9.2 Registers and rail examples

**DESIGN** The register is keyed by scope and anchored to the exact Claim it amends. A known-known (KK) entry names its source, witness, validity and invalidation dependencies. A known-unknown (KU) entry records `Aleatory`, `Parametric` or `Structural` and the experiment that would shrink uncertainty. An unknown-unknown (UU) entry records the decision's allowed residual treatment and the monitor or audit that could expose a misspecification. The rows below illustrate planned registrations.

| Source family | KK at stated support | KU to carry | Unexpected discrepancy to plant |
|---|---|---|---|
| B1 Roadbed | **DESIGN** A holder as printed in a pinned source row. | Operative date or exact role and span of a right. | Silent party-code reassignment without a geometry edit (B1:831–856, C-B1-01/03). |
| B2 Train Sheet | **DESIGN** Committed event order and exact car balance in a sealed trace. | Latency and delay under a different admissible headway or crew policy. | Legal-grant checks pass while a feasible progression stalls. Audit progress separately from safety (B8 §1.2). |
| B3 Roundhouse | **DESIGN** A principal's delivered decision brief at its anchor. | Organizational response delay and rival policy family. | A hidden-state-dependent acknowledgement or unusually strong score on recognizable topology (B3:317–327, 634–646, CF-02). |
| B4 Yard Check | **DESIGN** Parity for an identified release cell and its unit. | Train-mix versus gross tons per train, or copying and reporting lags in crossing counts. | Re-stamped stale batches mimic strong local agreement, or a mirror changes the named-yard population (B4:320–331, 353–355, C-B4-03). |
| B5 Tariff and AFE | **DESIGN** A published tariff at an applicable vintage, or a certified posting in the book at its anchor. | A shipper's price response, or complementary projects that jointly unlock a path. | A demand regime shift or a cross-cluster bundle that overturns the portfolio ranking (B5:461–476, 654–672, C-B5-01/02). |
| B6 Section Gang and Rail Mill | **DESIGN** A committed simulated inspection event, or a pack's checked reproduction receipt at its tested row. | Failure mechanism interaction and which asset cohort transfers. | Wear and crack growth interact with the opposite sign, or modeled hazard fits while the inspection obligation fails (B6:597–625, B8 §1.6). |

**DESIGN** Keep an unused-evidence register as well. It is the accessible, admissible catalog intersecting the decision support and time, minus evidence already consumed. A known external file with unverified licence or a partner asset outside the principal's capability contributes no data or identifying metadata to the actor's list. Rank feasible probes by expected value of **sample** information net of search, collection and delay cost when the decision distribution and the study likelihood are admissible. Where the residual-uncertainty contract supports only a probability-free flip margin (§9.3), do not compute an expected value: show which findings at attainable precision would separate the alternatives or resolve the binding ambiguity, the remaining regret range, and the probe's cost and delivery bounds, with probability and expected value explicitly unstated. Either path lets an agent decide under an explicit decision policy whether further work is worth attempting. Historical reports found through that process enter as candidate assertions until checked (mining §9.4, C-B5-02).

### 9.3 Residual uncertainty and joint realizations

| Term | Admission |
|---|---|
| Reference-class contamination | **DESIGN** Use \((1-\epsilon)P+\epsilon Q\) only with a versioned, time-appropriate reference class documenting population, inclusion, denominator, source and transfer. The published register reports the sensitivity family for \(Q\). |
| Catch-all hypothesis | **DESIGN** A reference-supported floor reserves mass for departures outside the named model set. Naming a mechanism debits the catch-all under the versioned update rule, then restores the independently supported floor. Without an admissible floor, use a flip margin. |
| Flip margin | **DESIGN** Pin the reference case, the affected option pair or requirement, the admissible joint domain and a single named stress axis or a registered joint stress path. Report the checked no-flip bound and the nearest witnessed feasible reversal along that path, in its native units, or an unbounded finding when no reversal exists in the domain. A found reversal without a lower certificate is an upper bound on the first flip, reported at its actual standing with the lower side unresolved. A multidimensional minimum needs a registered distance, whose weights and domain have a decision rationale, and an optimality witness. Distinguish loss of feasibility, a value reversal and an unresolved search, and keep a hard-feasibility flip separate from a value tie. Probability remains unstated. For a proposed siding investment, express along the named axis the delay or volume change at which the ranking reverses, over admissible joint worlds. **Wire type (r7, DR E06).** This row is the semantic authority, and Train Order's `FlipBoundary { axis, direction, tie, kind, domain, bound, witness }` (D7 §24.3) is its one wire type, so no second simplified definition exists. `axis` names the registered axis or joint path in its native unit (hours, tons, trains per day, a date, a rights category or money). `direction` says which crossing flips the decision, and `tie` gives the equality convention and whether the boundary is open or closed. `kind` is feasibility loss, value reversal or unresolved search. `domain` is the admissible joint domain, `bound` the checked no-flip bound (absent when no lower certificate exists) and `witness` the attained reversal. A monetary axis is one instance, and no quantity is converted into money to fit the schema (was `FlipCondition.threshold: ClaimValue<Money>`, which could not carry this row's delay or volume example). |
| Irrelevance finding | **DESIGN** Use a documented stability witness when a decision is invariant over all admitted perturbations in the tested domain. The witness names the exact decision and domain, including any residual inputs it leaves open. |

```rust
enum KuKind {
    Aleatory(VariationRef),
    Parametric(ParameterSetRef),
    Structural(HypothesisSetRef),
}

enum UuTerm {
    ReferenceClass { basis: RefClassRef, epsilon: Probability, contamination: FamilyRef },
    CatchAll { set: HypothesisSetRef, floor: Probability, basis: RefClassRef },
    FlipMargin { witness: FlipWitnessRef }, // Resolves one D7 §24.3 FlipBoundary: native-unit axis or path, direction, tie, kind,
                                            // domain, no-flip bound and witnessed reversal; probability deliberately absent (r7, DR E06)
    DecisionIrrelevant { witness: RobustnessRef },
}

struct InvestigationCase {
    trigger: ClaimId,
    affected: Vec<ClaimId>,
    competing_explanations: Vec<HypothesisRef>,
    candidate_probes: Vec<ProbeRef>,
    owner: OwnerRef,
    review_by: UtcMillis,            // Review deadline, resolved from its civil date under §32.4 (was the undefined ReviewInstant)
    disposition: Option<DispositionRef>,
}
```

**DESIGN** An ensemble's realization space ties infrastructure, traffic, pricing, maintenance and cash to coherent worlds. Join rows by the registered realization key and verify weights and membership. A paired option comparison keeps its world addresses and logs each non-shared input. Philox draws use §15.10's `DrawKey { world, stream, entity, ordinal }`, with a stable entity key (ID-46). Changing arena-slot assignment or drawing in an unrelated stream must not change otherwise shared randomness. Joint comparison uses the weakest participating determinism class (CF-03, C-B2-03, PLAN_SPINE §7).

**DESIGN** A DecisionCard distinguishes sampled stability from a robustness witness. A sample can find a counterexample but cannot certify an ordering, because an unsampled combination of rights, usable capacity and obligations can reverse it. The card declares its objective, hard requirements, admissible joint domain, materiality tolerance and versioned option menu, and says whether that menu is supplied, generated with unresolved coverage, or certified exhaustive for the claim. A robust choice within the menu needs a nonempty admissible domain and a checked witness that the chosen action meets the binding requirements throughout it. For each competitor the witness either proves infeasibility on the subdomain it excludes or bounds the competitor's possible advantage on the remainder, including where the competitor's feasibility is unresolved. The paired differences are enclosed by an exhaustive fixture, a checked analytic or optimization bound, or another witness covering the declared set. A zero-tolerance ranking needs a corresponding checked bound, and an allowed positive regret tolerance is stated with the resulting claim. Only such a witness supports `DecisionIrrelevant` or a "robust" ordering, and `DecisionIrrelevant` applies only to the witnessed decision and domain.

**DESIGN** Where the proof is incomplete, the card exposes the sampled result, which keeps its sample support, and the unresolved comparison, plus any constructive reversal that may be shown to the principal. A sample supplies a constructive reversal only when it establishes the world and the relevant feasibility and value predicates. An unresolved competitor stays on the card with its checked bound, the binding evidence gap and any authorized next probe, and the next admissible probe is ranked against that gap (§9.2). An inconclusive search is still useful when it names the binding input and an admissible next probe. A bound that settles the decision lets a study stop early, and an unresolved alternative with a checked negligible upside needs no further compute; a counterexample targets refinement at one bottleneck, data gap or regime. A certificate over a supplied menu is not a certificate of optimality over every feasible action in the model: a wider optimality claim also needs a completeness witness for the action generation (§24.4, §24.6; NS-2, BET-9).

**DESIGN Why.** In NS-2 an option generator could omit a detour because a dated right is unresolved, then certify the best of the remaining options. Even an exact solver over that menu would give a misleading headline, because the plausible alternative was lost before the comparison began.

**DESIGN Why.** A posterior over named forms can narrow while every form shares the same omitted mechanism. A reserved residual term and a permanent anomaly record expose that failure. Independent resampling across cost, available siding length and congestion would also discard dependencies exactly where a capital decision changes rank (mining §9.2–9.5, C-B5-01).

### 9.4 Discovering an omitted mechanism

- **DESIGN** Surprise monitors (§10) look for drift in prospective errors, missing coverage, dependence in residuals, out-of-domain inputs and stale feeds. Residual audits inspect balance by support, duplicate evidence lineage, unexplained exceptions and rank reversals by admissible regime.
- **DESIGN** Compare symptoms across independent report paths. A common release or parser can shift many observations at once. Split a discrepancy into hypotheses about source, observation operator, model, world and decision rule before selecting a probe.
- **DESIGN** Open one versioned anomaly bead per deduplicated trigger and affected scope. The bead references admissible evidence, suspect versions, a review deadline, an owner, competing explanations and the cheapest discriminating probe. Its conclusions supersede earlier claims by reference.
- **DESIGN** A resolved cause becomes a data defect, a named KU, a visible calibration correction or a logged false alarm. The affected decision owner sees the changed interval or flip margin at its authorized release time.

| ID | Obligation, gate or kill |
|---|---|
| `PO-EPI-11` | **DESIGN** A decision-facing Claim has exactly one admissible residual term. Plant an unattributed probability and a reused realization index with mismatched members. Both are refused. **Flip-path fixture:** a siding comparison whose test domain admits a nearer feasibility flip and a farther value reversal; stopping the search after the farther reversal must yield an upper bound with the lower side unresolved, never a reported minimum, and the feasibility flip stays distinct from the value reversal. Re-expressing the axis from hours to minutes preserves the physical threshold (1.5 h and 90 min are one boundary). **Public-schema round trip (r7, DR E06):** the same fixture is encoded as D7 §24.3 `FlipBoundary` records through the DecisionCard schema and round-trips byte-equal, with its upward or downward direction, tie convention, kind and unresolved lower side. Tonnage, date and rights-category axes also round-trip. **Mutants:** a duration encoded under a money unit fails; a witness without a lower certificate promoted to a checked bound fails; and replacing the nearer feasibility flip with the farther value reversal fails. **Whole-menu fixture:** an illustrative three-option screen holds a feasible incumbent, a proven dominated detour and a third option whose unresolved right could make it feasible and better. A certificate over the first two options passes only for that named pair. The full-menu certificate fails until a checked infeasibility or advantage bound closes the third option. Repeat with an empty admissible domain, which must fail as vacuous success. |
| `PO-EPI-12` | **DESIGN** Plant an omitted mechanism with normal-looking marginals but changed regime residuals or action rankings. The audit opens a traceable case and produces a new Claim or an explicit unresolved state. A planted true-null case must survive review without a fabricated mechanism. |
| `GATE-EPI-4` | **TARGET** Before a Train Order card uses a joint decision distribution, every binding input resolves at the common anchor and every paired realization join and residual-term witness passes. Before an omitted-mechanism experiment counts, its negative control and perturbation are both demonstrated. **Fail:** the card uses marginal inputs with a flip margin. |
| `KILL-EPI-4` | **DESIGN** Remove a catch-all probability or contamination weight if its reference class cannot be audited for the decision's support. Continue with a flip margin or a decision interval and keep the probability unstated. |

- **HYPOTHESIS** `A-EPI-4` assumes at least one feasible probe distinguishes the common explanations for a material residual. If all accessible probes give effectively the same predictions, record structural uncertainty and value the decision over that range.
- **HYPOTHESIS** `GB-EPI-4` proposes choosing probes by their effect on a paired decision rank near the capacity knee. Test against variance-minimizing probes on identical sealed alternatives and acquisition budgets. Demote if the rank-directed probes fail to reduce realized decision regret.
- **OPEN** `OPEN-EPI-4` belongs to Gauge and Train Order. Admit priced residual terms only after their reference classes pass independence and transfer review. Default to an unpriced flip margin and record the missing evidence.

## 10. Gauge: the forecast and calibration ledger, and surprise

### 10.1 Doctrine and Brenner verdicts

- **DESIGN** Register the forecast, baseline and resolution contract before the outcome period begins. Score exactly the registered quantity against the exact admissible release vintage.
- **DESIGN** Coverage, sharpness, skill, sample size, delay and missingness travel together. Prospective evidence keeps its support, as do parity, holdouts, sealed known answers and partner results.
- **DESIGN** Sequential evidence has an explicit filtration, dependence unit and error budget. Revisions, repeat mirrors and correlated yard rows cannot multiply statistical evidence.
- **DESIGN** A monitor can suspend a receipt and open an investigation. A correction is versioned and scored on fresh outcomes. Promotion, human approval and release remain governed by their own gates.

| Brenner anchor | Final verdict and consequence |
|---|---|
| B4:496–504, 923–955, B8 §1.4 | **DESIGN** Prospective public forecasts are one leg of Yard Check. The EP 724 archive is a Week 0 action. Dwell skill and coverage apply to the registered named-yard support. |
| B8 CF-05 and CF-09, MOR_CASE ERR-2 | **DESIGN** Form 55 is a system × month marginal for Class I. Even a passing prospective test carries that scope. |
| C-B4-03, B8 §1.4 | **DESIGN** Freeze dependency groups and report sampled regimes. Beating a weak comparator or scoring fit cases cannot open a validation gate. |
| B8 §1.3, C-B3-02 | **DESIGN** Public forecast skill and shadow agreement cannot establish causal improvement from live deployment. Interlocking needs separate exposure and detection-time evidence. A predictive qualification also says nothing about which causal mechanism transfers to a target railroad (§10.5; r7, DR E13). |

### 10.2 Registration, resolution and the first public series

| Series and pinned source | Initial forecast target | Resolution limits |
|---|---|---|
| STB EP 724 weekly (E086, B4:277, 496–504) | **DESIGN** Next reporting period's terminal dwell at named yards and carrier-system speed by train type, as distinct families. | Key by reporting perimeter (the reporting carrier as the publisher defines it for that period), yard where applicable, metric, unit and canonical `PeriodRef` (was "week"). Archive workbooks, AgTransport mirrors and portal snapshots by `GATE-SRC-EP724-ARCHIVE` before 2026-12-31. Crosswalk each metric only across witnessed equal periods and definition segments, and keep unmatched keys, revised records and definition changes visible with their original source keys. |
| Statistics Canada carloadings `23-10-0216` (E089, B4:280, R5:228) | **FACT** Table 23-10-0216-01, *Railway carloadings statistics, by total tonnage transported, monthly*, runs from 1999-01 to 2026-09 for Canada and its Eastern and Western divisions. It crosses carloading components (total traffic carried, non-intermodal loadings by commodity, intermodal loadings, traffic received from US connections, traffic received from Canadian connections) with separate estimates in number of rail cars, tonnes, units and TEU (Statistics Canada WDS cube metadata, retrieved 2026-11-27). **DESIGN** Next month's value for a pinned released vector. Register tonnage and car counts as distinct targets wherever the source exposes each measure; the table name alone never selects the measure. Register aggregate tonnes received from US connections as its own candidate series at its published support. | Bind table, vector, measure, unit, geography and loading or received-traffic population. Resolve at that released support and unit. Do not splice the older frozen Canadian weekly terminal tables into this series. Province, terminal and gateway targets need their own supported vectors. |
| ATTRAPI monthly (E090, B4:779, 1143) | **DESIGN** Next month's operator tonnes and tonne-km, and tonnes for published origin–destination pairs where the identifiers and scope are stable. | Keep tonne and tonne-km targets distinct. Pin admissible, attributed snapshots through Waybill. Missing release or O-D coverage yields a recorded unresolved case. Operator totals give no segment routing labels. A tonne-km ÷ tonnes ratio needs a like-population denominator (reporting-population recipe below). |
| FRA Form 55 monthly `8wvp-gjhh` (E085 with ERR-2, B4:275, CF-09) | **DESIGN** Next month's reported Class I freight train-miles at carrier-system support. | Preserve source-specific reporting scope and rolling vintages. Headquarters geography is metadata only. Compare with R-1 on compatible definitions as a parity check and register discrepancies, without counting the two sources as the same target (ID-40). |

**DESIGN** Each registered series segment binds a **reporting-population recipe**: the reporter perimeter, the eligible movements or equipment, the start and end events where applicable, the exclusions, the numerator and denominator behind any rate or mean, and the reporting calendar. The segment's `PeriodRef` pins the actual target-period boundaries, the source time basis, the boundary precision and the calendar revision alongside the publisher's original period label. The submission deadline, the publication time and the ingestion anchor remain separate clocks (§6.3). Gauge owns the recipe body and Waybill (§11) pins each version by its content digest (`ReportingPopulationRecipe`, §11.3; r6, CO5-I2-3 (c); was "Waybill (§11) pins the definition"). Yard Check (§21.4) and Test Track (§14.4) consume the same version as the forecast registry, so a simulator's observation operator reports what the publisher counts. Shape and unit parity alone cannot admit a crosswalk. Each recipe has a hand-computed known-answer fixture, so agreement between the two consumers cannot hide a shared mistake. An evidence-gap card can then name the missing compatible population, denominator or calendar witness while still showing each series at its supported scope. The recipe also declares the counted event or object and, where evidenced, its deduplication key. A continental rollup reports unique shipments, carrier-leg workload and publisher counts as separate estimands: one delivery can contribute legitimate workload on several legs and its cargo mass once. A shared physical itinerary proves neither a reporting join nor a deduplication key. Public series without an eligible linkage remain native-scope observations or inputs to an explicitly model-conditional crosswalk (§21), and the rollup inherits no promotion from them.

**FACT** 49 CFR §1250.1(a)(1) sets the EP 724 reporting week for the items in §1250.2(a)(1)–(9), which include system-average train speed and weekly average terminal dwell, as 12:01 a.m. Saturday to 11:59 p.m. Friday. §1250.1(a)(3) gives the weekly carloads by commodity of §1250.2(a)(11) a Sunday-to-Saturday week, and §1250.1(a)(2) gives the monthly grain-shuttle item the previous calendar month. §1250.1(b) separately requires the data by 5 p.m. Eastern Time each Wednesday ([49 CFR Part 1250, GovInfo CFR 2025 edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/xml/CFR-2025-title49-vol9-part1250.xml), read 2026-11-28; eCFR refused automated access the same day). The STB rail-service-data change log records CPKC's switch to one integrated reporting perimeter replacing the separate CP and KCS data (logged 2025-05-15) and a restatement of its combined weekly reports to a Saturday-to-Friday week (logged 2025-05-29), as Hump §17.9 cites (read 2026-11-27).

**DESIGN** Use the CPKC transition to plant two rows with the same apparent year/week key and different actual periods or perimeters. The crosswalk must preserve the mismatch, and the ledger must refuse a forecast committed after the actual period began even when it preceded the Wednesday filing deadline (`PO-EPI-13`). An unexplained source time basis leaves the commitment deadline unresolved. BD-0033 owns the period-key fixture and BD-0159 the admission mutation (§45). No existing CPKC series is spliced or retired by this.

| Known-answer fixture | Expected scope |
|---|---|
| US — EP 724 train speed | **FACT** 49 CFR §1250.2(a)(1) measures train speed for line-haul movements between terminals and calculates each train type's average "by dividing total train-miles by total hours operated" ([GovInfo CFR 2025, §1250.2](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/xml/CFR-2025-title49-vol9-sec1250-2.xml), read 2026-11-28; eCFR refused automated access the same day). **DESIGN** On synthetic eligible intervals of 100 train-mi in 2 h and 100 train-mi in 5 h, the combined speed is 200/7 ≈ 28.57 mph. Reject an arithmetic mean of 35 mph and a time-weighted harmonic mean of 700/29 ≈ 24.14 mph. Withhold the eligible hours and require an evidence gap for this rollup while preserving the source's published speed. §14.4 renders the same ratio from independently traced events. |
| US — UP EP 724 terminal dwell | **FACT** UP's methodology filed with the STB defines terminal dwell as the average hours a car resides at the terminal, beginning with train arrival, customer release or interchange receipt and ending with train departure, customer placement (actual or constructive), interchange offering or delivery. It excludes cars moving through on run-through trains, stored cars, bad-ordered cars and maintenance-of-way cars. Effective 2019-12-02 the definition of arrival and departure was modified, reflected in the reporting files from the week of 2019-12-11 ([UP EP 724 methodology](https://www.stb.gov/wp-content/uploads/UP_Methodology.pdf), retrieved 2026-11-27). **DESIGN** Trace one eligible car through the declared start and end events. Plant a run-through car, which changes yard inventory and leaves the UP dwell denominator unchanged. Pin the definition version across the 2019 change. |
| Canada — StatCan carloadings | **FACT** The Monthly Railway Carloadings Survey's Part IV ("Intermodal traffic received") reports COFC and TOFC as "included in traffic received from United States connections", Part II's line 66. Statistics Canada's published total-tonnage chart has three components: non-intermodal traffic loaded, intermodal traffic loaded and freight traffic from US connections ([survey instrument](https://www.statcan.gc.ca/en/statistical-programs/instrument/2732_Q1_V5); [The Daily, 2025-02-26, chart 2](https://www150.statcan.gc.ca/n1/daily-quotidien/250226/cg-d002-png-eng.htm); both retrieved 2026-11-27). **DESIGN** Emit the applicable published vectors separately. Plant a receipt already included in the US-connections total and catch a second count in a national total. A named-gateway or unique-shipment claim needs an independently supported mapping. |
| Mexico — ATTRAPI freight | **FACT** SICT's *Anuario Estadístico 2025* prints the 2025 national rail-freight *distancia media* as 729.9 km. Its displayed national inputs, 94,111.6 million tonne-km and 128,936.2 thousand tonnes, reproduce that figure to the printed precision (94,111.6 × 10⁶ ÷ 128,936.2 × 10³ = 729.91 km); Cuadro 2.2.11's rounded series repeats 128,936, 94,112 and 730 for 2025. In Cuadro 2.2.11 the note marked "a" on tonne-km states that the figures include interline, *remitido*, received and transit traffic; a second note, also marked "a", lists local, received, transit and *remitido* traffic, so the annual table does not unambiguously fix the net-tonnes perimeter. Both tables cite ATTRAPI as source ([SICT Anuario 2025, Cuadros 2.2.10–2.2.11, printed p. 83](https://micrs.sct.gob.mx/images/DireccionesGrales/DGP/PDF/DEC-PDF/Anuario_SICT_2025.pdf#page=84), read 2026-11-28). **FACT** ATTRAPI's open-data methodology page states that system net tonnes are obtained by summing only the movements reported as local and *remitido*, and tonne-km by summing all movement types ([ATTRAPI datos abiertos](https://www.gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357), read 2026-11-28; was HYPOTHESIS from a search index after the datos.gob.mx register returned HTTP 403 on 2026-11-27). The monthly CSV and its data dictionary were not seen. **DESIGN** Confirm both perimeters on each pinned monthly release and its dictionary before admitting each parser recipe; Waybill owns monthly admission and release lineage. Reproduce the annual statistic as `About::Record` under its published basis, which gives Test Track and Yard Check a shared expected output without implying continuity between the annual table and any monthly release. Plant an additional traffic type in tonne-km only. Keep the valid record calculation, and refuse a physical mean-haul, route or O-D inference without a like-population denominator and a compatible counting convention. An absent main O-D pair stays outside observed coverage unless the release supplies a stronger basis ([datos.gob.mx freight register](https://www.datos.gob.mx/dataset/registro_carga_sistema_ferroviario_mexicano); [ATTRAPI open-data page](https://www.gob.mx/attrapi/articulos/datos-de-acceso-abierto-para-consulta-y-analisis)). |

**DESIGN** Cross-border counting fixture (pure reducer in BD-0023 under `PO-EPI-10`; outward projection under `PO-EPI-8`). Trace one illustrative 100 t shipment loaded in Canada with eligible runs of 80 km in Canada, 120 km in the US and 50 km in Mexico, and give each admitted synthetic reporter its eligible contributions under its own recipe. The known answer for unique cargo is 100 t on the sealed shipment manifest. The workload answers are 8,000, 12,000 and 5,000 t-km, and 25,000 t-km on the disjoint three-leg support. Withhold the shipment linkage in the actor and public projection: the unique-tonnes rollup is refused while the separately scoped reported totals remain. Plant a receipt counted twice and an aggregation that infers unique cargo from equal units; both fail. The policy applies equally to dry-run discovery and a scored public target.

**DESIGN** Store the as-issued predictive law, weighted finite ensemble, or point forecast with its registered compatible score when no distribution is issued, with the author, the fitted artifact digest and its §6.3 information-bearing dependency closure, the role plan, the target window, and the resolution, missingness, revision, metric and score contracts. Raw and any corrected prediction are separate candidates with distinct registrations. The canonical seasonal-naive comparator predicts the matched previous seasonal period under a correspondence table frozen for the reporter and calendar before enrollment, including missing periods, definition breaks and unmatched extra weeks. For distributional scoring it shifts the matched historical value by the empirical distribution of signed seasonal errors from earlier same-definition, as-of forecast and outcome pairs, under a frozen calibration window, minimum-history rule, weighting and support treatment (DESIGN choice; was an unspecified "seasonal-naive"). Both arms use the same frozen eligible evidence population, input origin, horizon and resolution contract, and each binds its own fit and resolved cut where method-specific roles differ (§7.2). The comparator has its own registration in its own roster slot. A comparative candidate binds that slot before enrollment, not the comparator's completed registration, so a timely candidate never waits on the comparator's worker (r5, R5 review A item 2; was "its own registration, which a comparative candidate names"). An unavailable seasonal match or insufficient error history leaves that slot without an eligible comparator, and a pre-enrolled secondary fallback score or point baseline stays visible on its own track. For a period forecast the durable commit must precede the **start** of the target period, resolved to an instant under §32.4's calendar.

**DESIGN** Commitment order. The ledger, not the caller, assigns the durable commit position and the `RecordStamp`, and commits the immutable request first. It then appends a §32.4 clock witness bound to that exact durable commit anchor (§32 registers the witness, which declares its precision and uncertainty bound). A real-mode witness includes a checked UTC upper bound obtained after durable acknowledgement for that anchor, and the declared precision and uncertainty widen that bound. A clock sample taken before the write proves only when the service read the clock, so it is insufficient alone. Sealed fixtures may witness the exact ordered commit on their registered simulated clock. The candidate's and the comparator's commitments each need their own witness proving durability strictly before the start (an upper bound before the start), and their evidence cuts must be eligible at their declared origin. A lower bound at or after the start establishes lateness. An absent witness, or one whose bounds straddle the start, leaves prospective eligibility unresolved: a conservatively late witness can leave a genuinely early forecast unresolved, which is preferable to admitting a late one. A forecast after that boundary can have a separately registered nowcast scope at nowcast support and is ineligible for the prospective family. The anchor orders the commit within the ledger, and the clock witness establishes precedence over the external, civil period boundary. The pinned input cut (§6.3) and the commit witness establish different predicates and are separate checks. A controlled crash between durability and witnessing gives BD-0022 an objective fixture with no dependency on a real clock or a publisher.

**DESIGN** Close each primary track once, at its registered deadline, against a pinned Waybill acquisition anchor. At the close, check target support, basis and vintage again. The resolver selects the first eligible publisher release in evidenced publisher order, or the mature vintage named by the contract. A mirror can witness a release only through its admitted equivalence and lineage. An unproved first vintage yields a recorded non-resolution on that track, and a ranking based on first observed arrival belongs to a separately named diagnostic track. The close persists `Scored`, `Missing` or `Ineligible` with its acquisition cut, the disposition of each candidate release and the reason, retaining release latency, missing/retired status and schema failures as outcomes of the resolution process; a partial or absent outcome keeps that persistent disposition and its own denominator. A revised value appends a revision receipt. A registered rescore policy may report an additional score track, with the original as-issued track retained, and the revision contributes zero extra units to the primary monitor: the same realized outcome cannot add another update to the same sequential process. A carrier or yard definition change starts a new segment unless the predeclared crosswalk passes on the actual artifacts.

```rust
struct ForecastSlotRef(ContentHash);     // Gauge's frozen roster item (campaign, target, origin/horizon, arm, track)

// What a caller submits. It carries a roster slot and no stamp; a request that tries to supply a stamp is refused.
// (was: these fields sat directly on ForecastRegistration)
struct ForecastRequest {
    slot: ForecastSlotRef,               // One primary registration per slot (was absent: two timely requests could compete)
    claim: ClaimId,
    author: ArtifactOrPrincipalRef,
    artifact: ContentHash,               // The fitted artifact as issued
    dependencies: DependencyClosureRef,  // §6.3 information-bearing closure, eligible at input_cutoff
    role_plan: RolePlanRef,              // §7.2; must match the resolved cut
    input_cutoff: EvidenceCutId,         // Resolved cut (§6.3; was AsOf)
    target: ForecastTarget,          // was ScopeKey, which would force a guess at the future vintage
    horizon: HorizonRef,
    family: ForecastFamilyRef,
    baseline: Option<ForecastSlotRef>, // The frozen comparator slot for this comparative arm; None for a baseline or solo arm
                                     // (r5; was the comparator's ForecastRef, which made admission wait on its registration;
                                     // before that ClaimId, which names a body, not a registration)
    resolution: ResolutionContractRef,
    score: ScorePlanRef,
    monitoring: MonitorPlanRef,
}

// Immutable registration. Its anchor is available after the durable write.
struct ForecastRegistration {
    request: ForecastRequest,
    committed_at: RecordStamp,       // Assigned by the ledger (was also carrying the clock witness)
}

// A separate immutable append, bound to one registration's exact durable anchor. Scoring resolves the reading
// for that anchor; a registration of identical bytes at another anchor cannot borrow it.
struct ForecastCommitWitness {
    forecast: ForecastRef,
    clock: ClockWitnessRef,          // §32.4 ClockReading and registered witness revision
}

// The stable target. It excludes the outcome vintage and the role binding, which are not known at registration.
struct ForecastTarget {
    estimand: EstimandRef,           // Includes report definition, statistic and unit basis
    support: Support,                // Includes the target period and population
    series_segment: SeriesSegmentRef, // Definition segment; a definition change starts a new segment
}

enum Resolution {
    Pending,
    Scored { outcome: ClaimId, receipt: ScoreReceiptRef },
    Missing { reason: MissingOutcomeRef },
    Ineligible { reason: RefusalCode },
}

trait ForecastLedger {
    fn admit(&mut self, request: ForecastRequest) -> Result<ForecastRef, Refusal>; // The ledger builds the registration,
                                        // makes it durable at its slot, then appends its ForecastCommitWitness; a
                                        // byte-identical retry recovers that anchor and witness; different bytes at the
                                        // same slot are a typed conflict
    fn close(&mut self, forecast: ForecastRef, acquisition: AnchorRef)
        -> Result<Resolution, Refusal>; // Registered service only; retries return the committed disposition
                                        // (was resolve(forecast, outcome: ClaimId) -> ScoreReceiptRef: first caller wins)
}
```

**DESIGN** Roster slots. A `ForecastSlotRef` is the content address of a frozen roster item keyed by campaign, target, origin and horizon, arm and issuance track (for example raw or corrected). The roster fixes, before outcomes are visible, the permitted origin, the author or artifact policy, and which tracks enter comparison, as links between slots. By slot, the ledger publishes the canonical request digest, its resolved immutable prediction and the registration atomically at one anchor, after validating the referenced Claim body, the fitted artifact digest, the eligible dependency closure and, for a comparative arm, that its `baseline` slot is the one the roster links. The two arms can commit in either order. A byte-identical retry recovers the same anchor and any witness already attached, even after the deadline. Different bytes at the same slot are a typed conflict: they neither replace the record nor get a new witness. **Pairing at close (r5, R5 review A item 2).** At the registered close, join the two eligible registrations by their pinned slots and verify each one's own cutoff witness and matched outcome. If the comparator slot is unfilled or ineligible, persist that pair disposition and keep the candidate's standalone score and issued count; no primary paired skill or paired-monitor update exists for that pair. Late comparator material belongs only to an eligible diagnostic track. The pair disposition is recorded once per roster pair and track. Other pre-enrolled tracks keep their own slots and denominators, and diagnostic registrations and unfilled slots supply no extra primary score or monitoring unit. Without the slot, two workers can submit different timely forecasts for one roster item, or a lost acknowledgement can do so on retry, and neither the timestamp nor per-`ForecastRef` close tells the scorer which one counts.

**DESIGN** `frr-claim` owns the slot transition and its checks, with a synchronous test port for compare-and-append and the injectable clock at BD-0022. The live composition supplies durable compare-and-append through the §33 store adapter and appends clock evidence only after its durable acknowledgement. BD-0159 exercises the same transition on the native adapter, with the existing synthetic releases, before BD-0270 authorizes enrollment. The slot fixtures are in `PO-EPI-13`.

**DESIGN Why.** An immutable parser snapshot secures source bytes. A forecast commit secures what was predicted using which information. The two receipts together catch a late prediction, a mirror substitution and an ex post cleanup whose final values otherwise look entirely plausible. The anchor and its witness prove which prediction was already durable before the period (mining §10.1, B4:496–504, 532–537).

**DESIGN** The target is split from the evidence used to predict and to resolve it. A `ScopeKey` includes an immutable vintage and role binding, and the outcome release generally does not exist at registration, so comparing complete `ScopeKey`s would force an implementation to guess the future vintage, mutate the registration or weaken its equality check. Target equality still includes the reporting convention, support, population and period. At resolution, match the outcome Claim's definition, support and segment to `ForecastTarget`, then check its observed vintage, coverage and `Monitor` binding against the frozen resolution contract; the resolved score adds the actual release digest and the Monitor role witness. In a partial week, whether the first release is eligible comes from the frozen coverage rule, even when a later workbook looks complete. Use the ledger-assigned commit stamp and each registration's own commit witness for both candidate and baseline eligibility. Persist the primary disposition and score once per forecast and score track, and the monitor update once per stream and registered unit, committed with its receipt or through durable idempotent delivery. A mirror that delivers the same target twice, an arrival order that differs between replays, or a concurrent retry returns the full committed disposition, including missing and ineligible cases; conflicting payloads for the same identity enter discrepancy review. A corrected outcome may give a separate revision-track score with its own receipt, but contributes zero extra units to the original sequential stream, whose primary result and history stay intact. **FACT** The publisher already shows both cases. A CSX system outage on 2026-10-27 left the EP 724 and EP 787 reports without data for October 27–29, with restated reports promised only if the data are recovered; CPKC restated an item for weeks 19–24 of 2025, and Union Pacific restated "Trains Held" for weeks 1–14 of 2024 ([STB Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/), retrieved 2026-11-27).

### 10.3 Scores, coverage and feedback

| Target | Score and diagnostics |
|---|---|
| **DESIGN** Ordered quantity, including dwell, speed and volumes | Continuous ranked probability score (CRPS) on the registered distribution and unit, with candidate and baseline paired on identical cases. Report skill \(1-\bar L_{\rm model}/\bar L_{\rm baseline}\) where the baseline loss is positive. Otherwise show paired losses and mark the ratio undefined. |
| **DESIGN** Quantiles or central intervals | Admit these §10.2 predictions in their issued form: an `Interval`, or a `ClaimValue::Quantiles` grid (§8.2). A grid's quantile levels strictly increase, its values are nondecreasing in the Claim's unit, and it carries every level the chosen score pre-enrolled. Interval score \(u-l+(2/\alpha)(l-y)_++(2/\alpha)(y-u)_+\) at a registered central \(1-\alpha\) level. A grid may use the weighted interval score with its registered levels, weights and normalization, frozen before issuance. Show interval width and lower/upper misses. A finite grid by itself is ineligible for a CRPS or PIT receipt, so `GATE-YC-PROSP-01`'s distributional CRPS requirement is unchanged (r5, R5 review A item 7; was "use a declared weighted interval score when only a quantile grid is issued", with no grid shape in §8.2). |
| **DESIGN** Event or ordered class | Brier score for a stated event and ranked probability score for class distributions. If using log score, any positive probability floor belongs to the registered issued distribution and is fixed before resolution. |
| **DESIGN** Calibration | Report coverage hits over eligible resolved targets at each registered level, widths, bias and probability integral transform (PIT) diagnostics. Use randomized PIT for discrete outcomes under the predictive law. Stratify by source, horizon, carrier, yard or reporting regime where the denominator supports it. |

**DESIGN** Keep the numerator and denominator for scheduled, registered, resolved, paired, missing, excluded and revised cases. Report time blocks, carrier/yard coverage and any forecast windows that overlap. A full yard × week grid increases descriptive power. The independent or conditionally valid monitoring unit may still be the release week. Coverage on the reported population qualifies that population. Conformal intervals require registered exchangeability or an independently justified variant, with its own coverage checks.

**DESIGN** Outcome selection is part of the contract. Before outcomes open, freeze the enrollment population, the resolution deadline and the population to which a promotion would apply. Distinguish late or partial source releases from candidate abstention. For coverage claimed over the scheduled population, report the missing-outcome bounds \([\,\text{hits}/\text{scheduled},\ (\text{hits}+\text{unresolved})/\text{scheduled}\,]\) before any sampling uncertainty, using the registered eligible denominator and weighting rule. A narrower inference needs a registered, justified observation model. Losses are scored for the resolved population at that scope. A skill claim over the scheduled population needs a justified treatment of unresolved losses, or a bound sufficient for the registered decision, because unbounded losses on missing cases have no distribution-free bound.

**DESIGN Why.** A prespecified exclusion rule makes the computation reproducible but does not make the selection ignorable. In an illustrative null with true coverage 0.80, a reporting mechanism that publishes every miss and one quarter of the hits resolves 0.2 + 0.2 = 0.4 of the weeks, half of them hits, so resolved-only coverage converges to 0.50 however many independent weeks accrue. The scheduled-population bounds are [0.20, 0.80] and contain the truth. Reversing the selection would hide a real deterioration. The STB documents real partial weeks and restatements (§10.2), which makes this a relevant fixture; it makes no claim about the cause of any actual gap.

**DESIGN** Score service availability alongside forecast quality, because a model can improve paired CRPS by omitting the hardest yards or weeks. Before outcomes open, freeze the eligible target roster, the candidate's minimum issuance rate for any claimed deployment population, and the baseline fallback. Report the candidate's coverage of the roster, paired skill on common cases, and, where that policy is registered, a full-roster comparison of the candidate-plus-fallback policy. Separate prediction abstention from unavailable outcomes. Apply the same accounting to grouped public validation when a candidate may refuse difficult rows (BET-1's common-case rule).

**DESIGN** Fit a discrepancy correction only after the relevant resolution is logged and scored. Allow shared bias and dispersion terms across demonstrably compatible series, with uncertainty in the pooling. Publish the raw forecast, correction and corrected forecast under distinct method versions and score both on fresh outcomes. Small denominators remain visible. As-known hindcasts, Test Track simulation-based calibration and reference classes can inform priors or design. Each stays in its own evidence track.

### 10.4 Sequential monitors and actions

**DESIGN** Predeclare the outcome order, missingness rule, test unit, null, predictable adaptation, stake bounds and family error allocation. For an undercoverage test let \(H_t\) be the hit indicator at the registered unit and require \(E[H_t\mid\mathcal F_{t-1}]\ge p_0\) under the null. With predictable negative stakes \(\lambda_t\) keeping all factors nonnegative, \(E_t=\prod_{j\le t}(1+\lambda_j(H_j-p_0))\) is a nonnegative supermartingale under that null. Alarm at \(E_t\ge 1/\alpha_{\rm stream}\). An analogous bounded block-average score needs the corresponding conditional mean guarantee. Eventual marginal frequency by itself supplies insufficient justification.

**DESIGN** The conditional-null guarantee must cover the stream actually scored, including the timing and selection of partially observed blocks and any changing yard weights. Freeze the unit-opening order, the resolution deadline and the stake inputs before that unit's outcome is observed, and process each unit at its registered closure in the declared order. Late releases go to their registered diagnostic or revision track. If eligibility is revealed only together with the outcome, demonstrate the null under that observation process before a confirmatory update uses it; otherwise keep descriptive scores or a separately justified fixed-design result. A preregistered exclusion or a large effective sample size alone supplies no conditional guarantee. An operational alarm may still run while confirmation is pending.

**DESIGN** A race against seasonal-naive can use a predictable bounded paired loss difference with a null of no conditional candidate advantage. On a registered bounded outcome domain, normalize by a fixed scale declared before scoring. For unbounded scores, use a separately declared bounded statistic with its own estimand, or keep the raw proper score and use a preplanned inference design. A cap, exclusion or changed normalization must never be chosen after seeing the loss. Overlapping horizons and correlated releases need blocked or conditionally ordered scoring. If neither is justified, report diagnostics without an anytime-valid label.

**DESIGN** Record the direction and decision of each race. A gain test can reject "no conditional candidate advantage" and support a gain claim. A withdrawal test for an existing skill receipt instead protects the registered minimum conditional skill under its null and alarms in the deterioration direction. Failure to establish a gain leaves promotion unearned without establishing deterioration. The undercoverage process above keeps its own conditional null. Monitor fixtures exercise both directions under a null with a common weekly shock, with accepted candidates at the declared edge, and with a planted decline from a previously qualifying regime.

| Monitor | Input and action |
|---|---|
| Coverage or skill | **DESIGN** One update per eligible committed unit. Crossing the registered threshold issues an alarm Claim, suspends the scoped qualification for new uses and opens an investigation. |
| Conditional PIT or residual structure | **DESIGN** Enable sequential PIT only against a declared joint conditional predictive law and order of releases. Diagnose location, spread and cross-yard dependence. Correlated marginal PITs can be descriptive. Residual audits inspect common upstream causes. |
| Abrupt CUSUM shift | **DESIGN** Calibrate a cumulative-sum detector on null runs at the declared dependence unit. Treat alarms as operational triggers with reported false-alarm and delay estimates. Spend a separate budget if they also withdraw qualification. |
| Schema, identity, unit or staleness | **DESIGN** Waybill alarms on drift, stale activity vintage, missing releases or unresolved mapping. Quarantine the suspect vintage, preserve the last admitted snapshot with its age, and stop new scope-dependent qualification until reviewed. |
| Outside applicability or structural reversal | **DESIGN** If the new case falls outside the checked regime or admissible forms reverse a binding decision, suspend the transfer claim. Offer bounds or a supported coarser view. Route a scoped notification to Interlocking where a live authority dependency exists. |

**DESIGN** `Armed → InvestigationOpen → Disposition → Rearmed` is an append-only lifecycle. A disposition identifies a data defect, added hypothesis, frozen correction or false alarm. Cases keep the triggering evidence and reviewer. Rearming pins a new manifest, consumes its declared error budget and begins on eligible fresh outcomes. For multiple monitors and restarts, budget jointly or spend from a registered total. Retiring an inconclusive stream gives no free retry. Existing forecasts keep their historical record while the current envelope shows suspension.

**DESIGN** Confirmation family (r5, R5 review A item 5). Fixed and sequential confirmation register one error budget per selectable claim: the registered promotion decision and every alternative that can advance it, whatever its stream name, including any candidate (raw or corrected), horizon, series grouping, score or monitor whose result can be chosen. This is the selection-family principle that §28.8 adopts for Arena. Pin the member tests, the rule for choosing among them and their allocations in the `ScorePlanRef` or its linked monitor plan before outcomes open. The default is a fixed allocation whose sum is at most the family budget; it holds under any dependence among the members without estimating it, and a registered joint procedure may supply a different checked bound. An append-only allocation record is keyed by confirmation family and test, so a renamed stream or gate revision cannot reset a budget, and abandoned looks keep their allocations. A preselected single-arm test keeps its full registered allocation while the other alternatives stay descriptive. An arm chosen after inspecting outcomes is descriptive here and needs fresh eligible blocks to confirm. **Why.** If 20 independent null tests each reject with probability 0.05, at least one rejects with probability \(1-0.95^{20}\approx0.64\), so promoting whichever arm passes overstates the evidence. The skill, coverage and dependence conditions of §10.5 still decide each comparison (`PO-EPI-15`).

```rust
enum MonitorState {
    Armed { plan: MonitorPlanRef, last_unit: Option<ScoreUnitRef> },
    InvestigationOpen { case: InvestigationRef },
    Disposed { case: InvestigationRef, disposition: DispositionRef },
}

struct MonitorUpdate {
    state: MonitorState,
    score_unit: ScoreUnitRef,
    alarm_claim: Option<ClaimId>,
}
```

### 10.5 The Yard Check truth signal and gates

**DESIGN** §21 consumes five evidence legs with distinct claim types. Record parity checks reproduce filings and expose discrepancies. Sealed public holdouts perform holdout validation on their sampled support. Prospective scoring tests registered published targets. Test Track supplies known-answer coverage and refusal tests. Partner operating records, if admitted under OD-11, are sealed first and independently scored at their own support as partner reconciliation, the only realism use of that word (B4:937–950, 1182–1186, B8 CF-04/05; MF-1, ID-40).

**DESIGN** The ledger hands Yard Check immutable score and coverage receipts, validity domains, unresolved outcomes, comparator results and monitor dispositions. The M1 blind run builds the record. `GATE-YC-PROSP-01` (§21; was B4 `GATE-B4-PROSP-01`, B4:1205) keeps the M2 **TARGET** of at least 26 calendar weeks enrolled, CRPS skill at least 0.10 versus seasonal-naive and nominal 80% coverage in \([0.72,0.88]\), scoped to the eligible registered yards and periods. Twenty-six weeks is an enrollment target, not a confirmation: with 26 independent hits at true 80% coverage the standard error of the coverage fraction is about \(\sqrt{0.8\cdot0.2/26}\approx0.078\), almost the whole distance to either acceptance endpoint, and correlated rows within a release widen it. Six months gives about 26 weekly outcomes per series and fewer independent-equivalent ones (MF-11). Before the blind run, freeze the inference procedure and the dependence-adjusted information or precision each confirmatory score requires. Report both the calendar weeks and the dependence-adjusted count under that design. A yard panel adds diagnostic power but cannot multiply independent replication. An unverified dependence contract or insufficient information yields descriptive scores and a pending confirmation receipt with its actual denominator, which is a legitimate M2 outcome. §21's prospective gate and §40 reference this single admission test. The program gate at M3 uses the scored record with the other Yard Check legs at their respective supports.

**DESIGN** An EP 724 pass can qualify a named-yard weekly dwell forecast against the published series. A Form 55 pass can qualify the stated monthly system forecast. A car-level estimated time of arrival, an unreported yard and an operating-plan or capital decision require their own binding input and outcome evidence. Shadow or override evidence can support agreement, error and model-conditional estimates. Causal improvement requires its own identifying design (C-B3-02). Promotion eligibility never sets an authority flag.

**DESIGN** Causal transport (r7, DR E13). A forecast, parity or holdout receipt qualifies a prediction of an observed functional at its scope. It never qualifies an intervention effect. Two admissible mechanisms can match every admitted observational summary and still predict opposite responses to the same pricing, service or maintenance intervention, because observation-law equivalence (§7.3) does not imply intervention equivalence. An intervention-value Claim therefore cites Train Order's causal decision specification (`CausalDecisionSpec`, D7 §24.6.3). That specification binds the treatment and policy version, the baseline, the eligible population and interference scope, the timing and the observation and reviewer policy, the outcome and value perimeter, the identification basis, the remaining assumptions, the differences between the evidence setting and the target, and bounds on model disagreement. Gauge renders a predictive pass and the intervention ranking separately. Where the admissible causal models agree on the decision, the Claim carries that scoped robustness certificate. Otherwise it carries the reversal witness and an evidence-acquisition proposal (§9.2), and its guarantee kind for the intervention is `ModelConditional` (§8.3). Changing the reviewer policy or the interference population requires a scope and transport reassessment and never reuses the old receipt automatically (§29.8). **Fixture (proved under `PO-DEC-11`, D7 §24; CO7-I1-6):** two mechanisms with identical admitted summaries and opposite intervention responses. The predictive receipt may pass while the intervention ranking stays unresolved. An admitted randomized or otherwise identifying fixture then separates them. A mutant that promotes the predictive pass to an intervention claim fails.

**DESIGN** The §29.8 R1 → R2 consumer requests its own scoped confirmatory forecast receipt for the artifact, desk and public-metric scope it would promote. Apply §10.2 pre-period commitment, §10.3 population accounting and §10.4 conditional-null checks against the ladder's registered thresholds (its 30-forecast floor, 70–90% coverage band for nominal 80% intervals and e-process against the naive baseline), with the candidate, comparator, scope, missingness contract and dependence unit fixed. A forecast filed after its target period began is not prospective even when registered before resolution, and 30 resolved yard rows from one weekly release are not 30 replications. Show the resolved forecast count and the effective monitoring units separately. An unresolved, descriptive or suspended receipt leaves the promotion unopened. This authority predicate stays distinct from `GATE-YC-PROSP-01`, whose 0.72–0.88 band and 0.10 minimum skill apply to a different claim. Fixture: 30 cross-yard rows from one unresolved dependence block keep their 30 resolved rows in the report and leave the promotion unearned; a separately registered qualified campaign at the required scope is the positive control.

**DESIGN** For `GATE-YC-PROSP-01`, test the actual thresholds. On the same paired population and weights as the registered CRPS skill, establish positive baseline mean loss for the claimed population, and require the lower uncertainty bound of the mean of `0.90 × baseline CRPS − candidate CRPS` to be at or above zero; for positive baseline loss this is equivalent to skill of at least 0.10, and the ratio is reported where defined. Require the registered coverage uncertainty interval to lie wholly inside [0.72, 0.88] at the claimed population, including §10.3's treatment of missing outcomes. Before enrollment, freeze the group and weights, the uncertainty procedure and decision schedule, the minimum information or precision and the error allocation; a qualified result needs both inequalities under that procedure. A fixed-design plan uses its predeclared evaluation point and dependence justification (MF-11). A sequential plan additionally needs `GATE-EPI-6` and §10.4's conditional-null contract for its actual statistic, so GATE-EPI-6 does not apply to a fixed design. A race against zero gain, a positive point estimate with a crossing interval, or an undefined skill ratio leaves this promotion unearned: favourable point estimates remain descriptive evidence. A confirmatory receipt declares its fixed or sequential method, its error allocation and its observation contract, and §21 and §40 consume that one scoped disposition.

| ID | Obligation, gate or kill |
|---|---|
| `PO-EPI-13` | **DESIGN** Verify append-only forecast commits and scores. As-of replay at the declared determinism class survives late snapshots. Reject a one-week-late EP 724 forecast, wrong target definition, revised input from after cutoff and early target access (`T-YC-8`, was B4 T-008, by the App. B.5 home-area rule; `PO-YC-2`, was B4 PO-B4-05). **Dependency-closure and stamp fixtures:** pre-cut source bytes joined through a post-cut yard alias or fitted feature fail the historical claim until that dependency is replaced with an eligible version or demonstrably rebuilt from eligible inputs. A backdated `ForecastRequest`, a request that supplies its own stamp, and a commit whose clock-witness uncertainty spans the target boundary each fail to earn a prospective receipt. **Durability-order fixtures:** a write started before the period start and acknowledged after it, a crash after registration but before witnessing, and two registrations of identical forecast bytes at different commit anchors; none may borrow the early reading, and an idempotent retry can recover an already appended witness for the same anchor. **Roster-slot fixtures (on BD-0022's test port; repeated on the native adapter by BD-0159):** race identical submissions and then different payloads for one slot, lose the first acknowledgement, and retry after the period start; exactly one request and anchor survive, the original witness alone can qualify it, and the losing request has no primary score. **Pairing fixtures (r5; BD-0022's test port, then BD-0159):** run candidate-first, comparator-first and absent-comparator cases, plus a late comparator and a pre-enrolled fallback on its own track. The first two give the same paired score and disposition, each receipt keeping its actual commit anchor. The third keeps the timely candidate's standalone score and issued count without a paired score, and late comparator material enters no primary pair. A pre-period commit that references prediction bytes resolving only after the commit fails. **Period-key fixture:** two CPKC rows with the same apparent year/week key and different actual periods or perimeters; a forecast committed after the actual period began but before the Wednesday filing deadline is refused (§10.2). |
| `PO-EPI-14` | **DESIGN** Replayed duplicate releases, dependent mirrors, overlapping windows and revisions cannot spend the same unit twice. Resolve an eligible future vintage unknown at registration, then race mirror deliveries and interrupt before monitor acknowledgement: recovery yields one primary score and one stream update. Plant a partial week, a revision, a cohort-wide shift, a correlated null and an out-of-domain scale change. Verify the resolution rules, the advertised monitor actions in both race directions, and correct ledger denominators, including roster coverage and abstention. **Publisher-order fixtures:** replay the same pinned publisher vintages in opposite arrival orders and require the same primary value, score and monitor unit; include a late authoritative original whose order is unknown at close, whose track records non-resolution and stays closed when the original arrives. **Informative-missingness fixture:** at a true hit rate of 0.80, publish every miss and one quarter of the hits; resolved-only coverage is 0.50, and the ledger must reject promotion or withdrawal for the scheduled population on that selected fraction while reporting the [0.20, 0.80] bounds. **Skill-threshold and comparator controls (BD-0188):** baseline mean loss 1 with candidate mean loss 0.95 yields a positive gain and fails the 0.10 effect requirement of `GATE-YC-PROSP-01`. A valid seasonal correspondence with known error history yields an exact baseline ensemble. An unmatched extra week and a changed definition keep their enrolled cases and return the declared missing-comparator disposition (§10.2). **Quantile-grid fixtures (r5, §10.3; BD-0159 admits and keeps the issued bytes, BD-0188 checks score dispatch):** the central interval [2, 8] at the 80% level against an outcome of 10 scores \(6+10\cdot2=26\); crossing quantiles are refused at admission, and a CRPS or PIT request on a finite grid alone is refused. |
| `PO-EPI-15` | **DESIGN** A failing monitor suspends only its actual dependent qualifications and triggers the declared authority handoff. A late correction cannot alter old score rows, erase the alarm or restore promotion without the registered fresh-evidence rule. **Confirmation-family fixtures (r5, §10.4; BD-0187 sets up the monitors, BD-0188 checks the joint allocation, BD-0190 requires the receipt):** two interchangeable arms under one shared-null fixture, a renamed retry, budget exhaustion and a preselected single-arm control. A fixed or sequential promotion under `GATE-YC-PROSP-01` cites its allocated decision receipt, and the renamed retry draws from the same allocation record. |
| `GATE-EPI-5` | **TARGET** Before BD-0156 opens the M1 live roster, BD-0270 files the BD-0159 synthetic-release fixture result. The fixture must reject late or wrong-scope prospective commitments and catch a duplicate resolution that would append a second primary score or monitor update. At M1 exit, BD-0176 separately checks every enrolled case against its ledger status at the pinned review cut, including pending cases (bookkeeping, ID-40 case b). The live check is an M1 exit input (r6, R6 review A item 5; was one condition that also required "all scheduled cases match their ledger statuses" of the pre-enrollment filer). Archive and migration receipts from Week 0 remain Waybill-owned. |
| `GATE-EPI-6` | **TARGET** Before invoking confirmatory sequential evidence, the implementation satisfies the registered error budget on prespecified null simulations and meets the prespecified sensitivity and detection-delay targets on drift controls. Report the upper false-alarm bound, finite-run power and actual dependence unit. A simulated pass checks the implementation only: simulated false-alarm performance cannot establish the conditional null on carrier reports, which needs the registered dependence contract (MF-11, `KILL-EPI-5`). The null simulations include the informative-missingness process of `PO-EPI-14`, on which the monitor must issue no confirmatory promotion or withdrawal for the scheduled population, and a second fixture with an admissible observation process must keep the declared monitoring behaviour under delayed delivery. Interlocking tests enforceable exposure and detection time separately. |
| `KILL-EPI-5` | **DESIGN** Drop confirmatory status for a sequential stream if the null or dependence contract fails, including a null fixture with excessive false alarms. Keep descriptive residuals, quarantine or slow the affected qualification and re-register on justified units. |
| `KILL-EPI-6` | **DESIGN** Retire the crosswalk for a series segment if common-key parity or definition checks fail. Freeze the legacy series and qualify the successor prospectively under a new segment. Retain the rest of the public forecast program. |

- **HYPOTHESIS** `A-EPI-5` assumes a dated, comparable release stream yields enough eligible outcomes on the blocked support (MF-11 expects about 26 weekly outcomes per series in six months, with fewer independent-equivalent outcomes). The archive overlap audit and first blind ledger measure it. If it fails, suspend the prospective gate for that scope and continue known-answer and parity work.
- **HYPOTHESIS** `GB-EPI-5` proposes a release-blocked model race paired with conditional PIT on the joint yard panel. Challenge it with unchanged marginals and a planted cross-yard dependence shift. Keep the conditional monitor only if it catches the shift sooner at the same false-alarm budget on fresh nulls and alternatives.
- **OPEN** `OPEN-EPI-5` belongs to Waybill and Yard Check. Admit each post-migration EP 724 series to continuity only after the overlap, metric definition and entity checks pass (`T-YC-13`, was B4 T-013; was `OPEN-B4-07`; §40 registers `OPEN-EPI-5` as an alias of `OPEN-SRC-1`). A post-cutoff portal first release is canonical for scoring at its own admitted support (§11.4) whether or not continuity passes, so the default is a separately registered series with legacy and successor scores visible (r6, CO5-I2-3 (b); D3 `OPEN-SRC-1`, r5).
- **OPEN** `OPEN-EPI-6` belongs to Gauge and Yard Check. Freeze the dependence unit, null, horizon set, error spending and reporting thresholds using discovery outcomes and synthetic controls. Default to descriptive scores and fixed, preplanned evaluation until a confirmatory design is justified.

<!-- DRAFTER NOTES
Binding conflicts incorporated: B1 publication brackets replaced as valid-time evidence by C-B1-01. The spine's four clocks govern, with observation and delivery as metadata. B4 contraction thresholds are diagnostics under C-B4-01. B4's county GTM ceiling is downgraded pending independent scale and county transfer. B4's maximum baseline error is replaced by minimum error on common cases. Form 55 geographic wording in B1, B2, B5, R5 and uncorrected E085 yields to ERR-2 and CF-09. B3's earlier R3 release paths yield to B8's draft-only contract.
Unverified items left open: usable NEI county/SCC payload and independent county-scale transfer, observation lag bounds, EP 724 successor comparability, and null/dependence contracts on the public forecast series. No qualification or runtime result is asserted. New residual-uncertainty and monitoring mechanisms are design choices adapted from mining.
D10 register: PO-EPI-1…15, GATE-EPI-1…6, KILL-EPI-1…6, A-EPI-1…5, GB-EPI-1…5, OPEN-EPI-1…6 and NL-1…15. Round 1: §7.5 adopts the integrator-added GATE-EPI-7 (MF-1). No other new IDs; PO-EPI-1, -2, -6, -10 and -14 were extended in place. New type sketches: InformationCut, CheckReceiptRef, UseAssessment, ForecastTarget, KnowledgeState::Unresolved. GaugeEnvelope no longer embeds EffectEnvelope (Cab composition, §35.2). Cross-reference original B IDs inline. Coordinate Waybill's archive/crosswalk and Yard Check's prospective and partner gates with D3/D4. Gauge does not allocate a second prospective-performance gate ID. CF-07 mappings remain owned by the shared refusal registry.
Round 2 (integrator I1, 2026-11-27; detail in planning/rounds/R2_integration_I1.md): no new IDs. I2 hand-offs: §6.3 now
registers EvidenceCutId (with ResolvedCut) and CivilInstant as frr-core wire types whose meaning §6.3 defines; PO-EPI-2 gains
cut-identity fixtures; §8.6 points ExactSpeed to §32.2 (D9 to register it). Extended in place: PO-EPI-10 (elapsed-time and shared wire-type fixtures), PO-EPI-11 (whole-menu fixture), PO-EPI-13 (dependency-closure and stamp fixtures), PO-EPI-14 (informative missingness), GATE-EPI-6 (observation-process nulls), GATE-EPI-7 (receipt-resolution fixtures). New subsection §8.6 (type index). New type sketches: UseContext, ResolvedCheck, ForecastRequest, CurrentUseView, CanonicalClaim, EvidenceRead, Availability, UsePurpose, CalibrationStatus, GuardWitness, GuardReceiptSet, Bounds/Bound, ValidWindow/TimeBound, Probability, CoverageLevel. CheckReceiptRef no longer carries a kind; ClaimType's wire enum moves to frr-core (hand-off to D9 §35 and D10a §39.3/§40.2). Renamed in sketches: UtcInstant → UtcMillis (§32.4), Level → CoverageLevel, ReviewInstant → UtcMillis. Hand-offs: D5 §17 renames its EvidenceColour field; D9 §32 registers the forecast-ledger clock witness; D8 §29.7 consumes the current-use revisions at its send preflight; D4 §14.4/§21.4 consume the reporting-population recipes; D7 §24 applies the whole-menu robustness rule.
Round 3 (integrator I1, 2026-11-28; detail in planning/rounds/R3_integration_I1.md): no new IDs. Sketch changes: ClaimUse and
Provenance take EvidenceCutId (Provenance splits cut from used_inputs); EvidenceRead gains resolved_cut; ResolvedCheck gains
specification and evaluated_subject; ForecastRequest.input_cutoff is an EvidenceCutId and baseline an Option<ForecastRef>;
ForecastRegistration loses its clock field to the new ForecastCommitWitness; ForecastLedger::resolve becomes close(forecast,
acquisition). Extended in place: PO-EPI-2 (recipient projection), PO-EPI-3 (Canadian interswitching through settlement, §6.4),
PO-EPI-4 (subject/specification), PO-EPI-10 (resolved cut), PO-EPI-11 (flip path), PO-EPI-13 (durability order, period key),
PO-EPI-14 (publisher order), GATE-EPI-5 (synthetic releases first). New FACTs: SOR/88-41 ss. 2–6; 49 CFR §1250.1; SICT Anuario
2025 Cuadros 2.2.10–2.2.11; ATTRAPI methodology page (was HYPOTHESIS). Body round-history notes compressed to "was …" notes.
Hand-offs: D9 §32.4 ClockReading wording; D10a §39–§40 adapter (specification, evaluated subject); D8 §29.8 R1 → R2 row;
D10b §45 BD-0033, BD-0156, BD-0159, BD-0160; D7 §§22–23 and §26 and D5 §17 for the interswitching arm.
Round 4 (integrator I1, 2026-11-28; detail in planning/rounds/R4_integration_I1.md): no new gate, PO or kill IDs. Sketch changes:
ResolvedCut.could_read → eligible; Provenance gains producer_access; GuardWitness.expires → stable_during; ForecastRequest gains
slot (new ForecastSlotRef); Lane → LicenceLane and TaintSet → Taint (§11.3 names); SimCursor, DeliveryCursor and ReleaseStamp
defined in §8.6 (CO3-9 (5): D2 type lint 0 non-opaque). Held register text adopted into GATE-EPI-2 and GATE-EPI-4 (CO3-9 (1)).
Extended in place: PO-EPI-6 (sample-tie control), PO-EPI-10 (producer access, counting basis, activation and reverse order),
PO-EPI-13 (roster slots), PO-EPI-14 (skill-threshold and comparator controls). New FACT: 49 CFR §1250.2(a)(1).
Round 5 (integrator I1, 2026-11-28; detail in planning/rounds/R5_integration_I1.md): no new gate, PO, kill or OPEN IDs. Sketch
changes: TimeBound gains Unbounded { witness }; ClaimValue gains Quantiles; ForecastRequest.baseline becomes an
Option<ForecastSlotRef>; CurrentUseView gains dependency_heads; EvidenceRead gains verify_gate_use (§40.2 GateUseDecision);
TickWindow and SimCursor use frr-core Tick (§32.2) instead of bare i64. New rules: half-open validity membership (§6.3), slot
pairing at close (§10.2), dependency heads for current use (§8.2), the gate-use predicate (§8.3) and the confirmation family
(§10.4). Extended in place: PO-EPI-1 (membership), PO-EPI-4 (gate use), PO-EPI-10 (dependency heads), PO-EPI-13 (pairing),
PO-EPI-14 (quantile grid), PO-EPI-15 (confirmation family). New FACTs: CTA ss. 127(2)–(4) and 129(1) and SOR/88-41 s. 7(1)
(§6.4); the CTA straight-line reading stays HYPOTHESIS (pages unreachable). §8.6 notes now record the r4 owner definitions.
Round 6 (integrator I1, 2026-11-28; detail in planning/rounds/R6_integration_I1.md): no new IDs. Sketch change:
InformationCut::Actor.delivery becomes Option<DeliveryCursor> (Dated visibility, §6.3); DeliveryCursor.generation and
.revision are typed Option<WorldGeneration> and BeliefRev (CO6-I5-8). Rewritten in place: §6.3 actor
replay (Cursor and Dated bases), §6.4 Canadian arm (M2, §22.9 settle, §23 truth-cash projection), PO-EPI-3 and GATE-EPI-1
(M1 fixed receipts, M2 native continuation), GATE-EPI-2 (About::World trigger), GATE-EPI-5 (BD-0270 fixture, BD-0176 live
check), §10.2 recipe ownership, OPEN-EPI-5 (post-cutoff first release), §8.6 index rows (AssetVersion, ActorObject, §29.6
objects, the §15.4 Tick use, §21.3 GateBinding). Extended in place: PO-EPI-2 (dated-cut fixture).
Round 7 (integrator I1, 2026-11-28; external GPT-family deep review "DR"; detail in planning/rounds/R7_integration_I1.md):
no new IDs. Sketch changes: IntervalKind::CertifiedEnclosure and ::FeasibleSet carry RegionSemantics; new types
RegionSemantics, SensitivityDomain, DomainRule, ConfidenceRegion, RegionTarget, RegionConstruction (§8.2, DR E01),
ValueTag, KnowledgeTag, IntervalTag, RegionTag (§8.2 fixed-shape vocabulary, DR E08) and GuaranteeKind (§8.3, DR EX-04);
UuTerm::FlipMargin resolves a D7 §24.3 FlipBoundary (DR E06). New rules: region semantics with the exact Normal worked
values (§7.3), the fixed-shape projection rules (§8.2), the guarantee-kind table (§8.3), the flip-margin wire type
(§9.3), causal transport (§10.5, DR E13), and terrain versus rail support in §7.2's Measured row (DR OP-01). Extended in
place: PO-EPI-6 (region semantics), PO-EPI-8 (fixed-shape projection, guarantee kind), PO-EPI-11 (public-schema round
trip). §8.6 indexes MethodCardId, FunctionalDefinitionId, AssumptionRef and SelectionScopeRef. Arithmetic checked in r7
(2Φ(1)−1 = 0.6826894921; z0.975 = 1.959964; 1.920729 nat; Φ(1) = 0.841345; 1 − e^−0.5 = 0.393469).
-->
<!--
Drafter: D3 (Part III intro; §11 Waybill; §12 Roadbed; §13 Fieldbook; Appendix J)
Date: 2026-11-27
Sources read:
  planning/drafts/_DRAFTER_BRIEF.md
  planning/PLAN_SPINE.md (binding)
  planning/brenner/B8_adjudication_and_verdict_register.md (binding)
  planning/brenner/B1_network_twin_representation.md (in full)
  planning/brenner/B4_data_calibration_truth_signal.md (in full)
  planning/brenner/B7_cross_family_attack.md (C-B1-01..03, C-B4-01..03, CF-01, CF-04, CF-07, CF-09, §8)
  planning/research/R5_free_rail_data_sources.md (in full)
  MOR_CASE.md (Decision Contract, §4 E080-E096, Errata ERR-1..5)
  planning/idea_wizard/IW_codex_30_5_15.md (I-02, I-26)
  franken_mining COMPREHENSIVE_PLAN §11, §13 and Appendix J (structure and density only)
  frankensim crates/fs-evidence/src/color.rs:209 (Color), :848 (compose), :974 (check_regime);
  frankensim crates/fs-rand/src/lib.rs:135 (StreamKey), src/philox.rs:31 (philox4x32_10) - names checked
-->

# PART III — THE RAILROAD, END TO END

Part III follows a railroad from the first byte of public data to the capital program and the rule book. Each of its sixteen sections describes one subsystem, named in railroad argot (spine §5). Each uses the per-subsystem template of spine §10 where it applies: doctrine, verdicts, data model, algorithms, interfaces, the discriminating experiment, assumptions, galaxy-brain cards, PO/GATE/KILL tables and OPEN items.

| § | Codename | Subsystem | Crates |
|---|---|---|---|
| 11 | **Waybill** | Source registry, provenance, licence lanes, holdout manifests; the free-data catalog (Appendix J) | `frr-src`, `frr-ingest` |
| 12 | **Roadbed** | Network and rights twin: claim ledger, link carrier, projections, lineage | `frr-net`, `frr-net-sa` |
| 13 | **Fieldbook** | Hidden-infrastructure inference: sidings, signals, track class, capacity | `frr-infer` |
| 14 | **Test Track** | Sealed synthetic railroads, disclosure mirror, topology families | `frr-gen` |
| 15 | **Train Sheet** | Authoritative mesoscopic integer-tick DES kernel, with the T0 screens and **Timetable** (§15.13, the micro running-time and headway compiler) | `frr-kernel`, `frr-maxplus`, `frr-macro`, `frr-micro` |
| 16 | **Trip Plan** | Operating plan: blocking, train plan, car trip plans, empty distribution, power | `frr-plan` (schema and checker), `frr-plan-solve` (engines, ID-57) |
| 17 | **Hump** | Yards and terminals: classification, dwell, interchange tracks | `frr-yard` |
| 18 | **Section Gang** | Assets, degradation cards, inspection, maintenance of way, mechanical | `frr-assets`, `frr-degrade`, `frr-mow` |
| 19 | **Rail Mill** | Materials and physics generators; the frankensim `rail-v1` extension | `frr-wheelrail`, `frr-track`, `frr-fatigue`, `packs/rail-v1` |
| 20 | **Extra Board** | Crew, workforce, labor agreements, hours of service | `frr-crew` |
| 21 | **Yard Check** | Calibration, identifiability, traffic-field ensembles and the truth signal | `frr-flow` (traffic-field estimator, ID-36), `frr-recon` |
| 22 | **Tariff** | Demand, shippers, pricing, cost hierarchy, interchange economics | `frr-econ`, `frr-demand`, `frr-interchange` |
| 23 | **Paymaster** | Truth ledger, statement projection, metric engine, FA bridge | `frr-ledger`, `frr-fa-bridge` |
| 24 | **Train Order** | DecisionCards, VOI/EVSI, scenario index | `frr-decide` |
| 25 | **AFE** | The capital program as a set function; executive optimization | `frr-capital` |
| 26 | **Rule Book** | Regulation and operating rules as versioned data; compliance state machines | `frr-regime` |

**How the sections connect (DESIGN).**

```text
 public sources ──► Waybill §11 ──► Roadbed §12 ──► Fieldbook §13 ──┐
 (Appendix J)        snapshots       carrier, rights    latent         │ ensembles of whole
                     lanes, roles    projections        configurations │ configurations
                        │                 │                            ▼
                        ├──────────► Yard Check §21 ◄───────── Test Track §14 (sealed truth)
                        │            (scores claims)                   │
                        ▼                                              ▼
   Rule Book §26 ──► Train Sheet §15 (+Timetable) ◄── Trip Plan §16, Hump §17, Extra Board §20
   (law as data)        │                         ◄── Section Gang §18 ◄── Rail Mill §19
                        ▼
                 Tariff §22 ──► Paymaster §23 ──► Train Order §24 ──► AFE §25
```

Three rules hold across Part III:
1. **DESIGN.** No section redefines a type that another section owns. Import or reference each type from its named owner. Where one consumes another's type, it sketches only the fields it reads and marks them "owned by §N" (spine §10). The diagram arrows show data flow, not crate edges: §35.2 owns the permitted Cargo dependencies. Two-way study orchestration (Fieldbook calling Yard Check identification, Yard Check consuming Fieldbook results, Test Track consuming the grammar) sits above the pure contracts and exchanges frozen inputs and outputs. The workspace DAG checks every model, fit, generator and scorer edge.
2. **DESIGN.** Decision-facing evidence, material assumptions and product results that cross a section boundary are Gauge Claims (§8), each with an evidence class, a color scoped to estimand × support × vintage × evidence role (CF-05), and a licence taint (§11). Kernel events, counters and algorithm inputs use the owning section's typed quantities (§15, §32). Those working values are bound to their evidence and versions through the enclosing manifest or receipt, so no value crosses a boundary without provenance.
3. **DESIGN.** The real-evidence path is Waybill → Roadbed → Fieldbook and Yard Check → scope-admitted Train Sheet and decision studies. Test Track consumes a pinned Roadbed projection (by its `ProjectionReceipt`, §12.5) for real-adjacency inference cases, and it may consume a Fieldbook grammar as a matched-mechanism control. Its synthetic reports enter through Waybill's synthetic-origin admission path (§11.3), and its answer key stays with the scorer. The gym runs on §14 from M1 (spine §7.18). Blinded policy qualification requires separately generated topology under CF-04. Claims about real carriers wait for measured error on their own functional (§21). (Was "§11–§13 describe the real network; §14 builds sealed synthetic railroads", which hid the Roadbed-derived family; r4.)

---

## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `frr-ingest`)

A waybill is the shipping document that travels with a car and states what it carries, where it came from and who is responsible for it (Appendix A). Waybill does the same for every byte the project reads. It answers four questions before any byte acquires a meaning: where it came from and when, under what licence, in which lane it may live, and what role it plays in which method version. (The STB *Public Use Waybill Sample* is a source registered here, `SRC-US-061`, not this subsystem.)

### 11.1 Doctrine

- **DESIGN. Fetching is not interpreting.** One immutable registry of sha256-identified snapshots serves every consumer. Roadbed (§12), Fieldbook (§13), Test Track (§14) and Yard Check (§21) read snapshots; none of them fetches (CF-04).
- **DESIGN. Licence, lane and role come first.** A byte with no licence evidence is quarantined. A lane is derived from the licence and never set by hand. A role (Calibrate, Validate or Monitor) is fixed per method version before any Validate-role byte is read (B4 §9.6).
- **DESIGN. A source is an observation with quirks, not a truth.** Every quirk carries the probe that found it and its date. The Form 55 error that reached the evidence base (E085, corrected by ERR-2) is the reason (B4 §10).
- **DESIGN. Public data is perishable, so archive first.** The EP 724 consolidated workbook ends after 2026-12-31 (E086). The live NARN service is overwritten in place (B1 §9.5). Form 55 is a six-year rolling view (B4 P5). HIFLD Open went offline on 2025-08-25/26 (R5 key finding 5).
- **DESIGN. Taint is reachability by read-set.** An artifact's lane is the join over everything its producing principal *could* read, not just the values it used (LIC-3; B1 EV-013).
- **DESIGN. Exclusions are refused at the door and tested.** Every hard exclusion (spine §7.16) has a named enforcement point and a fixture that must fail (§11.7).
- **DESIGN. Holdouts are pre-registered.** Holdout manifests are hashed at M0, before any model exists (spine §9, B8 §5 wedge).

### 11.2 Verdicts carried in

| Item | Anchor | Final state | Consequence in Waybill |
|---|---|---|---|
| B4 ingestion architecture ("Manifest": registry, deny-list, lanes, role partition, drift detectors) | B4:1002–1162 | **DESIGN, adopted.** Codename becomes Waybill; crates `frr-src`, `frr-ingest` (spine §8) | §11.3–§11.4 |
| B1 stage S0 mirror and `frr-net-mirror` | B1:931, B1:968 | **Merged into Waybill** (CF-04) | Roadbed holds no fetcher |
| CF-04: one immutable registry; fetching split from interpretation; attribution and taint carried independently; ODbL review on the actual exported artifacts | B8 §2 | **Adopted** | PO-SRC-5, LIC-1, LIC-11 |
| B1 H-009: physically separate lane stores, one-way references, taint by read-set | B8 §1.1 | **CP** | LIC-2, LIC-3, PO-SRC-2; the metamorphic firewall test is PO-NET-1 (§12) |
| B1 H-008 (licence tags per row in one store) and H-010 (everything ODbL) | B1:628, B1:630 | **Refuted** | Row tags are kept as obligation sets; the boundary is physical |
| EP 724 archive | B8 §1.4 | **DO NOW (week 0)** | §11.5, GATE-SRC-EP724-ARCHIVE |
| Form 55 geography (CF-09, ERR-2) | B8 §1.4, §2 | **FACT** | Granularity contract "Class I: one county (HQ)" on `SRC-US-028`. Form 55 enters spatial products only at reporting-system support; it is never a county or corridor baseline or a spatial marginal (MF-6) |
| C-B4-03 holdout design | B8 §1.4 | **Amended** | `HoldoutManifest` carries group key, shared upstreams and negative controls; `RolePlan` fixes the lowest-baseline rule |
| B4 source-role partition (RolePlan) | B4:927–935 | **DESIGN, kept** | Role per (source, slice, regime) per method version |
| OD-09 OSM operating-tag quarantine (OPEN-NET-2) | B8 §6 | Default: **quarantined** | LIC-9 |
| OD-04 ShareAlike micro twin | B8 §6 | Default: **built, internal, never exported** | LIC-10 |
| OD-01 provider lanes (E047) | B8 §6 | Default: provider is a manifest field | `Principal::AgentSession` carries the provider lane; `registries/licence_positions.toml` is read at session start |
| OD-06 vulnerability self-limit (ERR-3) | B8 §6 | Default: **broad self-limit** | Output deny class `X-VULN-RANK`; NTAD hazard-exposure layer quarantined (`SRC-US-009`) |
| OD-08 AREMA/AAR private corpus | B8 §6 | Default: not purchased | `Licence::PartnerDua` and the Private lane accept it if bought |
| OD-11 design partner | B8 §6 | Default: no partner | The Private lane holds no partner data until a signed agreement and a named data steward exist |

### 11.3 Data model

**Registry layout (DESIGN).** Text files are the source of truth for the registry; the blob store holds bytes. Lanes are separate directories and separate database files (LIC-2).

```text
registries/sources/<SRC-ID>.toml         one SourceEntry per source, append-only versions
registries/deny/<class>.toml             deny classes (E093, OD-06); registration refuses matches
registries/roles/<roleplan-id>.toml      RolePlan per method version (sha256-named)
registries/holdouts/<holdout-id>.toml    HoldoutManifest (sha256-named; committed at M0)
registries/licence_positions.toml        provider lanes (OD-01), read at session start
store/open/raw/<sha256>                  Open-lane raw bytes
store/sharealike/raw/<sha256>            ShareAlike-lane raw bytes (physically separate)
store/private/<scope>/raw/<sha256>       Private-lane raw bytes, one directory per scope
store/quarantine/raw/<sha256>            quarantined bytes; readable only by named census recipes
store/<lane>/canon/<table-digest>        canonical typed tables
store/snapshots.jsonl                    append-only, hash-chained snapshot (custody) log
store/staging/<acquisition-id>/          staged candidate acquisitions; never read by consumers; kept for diagnosis
store/admissions.jsonl                   append-only, hash-chained custody-linked audit of interpretations, admissions and release-set head changes
store/drift/<snapshot-id>.json           drift reports
inbox/manual/<SRC-ID>/                   human-acquired files awaiting registration
```

**Types (DESIGN; stable Rust, `#![forbid(unsafe_code)]`; no frankensim type in any authority type, mining rule R-1, E012).** Part III's Rust blocks use std types only: text fields are `String` and the NRWN UUID is `[u8; 16]` (was `SmolStr` and `Uuid`, third-party types with no §34 admission row; r4). Exact quotients use `frr-core` types (§32).

```rust
// ---------- identity ----------
pub struct SrcId(String);              // ^SRC-(US|CA|MX|NA|OSM)-[0-9]{3}$ ; never reused (tombstoned)
pub struct Sha256(pub [u8; 32]);
pub struct SnapshotId(pub Sha256);      // sha256 over the canonical snapshot-manifest bytes (spine §8)
pub struct SchemaVersion { source: SrcId, major: u16, minor: u16 }   // a minor bump may only add columns

// ---------- licence, lane, admissibility ----------
pub enum Licence {
    UsPublicDomain,                     // US federal work; NARN: "unrestricted public use" (R5 §1, B1 EV-014)
    OglCanada { version: String },     // version read from the licence-evidence snapshot
    StatCanOpen,                        // listed separately by B4:1024; text confirmed at registration (OPEN-SRC-6)
    CcBy4,                              // datos.gob.mx (ATTRAPI), Iowa DOT, Source Cooperative HIFLD mirror
    Odbl1,                              // OSM; Overture rail (derived from OSM, R5 §2)
    NoExplicitLicence,                  // e.g. Quorum GMODS (R5 §5) => Quarantined(TermsUnchecked) until documented
                                        // terms and an internal acquisition/use decision exist; then Private(Internal) custody (LIC-1)
    ModelOnly,                          // GCOR, NORAC: rules are modeled, text is never mirrored (E096)
    PartnerDua(DuaId),                  // design-partner data-use agreement (M-P only, OD-11)
    Unknown,                            // => Quarantined(LicenceUnknown) until evidence is recorded
}
pub enum LicenceLane { Open, ShareAlike, Private }        // spine §7.15; one store per lane
pub enum Admissibility {
    Admitted(LicenceLane),
    Quarantined(QuarantineReason),      // LicenceUnknown | TermsUnchecked | Lic9OperatingTag | Od06Exposure | Drift(SnapshotId)
    ModelOnly,
    Excluded(DenyClass),                // never reaches a store; registration fails with RC-210
}
// Three answers stay independent (CF-04, MF-15): (1) acquisition and internal-use eligibility (Admissibility),
// (2) physical custody and allowed readers (LicenceLane + PrivateScope), (3) publication eligibility (§37, OD-06).
// A Private directory controls custody only; it grants no permission to acquire, use or redistribute.

// ---------- refusal basis (R008 / MF-15; ID-48) ----------
// §31's single registry owns the refusal field schema; RC-210 stays the one source-refusal code.
// `RefusalBasis` is declared in `frr-core::refusal` with these variants; §11 keeps their meaning and the source decisions
// (r6, CO6-I5-9 (a); D8 §31.12). Its field types `LegalCiteRef`, `SnapshotId` (meaning above) and `PolicyRevision`
// (D9 §37.3) use the `frr-core` homes or digest references that D9 §35.1 registers (CO6-I5-1, I6).
pub enum RefusalBasis {
    Legal { cite: LegalCiteRef },                        // statute or regulation clause, e.g. 47 USC 605, 49 CFR 1520
    Contractual { terms: SnapshotId, clause: String },  // licence or terms-of-use text, snapshotted
    Proprietary { holder: String, terms: Option<SnapshotId> },   // e.g. Railinc/Umler
    ProjectPolicy { policy: PolicyRevision },            // owner default (e.g. OD-06's source-side filter, ERR-3); OD-10 labels it
}
pub struct RefusalRecord {
    code: RefusalCode,                  // RC-210 at registration; other RC-nnn at later enforcement points
    bases: Vec<RefusalBasis>,           // one or more; each cites the operative clause, terms or policy revision
    decision: DecisionRef,              // who decided and when
    repair: Option<RepairRef>,          // the authorized repair, where one exists (e.g. a partner DUA under §38)
    unresolved_legal: bool,             // an unchecked legal basis stays explicitly unresolved, never silently assumed
}

// ---------- roles and access ----------
pub enum Role { Calibrate, Validate, Monitor }           // exactly one per (source, slice, regime, method version)
pub enum AccessMode {
    ArcGisRest { page_size: u32 },      // read from the service's maxRecordCount; NARN: 2,000 records per query (R5 §1)
    Soda { dataset: String },          // Socrata id, e.g. "m2f8-22s6"
    StatCanWds { table: String },      // e.g. "23-10-0216"
    Ckan { package: String },
    HttpFile, Ftp, Portal,
    ManualAcquisition { instructions: String },   // a human downloads in a browser; bot controls are never evaded
}
pub enum Cadence { Daily, Weekly, Monthly, Quarterly, Annual, Triennial, Irregular, Frozen { since: CivilDate } }   // CivilDate: D9 §32.4 (r5; was `Date`)
pub struct PollPolicy {
    every: Duration,
    change_probe: ChangeProbe,          // ArcGisEditDate | SocrataRowsUpdatedAt | WdsReleaseTime | HttpValidators
    archive_before: Option<CivilDate>,  // EP 724: 2026-12-31; Form 55: yearly (rolling six-year view)
}

// ---------- the registry entry ----------
pub struct SourceEntry {
    id: SrcId, version: u32,
    was: Vec<String>,                  // provenance: B4 row id ("S-FRA-F71"), B1 SourceId variant ("Form71")
    title: String, publisher: String, jurisdiction: SourceJurisdiction,   // Us | Ca | Mx | NorthAmerica | Osm (r5; was §26.3's
                                        // `Jurisdiction`, whose US | CA | MX regimes have no Na or Osm case)
    layers: BTreeSet<Layer>,            // Physical | Rights | Service | Traffic | Commercial (spine §7.1)
    objects: BTreeSet<RailObject>,      // Tracks | Switches | Sidings | Yards | Facilities | Crossings | Traffic | ...
    endpoints: Vec<Endpoint>,           // verbatim from Appendix J; fetchers refuse any other URL
    access: AccessMode, cadence: Cadence, poll: PollPolicy,
    licence: Licence, licence_evidence: Option<SnapshotId>, attribution: Option<AttributionText>,
    admissibility: Admissibility,       // COMPUTED from acquisition/use policy x source terms x deny-list x LIC-9 x
                                        // OD-06 source-side filters; never hand-set. Output publication is decided separately (§37)
    refusals: Vec<RefusalRecord>,       // typed refusal bases (MF-15); empty when admitted
    schema: SchemaVersion,
    contract: SchemaContract,           // columns, keys, granularity contracts, unit invariants
    vintage: VintageSemantics,          // reference period, as-of, revision policy, freshness evidence
    staleness_slo: Duration, mirror: MirrorPolicy, status: SourceStatus,   // Active | Frozen | Migrating | Retired
    quirks: Vec<Quirk>,                 // each with its probe id and date, e.g. B4 P5 for Form 55
    verification: Verification,         // V | VS | U as R5 marked it, plus later probes
}
impl SourceEntry {
    /// Role per method version is read from the RolePlans, never stored twice.
    pub fn roles(&self, plans: &RoleRegistry) -> Vec<(MethodVersion, SliceSelector, RegimeId, Role)>;
}

// ---------- the snapshot: three immutable records linked by digest (acquisition, interpretation, admission) ----------
pub struct Snapshot {                   // the immutable acquisition (custody) record; never edited
    id: SnapshotId, source: SrcId, entry_version: u32, schema: SchemaVersion,
    retrieved_at: UtcMillis,            // custody event only (D9 §32.4; r5, was `Timestamp`); Gauge owns the claim's durable record stamp (§6.3)
    retrieval: Retrieval,               // Automated{client: GenericClient, http} | Manual{operator_role, attestation} | Archive{origin}
    raw: Vec<BlobRef>,                  // { sha256, bytes, media_type } under store/<lane>/raw/
    upstream: UpstreamMeta,             // ArcGIS editingInfo.dataLastEditDate | Socrata rowsUpdatedAt | WDS releaseTime | Last-Modified
    published: Option<CivilDate>,       // the publication clock
    data_period: Interval,              // what the data cover, not when they were "updated" (B1 AN-007)
    licence_evidence: LicenceEvidenceRef, lane: LicenceLane,   // was `SnapshotId`, which left the evidence capture's own base case undefined
    acquisition: AcquisitionDisposition, // Complete{pinned_cut} | CompleteUnpinned | Partial{reason} | Failed{reason}
}
pub struct Interpretation {             // one parser reading of one snapshot; a new parser or schema is a new record
    snapshot: SnapshotId, parser: ParserVersion, schema: SchemaVersion,
    canonical: TableDigest,             // Merkle root over sorted (key, row_hash): row order never changes it (B4:1062–1063)
}
// Admission binds origin using authenticated custody, independently of parser output and TableDigest.
// SyntheticOrigin names a world, renderer version and sealed-run namespace. It is absorbing under Gauge NL-9 (§6).
// Canonical byte deduplication carries no admission or origin authority (r2).
pub struct AdmissionReceipt {           // binds an interpretation to its checks, read policy and anchor
    interpretation: InterpretationId, drift: DriftVerdict, completeness: CompletenessVerdict,
    frozen_readers: Vec<ReaderRunRef>,  // every reader enrolled for this scope at promotion time, run unchanged (R001, C076; step 5)
    roster: ReaderRosterVersion,        // the enrolled-reader roster the promotion was prepared and committed against (step 5; r4)
    read_policy: ReadPolicyRef, anchor: RecordStamp,   // D2 §6.3 (r5; was the undefined `GaugeRecordStamp`)
    origin: OriginBinding,              // Real{custody: SnapshotId} | Synthetic(SyntheticOrigin); the §6/§8 origin and reality envelope
    prev: Option<AdmissionId>,          // the append-only custody and admission logs hash-chain committed events
}
// An admission is immutable. The default release-set head is a separate committed pointer (§11.4 steps 5–6).
// (Was: "The source's current admitted receipt advances atomically only after every check passes.")
pub struct ReleaseSetManifest {         // immutable; one coordinated read of several admitted members (r2)
    contract: ReleaseSetContractRef,    // registered member roles, keys and joint-cut evidence the consumer requires
    members: BTreeMap<MemberRole, AdmissionId>,   // MemberRole: a role named by the contract, e.g. NarnLines, NarnNodes
    coherence: CoherenceReceiptRef,     // Coherent{publisher_evidence} | StructuralOnly | Mixed; structural checks never upgrade to a shared vintage
    expected_predecessor: Option<ReleaseSetId>,   // compare-and-set at the §33.4 durable writer, together with
    expected_roster: ReaderRosterVersion,         // the scope's roster version (step 5; r4)
}
pub struct SyntheticOrigin { world: WorldId, renderer: RendererVersion, run_namespace: SealedRunNamespace }  // §14.4
pub enum OriginBinding { Real { custody: SnapshotId }, Synthetic(SyntheticOrigin) }   // set by the importer's scoped
                                                // capability, never by the parser (r2, B-13)
// Type owners (r2). WorldId: `frr-core` typed id (§8.6 type index; §27.4, §31.3).
// RendererVersion and SealedRunNamespace: Test Track mirror version and the sealed-run namespace of §14.4 seeds and sealing.
// ReleaseSetId: content hash of a ReleaseSetManifest. ReleaseSetContractRef, CoherenceReceiptRef: versioned references
// to the registered contract and coherence receipt (§11.4 step 6), owned here. MemberRole: an enum per contract.
// ReaderRosterVersion: content hash of the versioned enrolled-reader roster of one default scope (§11.4 step 5; r4).

// ---------- publisher versions, candidates and version bridges (r7, DR EX-01; §11.4 "Publisher versions") ----------
// Five events stay distinct for every publisher vintage: publisher release, local acquisition (step 3), parse (step 4),
// semantic comparison (a VersionBridge) and admission for one decision scope (step 5). Failure to acquire or admit a
// vintage never changes its publisher-release status, and no vintage replaces a committed one in place (C076).
pub struct PublisherVersion {           // one publisher vintage of one source, e.g. FAF5.7, FAF5.7.1 or FAF 6
    source: SrcId, label: String,       // the publisher's own label, verbatim
    release: PublisherRelease,
    supersedes: Option<String>,         // the predecessor label the publisher names, if any
}
pub struct PublisherRelease {           // a publisher fact; never inferred from our acquisition or admission dates
    date: Option<CivilDate>,            // None: announced but not released (the evidence shows an announcement only)
    evidence: Vec<AvailabilityEvidence>,   // own retrieval, archive capture or publisher stamp (below)
    verification: Verification,         // how the release record itself was checked
}
pub struct SourceVersionCandidate {     // the project-side lifecycle of one PublisherVersion; append-only
    version: PublisherVersion,
    acquisitions: Vec<SnapshotId>,      // empty until acquired
    interpretations: Vec<InterpretationId>,   // a new vintage's schema may need a new parser version
    comparison: Option<VersionBridgeRef>,     // semantic comparison with the pinned predecessor
    admissions: Vec<(UseScope, AdmissionId)>, // per decision scope, never global
}
pub struct VersionBridge {              // VersionBridgeRef: its content hash. How two vintages' cells relate
    from: (SrcId, String), to: (SrcId, String),   // source and publisher label of each side
    zones: Option<ZoneCrosswalk>,       // zone-system change; None when the partitions are identical
    base_year: Option<(u16, u16)>,      // survey or benchmark base year of each side, e.g. (2017, 2022)
    commodity_map: Option<ContentHash>, mode_map: Option<ContentHash>,   // registered code maps; None when identical
    price_basis: Vec<(String, PriceBasis, PriceBasis)>,   // per money field: basis on each side
    revisions: Option<ContentHash>,     // the publisher's revisions of overlapping annual estimates
    unmatched: Vec<(String, QuantityValue)>,  // mass or value on either side with no counterpart, by field
    common_support: ContentHash,        // the cells on which aggregates are comparable
}
pub struct ZoneCrosswalk { pairs: Vec<(String, String, Allocation)> }   // (from zone, to zone, allocation)
pub enum Allocation { Exact, Modeled { method: MethodCardId, uncertainty: ContentHash } }
    // a zone split into several is Modeled with its uncertainty; it never manufactures observed lane detail
pub enum PriceBasis { ConstantDollars { year: u16 }, CurrentDollars }

// ---------- objects behind Gauge's opaque Waybill references (D2 §8.6 index; defined here r4, I1 hand-off) ----------
// Each `…Ref` that D2 holds is the content hash of one of these immutable records.
pub struct VisibilityRelation {         // VisibilityRelationRef: the frozen MF-2 relation an evidence cut resolves (§6.3; step 6)
    principal: PrincipalRef,            // D2 §8.6 opaque principal; actor, firm or desk scope recorded where it applies
    basis: VisibilityBasis,             // Cursor(DeliveryCursor) | Dated(Vec<(AdmissionId, CivilInstant)>): when each
                                        // admission became visible to that principal; DeliveryCursor is the D2 §8.6 wire value.
                                        // D2 §6.3's `InformationCut::Actor.delivery` is `Option<DeliveryCursor>`: present
                                        // exactly for `Cursor`, absent for `Dated` in a non-simulation cut (r6, CO6-I1-6 (b))
    grants: Vec<ScopeGrantRef>,         // scoped grants and their withdrawals, so a withdrawn principal is refused on warm hits
    supersedes: Option<ContentHash>,    // a new relation never rewrites an old one (PO-SRC-10)
}
pub struct AvailabilityWitness {        // AvailabilityWitnessRef: proof that an exact vintage was available by a cutoff (step 6)
    snapshot: SnapshotId, audience: Audience,   // Public | Scoped(PrincipalRef)
    available_by: CivilInstant,
    evidence: AvailabilityEvidence,     // OwnRetrieval{retrieved_at} | ArchiveCapture{origin, captured_at} | PublisherRelease{stamp}
}                                       // a catalog timestamp, reference period or later restatement is never evidence
pub struct SeriesSegment {              // SeriesSegmentRef: one definition segment of a registered series (D2 §10.2)
    source: SrcId, series: SeriesKey,   // e.g. reporter × metric × yard for EP 724
    recipe: ReportingPopulationRecipe,  // D2 §10.2's reporting-population recipe: perimeter, eligible movements, start and stop
                                        // events, exclusions, numerator and denominator, reporting calendar; content-addressed
    valid: Interval,                    // the segment's reference periods; a definition change starts a new segment (§10.2)
    predecessor: Option<ContentHash>, continuity: Option<ContinuityReceiptRef>,   // continuity needs its own receipt (§21.4 EP 724 step 3)
}

// ---------- admission checks (§11.4 step 5; defined here; r3, were named but undefined) ----------
pub struct SchemaContract {             // written at registration (step 1); a change is a new SourceEntry version
    columns: Vec<ColumnSpec>,           // name, type, unit, nullability, null tokens
    keys: Vec<KeySpec>,                 // natural keys and their uniqueness scope (e.g. per release, per reporter-week)
    granularity: Vec<GranularityContract>,  // the support each field is admitted at (Form 55 Class I: system × month, GB-SRC-2)
    unit_invariants: Vec<UnitInvariant>,    // magnitude identities checked by `Unit` drift
    row_kinds: Vec<RowKindSpec>,        // e.g. Form 71 Combined | Reporter | Unknown report scope (step 4)
    extent: ExpectedExtentRule,         // how `CompletenessVerdict.expected` is computed (metadata row count, ID list, pages, periods)
}
pub struct UnitInvariant { id: InvariantId, identity: InvariantExpr, support: SliceSelector, tolerance: RelTolerance }
pub enum DriftKind { Schema, Identity, Granularity, Semantic, Unit, Vintage, Location, Restamp }   // one per §11.4 drift row (B4 D1–D8)
pub struct DriftVerdict { checks: BTreeMap<DriftKind, DriftCheck>, detectors: DetectorSetVersion,  // all eight keys present, or validation fails
                          semantic_mode: SemanticMonitorMode }   // r7 (DR E12): frozen per source with the detector set
pub enum SemanticMonitorMode {          // §11.4 "Semantic monitor"
    Heuristic { sensitivity_label: String },   // a change detector; it makes no unchanged-source false-alarm claim
    Calibrated(SemanticNull),
}
pub struct SemanticNull {               // what a calibrated alarm controls; every Semantic alarm records it
    strata: ContentHash,                // comparable release strata (release type, season, cadence) and their pairing rule
    reference: ContentHash,             // the frozen distance reference and the held-out calibration split
    delta0: DriftValue,                 // conditional-mean envelope: an upper confidence bound on the mean distance, not a quantile
    allowance_micro: u32,               // α_ref, the reference-estimation error added to the alarm's error statement
    epoch: u32,                         // restart epoch k ≥ 1 (a new accepted reference window starts k + 1)
    scope: AlarmScope,
}
pub enum AlarmScope { PerReference, SourceLifetime { alpha_micro: u32 }, SourceFamily { family: ContentHash, alpha_micro: u32 } }
pub enum SemanticReview { FalseAlarm, PermissibleChange, ConsequentialChange }   // typed review disposition (KILL-SRC-2)
pub enum DriftCheck {
    Clear { stat: DriftStat },                                  // statistic and threshold kept even when clear
    Notice { stat: DriftStat, blocked_uses: BTreeSet<UseScope> },   // admitted; the named uses wait for a crosswalk or decision
    Quarantine { stat: DriftStat, reason: String },            // not admitted; candidate kept for review
    Frozen { since: CivilDate },                                // `Vintage`: series status becomes Frozen
    Relocate { notice: SnapshotId },                            // `Location`: migration workflow or ManualAcquisition
    StaleUnchanged,                                             // `Restamp`: freshness not advanced
    NotApplicable { reason: String },                          // e.g. no unit invariant registered for this source
}
pub struct DriftStat { value: DriftValue, threshold: DriftValue, reference: Option<AdmissionId> }   // per kind
pub enum DriftValue { Count(u64), Ratio { numerator: u64, denominator: core::num::NonZeroU64 }, EValue { numerator: u64, denominator: core::num::NonZeroU64 } }
    // exact values, so a threshold comparison is a checked cross-product (was an undefined `Ratio`; r4 type lint)
pub struct CompletenessVerdict { expected: ExtentDigest, observed: ExtentDigest, disposition: Completeness }
pub enum Completeness { Complete, Partial { missing: Vec<ExtentGap> }, Unverifiable { reason: String } }
pub struct ReaderRunRef {               // one frozen-reader receipt; content-addressed
    reader: FrozenReaderId, version: CodeVersion, applicability: ReaderScope,   // registered in the reader enrollment (step 5)
    fixture: FixtureId, candidate: CandidateRef,                // CandidateRef: Interpretation(InterpretationId) | ReleaseSet(ReleaseSetId)
    outcome: ReaderOutcome,             // Pass | Fail { diff: ReaderDiffRef } | NotApplicable { reason }
    receipt: ContentHash,
}
pub enum LicenceEvidenceRef {           // PO-SRC-8 base case
    Captured(SnapshotId),               // a data snapshot cites a licence-evidence capture
    IsEvidence,                         // the capture itself: held in custody as evidence, never readable by a model principal
}

// ---------- taint (B1 `Lane`, B4 `TaintSet`) ----------
// Placement (r5; CO4-I6-6 (c)): D9 §35.1 places `LicenceLane` and `Taint` in `frr-core::lane` as wire types, so
// `frr-claim` reads them without a `claim` → `src` edge. This section owns their semantics (join, lane, LIC-1…LIC-9).
pub struct Taint {
    attribution: BTreeSet<AttributionId>,   // obligations, carried independently of the lane (CF-04)
    share_alike: bool,                      // an ODbL input is in the read-set
    private: BTreeSet<PrivateScope>,        // Partner(PartnerId) | Internal(SrcId)
}
impl Taint {
    pub fn join(&self, other: &Taint) -> Taint;  // union and OR; monotone (PO-SRC-2)
    pub fn lane(&self) -> LicenceLane;           // Private if private is non-empty; else ShareAlike if share_alike; else Open
    pub fn publishable_open(&self) -> bool;      // !share_alike && private.is_empty()
    pub fn internal_only(&self) -> bool;         // share_alike && !private.is_empty()   (LIC-6)
}
pub enum Principal {                             // LIC-3: who could read what
    Recipe { code: CodeVersion, inputs: InputManifest },
    AgentSession { capset: CapSetHash, provider: ProviderLaneId },        // OD-01; ProviderLaneId owned by §28.7 (lanes §28.10; was `ProviderLane`, undefined)
    HumanAttestation { session: SessionId, visible_layers: BTreeSet<LicenceLane> },
}
pub struct ReadSet { principal: Principal, snapshots: BTreeSet<SnapshotId>, artifacts: BTreeSet<ArtifactId> }
pub fn taint_of(rs: &ReadSet, reg: &Registry) -> Taint;   // join over the readable set, not over values used

// ---------- roles and holdouts ----------
pub struct RolePlan {
    id: RolePlanId,                       // sha256 over the canonical body; frozen before any Validate-role read
    method_version: MethodVersion,
    assignments: Vec<RoleAssignment>,     // { source, slice: SliceSelector, regime: RegimeId, role }; slices never overlap
    holdouts: Vec<HoldoutId>,
    baseline_rule: BaselineRule,          // LowestErrorOnCommonCases (C-B4-03); "beat the maximum" is not representable
}
pub struct HoldoutManifest {
    id: HoldoutId,                        // sha256 over the canonical body; committed at M0 (GATE-SRC-HOLDOUT)
    purpose: HoldoutPurpose,              // SealedValidate | ProspectiveMonitor | NegativeControl
    slices: Vec<SourceSlice>,             // { source, snapshots | Future{from}, selector: states, years, groups }
    group_key: GroupKey,                  // County | Corridor | Subdivision | State (grouped audits, C-B4-03)
    buffer: BufferRule,                   // e.g. a one-segment spatial buffer (B4 §9.6)
    shared_upstream: Vec<SrcId>,          // declared common upstreams (NEI and Form 54 are both railroad-reported density)
    negative_controls: Vec<NegControl>,   // PlantedStaleBatch | ShuffledCounties | OneWeekLate (C-B4-03, T-YC-3, T-YC-8; was B4 T-003, T-008)
    max_uses: Option<u8>,                 // SealedValidate only: 5 (TARGET, B4 §9.6), then retire that sealed support
    alpha: AlphaSchedule,                 // binds the owning campaign's schedule, alpha_i = alpha / [i (i + 1)]
    committed: CommitRef,                 // git commit plus registry log sequence
}

// ---------- the two traits that split fetching from interpretation ----------
#[cfg(feature = "fetch")]                // the only asupersync code in frr-src (spine §8)
pub trait Fetcher {                      // runs under Ballast bounded admission (§33)
    fn fetch(&self, entry: &SourceEntry, prior: Option<&Snapshot>, budget: &mut FetchBudget)
        -> Result<FetchOutcome, FetchRefusal>;
}
pub enum FetchOutcome { Unchanged, New(Snapshot), NeedsManual { reason: String }, Moved { notice: SnapshotId } }

// frr-ingest: pure functions of bytes. No network, no clock, no asupersync.
pub trait Parser {
    fn source(&self) -> SrcId;
    type Row: CanonicalRow;
    fn parse(&self, snap: &Snapshot, blobs: &BlobStore) -> Result<CanonicalTable<Self::Row>, ParseRefusal>;
}

// ---------- supporting types (r5; CO4-I6-3: names used above, defined here from their comments) ----------
pub enum SourceJurisdiction { Us, Ca, Mx, NorthAmerica, Osm }   // registry coverage scope, not a §26.3 legal regime
pub enum QuarantineReason { LicenceUnknown, TermsUnchecked, Lic9OperatingTag, Od06Exposure, Drift(SnapshotId) }
pub enum DenyClass { Radio, AeiSelf, Ssi, StbConfWaybill, FraMgt, Leak, Railinc, PortalScrape, Amtraker, RowField, VulnRank }   // App. J.8 X-* rows
pub enum ChangeProbe { ArcGisEditDate, SocrataRowsUpdatedAt, WdsReleaseTime, HttpValidators }
pub enum Layer { Physical, Rights, Service, Traffic, Commercial }   // spine §7.1
pub enum RailObject { Tracks, Switches, Sidings, Yards, Facilities, Crossings, Mileposts, Bridges, Elevation, Traffic, Commodities, Finance, Rules }   // App. J.7 rows
pub struct Endpoint(String);                    // verbatim App. J URL or service path
pub struct AttributionText(String);
pub struct VintageSemantics { reference_period: Option<String>, as_of: Option<String>, revisions: RevisionPolicy, freshness: ChangeProbe }   // field names
pub enum RevisionPolicy { OverwriteInPlace, Versioned, RestatedWithNotice }
pub enum MirrorPolicy { Primary, CheckOf(SrcId), SubstituteOnCellEquality(SrcId) }   // §11.5 cell-level rule
pub enum SourceStatus { Active, Frozen, Migrating, Retired }
pub struct Quirk { probe: String, observed: CivilDate, note: String }    // e.g. probe "B4 P5"
pub struct Verification { mark: VerificationMark, probes: Vec<(String, CivilDate)> }
pub enum VerificationMark { V, VS, U }
pub struct MethodVersion(ContentHash);
pub struct ParserVersion(ContentHash);
pub struct CodeVersion(ContentHash);            // source commit and build digest
pub struct DetectorSetVersion(ContentHash);
pub struct ReaderRosterVersion(ContentHash);    // §11.4 step 5
pub struct RendererVersion(ContentHash);        // Test Track mirror version, owned by §14.4
pub struct SealedRunNamespace(ContentHash);     // §14.4 "Seeds, sealing and rotation"
pub enum MemberRole { NarnLines, NarnNodes }    // extended only by a registered ReleaseSetContract
pub struct SliceSelector { states: Vec<String>, years: Vec<u16>, groups: Vec<GroupKey> }
pub struct RoleRegistry { plans: BTreeMap<RolePlanId, RolePlan> }
pub struct Registry { entries: BTreeMap<SrcId, Vec<SourceEntry>>, roles: RoleRegistry }
pub enum Retrieval {                            // a generic tool client; never a browser-style identity
    Automated { client: String, http_status: Option<u16> },
    Manual { operator_role: String, attestation: AttestationRef },
    Archive { origin: String },
}
pub enum UpstreamMeta { ArcGisEditDate(UtcMillis), SocrataRowsUpdatedAt(UtcMillis), WdsReleaseTime(UtcMillis), LastModified(String), Absent }
pub enum AcquisitionDisposition { Complete { pinned_cut: UtcMillis }, CompleteUnpinned, Partial { reason: String }, Failed { reason: String } }
pub enum VisibilityBasis { Cursor(DeliveryCursor), Dated(Vec<(AdmissionId, CivilInstant)>) }
pub enum Audience { Public, Scoped(PrincipalRef) }
pub enum AvailabilityEvidence { OwnRetrieval { retrieved_at: UtcMillis }, ArchiveCapture { origin: String, captured_at: UtcMillis }, PublisherRelease { stamp: UtcMillis } }
pub struct ReportingPopulationRecipe(ContentHash);   // content address of D2 §10.2's recipe body, which D2 owns
pub struct ColumnSpec { name: String, ty: String, unit: Option<UnitRef>, nullable: bool, null_tokens: Vec<String> }
pub struct KeySpec { fields: Vec<String>, unique_within: String }        // e.g. "release", "reporter-week"
pub struct GranularityContract { field: String, support: String }        // e.g. Form 55 Class I: "system × month"
pub struct RowKindSpec { kind: String, discriminator: String }           // e.g. Form 71 Combined | Reporter | Unknown
pub enum ExpectedExtentRule { MetadataRowCount, IdList(ContentHash), Pages { per_page: u32 }, Periods(Cadence) }
pub struct InvariantExpr { lhs: Vec<String>, rhs: Vec<String>, population: String }   // one pinned common reporting population (r5)
pub enum RelTolerance { Ppm(u32), PublishedRounding }                   // 0.1% = 1,000 ppm
pub enum ExtentGap { Rows { expected: u64, observed: u64 }, Ids(Vec<String>), Pages(Vec<u32>), Periods(Vec<Interval>) }
pub struct ReaderScope { sources: Vec<SrcId>, release_sets: Vec<ReleaseSetContractRef> }
pub enum ReaderOutcome { Pass, Fail { diff: ContentHash }, NotApplicable { reason: String } }
pub enum PrivateScope { Partner(PartnerId), Internal(SrcId) }
pub struct InputManifest { snapshots: BTreeSet<SnapshotId>, artifacts: BTreeSet<ArtifactId> }
pub struct RoleAssignment { source: SrcId, slice: SliceSelector, regime: RegimeId, role: Role }
pub enum BaselineRule { LowestErrorOnCommonCases }
pub enum HoldoutPurpose { SealedValidate, ProspectiveMonitor, NegativeControl }
pub struct SourceSlice { source: SrcId, snapshots: SliceSnapshots, selector: SliceSelector }
pub enum SliceSnapshots { Fixed(BTreeSet<SnapshotId>), Future { from: CivilDate } }
pub enum BufferRule { None, Segments(u8), Distance(Mm) }
pub enum NegControl { PlantedStaleBatch, ShuffledCounties, OneWeekLate }
pub struct AlphaSchedule { campaign: ContentHash, alpha_micro: u32 }    // alpha_i = alpha / [i (i + 1)]
pub struct FetchBudget { requests: u32, bytes: u64, deadline: Duration }
pub enum FetchRefusal { BudgetExhausted, EndpointNotRegistered, AccessRefused { http_status: u16 }, Excluded(RefusalCode) }   // a refusal is recorded, never evaded
pub trait CanonicalRow { fn key(&self) -> Vec<u8>; fn row_hash(&self) -> ContentHash; }
pub struct CanonicalTable<R: CanonicalRow> { rows: Vec<R>, digest: TableDigest }
pub struct ParseRefusal { code: RefusalCode, row: Option<u64>, detail: String }
pub trait BlobStore { fn read(&self, blob: &BlobRef) -> Option<Vec<u8>>; }   // read side of `frr-store` (§33)
```

**Rules attached to the types (DESIGN).**
- `admissibility` and `lane` are computed. A registry edit that sets them by hand fails validation.
- `RolePlan.assignments` may not give one (source, slice, regime) two roles. Before any fitting or validation read, freeze the role assignments over resolved observation keys, revisions, declared upstream lineage and group/buffer closure. Mirrors, copies, corrections and material report derivatives stay in the same partition for the tested estimand, because duplicate upstream records can cross source IDs and keyed slice disjointness alone is insufficient. The evaluator logs access per role. A RolePlan is immutable once a Validate-role slice has been read under it. A changed plan is a new method version, under the same claim campaign and spending index where the tested claim persists.
- **Sealed use (DESIGN; r4).** Before any protected read for a new scoring request, the campaign writer commits its request index, spend and reservation against the enrolled groups' exposure history. The use is charged even if that committed request later fails or is inconclusive. Internal reads, bundled controls and exact resumes of that immutable request do not create extra looks. A new request must independently satisfy the campaign's freshness and conditional-test rules. A new parser, revision, mirror or `HoldoutId` never refreshes the same group's exposure history; a rotation supplies eligible untouched groups under the same campaign index. Prospective outcome resolution follows §10's target and revision rule, and only a registered confirmatory look spends its assigned budget. An independently scored sealed negative control uses its enclosing validation reservation. (Was "5 uses, then retired and replaced from rotation" with no charging rule.)
- A `Snapshot` is never edited. A changed upstream file is a new snapshot. A re-canonicalization after a schema minor bump writes a new `Interpretation` and computes its `TableDigest` from its canonical output. The raw bytes and their sha256 stay unchanged. A read must resolve an admission for the requested use and cut. The default head serves unpinned requests. A historical request may resolve a superseded admission, subject to current read permission (§6.3). No consumer reads a snapshot that has no `AdmissionReceipt` for its use (was "no current `AdmissionReceipt`"; r2).
- Origin is resolved before eligibility. Real-default heads, real Calibrate and Validate cuts and real Monitor outcome resolution refuse a `Synthetic` origin, even when its `TableDigest` equals a real capture's (§14.4; PO-GEN-3).
- `RefusalRecord.bases` is never empty for a refused or quarantined source, and a `ProjectPolicy` basis is labelled as an owner default (OD-10, MF-14). OD-06 is evaluated again, independently, on every output (§37), including outputs derived only from Open inputs.
- Snapshot identity uses sha256 (spine §8). The blob-store addressing hash inside `frr-store` is fixed by §35–§36 (mining used BLAKE3 for content and SHA-256 for interop, mining plan L592 via B4:1069).

**Provenance crosswalk (B4 registry rows → plan IDs).** Appendix J carries the full catalog.

| B4 row | SRC | B4 row | SRC |
|---|---|---|---|
| S-NARN-L / S-NARN-N | SRC-NA-001 / SRC-NA-002 | S-STB-PUWS | SRC-US-061 |
| S-NTAD-MP, -BR, -YD | SRC-US-001, -002, -003 | S-STB-FCS / CARSSTATE / URCS | SRC-US-062 / SRC-US-062 / SRC-US-033 |
| S-FRA-F71 / S-FRA-F71H | SRC-US-021 / SRC-US-022 | S-EPA-NEI23R | SRC-US-069 |
| S-FRA-F54 | SRC-US-026 | S-WSDOT-FGTS | SRC-US-013 |
| S-FRA-F55 | SRC-US-028 | S-STB-DOCKET | SRC-US-071 |
| S-STB-R1 | SRC-US-032 | S-OSM / S-OVERTURE-RAIL | SRC-OSM-001 / SRC-OSM-002 |
| S-STB-EP724 | SRC-US-041 | S-USGS-3DEP, S-NAIP | SRC-US-019, SRC-US-020 |
| S-STB-ODP | SRC-US-042 | S-ECFR | SRC-US-070 |
| S-USDA-AGT | SRC-US-043 … SRC-US-053 | S-TC-GCI | SRC-CA-004 |
| S-NRCAN-NRWN | SRC-CA-001 | S-STATCAN-* | SRC-CA-005, -006, -007, -008 |
| S-QUORUM | SRC-CA-010 | S-ATTRAPI-RFN / -MON | SRC-MX-001 / SRC-MX-003 |
| S-AMTRAK-GTFS | SRC-US-058 | | |

### 11.4 Mechanics: register, fetch, snapshot, interpret, check

1. **Register (DESIGN).** An agent or a human proposes a `SourceEntry`. Validation:
   - checks the ID format and the deny list (a match fails with RC-210, was B4 FRR-REF-210);
   - snapshots the licence evidence (the licence page, the CKAN `license` field or the ArcGIS item licence text, B1 W5);
   - computes admissibility and lane;
   - records endpoints verbatim from Appendix J;
   - writes the schema contract with its granularity contracts and unit invariants;
   - records each quirk with its probe.

   The registry is append-only. An edit mints a new entry version.
2. **Fetch (`frr-src`, feature `fetch`, under §33 bounded admission).**
   - Fetchers send a generic client string and no owner or project details.
   - They use conditional requests (ETag, Last-Modified) and the change probe of the entry: ArcGIS `editingInfo.dataLastEditDate` polled weekly for NARN (B1 §9.5), Socrata `rowsUpdatedAt`, WDS `releaseTime`.
   - ArcGIS pages are 2,000 records for NARN (R5 §1). **FACT (Esri Query (Feature Service/Layer) reference, checked 2026-11-27).** `resultRecordCount` is capped by the layer's `maxRecordCount`; a client can request `returnIdsOnly=true` and then fetch feature sets for subsets of object IDs; `historicMoment` applies only to archive-enabled layers that report `supportsQueryWithHistoricMoment`. **DESIGN.** Read the service limits, and pin a supported source revision or historic moment where available. Enumerate IDs, fetch bounded ID chunks, and verify the exact returned set, duplicates and release metadata across the acquisition. Offset paging against a mutable layer can produce a plausible row count and a stable hash over a mixture of releases, so an unpinned multipart read is marked unverified for coherent-release use.
   - Socrata uses the export endpoint for bulk pulls. Verify its completeness against the dataset's own metadata (row count, `rowsUpdatedAt`).
   - **Never evade access controls** (B4 §9.8): no user-agent spoofing, no CAPTCHA solving. HTTP 403 converts the entry to `ManualAcquisition`. ATTRAPI's zip host returned 403 to an automated client (R5 §2, E090). A human downloads in a browser into `inbox/manual/`, and the snapshot records `Retrieval::Manual`.
3. **Snapshot (stage).** The acquisition is staged under `store/staging/` in the authorized custody scope. `SnapshotId` is the sha256 of the canonical, versioned acquisition manifest, which contains every `Snapshot` field except `id`, including `retrieved_at`, `retrieval`, `published` and `lane` (r6, R6 review B item 5; was "source, entry version, schema, retrieval, upstream metadata, data period, blob hashes, licence evidence, acquisition disposition", which omitted the retrieval time, publication date and lane, so two retrievals of identical bytes could share one ID). The snapshot is appended to the hash-chained custody log. Raw bytes keep their own blob hash, so deduplication stays at the blob level, and go to the store of the lane the licence implies. Failed and partial acquisitions are recorded with explicit dispositions. An exact retry reuses the committed manifest or a verified pinned chunk; a fresh acquisition starts when the remote cut cannot be established. PO-SRC-4's fixture acquires identical bytes at two distinct retrieval times: one blob hash, two snapshot IDs, and each retained manifest resolves only its own custody facts.
4. **Interpret (`frr-ingest`, pure).** A parser per (source, schema version) produces a canonical typed table and its `TableDigest`, recorded as an immutable `Interpretation`.
   - Units are normalized to `frr-core` integers: mm, kg, ms and minor currency units (spine §7.6).
   - **Form 71 report scope below the crossing ID.** **FACT (49 CFR §§234.401 and 234.405, 2025 annual edition, govinfo, re-read 2026-11-28).** §234.401 makes the primary operating railroad the one that owns or maintains the track through the crossing; where several do or none does, the one operating the most trains through it; and where only one railroad operates through it, that railroad. A railroad that owns track leading into a private company, port or dock area is the primary operating railroad for all crossings within that area when a general-system railroad operates over that track through at least one of them. Under §234.405(b), where operating railroads use separate tracks through a crossing, each railroad other than the primary submits its own crossing data, referencing the primary's inventory number. **FACT (FRA *Guide for Preparing U.S. DOT Crossing Inventory Forms*, DOT/FRA/RRS-23, July 2016, second revision 2016-07-19, cover, Part I items 21–22, Part II items 1–6 and Appendix C; read r5 from the UNT Libraries web-archive copy of the FRA file whose path contains `2025-01`, because the FRA host returned HTTP 403 to our plain-UA fetch on 2026-11-28; was HYPOTHESIS in r4).** The guide describes a combined count for separate-track reports, with the primary reporter's data in other fields, and a primary report on behalf of operators sharing one track. Item II.1.E is the weekly item for fewer than one movement a day, referring to the normal operating season where applicable. Item II.5 concerns crossing-warning activation and II.6 the equipment governing train operations. The `2025-01` in the FRA URL is a path component, not an edition: the file is the July 2016 guide (that the live FRA URL still serves this same file is the r5 review B report, not re-read here). Each export vintage still needs a verified field map.
   - **Movement population (DESIGN; r5).** Preserve through day, through night, switching, urban transit, weekly movement and passenger observations with their distinct fields and counting support. Under the July 2016 instructions the through fields include qualifying local, passenger and commuter movements, and Part I Item 22 includes urban rapid transit in the passenger count. The §13.4 count likelihood uses the model's count projected onto the matching movement population and window. Derive a freight-only count only with a same-support, witnessed component relationship. Otherwise profile the unknown allocation or keep the mixed observation at its reported support. (Was implicit: matching a crossing, track and vintage could pass a mixed through count as freight through.)
   - **DESIGN (holds whichever way the hypothesis resolves).** `CrossingId` identifies the facility. An observation key also binds report kind (`Combined`, `Reporter`, `Unknown`; `SchemaContract.row_kinds`), the submitting railroad where one applies, and the source record and revision. Record field support and component lineage under `SchemaContract`. An exact combined-count relation requires an admitted witness of the contributing report revisions, compatible windows and like count fields. If that witness is missing, keep the records in one dependence group and either select the appropriate scoped observation or use a joint error model for uncertain composition; a combined record and its components are never counted as independent observations, and deduplication on crossing number never drops an independent filing. `Unknown` scope supports facility discovery and the raw filing audit; track or carrier inference needs admitted field-level support. A reported weekly count (including any seasonal support), an explicit zero and a blank daily field are different observations; a blank is never read as zero traffic. Historical P13 response-rate tabulations keep their original row denominator.
   - **Fixtures (BD-0032 parser fixture and PO-GEN-3).** Parse separate reports of 7 and 11 and a combined 18. Then change the 7 to 9 without refreshing the combined row. The old cut retains the proven sum; the later cut refuses to equate 18 to the latest components; neither cut assigns the combined count to the primary reporter's track or carrier. Keep the shared-track and seasonal-weekly cases. Movement-population case (r5): an exact synthetic daily report with 8 day through, 4 night through, 3 switching, 1 urban transit and 3 passenger movements, of which 2 are through. Expect a total of 16 and, where the component witness is supplied, 10 freight through. Without that witness, keep the mixed through observation (12) and leave the freight-only allocation unresolved. Adding the passenger field to the total, or passing 12 as freight through, fails. (Was the static 7 + 11 = 18 case only; r4.)
   - **Raw values are preserved; suspect values are flagged per field, not refused per row.** **FACT (FRA Crossing Inventory Guide, 2016, Part II; GCIS Electronic Submission Instructions v3.2.0, 2022, both read 2026-11-27).** Item 3.A is "the highest maximum timetable speed … for any type of train movement over the crossing"; Item 3.B is a separate typical speed range that cannot exceed 3.A; the valid range is 1–150 mph, and 0 is valid only when the update reason is "No Train Traffic"; Item 2 is the year the train count was collected or last verified. So a 0 can encode no traffic, and 1 mph is syntactically valid. **DESIGN.** Classify Form 71 speed at field level under the versioned filing instructions. Flag ambiguous extremes under B1 AN-008, and require evidence before a flagged value constrains a speed profile. Inlined flag rule (DESIGN; B1 AN-008 as amended by the instructions above, so no reader needs B1): a `MaximumTimetableSpeed` of 0 with update reason "No Train Traffic" is a valid no-traffic value, not a flag; any other 0 is `SuspectZero`; 1 mph is `SuspectLow` (valid syntax, ambiguous meaning); a value above 150 mph, or a typical-range maximum (3.B) above 3.A, is `Inconsistent`. No flagged value constrains a speed profile without an independent speed observation. A flagged speed field never invalidates the crossing's otherwise admissible geometry or counts. The Iowa counts stay as a probe (0: 210 rows; 1: 132 rows; B1 AN-008), with validation and refusal outcomes recorded separately. RC-213 (proposed) now refuses only a *use* of a flagged field that its flag forbids, not the row.
   - **Schemas and adapters (DESIGN; r7, DR EX-02).** A pure schema (a `SchemaContract`, its `CanonicalRow` types, and the §12.5 network schema with its internal identity and invariants) builds and tests with no adapter present. An adapter is a parser that populates a schema from a public release; it depends on its schema, never the reverse. A consumer that needs only a schema, such as Test Track's generated-topology family and its forward renderers (D4 §14.4 "Dependencies by purpose"), takes no adapter edge. A consumer that makes a claim about a public network or source still needs that source's adapter, parity receipt and admission.
   - **Parser and reference-set coverage (DESIGN; r6b, R6 fresh-eyes #1 and #3).** Each parser or reference set that a gate reads has one building bead, and that bead closes before the bead that files the first consuming gate (table below). Every interpreter sits behind BD-0032's fetch/interpret split and reads snapshots only. A source outside the table has no interpreter, so a gate that needs it records `NotRun` with the cause (D10a §40.1). (Was "Parsers cover NARN, Form 71, Form 55, R-1, EP 724, PUWS, FAF, NEI, StatCan, ATTRAPI, NRWN, 3DEP and OSM-SA (spine §8)": FAF, PUWS, NEI, StatCan, NRWN, OSM-SA, the EIS counts, TOFC/COFC, ERDC and WP-40's reference sets had no building bead.) The T-NET-2 state layers are read in their native forms: Iowa SRC-US-016, a CC0 feature service in EPSG:3857; North Carolina SRC-US-014, a file geodatabase in EPSG:2264; Washington SRC-US-093, the 1:24K rail lines, not the sealed SRC-US-013; Illinois SRC-US-090, Lake County centerlines, because IDOT's statewide layer is NARN-derived (r2). Each parser reprojects with a pinned transform before any metric buffer. The ATTRAPI parser reads the layer schema registered with SRC-MX-001 (vía férrea PolyLineZ and nodos PointZ in `Mexico_ITRF2008_LCC`; no per-segment ID). The OSM-SA parser emits a ShareAlike-lane table type that only `frr-net-sa` accepts (LIC-2).

| Source (App. J) | Interpreter | Building bead | First consuming gate | Milestone |
|---|---|---|---|---|
| NARN lines and nodes, and the 2021 copy (SRC-NA-001…003) | Release-set parser and manifest (step 6) | BD-0032 | GATE-NET-CARRIER | M0 |
| R-1 Schedules 700/702 (SRC-US-032; publisher copy SRC-US-094) | Schedule parser | BD-0032 | GATE-NET-RIGHTS | M0 |
| EP 724 and its successor (SRC-US-041, -042); AgTransport mirrors (SRC-US-043…052) | Weekly-filing parser; crosswalk per mirror | BD-0032 | GATE-SRC-EP724-XWALK | 2027-01-31 |
| Form 71 current, history, raw values and instructions (SRC-US-021…024); NTAD mileposts, bridges and yards (SRC-US-001…003); T-NET-2 state layers (SRC-US-014, -016, -090, -093) | Form 71 parser with the field flags above; point-layer and state-layer parsers | BD-0032 | GATE-NET-PT | M1 |
| ATTRAPI RFN 2025 layers (SRC-MX-001) | Layer parser (schema above) | BD-0032 | GATE-NET-BORDER | M1 |
| Form 55 (SRC-US-028) | System × month marginal | BD-0032 | GATE-YC-PARITY-01 (Form 55 vs 755 record) | M1 |
| R-1 Schedules 720 and 755 (SRC-US-032, -094) | Per respondent-year interpreters (D4 §14.4) | BD-0290 | GATE-YC-PARITY-01 | M1 |
| URCS 2024 Phase III (SRC-US-033) | .xlsm worktable and XML unit-cost interpreter (r6b, CO6-I6-6 (a): URCS is first read at M1) | BD-0141 | GATE-ECON-4 (BD-0146) | M1 |
| FAF5 (SRC-US-066, vintage FAF5.7, the committed pin); PUWS (SRC-US-061, mirror SRC-US-052) | FAF5 cells by distance band, commodity group and mode; PUWS lane distributions | BD-0032; BD-0142 fits `FafShareFit` and runs T-ECON-6 | GATE-ECON-3 (BD-0146) | M1 |
| FAF5.7.1 and FAF 6 candidate vintages (SRC-US-066; r7, DR EX-01) | One `SourceVersionCandidate` each (§11.3); a FAF 6 interpreter (new parser version: 2022 base, 134 domestic regions) and the FAF5↔FAF6 `VersionBridge` with PO-SRC-13's fixtures | BD-0361, BD-0362 | Admission per decision scope; no gate reads FAF 6 until its scope's admission and PO-SRC-13 pass | M2 |
| 3DEP (SRC-US-019) | DEM interpreter, emitting terrain elevation evidence only (r7, DR OP-01); BD-0305 is the rail-alignment producer of `RailProfile` (§12.7) | BD-0032; BD-0305 | GATE-INF-RULES (US Grade family, BD-0161; PO-INF-13) | M1 |
| NAIP (SRC-US-020; r7, CO6-I6-6 (c)) | Label protocol over rendered views and the image catalog (§13.11); no bulk download | BD-0316 | GATE-INF-SIDING (BD-0189) | M2 |
| NEI 2023 rail (SRC-US-069); Form 54 (SRC-US-026); EIS base-year counts and lineage classes (SRC-US-071; roster committed at M0 by BD-0027); WSDOT FGTS tiers (SRC-US-013); StatCan 23-10-0216 and annual tables (SRC-CA-005, -007); ATTRAPI monthly operator and O-D series (SRC-MX-003) | One interpreter each, recording field names, units, support and vintage; PUWS reuses BD-0032's parser and adds only its M2 holdout observation model | BD-0324 | GATE-YC-HOLD-01 (Form 54), GATE-YC-HOLD-02 (EIS), GATE-YC-NEI, GATE-EPI-2 (BD-0189) | M2 |
| NRWN marker posts (SRC-CA-001, `Frozen` 2019-07-25 files) | Marker-post interpreter | BD-0325 | GATE-NET-LRS, Canada (BD-0222's fit) | M2 |
| OSM-SA (SRC-OSM-001) | LIC-9 split: canonical table in the ShareAlike lane (`frr-net-sa` only); quarantine table (T-NET-10 census only) | BD-0325 | GATE-INF-SIDING ShareAlike detection receipt (BD-0189); GATE-NET-OSM (BD-0238), GATE-NET-IDENT (BD-0237) (r6b, CO6-I6-6 (b); was GATE-NET-OSM first, at M3) | M2 |
| TOFC/COFC terminals (SRC-US-005); ERDC transload facilities (SRC-US-006) | Facility point parsers, keeping ERDC's fused-input caveat | BD-0204 | GATE-ECON-10 (BD-0208) | M2 |
| R-1 Schedules 721–722 and 750 (SRC-US-032) | Per respondent-year interpreters; MOW-expense and road-capex schedules only under OPEN-FA-6's recorded numbers, otherwise marked missing | BD-0285 (reuses BD-0290's 720 and BD-0324's Form 54) | GATE-ASSET-1, GATE-ASSET-2 | M3 |
| WP-40 reference sets: short-line tariffs (SRC-US-095…097); AgTransport tariff rates and fuel surcharges (SRC-US-053, -051); URCS (SRC-US-033, reusing BD-0141's interpreter); CTA interswitching, with the dated Prairie extended-zone amount PO-REG-5 pins (SRC-CA-014; **HYPOTHESIS** its instrument is Determination R-2023-178, the 2023 Zone 5 rates: named by a web search, [U] because the CTA hosts timed out on 2026-11-28); CTA MRE determinations for s.151 inputs C, E and F, with A, B and D statutory (SRC-CA-015) | Reference-amount records: carrier, tariff and item, issue and effective dates, currency, and the rule row each exercises | BD-0203 | GATE-ECON-5 engine disposition; PO-REG-4, PO-REG-5 (BD-0206, BD-0208) | M2 |

5. **Check and admit.** Run the schema, completeness (`CompletenessVerdict`) and drift checks (`DriftVerdict`, one entry per `DriftKind`, table below) on every candidate interpretation. **Frozen-reader rule (R001, C076; ID-48).** Before a new source version or parser interpretation is promoted to default, every reader enrolled for that scope runs *unchanged* on the candidate and on its registered fixtures, and each run asserts support, field units and refusals against independently expected outputs.
   - **Reader enrollment (DESIGN).** A frozen reader is a registered triple: reader version, applicability scope, and fixtures with independently expected outputs. Waybill ships its own reference reader with WP-06. It reads each M0 source's typed table through the ordinary read capability and asserts keys, support, units and refusals against the registered expectation. PO-SRC-11's M0 proof runs on it, so no Waybill proof waits for a downstream crate. Downstream readers enroll when they ship: Roadbed's carrier reader and the public R-1 parity reader with WP-08 at M0, and the full Yard Check reader with WP-29 at M1. An enrolling reader first runs against the current default head; if it fails, its own scope stays pinned at that reader's last good cut.
   - **First cut.** A first cut is usable by exact pin within its registered bootstrap scope once the writer has committed an admission with custody, licence, release-set and typed-output checks and a passing reference-reader receipt.
   - **Promotion and enrollment (r4).** Each source or release-set default scope has one committed head and a versioned enrolled-reader roster in the same writer cell. Prepare a promotion against both coordinates and bind the passing receipts (`ReaderRunRef`: reader version, applicability, fixture, candidate cut, support, units, refusals) to that candidate and roster. The writer checks both coordinates at commit. Reader enrollment or version replacement likewise checks the head that the reader tested before recording the new roster. On either lost comparison, refresh the changed input and verify again before committing. If an enrolled reader is unavailable, the affected default stays pinned or unavailable. Commit the verdict and eligible head together under §33.4 (step 6). Admissions remain immutable. (Was a predecessor check on the head alone, which let a reader enrolled mid-promotion be skipped.)
   - **On failure or quarantine.** Derived products stay pinned to the last good cut, staleness is marked, and the candidate is retained for human review. Nothing recalibrates silently: a recalibration is a separately versioned decision (B4 §9.8, after mining §20.5).
   - **Writer at each milestone (DESIGN).** At M0 the commit runs on the WP-05 reference store (the `frr-store` memory driver and its semantic suite, BD-0024), which implements §33.4's publication contract: root-last publication, a predecessor check and idempotent exact retry. Its crash-injection harness drops uncommitted staging and reopens from committed state at each PO-RT-2 injection point (object staging, persistence, fence check, metadata commit, acknowledgement). That stub is what an M0 crash-and-retry fixture needs. From M1 the native durable driver (WP-09, BD-0044 and BD-0046) runs the same fixture suite through the shipped acquisition path (BD-0073). (Was "the §33.4 durable writer" with no milestone. That writer is WP-09, which is not upstream of WP-06.)
   - **Commit outcomes (PO-SRC-11).** Duplicate pages, an ineligible mixed cut, and interruption before the metadata commit preserve the prior head. Of two eligible successors against the same predecessor and roster, exactly one commits and the loser preserves the winning head. An exact retry after a committed but unacknowledged promotion returns its original result under current access, even after another head advance. Prior admissions remain byte-identical in every case. Race reader enrollment against prepared promotion in both commit orders; the loser re-verifies the new head or roster before any new commit. (Was "every fixture leaves the head unchanged", which a legitimate winning successor contradicts; r4.)
6. **Serve (evidence cut, MF-2).** Before handing out canonical data, the read capability resolves §6.3's evidence cut. The cut pins the record anchor, the exact source and interpretation versions, the RolePlan, and the principal's delivery cursor or dated visibility relation. Actor, firm or desk scope is recorded where it applies. A consumed dependency must be admitted at the anchor and visible to that principal by the requested cut. The claim's first-known stamp comes from its own durable admission in Gauge (§6.3), not from `retrieved_at`. Licence taint still joins the broader capability read-set under LIC-3 (Gauge records it as `Provenance.producer_access`, D2 §8.2), so a source the producer *could* read taints the output even when it did not delay the claim.
   - **Backfilled history** (archived NARN copies, OPEN-NET-1) is registered with `Retrieval::Archive{origin}`. A reconstructed hindcast requires evidence that the exact vintage was available to the intended public or scoped principal by the historical cutoff (§6.3). The reconstruction evidence is recorded, the later actual admission anchor is kept, and the claim carries the flag `reconstructed_first_known`. A catalog timestamp, a reference period or a later restatement cannot establish historical availability.
   - **Fixture (PO-SRC-10).** One row is corrected after two principals received different scoped deliveries at three cutoffs. Through the real query surfaces, each pinned result stays unchanged, and each current authorized query sees the corrected revision. The M0 run uses the Waybill query surface. The continuation through Roadbed and Cab (§12.5; r2) runs at M1, when the Cab surface exists: two desks in the same lane and at the same timestamp hold different delivery cursors for a rights correction; the cache is warmed with the later view first, then the earlier view, its receipt and its pagination are requested; the run repeats after a scoped grant is withdrawn. The earlier replay keeps its content when an authorized principal retrieves it, and the withdrawn principal is refused on warm hits too. **Dated control (r6, CO6-I1-6 (a); D2 §6.3 and PO-EPI-2).** One correction admitted by the twin before the query cutoff is dated visible to desk A before that cutoff and to desk B after it. With no cursor, A's non-simulation cut sees the correction and B's sees the earlier version. A third query with neither a cursor nor a dated relation establishes no actor eligibility and fails.
   - **Release sets (DESIGN; part of PO-SRC-11 and GATE-SRC-FREEZE; r2, r5).** Step 5 promotes a `ReleaseSetManifest` for a consumer that requires coordinated members. Start with the NARN lines and nodes roles for Roadbed S1: BD-0032 files the manifest with the exact member admissions, the capture interval, required keys and referential-integrity results. A publisher bundle manifest naming both members, or equivalent exact publisher joint-cut evidence, can establish `Coherent`. Equal dates, stable row counts and resolving keys establish structural checks only. Record mixed or incomplete candidates. The last coherent default stays visible for coherent-release use, with its staleness. **FACT (layer metadata `?f=pjson`, read r5 on 2026-11-28).** The public NARN lines and nodes layers report different `dataLastEditDate` values, both declare `isDataVersioned: false`, and neither advertises `supportsQueryWithHistoricMoment`, so the live service itself supplies no joint-cut evidence. The BTS ROSA P record "NTAD: North American Rail Network (NARN) 1995-Present" (rosap.ntl.bts.gov/view/dot/53568, read r5) is an archive landing page with two dataset ZIPs and no dated release list; whether it holds a paired lines-and-nodes bundle is unverified (contents not downloaded).
   - **M0 exact pin (DESIGN; r5).** When joint evidence is unavailable and the structural checks pass, BD-0032 may file `StructuralOnly` for BD-0036's coverage, line-byte parity and ID replay on the captured members. This is an exact-pin bootstrap at discovery scope. The projection receipt carries the coherence verdict. Dated rights, routing and a dated Test Track inheritance claim need applicable independent support for any connection or state that depends on the unverified join. (Was "may serve an explicitly mixed or unverified discovery view", which left M0 free either to stall or to treat a resolving join as a coherent cut.)
   - Use a writer that meets §33.4's durable-publication contract (step 5: the WP-05 reference store at M0, the native driver from M1) to commit the set disposition and advance its head together, after the blobs and receipts are durable. Compare the expected predecessor and roster at commit (step 5). A losing writer rechecks against the new head and roster before any new promotion. An authorized exact retry returns the committed result. Resolve an unpinned release-set head once per request and pin the selected members throughout consumption.
   - **Fixture (PO-SRC-11 extension).** Two individually valid, equal-cardinality NARN members from different cuts, including one fixture whose keys all resolve. Race two prepared successors and interrupt publication after member admission. Every reader sees one whole authorized release set, and a superseded set stays reproducible under its historical cut. Bootstrap control (r5): a line and node capture with stable counts and fully resolving keys but no publisher joint-cut evidence issues the exact `StructuralOnly` receipt, and its attempt to advance a coherent default fails; an explicitly mixed set with a changed node incidence stays out of dated traversal even when the line-byte parity test passes.
   - **Why (DESIGN).** Atomic admission per source (R001, C076) stops torn reads of one file. Roadbed reads NARN lines and nodes together, and two individually complete reads can come from different releases with every foreign key resolving while a node's meaning has changed. Separating immutable admissions from a committed head also lets a historical read resolve a superseded admission without special cases (§6.3).

**Publisher versions, candidates and bridges (DESIGN; r7, DR EX-01).** A publisher vintage is a `PublisherVersion` (§11.3) whose release is a publisher fact with its own evidence. Local acquisition (step 3), parsing (step 4), semantic comparison (a `VersionBridge`) and admission for a decision scope (step 5) are separate, dated events on its `SourceVersionCandidate`. Failure to acquire, parse or admit a vintage never changes its release status, and a release is never dated from our acquisition or admission. No vintage replaces a committed one in place: a committed study keeps its pinned admission, and a new vintage enters a scope only through steps 3–5 and that scope's RolePlan. A query that compares cells across vintages without an admitted `VersionBridge` covering them is refused with RC-220 (evidence family, §31.7).
- **FACT (FAF release record, read 2026-11-28; bts.gov returned HTTP 403 to our plain-UA fetches of `/faf`, `/faf/versions` and the release notice, so the BTS pages were read from Internet Archive captures; ID-4, amended r7, records these facts; D7 §22.7.1 relies on them, CO7-I4-2).** The BTS notice "Freight Analysis Framework: New Benchmark Release 7/31/2026" (capture of 2026-08-12) is dated Friday, July 31, 2026, and says BTS "released a new benchmark version" whose estimates are "for year 2022", that FAF 6 "integrates survey data from the foundational 2022 CFS", that "The FAF 6 zone system is consistent with the 2022 CFS", that out-of-scope commodities use "a new set of estimated origin-destination patterns", and that crude petroleum and natural gas points of entry and exit were updated. The BTS version history (capture of 2026-07-10) lists "Version 5.7.1 (August 15, 2025)", a revised 2024 preliminary estimate with final 2018–2023 estimates, and "Version 5.7 (June 25, 2025)". The live ORNL page `faf.ornl.gov/faf5/` names FAF5.7.1 the current FAF5 version (base year 2017, 2018–2024 annual estimates, 2030–2050 forecasts; last modified 2025-08-15), and the live FHWA FAF page says "FAF 6 is now available at the BTS website". The FAF6 User Guide (ORNL host, July 2026; 319,526 B, sha256 `5eff1c92…591d706`) describes 134 domestic regions, `value` in 2022 dollars beside `current_value` in each year's dollars, and the same seven CFS modes plus an import category; the FAF5 guide (347,323 B, sha256 `69ddf448…fbcf71f`) has 132 domestic regions and `value` in 2017 dollars. **HYPOTHESIS:** that the publisher labels the release "FAF6.0" (the review's reading; the notice says "FAF 6" and no version-page capture after 2026-07-31 was found).
- **DESIGN (FAF; binding under ID-4 as amended in r7).** FAF5.7 stays the pin of every committed study that names it (BD-0142's `FafShareFit` for GATE-ECON-3). FAF5.7.1 and FAF 6 are published candidate vintages of SRC-US-066 (was: "FAF5.7 is current; FAF6 announced", r5). Their release dates, the 2022 base and the 2022-CFS zones are the FACT above, read through Internet Archive captures. ID-4 now states the same facts and this bridge requirement. A FAF5-to-FAF6 comparison runs only through a registered `VersionBridge`: zones 132 → 134 domestic regions on 2017 → 2022 CFS geography, base year 2017 → 2022, `value` 2017 → 2022 constant dollars, the mode map (the same seven CFS modes), the commodity map, the publisher's revisions, the re-estimated out-of-scope O-D patterns and the unmatched mass. A FAF5–FAF6 difference is therefore not by itself a change in physical demand. A crosswalk that splits one zone carries `Allocation::Modeled` with its uncertainty.
- **Fixtures (PO-SRC-13).** (a) One unchanged synthetic flow rendered under a FAF5-like and a FAF6-like zone partition: totals agree exactly on common support, and the disaggregation inside a split zone stays `Modeled` with its interval. (b) The same pair with a planted 10% demand increase on one O-D pair: the bridge reports the change. (c) A committed FAF5.7 result is reproduced byte-for-byte after FAF 6 is admitted for another scope. Mutants: rescaling FAF 6 totals to FAF5 absorbs the planted change and fails (b); assigning a split zone's mass to one child as observed fails (a); replacing the FAF5.7 admission in place fails (c); dating the release from its acquisition fails the release-status check.

**Drift detectors (DESIGN).** These are B4's D1–D8, renamed so they cannot be confused with determinism classes D0–D4 (spine §6). Five of the eight kinds had a live example on 2026-11-27 (B4 P2–P10, E086, R5 §2).

| Kind (B4 name) | Detects | Live example (FACT) | Action |
|---|---|---|---|
| `Schema` (D1) | Columns added, removed, renamed or retyped | — | Quarantine |
| `Identity` (D2) | Entity code sets change | CP (20 yards) and KCS (14 yards) dwell series end 2025-05-02; CPKC continues with 11 (B4 P7) | Notice; a crosswalk is required before use |
| `Granularity` (D3) | A granularity contract is violated | Form 55 reports each Class I at one HQ county (B4 P5; ERR-2) | Notice; spatial use blocked |
| `Semantic` (D4) | Fill rates, registered quantile-sketch bins and category frequencies shift beyond their registered natural variation; betting e-process over snapshots under the source's registered `SemanticMonitorMode` (below), alarm at the epoch threshold (20 per reference; 1/α_k for a lifetime claim; r7, DR E12) | — | `Notice` at the threshold, with the affected fields' Calibrate and Validate uses blocked until a versioned decision; `Quarantine` when one snapshot exceeds the hard bound δ_max (below). Was "Notice or quarantine", with no rule between them |
| `Unit` (D5) | A registered same-population `UnitInvariant` misses its tolerance, or comparable matched-key values jump by a registered conversion factor (below) | R-1 755 line 104 against its same-column components. The BNSF 2025 Schedule 720 A–D products versus 755 line 104 near-match (B4 P8) is a separate cross-schedule diagnostic on unlike reporting populations (D4 §14.4; r5, was "the invariant used") | Quarantine on a unit failure. File a scope discrepancy, not a quarantine, when the populations differ or common support is unproved |
| `Vintage` (D6) | `data_period` end lags "updated" metadata | StatCan 23-10-0274 ends 2023-04-01 (B4 P10) | Status `Frozen` |
| `Location` (D7) | 3xx, 403, 404 or a migration notice | EP 724 → STB Open Data Portal (E086); ATTRAPI 403 (R5 §2) | Migration workflow or `ManualAcquisition` |
| `Restamp` (D8) | Revision date advances with no content change | Form 71 "Date Change Only": 11,396 revisions in 2026 (B4 P2) | Freshness is **not** updated |

**Unit and semantic thresholds (DESIGN defaults; frozen with the detector set before GATE-SRC-DRIFT, M1; r3).**
- **Unit tolerance.** Each `UnitInvariant` pins its fields, their common reporting population, units and tolerance. The default for an exact same-population accounting identity is a relative error ≤ 0.1%; where the publisher rounds a field, the default is the published rounding bound. GATE-YC-PARITY-01's 0.1% TARGET applies to its witnessed cross-schedule comparisons (D4 §21.9); the BNSF 2025 720-versus-755 residual (−0.0016%) is such a comparison, not a `UnitInvariant` (r5). Some sources have no registered identity. For those, compare like-support keys matched to the last admitted cut: `Unit` fires when the median new/old ratio lies within ±2% of a registered conversion factor or its inverse (1,000; 100; 5,280; 1.609344; 0.90718474; 2.20462) and at least 10% of matched keys moved by that factor. The E-SRC ×1000 swap is the potency case.
- **Semantic monitor (r7, DR E12; was one reading under a quantile-based null).** For each monitored statistic, compute a bounded per-snapshot distance d_t ∈ [0, 1] to the frozen reference window: total variation for sketch bins and categories, absolute change for a fill rate. Before GATE-SRC-DRIFT each source registers one `SemanticMonitorMode` (§11.3):
  - *Heuristic detector* (the default until a calibration record exists). The e-process below runs with a registered δ₀, and its alarm is a review signal carrying its sensitivity label. It makes no claim about false alarms on an unchanged source.
  - *Calibrated alarm.* The null is E[d_t | past] ≤ δ₀ within the snapshot's registered release stratum (release type, season, cadence). The registration freezes the strata, the distance reference and a calibration split, and sets δ₀ as a conditional-mean envelope: a finite-sample upper confidence bound at level 1 − α_ref on the mean of the same functional d(·, R), applied to reference-period snapshots held out of R, floored at 0.01. The default bound is empirical Bernstein (Maurer and Pontil 2009); Clopper–Pearson is admissible only for a binary distance. For a stable stratum whose conditional mean equals its mean, the probability of ever alarming is at most 1/threshold + α_ref. Seasonal or release-type dependence that breaks that equality is handled by strata, never by widening a quantile.
  - **Counterexample to the r3–r6 rule (FACT, arithmetic and a 500-run simulation in the r7 scratch script).** The rule set δ₀ to the 95th percentile of the reference window's own snapshot-to-snapshot distances. A stable process with 96% zeros and 4% ones has 95th percentile 0, so δ₀ = 0.01 after the floor, while its mean is 0.04, outside the stated null. Under aGRAPA the stable source alarms by snapshot 104 with probability 0.087, and by snapshot 520 with probability 0.95; with δ₀ at the true mean the probability by 520 is 0.006. The quantile was also taken over adjacent-snapshot distances, a different functional from the monitored distance to the frozen window.
  - **E-process.** E_t = Π_{u≤t} (1 + λ_u (d_u − δ₀)), with a predictable bet λ_u ∈ [0, 1/(2δ₀)] chosen from earlier snapshots only (for example aGRAPA; Waudby-Smith and Ramdas, JRSS B 2024). Each factor is positive and has conditional mean ≤ 1 under the null, so E_t is a nonnegative supermartingale, and Ville's inequality bounds the probability of ever reaching 1/α by α. A source alarms on the mean of its statistics' e-processes, which is an e-process under their joint null; the per-statistic values locate the drift.
  - **Error scope.** Every `Semantic` alarm records its `SemanticNull`, or the heuristic label. A per-reference alarm uses threshold 20 (α = 0.05). A versioned decision that accepts a new reference window starts epoch k + 1. A source-lifetime claim spends α_k = α / [k (k + 1)] on epoch k, giving thresholds 40, 120, 240 and 400 for k = 1…4 at α = 0.05 (Σ α_k = α), and allocates each epoch's reference allowance the same way. A claim across sources needs its own family allocation; per-source control implies none.
  - **Registered delay (TARGET, for planning).** On the 96/4 example with a 100-snapshot calibration split, the 95% Clopper–Pearson envelope is δ₀ = 0.089 (empirical Bernstein: 0.180). With δ₀ = 0.089, no stable run alarmed by snapshot 520 in 500 runs. A persistent rise of the spike rate to 0.25 was detected at a median of 47 snapshots, and a rise to 0.40 at a median of 22. Each source's calibrated registration states its own delay and power at named shifts.
  - δ_max defaults to 0.25 total variation, or 0.20 absolute fill-rate change, in one snapshot. KILL-SRC-2 can revert a calibrated source to the heuristic mode and demote `Semantic` drift to notice-only (§11.12).

**Why one registry and not two (DESIGN).** B1 designed its own mirror (`frr-net-mirror`) and B4 designed its own registry (`frr-registry`). Two registries would let Roadbed and Yard Check disagree about which bytes a claim rests on. That is exactly the failure that a provenance freeze exists to prevent (MOR Changeability: identifier and schema freezes are expensive to reverse). One registry with a fetch/interpret split also makes the network-off rebuild (PO-SRC-5) possible. **Rejected:** per-consumer fetchers, because they put network access, and therefore nondeterminism, inside model crates that spine §7.5 requires to be pure.

### 11.5 The Week-0 EP 724 archive (GATE-SRC-EP724-ARCHIVE)

- **FACT.** The STB EP 724 consolidated workbook ends after 2026-12-31, and STB is moving users to its Open Data Portal (E086; R5 key finding 6). On 2026-11-27 that leaves 34 days (B4:95).
- **FACT.** EP 724 is the only public weekly series of terminal dwell by named yard: about 70 named yards (B4 EV-011). It is the Monitor leg of the RolePlan (B4:935) and the data behind the M1 "first EP 724 blind run" (spine §9).
- **FACT.** The USDA AgTransport mirrors were updated 2026-11-19 with last week 2026-11-13 (B4 P7). The R5 survey found weekly per-carrier workbooks through the week of 2026-11-18 (R5 §1).
- **FACT (STB Rail Service Data page, read 2026-11-27).** "After December 31, 2026, the consolidated 'All Class I Railroads' performance data spreadsheet will be discontinued. Users should access the most current EP 724 datasets directly through the Open Data Portal." The same page records a real reporting gap: after a CSXT system outage on 2026-10-27, EP 724 and EP 787 reports for the week ending 2026-10-30 omit 2026-10-27 to 10-29, with a restatement promised if the data are recovered. A complete-looking weekly file can therefore carry a partial week.
- **FACT (FR 2026-09189, EP 787 final rule, read 2026-11-27).** EP 787 is a separate weekly collection, effective 2026-06-07 with initial reporting on 2026-07-08. Original ETA (OETA) attainment is a system-level percentage of eligible domestic manifest shipments that moved during the week and were delivered no later than 24 h after OETA, early deliveries counting as on time; industry spot-and-pull (ISP) is reported per operating division and for the system. Eligibility, cutoff, bad-order, cancellation and customer-caused-miss rules follow D5 §17.8's codified operator (r5 alignment; review F item 9). These aggregates carry no shipment-level event histories. Carrier implementation details and methodology vintages stay OPEN-YARD-3 (ID-32). EP 787 is registered as `SRC-US-054`, not as part of the EP 724 overlap denominators.
- **DESIGN.** Archive the consolidated workbook first, and preserve the dated source listings, the migration notice and the metric definitions with the bytes. Freeze a dated expected-file inventory (the obligations, including explicit gaps and revisions) and record a disposition for every target. Re-enumerate through the cutoff and capture later available revisions as separate acquisitions. Keep a second authorized copy and verify restore by hash against the independently retained manifest. A first capture happens before normal parser work. If the registry schema has not frozen yet, raw bytes are snapshotted with sha256 and a minimal manifest. When GATE-SRC-FREEZE passes, the frozen-schema interpretation is attached as an `Interpretation` record: fields are added, the acquisition record and bytes are never altered. Week 0 may overlap M0 in December; the archive cutoff governs the acquisition lane, and nothing else may block it.

| Target | SRC | What is archived | Method | Done when |
|---|---|---|---|---|
| EP 724 workbooks | SRC-US-041 | Every workbook the STB EP 724 page lists: the consolidated workbook and every weekly per-carrier .xlsx, plus the dated page listing, migration notice and metric definitions | `HttpFile`; `ManualAcquisition` if blocked | Every inventoried file has a snapshot with sha256, appears in the archive manifest with its listed title, and restores from the second copy by hash |
| EP 787 service metrics | SRC-US-054 | The weekly OETA and ISP files the STB page lists, with the final rule and carrier methodology notes | `HttpFile` | Inventory and snapshots present; kept outside EP 724 overlap denominators |
| STB Open Data Portal series | SRC-US-042 | Every EP 724-derived series the portal exposes at `opendata.stb.gov` | `Portal` (probe first: OPEN-SRC-1) | Series list, coverage dates and one full export per series are snapshotted |
| AgTransport rail mirrors | SRC-US-043 … SRC-US-052 | Full exports of `9z94-b4fw`, `2wy9-nmz4`, `iacs-9uck`, `grdc-x6yk`, `nwye-ushu`, `5pbv-pd4d`, `tb7q-kn5i`, `cvu8-kpyk`, `f883-g4tq`, `xve5-xb56` | `Soda` export | Row counts equal the dataset metadata |
| Same week, lower urgency | SRC-US-028, SRC-NA-001/002, SRC-US-021/022 | Form 55 six-year view; the current NARN service; Form 71 current and history | `Soda`; `ArcGisRest` | Snapshots present |

- **The crosswalk (GATE-SRC-EP724-XWALK, was the second half of B4 GATE-B4-EP724-XWALK; T-YC-13, was B4 T-013).** Compare the portal and AgTransport each independently against the pinned legacy primary, by reporter × metric × yard × definition segment and comparable week, at a pinned revision cut. Freeze each expected overlap frame and its minimum before comparing cells (DESIGN default, r5: four distinct comparable weeks, an operational screen with no predictive qualification). Class each comparison `Pass`, `Divergent`, `InsufficientOverlap` or `NoLegacySeries`, and preserve expected, comparable, equal, divergent, missing and noncomparable counts. TARGET: ≥ 95% of comparable cells equal within rounding on each eligible overlap by 2027-01-31. Potency: seeded cell, unit, identity and missing-series mutations in a copy must all be flagged. The CP/KCS→CPKC identity drift is recorded as an `Identity` drift with an explicit yard crosswalk (B4 AN-005). This is parity (ID-40): agreement between public copies, not a calibration claim. **Independent admission (DESIGN; r5).** The crosswalk controls continuity and historical substitution only. A portal-native series (renamed, a new reporter or a new definition, possibly with zero legacy overlap) can qualify separately under §11.4 with its publisher definition, coverage, revision and release-clock evidence, as a new §10 series segment; it earns no historical splice. BD-0033 exercises that case with zero overlap and refuses the splice. (Was: portal primacy conditioned on the crosswalk pass, which could strand a valid portal-native series.)
- **Mirror equivalence is cell-level.** Register reporter, metric definition and units, terminal identity, reporting week and comparable revision cut. Per mirror and series, report eligible primary keys, comparable matched keys, equal cells, divergent cells, withheld or missing values, noncomparable keys and discontinuities. Completeness is reported separately from agreement: a mirror could pass with 95% agreement on a small overlap and still be unfit to substitute for complete history, and a 100% matched small overlap is no evidence about missing primary cells (a source-wide 95% rate could pass with one yard's whole series missing). A mirror counts as a substitute only for keys where it is cell-equal to the primary at the approved cut. Matching titles prove nothing (B4 §9.8). Missingness is preserved, and a successor definition change starts a separate series rather than a bridged one. Only the EP 724 mirror series (`SRC-US-043…049`) enter EP 724 overlap denominators; `SRC-US-050…052` stay in the wider archive inventory with their own roles.
- **Covered periods (DESIGN; r3).** Comparability also requires the same witnessed within-week coverage, in addition to the same reporter, metric definition, unit and revision cut. A partial week (the CSXT week ending 2026-10-30 above) and its complete restatement are distinct observation versions. Equal displayed values on different coverage are noncomparable. Retain both versions and pass their coverage dispositions to §10's precommitted outcome rule. BD-0033 persists the covered-period comparison with the cell-level parity receipt. The rendering of the reporting population is §14.4's EP 724 operator.
- **Cost.** About 2 agent-days (T-YC-13, was B4 T-013), urgent.
- **On failure.** A file not archived by 2026-12-31 is recorded as `Lost{expected_title, reason, last_attempt, expected_support}` and surfaced. Every later EP 724 product cites the gap. Admitted captured history stays usable at its recorded support. Nothing is backfilled from a mirror that has not passed the cell-equality check for that key; a backfill query resolves the cell-level parity receipt before substituting a mirror value.

### 11.6 Licence lanes and the LIC rules

| Lane | Licence classes | Store | Publishable as | B8 default |
|---|---|---|---|---|
| **Open** | Admitted US federal public domain, OGL-Canada, StatCan Open and CC BY 4.0 inputs (ATTRAPI, Iowa DOT, Source Cooperative HIFLD mirror), each with release-specific licence evidence | `store/open/` | Eligible outputs, with the attribution strings and obligations carried in the product, subject to the separate output-policy checks (§37, OD-06) | — |
| **ShareAlike** | ODbL 1.0: OSM and Overture rail (OSM-derived, R5 §2) | `store/sharealike/`, served by `frr-net-sa` | An ODbL database, or a Produced Work with attribution, but only after the OPEN-NET-12 counsel memo and an OD-04 change | OD-04: built, internal, never exported |
| **Private** | Partner data-use agreements, or another documented internal-use basis. Sources with no explicit licence (Quorum GMODS) or unchecked terms (Amtrak GTFS, B4:1144) are reviewed and stay Quarantined until that basis is recorded (LIC-1) | `store/private/<scope>/`; each scope is a separate reader population | Never public; internal only within the authorized recipient scope | No partner data until OD-11 |
| *Quarantined* (not a lane) | Unknown licence; terms unchecked (Quorum GMODS, Amtrak GTFS until reviewed); LIC-9 operating tags; OD-06 exposure layers (typed `ProjectPolicy` basis); Port of Vancouver Railinc-built metrics | `store/quarantine/` | Nothing | — |
| *Model-only* (not a lane) | GCOR, NORAC | No bytes stored | Our own rule models only (§26) | — |
| *Excluded* (not a lane) | Deny classes (§11.7) | Nothing; refused | Nothing | — |

**Why physically separate stores, not row tags (DESIGN; moved here from GB-NET-3 in r2).** Taint spreads through what a principal *could* read (LIC-3), so it is a property of the read-set graph, not of a row. A per-row licence tag (B1 H-008) is checked only where a row is consumed; it cannot see a comparison, a selection or a QA decision that consulted ShareAlike data without copying a value (LIC-5, OSMF guideline W8). Separate stores make the could-read set mechanical: a capability either opens `store/sharealike/` or a Private scope or it does not, the Open lane rebuilds with those stores absent (PO-NET-1, GATE-SRC-LIC), and an export's LIC-11 closure is a list of opened stores rather than a scan of row tags. GB-NET-3 keeps the arithmetic (30 of 40 artifacts reachable in B1's illustrative trace).

**The LIC rules (normative; LIC-1…LIC-10 from B1 §9.8, amended; LIC-11 new).**

| ID | Rule | Enforced by |
|---|---|---|
| LIC-1 | **Lanes.** Open, ShareAlike and Private, as above. Attribution obligations are a set on every claim, carried independently of the lane (CF-04). Two ingest-time classes never reach any lane: `Excluded`, refused at registration, and `Quarantined`, held pending a decision. A source with no licence evidence is quarantined. | `Admissibility` is computed (§11.3) |
| LIC-2 | **One-way references.** ShareAlike and Private stores may reference Open IDs. Open schemas contain no field typed to hold a ShareAlike or Private ID. Stores are separate files. | Types; separate stores |
| LIC-3 | **Taint by read-set.** An artifact's taint is the join over what the producing principal could read: a recipe's declared input manifest, an agent session's capability set, or a human attestation session's visible layers. Each capability is pinned to the actual stores and Private scopes it opens. This covers comparison and selection influence (B1 EV-013, OSMF guideline W8). A join over two or more Private scopes requires an authorized producer and recipients permitted by every applicable scope's terms. Taint is broader than evidence-cut eligibility (§11.4 step 6): it never delays a claim, it only restricts where the claim may go. | `taint_of(ReadSet)`; PO-SRC-2; mixed-scope receipt test; negative control: a producer holding a restricted capability it never uses still cannot emit into Open |
| LIC-4 | **Feature-type purity for publication.** Every feature type in a published Open layer is wholly Open-sourced. A published ShareAlike layer ships under ODbL with its derivative database or its method (recipes are content-addressed, so the method can always be offered; the ODbL §4.6 reading is OPEN-NET-12). | Export path (§31) |
| LIC-5 | **No comparison-based curation in the Open lane.** Inclusion, exclusion, QA rejection and conflict resolution of Open records may not consult ShareAlike data. Open-lane attesters work in an Open-only viewer. | Cab viewer modes (§31); attestation `visible_layers` |
| LIC-6 | **No Private ∧ ShareAlike in public.** Such artifacts are `InternalOnly`; export, MCP and report paths refuse them. | `Taint::internal_only` |
| LIC-7 | **Fitted parameters inherit their training lane** (mining INV-007). A prior refit on OSM yields ShareAlike realizations. Whether OSM-fitted parameters are a derivative database stays OPEN (OPEN-SRC-4); the conservative default stands. | Recipe input manifests |
| LIC-8 | **Metrics-only exception.** A scalar quality metric comparing Open outputs with ShareAlike data is a terminal ShareAlike artifact. No Open recipe may read it. KILL-NET-5 can revoke this exception. | Read capability refuses it to Open recipes |
| LIC-9 | **OSM tag admissibility: admit what imagery or the ground can see.** Details below. Default per OD-09: quarantined. | `frr-ingest` OSM-SA tag filter; PO-NET-9 |
| LIC-10 | **Gym scenario families** are computed from the receipt lane, never declared: `open` scenarios are publishable benchmarks (Open carrier plus synthetic micro); `sharealike` scenarios are publishable under ODbL only after OD-04 changes; `private` scenarios are internal. | Projection receipt (§12) |
| LIC-11 | **Export review applies to the actual artifact and its dependencies** (CF-04). Before any public release, the artifact's full read-set closure is listed with each source's licence and attribution text, and the release is refused unless every closure member is publishable in the target lane. | Export path; PO-SRC-8 |

**LIC-9 in detail (DESIGN, default per OD-09).**
- **FACT (B1 EV-011, 2026-11-26 Geofabrik extracts).** US `railway=rail` ways carry `maxspeed` on 37.1% (150,262 ways), `railway:track_class` on 26.0%, `railway:ptc` on 32.9%, `railway:ctc` on 16.2% and `railway:atc` on 14.8%.
- **FACT (B1 EV-012).** Some of these tags cite employee timetables and track charts:
  - `source:maxspeed = Amtrak ETT 2010-01-18` on 2,752 objects; SEPTA ETT 239; CSX ETT 165; Conrail ETT 122; NS ETT 68;
  - `source:railway:track_class = CPKC Newport Sub ETT` on 16;
  - `source = CRML Track Chart` on 2.

  Only 12.6% of US rail ways carry any `source` tag, so the provenance of most operating tags is unknown.
- **Admitted:** geometry, `railway=*`, `service`, `usage`, switches, signals as physical objects, crossings, bridges, tunnels, `name`, `operator`.
- **Quarantined:** `maxspeed*`, `railway:track_class`, `railway:ctc|atc|ptc|etms`, `railway:traffic_mode`, `railway:preferred_direction`, and any tag whose `source*` cites an ETT, track chart, special instructions or bulletin.
- **Mechanism.** The OSM-SA parser splits tags into the admitted canonical table and a quarantine table. The quarantine table is readable by one recipe only: the T-NET-10 provenance census (was B1 T-010). Its capability is named and narrowly scoped to the quarantined fields, and the census emits a terminal, authorized count report that no other recipe may read (PO-NET-9).
- **Why (B1 §10).** Using Form 71 timetable speeds while quarantining ETT-sourced OSM speeds is consistent. Form 71 is a railroad's own filing to a regulator, published by the government. An ETT copied into OSM is a proprietary document redistributed without its owner's consent, which is inside the E093 exclusion of "leaked timetables and track charts".
- **Decision.** OPEN-NET-2 maps to OD-09. The options are: quarantine all (default); admit tag values whose `source*` names imagery, a ground survey or a public document; or exclude entirely. The owner rules after T-NET-10 (1 agent-day).

### 11.7 Hard exclusions and where each is enforced

Every source exclusion is enforced at registration (RC-210) and at the named further boundary below. **DESIGN (R008, MF-15; ID-48).** Each refusal carries one or more typed bases (`RefusalBasis`, §11.3, declared in `frr-core::refusal`; r6): legal, contractual, proprietary or project policy. Each basis cites the operative clause, terms or policy revision, and names an authorized repair where one exists. An unchecked legal basis stays explicitly unresolved rather than being assumed. RC-210 stays the single code in §31's registry, which owns the refusal field schema. OD-06 is a separate, configurable output-publication decision (§37): it is enforced independently on outputs, including outputs derived only from Open inputs, and a source-side OD-06 quarantine carries a `ProjectPolicy` basis labelled as an owner default (OD-10). R5's narrower hazmat-exposure limit is the minimum; the broader default is the owner's choice (MF-15). Each source deny class has a fixture that tries to register a matching source and must fail, and each publication policy has an export fixture that must refuse (PO-SRC-3, PO-SRC-12).

| Exclusion (spine §7.16; E093) | Deny class (B4:1146) | Where enforced, besides registration | Reason (typed `RefusalBasis`) |
|---|---|---|---|
| ATCS, PTC 220 MHz, EOT/HOT or voice radio intercepts | `X-RADIO` | `frr-ingest` has no radio, SDR or telemetry input type; `frr-src` fetchers reach only registered HTTPS endpoints; Cab has no ingest adapter for it (B3:831) | `Legal`: 47 USC 605 and ECPA (E093) |
| Self-deployed AEI readers | `X-AEI-SELF` | No AEI parser exists | `Legal`: FCC licensing precedent (R5 §13); the exact clause is recorded at registration, unresolved until cited |
| Security Sensitive Information: 49 CFR 15/1520, hazmat routes under 172.820, 174.312, AskRail, HIFLD Secure | `X-SSI` | Fieldbook ethics guard (§13.10; was mis-cited as §13.6): no hazmat route is inferred and public PTC line lists are never inverted into hazmat routes | `Legal`: 49 CFR 15/1520 and the cited hazmat-routing sections (E093) |
| Confidential STB Waybill Sample (49 CFR 1244) | `X-STB-CONF-WAYBILL` | Only the public sample (`SRC-US-061`) has a parser | `Legal`: 49 CFR 1244 (E093) |
| Confidential FRA MGT density layer | `X-FRA-MGT` | Reconstruction-disclosure default (OD-05): public outputs carry density *class* only, labelled "franken_railroads estimate; not FRA data" (B4 §9.8), enforced at export (§21, §31) | `Proprietary` (confidential agency layer; E084, E093); the reconstruction limit on outputs is the separate OD-05 `ProjectPolicy` |
| Leaked employee timetables, track charts, special instructions | `X-LEAK` | LIC-9 quarantine of ETT- or chart-sourced OSM tags at parse time | `Proprietary` (the railroad's own documents, redistributed without consent; E093; B1 EV-012) |
| Railinc and UMLER data | `X-RAILINC` | Port of Vancouver Railinc-built metrics are quarantined until terms are checked (`SRC-CA-016`). A partner can deliver its own authorized, independently admissible export under §38 | `Proprietary` and `Contractual` (Railinc terms; E093; R5 §5) |
| Scraped customer portals | `X-PORTAL-SCRAPE` | Fetchers carry no cookie, session or credential support | `Contractual` (portal terms of use; E093); any legal basis is recorded per jurisdiction and stays unresolved until cited |
| Decrypted Amtrak feed ("Amtraker") | `X-AMTRAKER` | Only static GTFS is registered, and it stays Quarantined (`TermsUnchecked`) until a documented internal-use basis is recorded (`SRC-US-058`) | `Legal` and `Contractual` (unauthorized decryption; E093; R5 §5) |
| Trespass, field collection or drones over rights-of-way and yards | `X-ROW-FIELD` | NAIP audits are desk-based only (`SRC-US-020`); the plan has no field-collection workflow | `Legal` (trespass) and `ProjectPolicy` (no drone or field collection; E093) |
| Ranking assets by attack consequence or hazmat exposure (OD-06, broader than the legal minimum: ERR-3) | `X-VULN-RANK` (output class, new) | Export guard refuses any output that joins asset criticality or chokepoint rank with hazmat exposure; NTAD hazard-exposure layer quarantined (`SRC-US-009`) | `ProjectPolicy`: OD-06 owner default (ERR-3, OD-10). R5's narrower hazmat-exposure limit is the minimum (MF-15). Publication is decided at export (§37), separately from source refusal |
| Issuing movement authority to, or controlling, any real train | — (not a data class) | No movement or safety-critical effect type exists (§29 Interlocking) | **Legal floor** (spine §7.10; MF-13; B8 §1.3): movement authority stays with qualified, railroad-designated persons. Not an OD |
| Any other real-time operational role for real trains (dispatch advice consumed live, real-time intake) | — (scope rule) | Dispatch output is advice; the effect registry has no real-time class (§29) | `ProjectPolicy`: OD-10 owner default ("no real-time control", MF-14; ERR-5), labelled as a default and subject to the legal floor above |
| Bot-control evasion | — (process rule) | Fetchers do no user-agent spoofing or CAPTCHA solving; 403 converts to `ManualAcquisition` | `ProjectPolicy` and `Contractual` (site terms; B4 §9.8) |

### 11.8 Interfaces

| Consumer | Reads from Waybill | Constraint |
|---|---|---|
| §12 Roadbed | Canonical tables of NARN, NTAD layers, Form 71/54, ATTRAPI, NRWN, state GIS, dockets (rights instruments); OSM-SA into `frr-net-sa` only | Snapshot IDs only; read-set recorded |
| §13 Fieldbook | Form 71 current and history, Form 54, R-1 700/720, 3DEP, NAIP audit labels, eCFR snapshot (via §26) | RolePlan slices: Calibrate for fitting, Validate only inside the scoring harness |
| §14 Test Track | Source quirk parameters for source simulators (block-copy rate, vintage batches, NEI even split) | Parameters only; no sealed holdout bytes |
| §21 Yard Check | RolePlans, holdout manifests, all calibration sources, Monitor series | Validate slices readable only by the scoring harness capability |
| §22 Tariff | PUWS, FCS, CARSSTATE, CFS, FAF, URCS (side view only, spine §7.12), rate and surcharge series | FAF by pinned vintage per committed study (FAF5.7 for `FafShareFit`); another vintage only by its own scope admission, and a cross-vintage comparison only through an admitted `VersionBridge` (§11.4; ID-4 as amended r7; r7, DR EX-01). D7 §22.7.1 applies the same rule (CO7-I4-2) |
| §23 Paymaster | R-1 financial schedules, StatCan financial tables | — |
| §26 Rule Book | eCFR, CROR text, STB and CTA instruments, docket status | Law and docket actions are versioned separately (C-B5-04) |
| §18 Section Gang, §20 Extra Board | Bridges, Form 54/57, FRA waiver dockets; STB Form C, Wage Forms, RRB | — |
| §15 Train Sheet | Hazard feeds as exogenous scenario inputs (NWS, NCEI, USGS, FEMA, NIFC) | Never real-time control |
| §6–§10 Gauge | `SnapshotId`, `InterpretationId` and `AdmissionReceipt`; retrieval and publication metadata (`retrieved_at` is a custody event, `published` the publication clock); `Taint` on every Claim; the versioned principal visibility relation (MF-2) | Gauge owns record stamps and evidence-cut semantics (§6.3); §27 owns simulated delivery cursors |
| §31 Cab, §37 Security | Lane, taint and LIC-11 closure for every export; deny-list for every ingest request; `RefusalRecord` with typed bases | Refusals from the single registry (CF-07); §31 owns the refusal field schema; §37 owns the separate publication decision (OD-06) |

### 11.9 The discriminating experiment

**Claim under test.** One immutable registry with fetching split from interpretation is sufficient for both Roadbed and Yard Check, and read-set taint keeps the Open lane clean.

**Experiment E-SRC (about 4 agent-days, M0).**
1. With the network disabled, rebuild from snapshots alone:
   - the Roadbed S1 carrier for Iowa;
   - the independently extracted BNSF 2025 Schedule 720 A–D products and Schedule 755 line 104 known answers, with the cross-schedule scope disposition of D4 §14.4 (B4 P8; r5, was "one Yard Check parity identity, R-1 720 track-miles × density = 755 GTM");
   - one Fieldbook input table (Form 71 with count vintage from the history table).

   Any interpretation step that needs a live fetch, or a second registry, fails PO-SRC-5.
2. Run T-YC-13 (was B4 T-013) on EP 724 (§11.5).
3. Run the drift-injection battery: a column rename, a ×1000 unit swap, a Form 55-style granularity collapse, an identity rename and a re-stamp without change. All five must be detected (GATE-SRC-DRIFT).
4. Run the deletion test: rebuild every Open artifact with the ShareAlike and Private stores absent. The Merkle roots must not change (PO-NET-1, §12).
5. Run the evidence-cut fixture (one corrected row, two principals, three cutoffs, and the r6 dated control; PO-SRC-10) and the admission outcome matrix (crash/retry, duplicate page, same-cardinality mixed release, competing successors, reader enrollment racing promotion; PO-SRC-11, §11.4 step 5) through the real query surfaces, on the WP-05 reference store with Waybill's reference reader (§11.4 step 5).

**What would kill the design.** If Yard Check or Fieldbook needs source semantics that a `SourceEntry`, `RolePlan` or `HoldoutManifest` cannot express (for example a role that depends on the method's internal state), the schema is revised before GATE-SRC-FREEZE. If two consumers need different canonical tables from the same snapshot, the parser contract is wrong and is split by schema version, never by consumer.

### 11.10 Assumptions

| ID | Assumption | Basis | What breaks if false |
|---|---|---|---|
| A-SRC-1 (was B1 A-005) | The source mirror stays ≤ 15 GB at M36 | NARN ≈ 164 MB per release; Form 71 monthly snapshots ≈ 2.7 GB compressed; OSM extract plus diffs ≈ 2.3 GB (B1 A-005; parts [U]) | Storage planning (§35); no design change |
| A-SRC-2 (was B1 A-011) | The OSMF Horizontal Map Layers guideline is the binding reading for design | Community guidance endorsed by the OSMF board on 2014-06-06 (B1 EV-013) | LIC-3 may over-taint; counsel memo OPEN-NET-12 decides |
| A-SRC-3 | Upstream dataset IDs (Socrata ids, ArcGIS service names) are stable between announced migrations | No ID change seen in the probes except the announced EP 724 move (E086) | `Location` drift fires; migration workflow; old IDs tombstoned |
| A-SRC-4 | The licence shown at retrieval governs that snapshot | Licence evidence is snapshotted with each source (DESIGN) | A retroactive licence change forces review of every artifact whose closure includes the source (LIC-11) |
| A-SRC-5 | Manual acquisition of ATTRAPI files stays lawful and repeatable at a monthly cadence | Browser download works; automated client got 403 (R5 §2) | Mexican monthly series go `Frozen`; KILL-SRC-1 |
| A-SRC-6 | Roles can be assigned before data are seen | B4 RolePlan v1 (B4:929–935) | A post hoc role change is a new method version; old claims keep the old plan |

### 11.11 Galaxy-brain cards

**GB-SRC-1 · The archive is worth more than its bytes.**
- **Equation.** Archive when C_archive < P_loss × V_history, where P_loss is the chance that no complete, cell-equal public copy survives.
- **Substituted (illustrative).** C_archive ≈ 2 agent-days plus a share of a ≤ 15 GB mirror (A-SRC-1). V_history includes every M1–M2 deliverable that needs EP 724 history: the first blind run (spine M1), at least 26 weeks of registered forecasts for the prospective gate (GATE-YC-PROSP-01, was B4 GATE-B4-PROSP-01; confirmatory status needs the dependence-adjusted count, MF-11, GATE-EPI-6), and seasonal-naive baselines. At P_loss = 0.1, any V_history above about 20 agent-days of rework justifies the archive.
- **Intuition.** The loss is irreversible. Only one older NARN copy was found (B1 EV-004). Form 55 rolls off after six years. HIFLD Open disappeared in a day (R5).
- **Assumptions.** OPEN-SRC-1 is unresolved: the portal's back history is unknown.
- **What would flip it.** The portal publishes full EP 724 history that is ≥ 99% cell-equal to the workbooks. The archive then becomes immutability insurance only.

**GB-SRC-2 · Drift contracts catch what reviews miss.**
- **Equation.** Silently wrong claims D = Σ_s r_s · n_s · (1 − d_s), where r_s is the rate of upstream semantic change, n_s the claims derived from source s, and d_s the detection probability.
- **Substituted.** The 2026-11-27 probes (B4 P2–P10, E086, R5) found live instances of five of the eight drift kinds in one day (§11.4 table). One of them, the Form 55 granularity collapse, had already reached the evidence base as E085 and R5:204 and was corrected only by ERR-2. With d_s = 0 for that source, every county-level Class I train-mile claim would have been wrong.
- **Intuition.** Column descriptions are not fill patterns. A contract that states "Class I: more than one county" turns a silent error into a refusal. The durable form of that contract is a typed support: Form 55 Class I quantities are admitted at reporting system × month, so a spatial use is refused even if a future export populates more county labels. Admitting a different measurement support needs independent evidence and a new contract version.
- **Assumptions.** Contracts are written from probes, not from documentation (B4 §10).
- **What would flip it.** Six months of polling in which detectors fire only on known cases, while semantic-drift false alarms exceed the KILL-SRC-2 threshold.

**GB-SRC-3 · Pre-registration is the cheapest truth signal.**
- **Equation.** With k independent level-α looks at one holdout, P(at least one false pass) = 1 − (1 − α)^k. For adaptive confirmation, each committed look needs a valid test given its history, with α_i = α / [i(i+1)] and Σ α_i ≤ α.
- **Substituted.** α = 0.05 and k = 5 give 1 − 0.95⁵ = 0.226 uncorrected. With the spending schedule the total is α(1 − 1/6) = 0.0417.
- **Intuition.** Hashing holdout manifests at M0, before any model exists, lets any reviewer check that the holdout was chosen blind. That costs almost nothing.
- **Assumptions.** Holdout slices can be named before their content is inspected (A-SRC-6).
- **What would flip it.** Sources revise so often that holdout capacity is consumed faster than it is replaced. Rotation goes to untouched groups under the same claim campaign and spending index (a rotation never starts a fresh budget). If freshness or independent support cannot be proved, the result is used for discovery only.

### 11.12 Proof obligations, gates and kills

**Proof obligations**

| ID | Statement | Verification |
|---|---|---|
| PO-SRC-1 Registry closure (was B4 PO-B4-01) | Every derived artifact's input closure resolves to registered snapshots; no unregistered bytes | Closure check on every artifact; network-off rebuild |
| PO-SRC-2 Taint monotonicity (was B4 PO-B4-02; B1 LIC-3) | Taint never shrinks along the derivation DAG; taint(out) ⊇ join of taint over the read-set; no ShareAlike or Private taint in an Open-published output | Property test on random DAGs; mutation fixture: a recipe that reads one OSM tag for an Open artifact must fail CI (T-NET-3, was B1 T-003) |
| PO-SRC-3 Exclusion (was B4 PO-B4-03) | Registering a source of any deny class fails with RC-210 | One fixture per deny class |
| PO-SRC-4 Snapshot immutability | Raw bytes re-hash to their sha256; the snapshot log's hash chain verifies; no snapshot is ever rewritten; `SnapshotId` binds every acquisition field (§11.4 step 3; r6) | Hash audit in CI and in `frr doctor`; the two-retrieval fixture of §11.4 step 3 (r6) |
| PO-SRC-5 Fetch/interpret split (CF-04) | `frr-ingest`, `frr-net`, `frr-infer`, `frr-recon` and `frr-gen` have no network capability and no dependency on `frr-src/fetch`; the E-SRC network-off rebuild succeeds | Dependency audit; sandboxed rebuild |
| PO-SRC-6 Role uniqueness | Exactly one role per (source, slice, regime) per method version; a RolePlan is immutable after its first Validate-role read | Registry validation; read-log audit |
| PO-SRC-7 Holdout commit | Holdout manifests v1 are hashed and committed at M0. A changed manifest gets a new ID and retains the exposure history of shared outcome groups. Sealed-use accounting follows the committed request index and `max_uses` (§11.3 sealed use) | **BD-0029 contract fixture.** Race two requests for a last available use, resume after a committed inconclusive request, and repeat via a mirror and a revised manifest. One racing request reserves the last use, and the aliases cannot reopen it. Resolve successive registered Monitor periods without spending at ingest; the §10 look consumes its registered spend once. (Was "commit audit; counter test"; r4) |
| PO-SRC-8 Licence evidence | Every data snapshot cites a licence-evidence capture (`LicenceEvidenceRef::Captured`). The capture itself is `IsEvidence`: it is held in custody and no model principal can read it. Lanes are derived, never hand-set. LIC-11 closure lists exist for every export | M1 (BD-0073): registry validation, with a planted data snapshot that has no evidence reference and a recipe that requests an evidence capture, both refused. The LIC-11 check runs as a dry-run over the closure `taint_of` computes for each candidate artifact, so it needs no export path at M1. §31's export path re-runs it when it ships (WP-42). (Was "export dry-run" with no export path before M2) |
| PO-SRC-9 Drift potency | Each drift kind has an injected fixture that the detector catches | M1 (BD-0072 fixtures, BD-0073 test): the GATE-SRC-DRIFT battery, one planted case per `DriftKind`, including the ×1000 unit swap, a conversion-factor jump on a source with no identity, and a semantic shift that drives the e-process past its threshold, with a reference-window control that stays below it. **Semantic calibration controls (r7, DR E12):** the stable 96%/4% stream, on which the quantile-δ₀ mutant must be refused a calibrated registration and the envelope rule must issue no lifetime-control alarm; a seasonal source whose pooled reference alarms while its stratified reference does not; unequal release cadence (weekly and monthly releases of one source) paired by stratum; reference re-estimation over four restarts, with the α_k thresholds 40, 120, 240 and 400 recorded in each alarm; and a persistent real shift detected within the registered delay |
| PO-SRC-13 Publisher versions and bridges (new r7; DR EX-01) | A publisher release, an acquisition, a parse, a semantic comparison and a scope admission are distinct records. A committed admission is never replaced in place. A cross-vintage comparison needs an admitted `VersionBridge` and is otherwise refused with RC-220 | §11.4 "Publisher versions" fixtures (a)–(c) and their four mutants, on synthetic FAF5-like and FAF6-like partitions; one FAF5.7 committed result reproduced byte-for-byte |
| PO-SRC-10 Evidence cut (new; MF-2) | A query at anchor T for principal P sees exactly the dependencies admitted at T and visible to P by its delivery cursor or visibility relation. A late correction and a later desk delivery leave earlier pinned results unchanged, while current authorized queries see the corrected revision. Licence taint still joins the broader could-read set (LIC-3) | M0 (BD-0029): one-row correction across two principals and three cutoffs, exercised through the Waybill query surface; reconstructed hindcast refused without availability evidence. Dated control (r6, CO6-I1-6): a correction dated visible to desk A before the cutoff and to desk B after it; with no cursor A sees the correction and B the earlier version; a query with neither basis fails (§11.4 step 6 fixture). M1 continuation (r2) through Roadbed and Cab, once the Cab surface exists (§11.4 step 6, §12.5): same lane and timestamp, different delivery cursors for a rights correction, later view cached first, then the earlier view, receipt and pagination; repeated after a scoped grant is withdrawn |
| PO-SRC-11 Atomic admission (R001, C076; release sets r2; roster r4) | A source's default head, or a release set's head, advances only after complete schema, drift, completeness and frozen-reader checks, with the current predecessor and enrolled-reader roster jointly verified by a writer meeting §33.4's durable-publication contract (§11.4 step 5). Admissions are immutable; consumers never read staged material; readers see whole committed cuts and keep the last good cut on failure; every reader sees one whole release set | **M0, contract scope (BD-0029; input to GATE-SRC-FREEZE).** Run §11.4 step 5's commit-outcome matrix on the WP-05 reference store with Waybill's unchanged reference reader: crashes at every PO-RT-2 injection point, duplicate pages, equal-cardinality mixed releases with resolving keys, competing successors, interruption after member admission, and concurrent reader enrollment or replacement in both commit orders. Check the exact retry after a later head advance. An unchanged-reader run precedes every default promotion. **M1 (BD-0073).** Rerun through the shipped acquisition and publication path on the native driver, and retain each downstream reader's enrollment run (§11.4 step 5) |
| PO-SRC-12 Refusal basis (new; R008, MF-15) | Every refused or quarantined source has at least one typed `RefusalBasis` with its cited clause, terms or policy revision; OD-06 output refusals are decided at export independently of source refusals | Registry validation; a source with an empty basis fails; an Open-only output that violates OD-06 is refused at export |

**Gates**

| Gate | When | Pass criterion | On fail |
|---|---|---|---|
| GATE-SRC-EP724-ARCHIVE (was the archive half of B4 GATE-B4-EP724-XWALK) | Week 0; deadline **2026-12-31** | Freeze the enumerated §11.5 inventory, and capture each listed artifact with sha256, retrieval and observed coverage. Re-enumerate through the cutoff and retain revisions. Every target has an expected-file disposition. A complete pass requires every target snapshot, the listing evidence and a verified restore from the second copy. Report complete and lost counts by target class | Record and surface `Lost{…}` with reason, last attempt and expected support. Admitted captured history stays usable at its recorded support, and gaps propagate to every affected EP 724 product |
| GATE-SRC-EP724-XWALK (was the crosswalk half of B4 GATE-B4-EP724-XWALK) | **2027-01-31** | Parity (ID-40). Cite the GATE-SRC-EP724-ARCHIVE receipt and apply §11.5's per-mirror, per-segment rule against the pinned legacy primary: ≥ 95% equality within rounding on each passing overlap at a pinned revision cut, with the overlap frame and minimum frozen first. File every comparison disposition (`Pass`, `Divergent`, `InsufficientOverlap`, `NoLegacySeries`), the expected, comparable, equal, divergent, missing and noncomparable counts, and the seeded cell, unit, identity and missing-series mutation results (r5) | Mirrors not cell-equal are not substitutes. Substitution is eligible only on individually verified equivalent keys; divergent and missing keys stay unavailable for backfill; discrepancies registered; the pinned legacy history and its gaps are kept. Missing legacy overlap leaves continuity unresolved. Independently admitted successor segments (§11.5) serve their own prospective targets under their own verified definition and vintage |
| GATE-SRC-FREEZE (provenance and licence schema freeze) | M0 exit | `SourceEntry` v1 (with typed `RefusalBasis`), `Snapshot`, `Interpretation` and `AdmissionReceipt` v1 with the admission-check types (§11.3), the principal visibility relation and evidence-cut contract (MF-2, §6.3), the `Taint` lattice and LIC-1…LIC-11 frozen in an ADR. Every M0-set source has licence evidence. PO-SRC-1…4 and PO-SRC-10…12 pass at M0 contract scope (PO-SRC-4 on the Week-0 archive; PO-SRC-10 through the Waybill query surface; PO-SRC-11 on the WP-05 reference store with Waybill's reference reader, covering the §11.4 step 5 commit-outcome matrix, including competing successors and reader enrollment racing promotion). At M0, a late correction and a later desk delivery preserve each earlier pinned result while current authorized queries see the correction. The M0 exit review joins this receipt with the schema and holdout receipts and with the enrollment receipts of Roadbed's carrier reader and the R-1 parity reader on the pinned NARN cut (WP-08). PO-SRC-10's Cab continuation and PO-SRC-11 on the native driver run at M1 (BD-0073) | M0 does not exit |
| GATE-SRC-HOLDOUT | M0 exit | RolePlan v1 and holdout manifests v1 (EIS anchors, WSDOT tiers, NAIP audit sample, held-out states and years, planted stale Form 71 batch) hashed and committed; PO-SRC-6/7 green | M0 does not exit |
| GATE-SRC-MIRROR (was B1 GATE-NET-SRC, stage S0) | M0 + 1 month | All Open sources have a monitored acquisition path appropriate to their cadence and coverage, including registered manual drops (the ATTRAPI manual drop recorded). Every acquisition has a disposition. Promoted defaults have complete manifests and passing receipts from every enrolled frozen reader (PO-SRC-11). Apply the ≤ 5% unexplained row-delta check where a previous comparable release exists, as an additional drift check. Excluded classes are unreachable. (Was "every admitted cut has … a successful frozen-reader receipt", which first cuts admitted by exact pin could not meet) | Keep affected readers pinned to their last good cuts and surface the stale or missing source before the full poller is declared live. Roadbed S1 may build from the admitted M0 pinned bundle, so the complete polling service does not block it (§43.5) |
| GATE-SRC-DRIFT (was B4 GATE-B4-DRIFT-01) | M1 | Every source has a schema contract and sketches; the §11.4 unit and semantic thresholds are frozen, with each source's `SemanticMonitorMode` and, for a calibrated alarm, its `SemanticNull` (r7, DR E12); injected drifts 100% detected and the semantic calibration controls pass (PO-SRC-9) | Sources without contracts are `Quarantined`; a source without a calibration record runs the heuristic detector |
| GATE-SRC-LIC (was B4 GATE-B4-LIC-01) | M1 | PO-SRC-2 holds on the full derivation DAG; the Open-lane twin builds with ShareAlike and Private stores absent | Block every Open export |

**Kills**
- **KILL-SRC-1 (monthly Mexico by manual acquisition).** Trigger: three consecutive expected reference months of ATTRAPI monthly data (`SRC-MX-003`) remain missing at their registered acquisition deadlines. A poll that returns no new bytes is not by itself a missing month, and one release may deliver several months. Action: freeze that series at its last admitted month. A monthly query returns `Unavailable` for exactly the missing periods, and the forecast ledger applies its registered missing-outcome rule (§10). Offer the annual Anuario (`SRC-MX-004`), once admitted, as a separate queryable product at its own metric, operator and reference-year support. An estimated monthly allocation from it needs a separately registered derived method and its own evidence claim. Recovered monthly releases are admitted at their actual availability under §11.4, and historical cuts stay unchanged. Fixture: an annual total during a three-month gap, then one late monthly release. Expect three missing months before the admission and two after it, an unchanged historical cut, and an annual query that stays independently reproducible. (Was: "cannot be acquired for three consecutive months … Mexican monthly products fall back to the annual Anuario with that vintage stated", which left monthly support ambiguous.)
- **KILL-SRC-2 (semantic drift as quarantine; amended r7, DR E12).** Each reviewed `Semantic` alarm (notice or quarantine) gets a typed `SemanticReview`: `FalseAlarm` (no change in the source's semantics), `PermissibleChange` (a genuine change accepted under a new reference window) or `ConsequentialChange` (a crosswalk or decision is needed). Trigger: over three months, more than 20% of a source's reviewed `Semantic` alarms are `FalseAlarm`. Action: for that source, a calibrated alarm reverts to the heuristic mode, `Semantic` drift is demoted to notice-only, and recalibration is a versioned decision. The other kinds stay blocking. The `PermissibleChange` share is reported separately as a reference-staleness signal and never fires the kill. (Was: "more than 20% of `Semantic` quarantines are accepted unchanged by human review", which counted a genuine but permissible change as a false alarm.)

### 11.13 OPEN items

| ID | Question | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-SRC-1 (was OPEN-B4-07; one decision with OPEN-YARD-4, OPEN-YC-5 and OPEN-EPI-5) | STB Open Data Portal: coverage of EP 724 series after 2026-12-31, API and licence | Waybill lead | Probe `opendata.stb.gov` now (½ day). Record the exact source publication clock, field definitions and covered periods, and keep later corrections distinct from first releases. If the portal lacks history that is cell-equal to the workbooks, the archive is primary for that history | By period (r4; r5 separates admission from continuity): the Week-0 archive is primary for every legacy week first published through the recorded 2026-12-31 cutoff, inclusive, and wherever historical equivalence is absent. After the cutoff, a portal first release is canonical at its admitted series support under §11.4, whether or not it has legacy overlap (§11.5 "Independent admission"). `GATE-SRC-EP724-XWALK` controls continuity and historical substitution only. AgTransport mirrors stay a check in both periods. (Was: portal-canonical only once its series passes the crosswalk, and archive-primary for weeks "before" 2026-12-31.) |
| OPEN-SRC-2 (was OPEN-B4-01) | Semantics of Form 71 `revisiondate` and "Date Change Only", and which historical vintages follow the documented field semantics | Waybill lead | Read field reference `6phk-249c` and pin the FRA Form 71 instructions by version (1 h). Partly settled 2026-11-27: the 2016 Guide defines Item 2 as the year counts were "collected or last verified", and the 2022 GCIS instructions require Item 2 to equal the update year when counts change and allow speed 0 only with update reason "No Train Traffic" (§11.4 step 4). Still open: the per-field meaning of `revisiondate` and adherence in older vintages | `Restamp` drift; freshness never taken from `revisiondate`; count year, per-field last content change and administrative revision kept separately (PO-INF-7) |
| OPEN-SRC-3 (was OPEN-B4-05) | WSDOT FGTS tonnage units and licence | Waybill lead | Read the layer metadata (1 h) | Quarantined (`LicenceUnknown`) until recorded |
| OPEN-SRC-4 (was OPEN-B4-08) | Are posteriors or parameters fitted on OSM an ODbL derivative database? | Owner with counsel | Counsel memo (shared with OPEN-NET-12) | Tainted ShareAlike (LIC-7) |
| OPEN-SRC-5 (was OPEN-B4-15) | TC Grade Crossings Inventory vintage, and what its `Rank` column means | Waybill lead | Read the preamble PDF (1 h). If `Rank` is a risk ranking, it falls under OD-06 | `Rank` quarantined |
| OPEN-SRC-6 | Exact licence or terms texts for every App. J row marked "Unchecked (OPEN-SRC-6)": StatCan tables, ORWN (Ontario), the CROR (SRC-CA-013), Transport Canada's *Rules Respecting Track Safety* (SRC-CA-019), the Duty and Rest Period Rules (SRC-CA-022) and INEGI's CEM (SRC-MX-006); and the official-text terms of the LRSF and its Reglamento (SRC-MX-009) and NOM-003-ARTF-2023 (SRC-MX-010), recorded "to be recorded" (r4; adopts the D10a held text, which omitted SRC-CA-022 and SRC-MX-006) | Waybill lead | Snapshot each licence or terms page at registration (M0, GATE-SRC-FREEZE) | Quarantined until recorded |
| OPEN-SRC-7 | Which TDIH successor series can be acquired and admitted, and at what support? (was "Where Transport Canada's weekly service data is published now"; location answered r2) | Waybill lead with Yard Check | **FACT (open.canada.ca record 69ccf9bb…, read 2026-11-27).** Transport Canada's "Weekly rail system performance indicators" (OGL-Canada, weekly) covers "select freight rail carriers operating in Canada, starting with the reference period of April 10, 2023"; the record lists HTML pages on `tdih-cdit.tc.canada.ca` and a data-dictionary XLSX, and no direct data file. Registered as SRC-CA-020; the annual-report origin-dwell table as SRC-CA-021. Still to do: pin actual rows, the dictionary, carrier definitions, licence terms and revision behaviour; compare support with SRC-CA-006; test that a terminal query cannot consume regional origin dwell (SRC-CA-021) | `SRC-CA-006` stays `Frozen` at 2023-04-01 (ID-3). Successor values stay unavailable until acquired and admitted. The annual extract has its own support and admission |
| OPEN-SRC-8 | Terms of the Port of Vancouver metrics, Port of LA Port Optimizer and the Amtrak reports and GTFS | Waybill lead | Read the terms. Railinc-built data that is redistributable only under Railinc terms becomes `X-RAILINC` | Quarantined or Private(Internal), as §11.6 states |

---

## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`)

Roadbed is what the railroad runs on, and who may run on it. It holds the physical network (track, junctions, facilities) and the rights over it (ownership, operation, trackage and haulage rights, dispatching, interchange) as a time-versioned claim ledger over a junction-anchored link carrier. Every graph that another section consumes is a *projection* regenerated from that ledger, with a receipt. No graph is edited by hand. This is idea I-02, kept by the idea wizard (IW). Its continental "track-object atlas" variant (I-26) was cut because coverage varies too much by country.

### 12.1 Doctrine

- **DESIGN. No single source is the twin.** NARN is mixed-resolution, OSM is ShareAlike and partly sourced from proprietary documents, and ATTRAPI nodes are not switches (B1 findings 1, 5; EV-021). The authority is a ledger of claims, each tied to the evidence behind it. Graphs are views of that ledger (B1 H-003, CP amended).
- **DESIGN. Source keys are footprints, never authority keys.** FRAARCID is 98.3% persistent (B1 EV-004), but 70% of Iowa's degree-2 splits carry no information (EV-006), and sub-arc sources have no FRAARCID at all. Twin-minted IDs on junction-anchored links carry identity. Source keys record where each link came from.
- **DESIGN. A publication date is not a valid date.** When a change first appears in a release, that tells us when the twin first *knew* about it. Valid-time bounds come only from an operative, applicable effective instrument, or from dated old-state and new-state observation witnesses of one persistent transition, widened by a justified *enclosing* reporting-lag limit (§6.3 owns the constructors). A fitted lag quantile is a separately labelled statistical estimate and cannot enter the enclosing-bound constructor. Without a dated witness the bound is open (C-B1-01).
- **DESIGN. Every in-scope source-arc interval is represented in the carrier** (was "Every source byte lands on some link"; r2). Carrier coverage is gated independently of raw-row parity and of dated traversability. Anchorless closed components get canonical closed links (C-B1-02). Representation is not traversability: routing reads the dated traversal projection (§12.6 A1, Lifecycle), never the coverage graph's raw adjacency.
- **DESIGN. Rights are relational and timed.** E070 lists seven legal forms of asset control. A NARN owner field "covers operation, maintenance and/or ownership" (E070, B1 EV-002). **FACT (NARN metadata and data dictionary, read 2026-11-27).** The abstract adds that RROWNER1–3 include "the railroad dispatcher (operational control)" and that "the same entity may fulfill one or more of these roles on the same line"; the dictionary defines RROWNER1 as the railroad "in charge of railroad dispatching (operational control), maintenance responsibility, and/or property ownership"; trackage rights are separate fields (TRKRGHTS1…n, with no right type, date or instrument; B1 W2). Rights are therefore typed edges between parties and spans, with instruments where they exist. They are never a column on an arc. Physical connectivity, carrier identity and service rights are three separate answers: a diamond, a working interchange, overhead running rights and local access give different answers to "can this carrier serve this shipper?"
- **DESIGN. Mint internal IDs now and promise them externally later.** Internal IDs are minted at M0 on admitted carrier inputs; Mexican identities stay provisional and source-local until the MF-16 overlap census authorizes cross-source lineage (§12.9). The published identity contract waits for a second release-pair replay with false joins measured (DR-1).

### 12.2 Verdicts carried in

| Item | Anchor | Final state | Consequence in Roadbed |
|---|---|---|---|
| H-003 claim ledger over a junction-anchored link carrier; projections regenerated | B1:30; B8 §1.1 | **CP, amended** (C-B1-01, C-B1-02) | `ValidBasis` and `FirstKnown` in `NetTime` (§12.5); `LinkShape::Closed`; carrier-coverage PO-NET-13 separate from parity |
| H-001 NARN arc table as twin | B1:28 | **Refuted as authority** | Survives as the NARN-parity projection and as the Open carrier source |
| H-002 OSM micro graph as twin | B1:29 | **Refuted as authority** | Survives as the ShareAlike micro projection (`frr-net-sa`) plus an Open synthetic micro |
| H-007 identifiability-classed latents | B1:34; B8 §1.1 | **CP** | `AttrState` and `Identifiability` (§12.5); inference in §13 Fieldbook; class III attributes become scenario axes |
| H-009 separate licence lanes | B1:39; B8 §1.1 | **CP** | Open `frr-net`, ShareAlike `frr-net-sa`; LIC-1…LIC-11 (§11.6); PO-NET-1 |
| H-011 native keys as authority | B1:35 | **Refuted as authority; survives as footprints** | `Footprint`, `SourceKey` |
| H-012 twin-minted IDs, footprints and lineage | B1:36; B8 §1.1; DR-1 | **CP for internal IDs; external freeze deferred** | `IdContract::InternalOnly` until GATE-NET-IDFREEZE |
| H-013 content-addressed entity IDs | B1:37 | **Refuted** | Content addressing applies to claims, versions and receipts only |
| H-005 nulls; H-006 estimates everywhere | B1:32–33 | **Refuted** (H-006 survives for class II) | Render rule PO-NET-6 |
| C-B1-03 lineage and conflation potency | B8 §1.1 | **Adopted** | Three separate metrics; fixtures F-LIN-1…4 (PO-NET-14); `PartyRelation` keeps affiliates distinct (PO-NET-15) |
| CF-01 ID ownership | B8 §2 | **Adopted** | Roadbed owns immutable network IDs and versioned physical spans. §18 Section Gang owns asset IDs and span mappings. §15 Train Sheet owns scenario-local resource IDs. NARN IDs and mileposts are source references |
| CF-04 shared registry | B8 §2 | **Adopted** | Roadbed reads snapshots from §11 Waybill and never fetches (PO-SRC-5) |
| OD-04 ShareAlike twin | B8 §6 | Default: built, internal, never exported. Question: is a ShareAlike micro twin worth maintaining? Decision rule: the cost of the two-twin build, measured after GATE-NET-OSM (M3), against the micro projections that gate admits (r4; held register text adopted) | LIC-10 scenario families; `frr-net-sa` has no export path |
| OD-09 OSM operating tags (OPEN-NET-2) | B8 §6 | Default: quarantined | LIC-9 at the OSM-SA parser |
| ERR-4 Part 1145 vacated (2025-07-08, No. 24-1811); Part 1144 in force, with its repeal proposed (EP 788) | MOR Errata; ID-27; ID-5; §26.4 | **FACT** | `RightKind::ReciprocalSwitching` preserves contractual, historical and operative prescribed instruments (an order under 49 USC §11102(c) and the operative Part 1144 version that §26.4 pins), each with its effective scope. A pending, vacated or hypothetical regime (Part 1145; a finalized EP 788 repeal) creates no operative right and enters only as a §26 regime-path branch |

### 12.3 The five layers and where Roadbed sits

The spine's five layers (spine §7.1) are Physical → Rights → Service → Traffic → Commercial. Roadbed owns the first two. The other three reach the network only through `SpanRef`, `PointRef`, `RouteRef`, `AnchorId`, `FacilityId` and `PartyId`. The rule that "references point leftward" is enforced by crate dependencies (`frr-plan`, `frr-yard`, `frr-econ` depend on `frr-net`; never the reverse).

Inside Roadbed the store has five *storage* layers (B1 §9.1). References point only leftward here too:

```text
 L0 Mirror (Waybill §11)  ──► L1 Carrier ──► L2 Claims ──► L3 Latent spec ──► L4 Projections
 snapshots, sha256           anchors, links    NetClaim on      NetworkBeliefSpec   macro | meso | micro |
 owned by §11                footprints,       Span/Point/      (classes, priors,   NARN-parity |
                             lineage events    Party/Right      constraints; §13)   realizations (§13)
                                                                                    each with a receipt
                                                                                    and a computed lane
 Open:       open.fsqlite                         (frr-net)
 ShareAlike: odbl.fsqlite      micro track graph, OSM switch/signal points (frr-net-sa only)
 Private:    private/<scope>.fsqlite              (partner rights, timetables under DUA; empty until OD-11)
```

**Why projections are regenerated and never stored as authority (DESIGN).** A stored graph that is also edited becomes a second source of truth, and its edits cannot be traced to evidence. Mining's Strata made the same choice: projections "regenerable… no [authority]" (mining plan §13, L4). The ledger remains projection authority. Immutable projection shards are cached by input closure, geometry and evidence cut, recipe, lane, realization and output schema. Dirty shards are rebuilt, and dependent neighborhoods, aggregates and global priors are invalidated as registered, because a changed junction, reporting scope or shared prior can invalidate more than the edited tile (mining §13.7's dirty-region update is the precedent). Reuse requires the same input closure and authorized scope. Incremental and warm outputs are compared with the cold rebuild on a split, a changed junction, a changed rights claim and a changed prior; full rebuild equivalence is the decisive test. **HYPOTHESIS (cost).** B1's 13 MB per meso realization is a planning estimate (B1 A-006). The illustrative regeneration workload is about 166 core-seconds for a 100-member batch (GB-NET-2), not a measured time for one member; measured build, sample and I/O costs are recorded on the scheduled allocation (MF-4; ID-44). **Rejected:** a mutable topology database edited by conflation scripts, because every edit would need its own provenance, and the licence firewall could not be checked by deleting a store (PO-NET-1).

### 12.4 What the data show (B1 findings 1–5)

| # | FACT (anchor) | Design consequence |
|---|---|---|
| 1 | **NARN is mixed-resolution.** `NET=S` "Passing sidings over 4000 feet long": US 8,692 arcs (7,238 mi), CA 1,499 (1,207 mi), MX 2 (0.5 mi). `NET=Y` yard tracks: US 39,941 arcs (10,524 mi), CA 39,085 (7,285 mi), MX 2 (2.4 mi). Main lines collapse multiple tracks into one arc with `TRACKS=n`. Median arc length is 0.68 mi for M, 0.10 for Y and 0.17 for O (B1 §0, EV-001) | Sidings and yard tracks are `TrackSlot::Siding` and `TrackSlot::Yard` spans, observed where NARN has them. Main-track count is a claim on a corridor span. E080's "cannot support sidings… as objects" is partly wrong (AN-001) |
| 2 | **FRAARCID is a stable key, but attributes change in place without dates.** Of 97,769 US M/I arcs in the old copy (edit stamp 2023-02-23) against the 2026-10-20 service: 96,070 (98.3%) keep their ID, 99.98% of those with the same node pair. In-place change rates: RROWNER1 8.00%, TRKRGHTS1 8.29%, SUBDIV 15.0%. Status changes keep the ID (1,212 moved to X, R, A, T, Y or O). 487 IDs vanished (1,397 mi); 174 of them are ≥ 90% covered by new arcs; 299 are < 30% covered. 1,252 new IDs (EV-004, EV-005) | Footprint persistence is the first lineage step. Rights changes need valid-time handling (C-B1-01). The 299 poorly covered vanished arcs go to geometric matching or the human queue |
| 3 | **70% of Iowa's degree-2 nodes carry no information.** 537 of 767 have no attribute or boundary differing across them. Split reasons: county 175, TRACKS 28, SUBDIV 25, NET 24, branch 17, division 17, owner 16, yard 9, rights 7 (EV-006) | Degree-2 nodes are not anchors. Their information becomes span-claim boundaries. Iowa: 4,797 arcs → 4,030 links (ratio 0.840, A-NET-1) |
| 4 | **Party identity churns across sources.** Iowa Form 71 railroad codes match the snapped NARN arc's holders 59.6% of the time. Top mismatches are (DME, CPKC) 1,282, (CC, CN) 901, (IANR, CN) 378 and (CEDR, CN) 171. A 9-row alias table (DME, ICE, SOO, CP → CPKC; CC, IC, WC → CN; CNW → UP; BN → BNSF) raises this to 89.5% (EV-009) | Parties are twin-minted. Marks are timed claims, and an alias maps a mark to a party; it never merges parties (C-B1-03). 89.5% is below the 95% target of GATE-NET-PARTY |
| 5 | **OSM US operating tags are partly ETT-sourced.** `maxspeed` 37.1%, `railway:track_class` 26.0%, `railway:ctc` 16.2%; `source:maxspeed=Amtrak ETT 2010-01-18` on 2,752 objects; only 12.6% of US ways carry any `source` tag (EV-011, EV-012) | LIC-9 quarantine (§11.6). Track class, speed and control method are inferred in §13 Fieldbook from public filings and rules, not from OSM |

Further facts used below:
- the NARN Lines service has 34 fields and no date field (B1 W1);
- TRACKS is static except on 3 arcs (EV-016);
- dropped clearance fields (`IM_RT_TYPE`, `DBLSTK`) exist in the 2021 copy only (EV-015);
- the Iowa crossing snap distance has p50 1.5 m and p95 15.1 m, with 97.4% within 30 m (EV-008);
- the Iowa milepost SUBDIV match is 78.8% (EV-010);
- geometry has 7.26 vertices/km, and MILES vs geodesic length differs by 0.27% at p99 (EV-017).

### 12.5 Data model

`Claim`, `EvidenceClass` and `KnowledgeState` are owned by §7–§8 (Gauge), and `ClaimId` is their `frr-core` wire value. `AsOf`, `EvidenceCutId` and `CivilInstant` are owned by §6.3. `SnapshotId`, `SrcId`, `Taint` and `LicenceLane` are owned by §11. `GeoPoint` (with its `HorizontalFrame`), `Height` (with its `VerticalDatumId`) and `Mm` are owned by `frr-core` (§32; r5, was "`HDatum`, `VDatum`", names D9 does not define; `Mm(u64)` is D9 §32.2's nonnegative millimetre length, was the undefined `LengthMm`, r5), with `CivilDate` and `UtcMillis` from §32.4 and `Determinism` from §36.2. `EvidenceColour`, `ClaimValue` and `Provenance` are Gauge's (D2 §8), `RecordStamp` is §6.3's, `Region` is Train Sheet's (§15) and `Jurisdiction` is Rule Book's (§26.3). `InterchangeId` is the shared `frr-core::key` newtype whose commercial meaning §22 owns (D7 §22.3); `BorderCrossingId` is §16.9's `frr-core::service` key, whose geometry this section owns (r5, I3 hand-off).

```rust
// ---------- identity (owned here, CF-01) ----------
pub struct AnchorId(u128);  pub struct LinkId(u128);
pub struct RightId(u128);   pub struct FacilityId(u128);
// PartyId(u128): the legal-party key. §12.5 owns its meaning and minting (twin-minted parties, C-B1-03); the newtype
// lives in `frr-core::key` with the other commercial keys (D7 §22.3), so `plan::schema` can carry
// `ServicePromise.recipient` without a `plan → net` edge. Decides the D9 §35.2 OPEN with its default (r4).
// ClaimId: the single `frr-core` claim id, the content address of the claim body (§8; Part II type index). Roadbed
// imports it (H-013: claims, not entities). Was a Roadbed-local `pub struct ClaimId(Sha256)`, a second definition (r3).
pub enum IdContract { InternalOnly, Published { adr: AdrId, since: TwinVersion } }   // DR-1
pub struct ReleaseId { source: SrcId, snapshot: SnapshotId, published: Option<CivilDate>, data_edit: Option<UtcMillis> }
pub enum NativeKey {
    FraArc(u32), FraNode(u32), DotCrossing([u8; 7]), OsmWay { id: u64, ver: u32 }, OsmNode { id: u64, ver: u32 },
    AttrapiFeature(String), NrwnNid([u8; 16]) /* the NRWN UUID's 16 bytes */, Row(u64),
}
// ATTRAPI keys (from the SRC-MX-001 schema; r2): a node is `AttrapiFeature("nodo:<IDND>")`; a vía férrea
// segment has no native ID, so it is `Row(ordinal)` inside its release, carrying IDVIA only as evidence. Neither is
// assumed stable across releases (OPEN-NET-7); lineage between ATTRAPI vintages is geometric (A2).
pub struct SourceKey { release: ReleaseId, key: NativeKey }

// ---------- carrier ----------
pub enum Level { Macro, Meso, Micro }
pub enum AnchorKind {
    Junction { degree: u8 }, Turnout, Diamond, EndOfTrack, Border(BorderKind), ConcessionLimit, LaneEdge,
    ClosedRepresentative,                          // C-B1-02: the canonical vertex of an anchorless component
    ParallelArcEnd,                                // A1 step 3: an endpoint of parallel source arcs, promoted for the chain walk
}
// Defined here (were undefined; r2):
pub enum BorderKind { UsCa, UsMx, ProvinceState(String) }   // international pair from NARN node BNDRY = international (32 nodes, SRC-NA-002);
                                                             // ProvinceState only where a rule pack needs a sub-national edge
pub enum Side { Left, Right, On }               // lateral side of a PointRef relative to increasing s; On within the match tolerance
pub enum LinkShape {
    Open { from: AnchorId, to: AnchorId },
    Closed { at: AnchorId, orientation: Orientation },   // canonical anchored closed link
}
pub enum Orientation { Canonical, Reversed }    // against the closed-link canonical direction rule (defined r5)
pub enum Measure { Linear { s: Mm }, Circular { s: Mm, period: Mm } }  // circular LR on closed links
pub struct Polyline { vertices: Vec<GeoPoint> }  // ordered vertices of one geometry version; each GeoPoint carries its
                                                 // HorizontalFrame (D9 §32; defined r5)
pub struct Link {
    id: LinkId, contract: IdContract, level: Level, lane: LicenceLane, shape: LinkShape,
    geom: Polyline, length: Mm,                    // Karney geodesic on GRS80, nonnegative mm (was `LengthMm`, "i64 mm"; r5)
    footprints: Vec<Footprint>,                    // every source arc that lands here, with its sub-span
    lineage_root: LinkId, parent: Option<LinkId>, minted: ReleaseId,
}
pub struct SourceMeasureRange { from: Mm, to: Mm }   // along the source arc in its digitized direction (defined r5)
pub struct Footprint { key: SourceKey, source_range: SourceMeasureRange,   // the interval of the source arc that lands here
                       s0: Mm, s1: Mm, reversed: bool, match_q: MatchQuality }
pub enum MatchQuality {                         // how a footprint or point reached its link (A1, A2, A5, A7)
    Exact,                                      // carrier source itself (NARN arc on the link it minted)
    Persistent,                                 // same native key across releases (A2 step 1)
    Geometric { hausdorff_mm: u32, frechet_mm: u32 },   // A2 step 2 or A7 border match, within the registered tolerance
    Snapped { d_mm: u32, second_mm: Option<u32> },      // A5 point snap: nearest and second-candidate distances
    Reviewed { reviewer: AttestationRef },      // human queue disposition
}
pub enum TrackSlot { Corridor, Main(u8), Siding(SidingKey), Yard(TrackKey), Industry(TrackKey) }
pub struct LinkVersionRef { link: LinkId, geometry_version: GeometryVersionId }  // stable identity + pinned coordinate system
pub struct SpanRef  { link: LinkVersionRef, s0: Measure, s1: Measure, track: TrackSlot }  // a versioned physical span (CF-01)
pub struct PointRef { link: LinkVersionRef, s: Measure, track: TrackSlot, side: Option<Side> }
// A realignment keeps the LinkId and mints a new GeometryVersionId. A persisted reference never resolves an old offset
// against new geometry; it moves only through an explicit overlap map (§12.6 A2 step 6). Closed links use a canonical
// direction rule, and spans may cross the circular seam (Measure::Circular).

// What Gauge's versioned network references address (D2 §6.4 `SubjectRef`, §7 `SpatialSupport`; r4, I1 hand-off). D2 keeps
// opaque refs, because `frr-claim` imports no subsystem type (§35.2); each is the content hash of the canonical bytes named here.
//   NetSpanVersionRef     → one `SpanRef` (its `LinkVersionRef` pins the LinkId and GeometryVersionId)
//   SpanSetVersionRef     → one `SpanSet`
//   LayerObjectVersionRef → a `NetObjectVersion` when the home layer is Roadbed; other homes define their own target
pub struct SpanSet { members: Vec<SpanRef>, basis: SpanSetBasis }   // sorted by (LinkId, s0, track); no overlap within a track
pub enum SpanSetBasis { Projection(ContentHash) /* a ProjectionReceipt */, Selector(ContentHash) /* registered selector */, Explicit }
pub struct NetObjectVersion { object: NetObjectId, release: ReleaseId }   // the entity under its minted ID, read at a release
pub enum NetObjectId { Anchor(AnchorId), Facility(FacilityId), Party(PartyId), Right(RightId), Lrs(LrsId) }

// ---------- linear referencing (§12.6 A6; r6b, R6 fresh-eyes #5: `LrsId` and D9 §32's `LrsRouteRef` had no record) ----------
pub struct LrsId(u128);                            // one milepost system per (party, subdivision, epoch); never a key on its own
pub enum MpUnit { StatuteMile, Kilometre }
pub struct Lrs {
    id: LrsId, party: PartyId, subdivision: String, unit: MpUnit, valid: ValidSpan,
    route: Vec<SpanRef>,                           // the ordered, directed spans the posted sequence runs over
    calibration: Option<LrsCalibration>,           // None until BD-0222 fits it; milepost views stay `Estimated` (GATE-NET-LRS)
}
pub struct LrsRouteRef(ContentHash);               // content hash of one `Lrs` (id, route and calibration) at a twin version;
                                                   // what D9 §32's `MilepostQuery.route` names
pub struct LrsCalibration {                        // a fitted claim (A6), never a key
    control: Vec<(LinearReferenceValue, PointRef, ClaimId)>,   // D9 §32 marker value, its snapped point, the source claim
    pieces: Vec<(LinearReferenceValue, LinearReferenceValue, SpanRef)>,   // monotone piecewise-linear map, one span per piece
    equations: Vec<MpEquation>,
    holdout: HoldoutId,                            // T-NET-7's held-out milepost set, frozen before the fit (§11.3)
    report: LrsFitReport,
}
pub struct MpEquation { at: PointRef, back: LinearReferenceValue, ahead: LinearReferenceValue, evidence: ClaimId }
pub struct LrsFitReport {                          // T-NET-7's three numbers, with their denominators
    eligible_arcs: u32, monotone_arcs: u32,        // monotone share
    heldout: u32, unplaced: u32, residual_p90_mm: u64,   // residual; an unplaced held-out post counts above the threshold
    planted_equations: u32, detected_equations: u32,     // equation recall on planted equations
}

// ---------- time: four clocks (spine §7.2), amended per C-B1-01 ----------
// ValidWindow and its endpoint TimeBound are Gauge's shared types (D2 §6.3, §8.6). r6, R6 review B item 2: was a local
// `Bound` over `CivilDate` with one basis for both ends, which could not store a 10:00 end, a witnessed `Unbounded` end
// or an instrument start with an observed end, and whose name collided with Gauge's `Bound<Q>`.
pub enum ValidBasis {                             // §6.3 owns the constructors (C-B1-01); these are the network cases
    Instrument(InstrumentRef),                     // an operative, applicable instrument that names the event and its date:
                                                   // STB/CTA decision effective date, AB consummation notice, concession title
    LagBounded { old: ObsWitness, new: ObsWitness, lag: LagBoundId },   // both windows dated, one persistent transition,
                                                   // and an enclosing (not statistical) lag limit
    AssertedCurrent { new: ObsWitness },           // a dated new-state witness proves onset by its window end; NotAfter only
    Unknown,                                       // metadata-only observations: the bound stays Open
}
pub struct ObsWitness {                            // a dated, relevant observation window for one state
    window: Interval, claim: ClaimId,
    contract: SourceContractRef,                   // the source contract that establishes this row's observation witness
}
pub struct ValidSpan { window: ValidWindow, start_basis: ValidBasis, end_basis: ValidBasis }   // one basis per endpoint (r6)
pub struct FirstKnown {                            // the publication bracket lives here, and only here
    last_without: Option<ReleaseId>, first_with: ReleaseId,
    retrieved_at: UtcMillis,                       // custody metadata (= §11 Snapshot.retrieved_at); not the record stamp
    reconstructed: bool,                           // true for backfilled archives (OPEN-NET-1); needs availability evidence (§11.4)
}
// Catalog, publication, edit and retrieval stamps are stored as separate provenance. The Gauge admission stamp (`recorded`)
// is the claim's first-known record time; the release bracket and retrieval metadata are kept apart from it.
pub struct NetTime { valid: ValidSpan, first_known: FirstKnown, published: Option<CivilDate>, recorded: RecordStamp }
    // RecordStamp: D2 §6.3's durable admission stamp (r5; was the undefined `RecordSeq`)
pub enum ChangeKind { OwnerChange, RightsChange, StatusChange, NewArc }   // defined r5
pub struct LagBound {                              // a reporting-lag characterization per (source, change kind)
    id: LagBoundId, source: SrcId, change: ChangeKind,
    pairs: u32,                                    // instrument-dated changes paired with their first report
    bound_days: u32, assurance: LagAssurance,      // justified enclosing bound, or a separately labelled statistical estimate
    study: ClaimId,                                // the claim recording the pairing study and its sample
}
pub enum LagAssurance {
    Enclosing { justification: ClaimId },          // a justified enclosing limit; the only kind LagBounded may cite
    StatisticalEstimate { quantile_milli: u16, n: u32, censored: u32 },   // e.g. the 0.95 quantile of observed lag,
                                                   // TARGET n >= 30; carries coverage and tail uncertainty; never encloses
}

// ---------- claims (body owned by §7–8 Gauge; network fields here) ----------
pub enum Subject { Span(SpanRef), Point(PointRef), Anchor(AnchorId), Facility(FacilityId), Party(PartyId),
                   Right(RightId), Lrs(LrsId), Aggregate(AggSupport) }
pub enum AggSupport { CountyPartyMonth { fips: u32, party: PartyId, month: YearMonth },
                      CarrierYear { party: PartyId, year: u16 }, StatePartyYear { state: u8, party: PartyId, year: u16 },
                      BeaRegionPair(u16, u16), Subdivision(LrsId) }
pub struct YearMonth { year: u16, month: u8 }      // a reporting month, 1..=12 (defined r5)
pub struct NetClaim {
    id: ClaimId, subject: Subject, attr: AttrKey, value: ClaimValue, support: Support, additivity: Additivity,
    evidence: EvidenceClass,                       // owned by §7
    color: EvidenceColour, state: KnowledgeState,  // COMPUTED (§8); never written by a recipe (r5; was the undefined `Color`)
    taint: Taint,                                  // COMPUTED from the read-set (LIC-3)
    admissibility: Admissibility,                  // §11.3: Admitted(lane) | Quarantined(reason) | ... (r5; was the undefined `Admission`)
    time: NetTime, provenance: Provenance,         // Source(SourceKey) | Recipe(RecipeRef) | Attested(AttestationRef)
    supersedes: Option<ClaimId>,
}

// ---------- rights graph ----------
pub struct Timed<T> { value: T, time: NetTime }    // a dated value with its four clocks (defined r5)
pub struct ReportingMark(String);                 // a mark as filed in its source namespace and vintage (defined r5)
pub struct Party {
    id: PartyId, country: Jurisdiction,            // §26.3 US | CA | MX (r5; was the undefined `Country`, as D5 §15 did)
    names: Vec<Timed<String>>, marks: Vec<Timed<ReportingMark>>,
    relations: Vec<Timed<PartyRelation>>,          // never identity
    legal_entity: Option<LegalEntityRef>,          // corporate registry or STB docket reference
}
pub enum PartyRelation { ParentOf(PartyId), SubsidiaryOf(PartyId), SuccessorOf(PartyId), AffiliateOf(PartyId) }
pub struct MarkAlias { mark: ReportingMark, party: PartyId, time: NetTime, evidence: ClaimId }
    // evidence names the legal party in the source namespace and vintage (e.g. DME -> CPKC from its valid date).
    // A dated mark-to-legal-party assertion; corporate or brand rollups are PartyRelation/GroupRollup, never aliases.
pub struct GroupRollup { group: PartyId, members: Vec<Timed<PartyId>>, evidence: ClaimId }   // grouping only; no succession
pub enum Role { Own, Maintain, Dispatch, Operate }
pub enum RoleSet { Known(BTreeSet<Role>), AnyOf(BTreeSet<Role>) }
    // NARN RROWNER => AnyOf{Own, Maintain, Dispatch}: the data dictionary names dispatching (operational control),
    // maintenance and ownership (B1:733). A located Operate needs its own evidence on the span and vintage (§12.7).
pub enum TrScope { Overhead, Local, Unspecified }
pub enum RightKind {                               // E070: seven forms, plus assignment and Canadian/contract switching
    Fee, Easement, StructureOnOthersLand, Lease,
    TrackageRights { scope: TrScope },             // the holder's own trains and crew run on the grantor's track.
                                                   // Mexico: derecho de paso (LRSF art. 2 fr. III; art. 36)
    Haulage,                                       // the grantor's locomotives and crew move the holder's cars.
                                                   // Mexico: derecho de arrastre (LRSF art. 2 fr. II; art. 35)
    Concession, Assignment,                        // Mexico (E071)
    Interswitching,                                // Canada, CTA regime (R5 §10); regulated vs long-haul in §26
    ReciprocalSwitching,                           // contract, historical instrument or operative order; §26 owns applicability
    Role(RoleSet),                                 // a role with no stated legal form
}
pub struct Right {
    id: RightId, holder: PartyId, grantor: Option<PartyId>, kind: RightKind, scope: Vec<SpanRef>,
    time: NetTime, instrument: Option<InstrumentRef>,   // STB FD/AB docket, CTA decision, concession title
    restrictions: Vec<Restriction>,                // traffic class, direction, local service, endpoint relation, interchange-only
}
pub enum Restriction {                             // a limit an instrument places on a right (defined r5). §15's kernel
                                                   // `UnitRestriction` is a different type (I3 renamed it, r5; R4 fresh-eyes #10)
    TrafficClass { allowed: Vec<String> },         // named commodity or service classes, verbatim from the instrument
    Direction { with_increasing_s: bool },
    LocalServiceOnly { industries: BTreeSet<FacilityId> },   // serve the named industries only; no overhead movement
    EndpointRelation { basis: EndpointBasis, origin: PointRef, destination: PointRef },   // LRSF art. 36 origin and
                                                   // destination, or an instrument's named relation (r6, R6 review B item 4)
    InterchangeOnly { at: Vec<InterchangeId> },
}
pub enum EndpointBasis { OperatingLeg, Shipment }   // which endpoints the applicable instrument or order names (r6)
pub struct Interchange {                           // an interchange point: two or more parties exchange cars here
    id: InterchangeId,                             // the shared frr-core::key (D7 §22.3), one key per point (r5; was FacilityId)
    facility: FacilityId,                          // the Roadbed facility (FacilityKind::Interchange) that evidences it
    at: PointRef, parties: BTreeSet<PartyId>,
    kind: InterchangeKind,
    crossing: Option<BorderCrossingId>,            // an interchange located at a border crossing names it (§16.9; r5)
    basis: ClaimId,                                // Derived from the rights topology unless an instrument names it
    status: HandoffStatus,                         // a crossing with no connecting path (a diamond) is never a candidate
    ca_interchange: Option<ClaimId>,               // Canada: the dated CTA s.111 witness (§12.7); None = predicate missing
}
pub enum InterchangeKind { Junction, InterchangeYard, InterswitchingZone }
    // r5: `BorderCrossing` removed. A border crossing is its own facility (below), and a through-carrier crossing with no
    // custody transfer is not an interchange (D5 §16.9, BD-0192; R4 fresh-eyes #2, Flow D #14; D1 glossary follows D7 §22.3).
pub struct BorderCrossing {                        // a dated crossing facility at a border anchor (r5; §16.9 owns its key)
    id: BorderCrossingId, facility: FacilityId,
    anchor: AnchorId,                              // an AnchorKind::Border(BorderKind) anchor of the pinned release
    jurisdictions: (Jurisdiction, Jurisdiction), valid: ValidSpan, evidence: Vec<ClaimId>,
}
pub enum HandoffStatus {                           // EVIDENCE state of an interchange point (defined here; r3). Not the
                                                   // operational handoff (§16.9's offer, delivery and custody machine) and not
                                                   // a commercial commitment (§22; r5, was the retired "§22 `CommitmentState`")
    Candidate { adjacency: ClaimId },              // physical adjacency only
    Confirmed { parties: BTreeSet<PartyId>, custody_change: ClaimId, scope: Vec<SpanRef>, valid: ValidSpan,
                evidence: Vec<ClaimId> },          // parties, custody change, applicable scope, date and evidence
}
pub enum FacilityKind { Yard, IntermodalTerminal, Transload, Industry, Port, Station, Bridge, Tunnel, GradeCrossing,
                        Interchange, BorderCrossing /* r5 */, Shop, Fueling, MilepostMarker }

// ---------- lineage ----------
pub enum LineageKind {
    Persist, Reclassify { from_net: NetClass, to_net: NetClass },   // abandonment is a Reclassify, never a deletion
    Split { children: Vec<LinkId> }, Merge { parents: Vec<LinkId> }, Realign { hausdorff_mm: u32 },   // nonnegative (r5; was i64)
    Rekey { old: SourceKey, new: SourceKey },      // renumbering with geometric persistence
    NewJunction { at: AnchorId },                  // a physical event, reported separately (T-NET-1, was B1 T-001)
    Retire, Revive,
}
pub enum NetClass {                                // NARN Lines `NET` (defined here; r3). Codes verbatim from the NARN
                                                   // data dictionary (B1 EV-001); `Main` per R5 §1
    Main /* M */, PassingSiding /* S: "over 4000 feet long" (21 of 94 Iowa chains are shorter, AN-001) */, Yard /* Y */,
    MinorIndustrialLead /* O */, MajorIndustrialLead /* I */, OutOfService /* X */, Abandoned /* A */,
    AbandonedRemoved /* R */, Trail /* T */,
    Unconfirmed(String),                          // a code outside the pinned dictionary, e.g. `F` (3,032 mi, R5 §1; meaning unconfirmed)
}
pub struct LineageEvent { link: LinkId, kind: LineageKind, release: ReleaseId, time: NetTime, evidence: LineageEvidence }
pub enum LineageEvidence { Auto { coverage_milli: u16, hausdorff_mm: u32 }, Attested { who: AttestationRef, session_lane: LicenceLane } }   // r5

// ---------- hidden attributes (semantics here; inference in §13) ----------
pub enum Identifiability { Direct, Contracting { kappa_milli: u16, holdout: HoldoutId }, NonIdentifiable { kappa_milli: u16 } }
pub enum AttrState<T> {
    Observed { claims: Vec<ClaimId>, fused: T }, Conflicted { claims: Vec<ClaimId>, tolerance: Tol<T> },
    Constrained { constraints: Vec<ConstraintId> }, Latent { spec: SpecHash, class: IdClass, constraints: Vec<ConstraintId> },
    NotObservable { reason: String }, NotApplicable,
}
pub struct Tol<T> { abs: T, rel_ppm: u32 }        // conflict tolerance per attribute (defined r5)

// ---------- projections ----------
pub enum ViewMode { Record, NarnParity(ReleaseId), Realization { spec: SpecHash, r: u32 } }
// AsOf is imported from Gauge (§6.3). It binds knowledge and delivery (record anchor, principal, delivery cursor),
// independently of valid time. Roadbed no longer defines its own AsOf (was `enum AsOf { Known(Timestamp),
// Valid { t: Date, known: Timestamp }, Release(ReleaseId) }`; r2), because a timestamp and lane cannot
// tell a twin-record replay, a reconstructed hindcast and an actor replay apart.
pub enum NetSelection { AsKnown, ValidAt { t: CivilInstant }, SourceRelease(ReleaseId) }   // the subject's valid-time
                                               // predicate; CivilInstant: §6.3's civil date-time in a named zone, a
                                               // `frr-core` wire type (was "the §6/§32 civil valid-time instant")
pub struct ProjectionRequest { level: Level, mode: ViewMode, as_of: AsOf, selection: NetSelection,
                               region: Region, attrs: AttrSet, lane_ceiling: LicenceLane, det: Determinism }
    // Region: Train Sheet's (§15); Determinism: D9 §36.2's D0–D4 class (r5; was the undefined `DetClass`)
pub struct AttrSet(BTreeSet<AttrKey>);
pub struct TwinVersion { seq: u64, root: ContentHash }   // a committed Roadbed ledger version (defined r5)
pub struct ProjectionReceipt {
    request: Sha256, twin_version: TwinVersion, snapshots: Vec<SnapshotId>, recipes: Vec<RecipeRef>,
    evidence_cut: EvidenceCutId,                   // §6.3; the cut resolved before any input or cache read
    admitted_inputs: InputManifestRef,             // exact (AdmissionId, InterpretationId) pairs and release-set members read
    // EvidenceCutId and CivilInstant: the §6.3 foundation wire types, shared through `frr-core` (§35.2). EvidenceCutId is
    // the content address of §6.3's `ResolvedCut`. InputManifestRef: content hash of the exact consumed-input manifest
    // (Waybill §11.3), owned here. (Was: "§6.3 … names no id type … the §6.3 owner should register it"; "CivilInstant:
    // until §6/§32 register it". §6.3 now defines both: R2 carry-over CO-7.)
    attestations: Vec<AttestationRef>, merkle_root: Sha256, taint: Taint, color_floor: EvidenceColour,
    staleness: Staleness, counts: Counts, coverage: CarrierCoverage, conservation: ConservationReport, det: Determinism,
    linkage: Vec<LinkageDenominators>,             // R001; crossing and yard denominators reported separately
    topology_lineage: TopologyLineage,             // whether the topology inherits real adjacency, recorded apart
                                                   // from whether its hidden state is synthetic
    coherence: CoherenceReceiptRef,                // the NARN release set's Coherent | StructuralOnly | Mixed verdict (§11.4; r5)
}
pub enum TopologyLineage { RealAdjacency { snapshots: Vec<SnapshotId> }, Generated { grammar: ContentHash } }   // r5
pub struct Staleness { oldest_input: CivilDate, stale_sources: Vec<(SrcId, u32 /* days past SLO */)> }   // r5
pub struct Counts { anchors: u64, links: u64, claims: u64, refused: u64 }    // r5
pub struct ConservationReport { source_mm: u64, projected_mm: u64, unexplained_mm: u64, within_tolerance: bool }   // length
                                                   // through contraction, from the same union rule as CarrierCoverage (r5)
pub struct CarrierCoverage {                       // computed from the projected carrier, not from raw rows
    source_arc_mm: u64, covered_mm: u64,           // covered_mm = length of the per-source-arc interval UNION, never a sum
    uncovered: Vec<(SourceKey, SourceMeasureRange)>,   // gaps per source arc
    overlaps: Vec<(SourceKey, SourceMeasureRange, u8)>, // duplicate multiplicity > 1 and ambiguous overlaps
    by_parent: BTreeMap<SrcId, (u64, u64)>,        // covered vs source length per parent source where two datasets overlap
    routed_mm: u64,                                // unique routed geometry in the projection, measured separately (r5: u64, was i64)
    closed_components: u32, self_loops: u32, parallel_pairs: u32,
}
pub struct LinkageDenominators {                   // R001 (ID-48): point linkage, per source × vintage × country × state × region
    object: LinkedObject,                          // Crossing | Milepost | Bridge | Yard (A5; Milepost and Bridge r2)
    enumerated: u32, eligible: u32, uniquely_linked: u32, ambiguous: u32, unmatched: u32,
    excluded: Vec<(ExclusionReason, u32)>,
    precision: Option<PrecisionAudit>,             // a separately labelled, independently drawn audit sample
}
pub enum LinkedObject { Crossing, Milepost, Bridge, Yard }
pub enum ExclusionReason {                         // why an enumerated object is not in the eligible denominator
    NoGeometry, OutOfScopeTrack,                   // e.g. a crossing on a NET class outside the requested level
    Closed,                                        // a crossing or yard reported closed or removed in the source release
    OutsideRegion, DuplicateSourceRow, Sentinel,   // Sentinel: a geometry-defining field unusable under §11.4 step 4
}
pub struct PrecisionAudit {                        // an independently drawn audit of linked objects (T-NET-2)
    manifest: HoldoutId,                           // frame, seed and draw rule committed before linkage (§11.3 HoldoutManifest);
                                                   // the sample is then drawn from the issued links (§12.6 A5)
    reference: SrcId,                              // the state cross-check layer or desk adjudication used as truth
    drawn: u32, correct: u32, wrong_link: u32, wrong_track: u32, unresolved: u32,
}
pub struct Ledger { claims: BTreeMap<ClaimId, NetClaim>, lineage: Vec<LineageEvent>, version: TwinVersion }   // BD-0036 (r5)
pub struct Graph { level: Level, anchors: Vec<AnchorId>, edges: Vec<(LinkId, AnchorId, AnchorId)>, spans: Vec<SpanRef> }   // r5
pub trait Projector { fn project(&self, ledger: &Ledger, req: &ProjectionRequest) -> Result<(Graph, ProjectionReceipt), Refusal>; }

// ---------- capital overlays (r6b, R6 fresh-eyes #4: D5 §15.11's `InfraSpecRef` had no producer) ----------
pub struct InfraSpecRef(ContentHash);              // content hash of one InfraSpec's canonical bytes
pub struct InfraSpec {                             // a dated overlay of proposed objects on one pinned projection
    base: ContentHash,                             // the pinned ProjectionReceipt it overlays, never a live head
    project: CapitalProjectRef,                    // D7 §25's project record that proposes it
    spans: Vec<ProposedSpan>, units: Vec<ProposedUnit>, rights: Vec<ProposedRight>,
    in_service: CivilDate,                         // proposed objects are traversable only from this date
}
pub struct ProposalKey(u32);                       // stable logical key inside one spec; D5 §15.11 mints world IDs from it
pub enum ProposedEnd { Existing(PointRef), Proposed(ProposalKey) }
pub struct ProposedSpan { key: ProposalKey, from: ProposedEnd, to: ProposedEnd, length: Mm, track: TrackSlot,
                          design: ContentHash /* grade, curvature, speed, clearance and weight limits, as §16's families read them */ }
pub enum UnitKind { Turnout, Crossover, Signal, Bridge, YardTrack }   // D7 §25's `WorkScope::New` kind maps onto it
pub struct ProposedUnit { key: ProposalKey, kind: UnitKind, at: ProposedEnd }
pub struct ProposedRight { holder: PartyId, grantor: Option<PartyId>, kind: RightKind,
                           proposed: Vec<ProposalKey>, existing: Vec<SpanRef>, restrictions: Vec<Restriction> }
pub struct OverlaidProjection { graph: Graph, base: ContentHash, overlay: InfraSpecRef }   // what D5 §16.6 reads
pub trait Overlay { fn apply(&self, base: &(Graph, ProjectionReceipt), spec: &InfraSpec) -> Result<OverlaidProjection, Refusal>; }
```

**Rules attached to the types (DESIGN).**
- A `ProjectionRequest` whose computed taint exceeds `lane_ceiling` is refused through §31's authority/wall family (ID-42; was "RC-1xx `LaneCeiling`"). It is never silently widened.
- **Evidence cut through Roadbed (DESIGN; r2).** Claims, projections, lineage and rights queries resolve the same §6.3/§11 evidence cut before reading inputs or a cached result. `SourceRelease` selects content and still requires authorization for that release and its scope. The authenticated principal must be authorized for the requested cut and for every returned reference.
- Cache lookup uses the authorized, resolved input binding, including delivery and admission identity. Current access is rechecked on every retrieval, including warm hits, pinned replays and continuation pages. The storage layer may deduplicate identical content after authorization; deduplication grants no access. LIC-3 applies to the producer's full capability read-set: an authorized query slice is never a basis for reducing taint (§37.3's "actual read set" means LIC-3's could-read set). PO-SRC-10's M1 continuation tests this through Roadbed and Cab (§11.4 step 6).
- `Realized<T>` values (§13) have no `From` into `NetClaim`. They are filtered out of `ViewMode::Record` (PO-NET-5).
- **Capital overlays (r6b, R6 fresh-eyes #4).** An `InfraSpec` is a proposal, not evidence. It never writes the ledger, mints no ledger `LinkId` and never appears in `ViewMode::Record`. `Overlay::apply` refuses unless `base` is the receipt of the graph it is given, every `Existing` end resolves on that graph and every `Proposed` end names a key in the spec. It mints overlay-local link IDs from `ProposalKey`, so one spec on one base always gives the same bytes. Consumers: D5 §16.6's path oracle over a capital overlay, which D7 §25.5 step 3 runs with and without each candidate set's overlay; D5 §15.11's `Construct` (its `in_service: Tick` is this date on the world clock); and D5 §15.18's interface row. BD-0199 names the overlay and the oracle run.
- Open-lane schemas have no field typed to hold a ShareAlike or Private ID (LIC-2).
- The ledger lint checks each endpoint of `valid.window` against its own basis (PO-NET-7; r6, per endpoint). An operative applicable `Instrument` supplies `TimeBound::Exact` for an established instant, the calendar-resolved `Between` of a date-only instrument (D2 §6.3), or `Unbounded` with its in-scope witness. A release-diff `Between` needs `ValidBasis::LagBounded` with two dated witnesses and a `LagBound` whose assurance is `Enclosing`; a `StatisticalEstimate` lag supplies no enclosing endpoint. `AssertedCurrent` gives `NotAfter` only, and `Unknown` gives `Open`. (Was: the rule applied to `valid.from` alone and rejected the date-only instrument interval that Gauge constructs.)
- Lengths are D9 §32.2's nonnegative `Mm(u64)` (raw `*_mm` receipt fields are nonnegative integers too); a signed offset or difference is a separate type, computed in checked arithmetic (r5; was "`i64` mm", which contradicted D9 §32.2). Money never appears in Roadbed. Statute miles and kilometres are distinct types (B1 §9.6). Mixing an unregistered datum is refused (RC-106, was B1 FRR-REF-106).

### 12.6 Algorithms

**A1. Carrier build (stage S1; deterministic, D0).**
1. Load all NET classes from the exact line and node admissions named by the NARN release-set manifest (§11.4 step 6), build the node–arc graph on FRA node IDs, and copy the manifest's coherence verdict into the `ProjectionReceipt` (r5; was "one NARN release from its snapshot").
   This is the **coverage graph**. A `StructuralOnly` bootstrap certifies coverage of its captured source intervals only (§11.4 "M0 exact pin"). A routing projection is derived after resolving dated physical state and connections between incident track ends (Lifecycle and Dated traversal, A3). Preserve the coverage graph, source statuses, raw incidence and the provenance of every unresolved connection, even when an interval is unavailable to routing (r2).
2. Anchors are:
   - nodes of degree ≠ 2;
   - international `BNDRY` nodes (32 of 250,204, B1 EV-006);
   - ATTRAPI concession limits;
   - lane edges.
3. **Normalize, then walk (r2).** Normalize the undirected multigraph before contraction. Promote the endpoints of parallel source arcs to anchors (`AnchorKind::ParallelArcEnd`) for the chain walk, and emit a source self-loop as its own closed link. Then walk maximal anchor-to-anchor chains and apply step 4 to the remaining anchorless components.
   - **Birth key and mint.** Allocate in canonical birth-key order. The birth key includes the lane and private scope where applicable, the mint release, the canonical endpoints and the ordered list of source keys with their canonical source-measure intervals. It is stored beside the minted ID. `LinkId = blake3("frr.link.v2" ‖ birth key)[..16]`. Distinct birth keys must resolve to distinct IDs: a digest collision is a typed integrity failure unless a deterministic, recorded disambiguation succeeds. Later projections and geometry changes reuse the recorded ID; an ID is minted once and never recomputed.
   - **Why.** B1 §9.4's `blake3("frr.link.v1" ‖ lane ‖ min SourceKey ‖ mint ReleaseId)[..16]` collides before hashing when one source arc is cut at an internal anchor: both links born in the same release share that minimum key. It is kept as the provenance of the original mint proposal (was the operative rule in r1).
4. **Anchorless components (C-B1-02).** For every connected component with no anchor:
   - The **canonical representative** is the vertex with the smallest native node key, minted as `AnchorKind::ClosedRepresentative`.
   - **Orientation:** compare the two canonical oriented walks starting at the representative. Use lexicographic source half-edge order and, for a self-loop whose half-edges share a source key, the lexicographically smaller quantized coordinate sequence. Geometric payload and oriented measures use the same chosen direction (was "`s` increases toward the incident arc with the smaller `SourceKey`", which cannot orient a single-key self-loop; r2).
   - **Measure:** `Measure::Circular` with period = component length.
   - **Self-loops** (an arc whose two end nodes are the same) become `Closed` links at their node.
   - **Parallel arcs** (two arcs on one node pair) remain two links, ordered by `SourceKey`. They are never merged. Step 3's normalization runs first, so the closed-cycle rule cannot contract two parallel arcs with degree-two endpoints into one link.

   The rule depends only on keys, so reversing a source arc's digitizing direction or permuting ingest order cannot change it (PO-NET-12).
5. **Census before the schema freeze:** count anchorless components, self-loops and parallel pairs per country and per NET class, and record them in the receipt. The NARN frequency of such components is unverified (C-B1-02). The census is a GATE-NET-CARRIER deliverable.
6. **Lengths.** Compute the Karney geodesic on GRS80 in mm. Keep NARN `MILES` as a source claim. The receipt fails if the two differ by more than 0.5% on more than 1% of arcs. The FACT baseline is p99 0.27% (EV-017).
7. **Coverage.** For every in-scope source arc, compute the union of the projected carrier's source-measure intervals and their duplicate multiplicity. Report gaps, ambiguous overlaps and covered source length by country and NET class, independently of NARN parity (PO-NET-13). A summed-length equality is not enough: a duplicate footprint could offset a gap elsewhere, so an uncovered interval can never be compensated by another arc's duplicate. Where two source datasets cover the same geometry, account for each parent source separately, and measure unique routed geometry in the projection separately.

**A2. Lineage per release (stage S2).** Releases are detected by weekly polling of `editingInfo.dataLastEditDate` (B1 §9.5); §11 fetches them. The pipeline runs in order:
1. **Candidate components (r4).** Index the new release's geometry. Collect old-to-new and new-to-old candidates with oriented interval overlaps, endpoints and incident connectivity. FRAARCID and node-pair agreement is evidence on an edge of this correspondence graph, not a decision by itself. Resolve each connected component once, before transferring any claim, so the result never depends on input order.
2. **One-to-one.** Preserve identity (`Persist`) when the uniquely compatible footprint persists. A changed geometry payload on the same evidenced entity mints a new `GeometryVersionId` in its `LinkVersionRef` and records `Realign`; a NET change records `Reclassify` independently. Auto-`Rekey` a vanished key only when both sides have ≥ 90% coverage within the existing 20 m tolerance, join at compatible endpoints, and have no competing compatible interval assignment. (Was a one-sided "≥ 90% covered by exactly one new ID" test and a same-key `Persist` that could reuse offsets on changed geometry.)
3. **Partition.** Accept `Split` or `Merge` only where oriented assignments uniquely partition the claimed support with no conflicting interval consumption (20 m coverage plus Hausdorff distance). Report uncovered intervals and resurvey residuals explicitly. Order candidate diagnostics by (distance_mm, LinkId), so ties never depend on hash order. Competing compatible assignments stay unresolved for review.
4. **Retire** when coverage is < 30% and no candidate is found. Retirement of a footprint is a lineage disposition; dated traversal still reads the physical and legal status claims dated under A3.
5. **Human queue** for the remaining components → `Attested` lineage where warranted. Keep the old span support and alternatives until resolved. Attestation sessions run in an Open-only viewer (LIC-5).
6. **Span transfer.** The old claim and its versioned support (`LinkVersionRef`) are kept. Successor mappings are derived with source and target intervals, direction, residual and confidence, and unresolved alternatives are preserved. Extensive values are repartitioned only under an admitted measure or allocation rule, with quantity-specific conservation units: exact repartition is conserved to 1 mm (PO-NET-4), while a resurvey length change is a geometry revision, not a conservation failure. CRN keys use `(lineage_root, measure bucket)` on a canonical predecessor coordinate, or an equivalent stable entity key, on uniquely mapped support, not `LinkId`, so draws on unaffected spans stay paired; partial pairing elsewhere is reported (PO-NET-11, B1 §9.2). Section Gang's span mappings (§18) and Train Sheet's resource mappings (§15) bind to the same geometry-version reference.

How the assignment's lineage terms map onto the design:

| Term | Representation |
|---|---|
| Split | `Split{children}` with span remapping |
| Merge | `Merge{parents}` |
| Renumber | `Rekey` under step 2's reciprocal test, or `Persist` with a geometric check when KILL-NET-2 fires (Jaccard < 0.90) |
| Abandon | `Reclassify` to NET A, R or T, plus lifecycle claims dated from the AB docket. Never a deletion: 1,212 status moves kept their IDs (EV-005) |
| Role change | A new or superseding `Right` or `MarkAlias` claim, never a link event. Owner and rights changes are in place on 8.0% and 8.3% of arcs (EV-004) |

**A3. Valid-time derivation (C-B1-01; §6.3 owns the constructors).** A change is first seen in release k+1 and was absent in release k. Let a and b be the beginning and end of the dated, relevant old-state and new-state observation windows. Catalog, publication, edit and retrieval stamps are stored as separate provenance, and none of them is an observation date by default: a snapshot downloaded today can contain a stale row, an anticipated change or a corrected historical report. A source contract must establish a row's observation witness before an upstream date can enter this calculation. NARN has no date field (W1), and catalog dates differ from vintages (AN-007), so NARN rows alone are metadata-only.

```text
if an operative applicable instrument dates onset      ⇒ start = Gauge's resolved instrument bound; start_basis = Instrument
elif both observations witness one persistent transition
     and a supported enclosing lag limit L applies      ⇒ start = Between(a − L, b); start_basis = LagBounded
elif the dated new-state observation proves onset by b  ⇒ start = NotAfter(b);       start_basis = AssertedCurrent
else                                                    ⇒ start = Open;              start_basis = Unknown
first_known = { last_without: k, first_with: k+1, retrieved_at }   (always recorded, separately from the Gauge admission stamp)
```

- **C-B1-01 counterexample.** The true date is January 1, an extract in March still shows the old holder, and an extract in September first shows the new holder. The old rule `Between(Mar, Sep)` excludes the true date: March–September brackets the *reporting* change, not the change. A dated September witness supports `NotAfter(Sep)`, which contains it. Once admitted, an applicable January instrument supplies its own precision under D2 §6.3 (`Exact` for a stated instant, the resolved civil-day `Between` for a date-only instrument; r6, was "supports `Exact(Jan 1)`"). With an enclosing limit L ≥ 2 months and dated witnesses at both ends, `Between(≤ Jan 1, Sep)` also contains it. With only extract metadata, the onset stays `Open`.
- **Why NotAfter needs a dated witness.** A release that reports the new holder asserts that the change has happened by its *observation* date, which a source contract must establish. **Why the old lower bound is not sound:** a release that still shows the old holder may simply be stale.
- **Lag study (DESIGN).** Pair applicable instrument-dated changes (STB FD control and trackage-rights decisions, AB consummation notices) with the first release that reports each change. Include unreported and right-censored changes, and preserve the observed regime. Record the study as a claim. A fitted quantile is a `LagAssurance::StatisticalEstimate` that carries statistical coverage and tail uncertainty: a 95th-percentile lag allows a tail beyond the fitted value, so it cannot enter the enclosing-bound constructor. Repeated or reversible changes need event-specific witnesses. Until an enclosing limit is justified, every rights-change `start` bound with a dated witness is `NotAfter`, and without one it is `Open`.
- **Historical cut.** On the historical record cut, neither later evidence nor a corrected claim can appear early: replay before and after an instrument's admission gives the then-open bound and the later instrument-supported bound respectively (PO-NET-7; r6, was "the later exact date").
- **End endpoint (r6; was "The same logic applies to `valid.to`").** Resolve `end` and `end_basis` independently under the same constructor rules. BD-0041 round-trips the §12.7 10:00 handoff through ledger storage, and adds a start established by an instrument with an end bounded by a dated observation. Each endpoint keeps its own precision and witness on replay.
- **Lifecycle** (B1 §9.5). Proposed, Authorized, UnderConstruction, InService, OutOfService (X), AbandonmentAuthorized, Abandoned (A), Railbanked, Removed (R) and Trail (T) are evidenced states on two separate axes: physical use and legal lifecycle. Restoration and unresolved branches are permitted, and authorization, exercise, discontinuance and abandonment keep their own claims, because future rights and investment studies need those distinctions. NARN supplies undated status observations; a docket supplies dates only for the acts it actually establishes. The two are combined, never overwritten.
- **Dated traversal (DESIGN; r2).** On the requested cut, partition span and connection support into traversable, unavailable and unresolved. A shared node preserves incidence only. A diamond may carry straight-through continuations on each track without a connecting turn. A civil date inside an uncertain lifecycle transition yields unresolved traversal where the alternatives disagree. An undated source assertion can support its observed snapshot view while leaving historical validity open.
- Preserve present but unavailable track and historical alignments for inspection. Admit unresolved edges or turns only under named, labelled scenario assumptions. Macro contraction, rerouting and capacity-resource compilation consume the same dated traversal view and preserve its receipt. Rights evaluation in §12.7 follows the physical checks.
- **Why.** B1's replay found more than a thousand formerly M/I arcs that keep their IDs after moving to other NET classes (1,212 status moves, EV-005). If traversal inherited the coverage graph's adjacency, every coverage and lineage test could pass while the simulator still used a removed shortcut; dropping such spans from the carrier would instead erase evidence that historical replay and reactivation studies need. PO-NET-13's dated-traversal extension (r2) tests both sides.

**A4. Party resolution (stage S3).**
1. Mint parties from the FRA owner-code list (the railroad, parent and holding-company code fields of SRC-US-028, App. J; r5) and from STB FD control decisions. The Railinc mark registry is excluded (E093, T-NET-8, was B1 T-008).
2. Marks are `Timed` claims.
3. Resolve each mark in its source namespace and observation vintage to an evidenced legal party (`MarkAlias`, EV-009 table). Group and brand rollups are preserved separately (`GroupRollup`). The 59.6% → 89.5% gain of EV-009 measures alias-based *agreement*, which is useful for grouping; it proves neither succession nor the transfer of an individual right. A successor takes a previous holder's right only with evidence of that transfer and its effective scope.
4. Parent, subsidiary and successor relations are typed edges. **Affiliated legal entities are never merged.** A parent and a subsidiary in one corporate group with different roles stay two parties (C-B1-03, PO-NET-15).
5. Consistency is GATE-NET-PARTY's crossing-to-span mark agreement, EV-009's statistic re-run per state in IA, NC, WA and IL (T-NET-8, was B1 T-008). The 20 held-out mergers are its potency check and must resolve. Group-rollup agreement and independently labelled legal-party and role accuracy are reported as separate denominators (r6, R6 review B item 7; was "measured on held-out mergers", which named the potency check as the estimand).

**A5. Point conflation (stage S4).** Crossings, mileposts, bridges and yards are snapped to (link, s, track):
- Candidates are deterministic, ordered by (distance_mm, LinkId).
- Ambiguity is recorded as `Conflicted`, never broken by guesswork.
- **Numbers frozen before M1 (DESIGN defaults; r2).** §40.1 forbids changing a denominator after results are seen, so these are fixed now and change only by a recorded owner decision before the T-NET-2 manifest is committed. The ratification record is that manifest itself (BD-0027, GATE-SRC-HOLDOUT): it hashes these values with the sample frame, seed and draw rule, so a later change is a new manifest ID. They restate B1's Iowa method (EV-008, T-002) so no reader needs B1.
  - **Search radius and link test.** Enumerate eligible carrier links within 100 m of the point (geodesic distance to the polyline, in mm). Let d₁ be the nearest distance. The point is *linked* when d₁ ≤ 30 m; it is *unmatched* when d₁ > 30 m or no candidate exists, and the nearest candidate is kept for review. The 100 m enumeration lets the potency test see displaced points.
  - **Ambiguity rule (B1 EV-008, with a scoped publication check; r3).** A linked point is *ambiguous* (`Conflicted`) when a second candidate whose holder set (RROWNER1–3 ∪ TRKRGHTS1–3, after the A4 alias table) is disjoint from the first candidate's lies within 2·d₁ + 10 m. That disjoint-holder test and its 0.4% Iowa figure stay as the diagnostic. For crossings, keep every plausible candidate in the window. A candidate with an overlapping holder set collapses to `TrackSlot::Corridor` only when admissible geometry and topology place both candidates on the same corridor support, meaning parallel links between the same anchor pair (A1 step 3) as the carrier records them. Distance alone never establishes this. Shared marks, parent groups or missing holder sets leave distinct corridors `Conflicted`, because one carrier can hold rights on two distinct parallel lines. A resolved corridor-only link counts at corridor resolution. A track-scoped use needs a track-scoped witness. **HYPOTHESIS.** The 0.4% Iowa baseline was measured under the earlier rule, which treated every overlapping-holder pair as a track-slot ambiguity. The amended rule can only add `Conflicted` cases, so the Iowa rate is re-measured before the manifest freeze and is expected to be ≥ 0.4%. (Was: "A second candidate with an overlapping holder set (parallel tracks of one railroad) is a track-slot ambiguity: the point links at `TrackSlot::Corridor` and is not counted as ambiguous.")
  - **Terminal area.** The union of 1 km buffers around the NTAD Rail Yards polylines (SRC-US-003) of the pinned release, dissolved, plus any registered terminal polygon named in the T-NET-2 manifest (for Illinois, the Chicago terminal, B1 T-002). The polygon set is hashed into the manifest before any result is seen. The ≤ 5% ambiguity allowance applies only inside it; ≤ 1% applies outside.
  - **Per object kind.** Crossings and bridges are points (bridges carry `Rail_MilePost` and `Num_Tracks`, SRC-US-002). Mileposts are points with no railroad field (SUBDIV, MILEPOST, state, lat/lon; B1 EV-010); their holder test uses the SUBDIV name match to the candidate link instead of a holder set. Yards are polylines: a yard is *linked* when at least 90% of its densified length (1 m vertices) lies within 30 m of carrier links, and *ambiguous* when those links have disjoint holder sets outside a shared terminal; its network connection is a separate candidate (bullet below).
  - **Denominators.** The 97% and ambiguity thresholds are evaluated **per state** (IA, NC, WA, IL) and per object kind, never pooled; a pooled figure is reported as a diagnostic only. The eligible denominator is enumerated minus typed `ExclusionReason` rows. GATE-NET-PT's 97% applies to crossings; mileposts, bridges and yards report the same counts without a pass threshold at M1.
  - **Audit (T-NET-2, inlined from B1 T-002).** Run the Iowa method in NC (cross-check layer NCDOT RailroadTrackArc, SRC-US-014), WA (WSDOT 1:24K rail lines, SRC-US-093; was the FGTS corridors SRC-US-013, which are sealed Val in RolePlan v1) and IL (Chicago terminal complexity; cross-check layer Lake County centerlines SRC-US-090, plus desk NAIP review alone in Cook County, because IDOT's statewide layers are NARN-derived and cannot serve as an independent reference), with Iowa (SRC-US-016) as the baseline state. The IL precision is reported separately for the Lake County and NAIP-only strata (r2 source check). Precision sample per state: 200 linked crossings by a seeded stratified draw (100 inside terminal areas where the state has them). The sampling frame, seed and draw rule are committed in the point holdout manifest before linkage. The names are then drawn from the deterministically issued links, so the sample conditions on issuance. An independent reviewer adjudicates them against the state layer and desk NAIP review (`PrecisionAudit`). Unresolved cases stay in the verification denominator. A stratum too small for 200 is censused under the same preregistration, or left unqualified. (Was "committed in the point holdout manifest before linkage results are seen": names drawn from issued links cannot exist before linkage.) Precision is a publication criterion of GATE-NET-PT (r3). BD-0077 exercises same-holder adjacent distinct corridors, parallel tracks on one evidenced corridor and the large-displacement case. Potency: displace 2% of crossings by 100–500 m; at least 95% of them must come back unmatched or `Conflicted`.
- **DESIGN (R001; ID-48).** Publish separate crossing and yard linkage denominators (`LinkageDenominators`) by source, vintage, country and evaluated region: enumerated source objects, eligible objects, uniquely linked, ambiguous, unmatched, and excluded with reason. Report precision on a separately labelled, independently drawn sample. Preserve the crossing type (at grade or grade-separated): a grade-separated crossing may lie near a line without intersecting it at grade, and supplies no at-grade link. Distinguish a yard's mapped footprint, its candidate network connection and its evidenced service access; a nearby centroid, which can be close to several tracks, grants no access. Prospecting therefore receives an honest "candidate connection" result with its documentary follow-up.
- Suspect source fields are interpreted under §11.4 step 4 (B1 AN-008). A flagged speed field cannot invalidate otherwise admissible crossing geometry.
- Agreement between Form 71 and NARN cannot promote color until OPEN-NET-13 (was B1 AN-002) is resolved. Crossings sit closer to NARN (p50 1.5 m) than NARN's stated accuracy (12.2 m at 90%), which suggests co-registration (PO-NET-8).

**A6. Linear referencing (stage S5).**
- Each `Lrs` is per (party, subdivision, epoch).
- Its calibration (`LrsCalibration`, §12.5) is a claim fitted from NTAD mileposts, Form 71 mileposts, bridge mileposts, Form 54 (BD-0324), NRWN marker posts (BD-0325) and ATTRAPI placa kilométrica. **Fitting rule (DESIGN; r6b, R6 fresh-eyes #5).** Use only uniquely snapped (A5), unflagged control points. Fit a monotone piecewise-linear marker-to-(link, s) map along `Lrs.route`, breaking only at an equation. An equation is declared where the best monotone fit with a break lowers the sum of absolute residuals by at least 0.1 mi relative to the fit without it.
- **T-NET-7 (inlined from B1 T-007; r6b, R6 fresh-eyes #5; GATE-NET-LRS's one procedure).**
  1. *Held-out set.* Before fitting, the point holdout manifest (§11.3) commits, per `Lrs`, a seeded 20% draw of its control mileposts, stratified by source. The fit never reads them.
  2. *Monotone share.* The denominator is every NARN arc on an `Lrs` route that carries ≥ 3 fitted control points, after the registered equations split it. The numerator is the arcs whose markers increase or decrease strictly with s. This is B1's Iowa reading (raw 88.4%, EV-010). Target ≥ 95%.
  3. *Residual.* For each held-out post, take the distance along the route between its snapped position and the position the fitted map gives its marker. Report p90 over the held-out set; the target is ≤ 0.05 mi (80.5 m). A held-out post the map cannot place counts as above 0.05 mi.
  4. *Equation recall.* Labels come from planted equations, not from track charts (LIC-9 quarantines anything sourced from a track chart). A seeded copy of the control set carries marker jumps of 0.3–2 mi at known positions. A plant is detected when a declared equation falls between the two control points that bracket it. Recall is detected over planted, and the target is ≥ 90%. Equations found on real data are reported as diagnostics only.
  5. *Scope.* Each country is reported separately: Canada uses NRWN's 2019 posts (OPEN-NET-10) and Mexico uses placa kilométrica. A scope with fewer than 30 eligible arcs records `NotRun` with that cause (D10a §40.1). BD-0222 runs the procedure, and BD-0223 files the result.
- Equations (milepost discontinuities) are explicit.
- The internal coordinate is always (link, s). Mileposts are a derived view, never a key (CF-01).
- Raw monotonicity baseline: 88.4% in Iowa; subdivision names collide across railroads ("CEDAR RAPIDS (CN)" and "CEDAR RAPIDS (IANR)", EV-010).

**A7. Border stitching (stage S6; MF-16).** Before any Mexican identity authority is assigned, compare the pinned NARN lines and nodes with the pinned ATTRAPI RFN release (2025 layers: vía férrea, nodos, origen-destino, estructuras, placa kilométrica; CC BY 4.0; datos.gob.mx listing last updated 2026-11-05, read 2026-11-27). Report matched, ambiguous and uncovered route length *in both directions* by NET class or source equivalent, with node and connectivity disagreements, release support and licence evidence. A high NARN-to-ATTRAPI match can coexist with omitted ATTRAPI-only links, mismatched junction connectivity or incompatible classifications, so matchability and admissibility are reported separately, and actual coverage is reported where the sources disagree. Border candidates are audited for actual connectivity. B1's 32 `BNDRY` nodes (which become `Border` anchors) and 9,917 mi of Mexican main are pinned-release comparison figures. The ≥ 95% NARN-to-ATTRAPI geometry target stays (T-NET-11, was B1 T-011), and reverse coverage is published separately. Cross-border grade needs a registered vertical transform (B1 §9.6).
- **Census owner and milestone (one owner; r2).** The census is owned by Roadbed WP-08 and filed once at **M1** under GATE-NET-BORDER (beads BD-0077 build and BD-0079 verdict). It is the census MF-16 requires before the Mexican identity authority is chosen. A later rerun (for example on a new ATTRAPI vintage, or §43.8's M3 refinement) is a refresh of the same census under the same gate and tolerances, filed as a new receipt; it is not a second owner. BD-0237 cites this census rather than owning it.
- **Geometry, identity and review sample (DESIGN defaults, frozen before M1; r2, identity split r5).** *Geometry:* a NARN arc interval is *within the buffer* when it lies within 30 m of ATTRAPI vía férrea geometry (the PT radius, since both sources are independently digitized; A2's 20 m lineage tolerance compares two releases of one source). Measure the union of buffered intervals in both directions, with 20 m and 50 m sensitivity; the ≥ 95% forward geometry target is judged at 30 m. *Identity (r5):* proximity is not identity, because two parallel ATTRAPI intervals can both lie inside the buffer. Enumerate oriented interval candidates; a chain whose discrete Fréchet distance exceeds 100 m stays *ambiguous*. Resolve the other candidates with A2's connected-component, reciprocal and nonoverlapping assignment rules at this A7 cross-source tolerance, requiring a unique alignment with compatible endpoint continuation, and preserve one-to-many partitions and unresolved alternatives. BD-0077 plants parallel lines that pass the buffer and Fréchet checks but exchange endpoint continuations; the identity transfer must fail. *Review sample:* freeze the sample frame, rule and seed before matching results are opened. Review all pinned border candidates (32 in the B1 release), a seeded draw of up to 100 ambiguous or unmatched candidates stratified by direction (forward, reverse) and NET class (all of them if fewer), and a seeded draw of up to 30 accepted nonborder components (r5; this supplements the DR-1 freeze audit). A reviewer who did not run the matcher records correct, wrong and unresolved assignments against eligible imagery or independently supported connectivity. (Was: a review sample drawn only from ambiguous or unmatched cases, which never examines a false unique match.)
- **ATTRAPI schema facts the census uses (FACT, r2; SRC-MX-001).** The 2025 vía férrea layer has 832 PolyLineZ main-track segments (TIPO_VIA is "Vía principal" in every record) in `Mexico_ITRF2008_LCC` metres, and no per-segment identifier (IDVIA names one of 157 lines). The census therefore matches by geometry only, after reprojecting both sources with one pinned transform; IDVIA, ENTIDAD and DDP are carried as evidence on each match, never as a key. Because ATTRAPI lists main track only, NARN Mexican sidings and yard arcs are reported in their own unmatched stratum and do not count against the ≥ 95% main-track criterion.

**A8. Micro (stage S7, ShareAlike lane, `frr-net-sa`).**
- OSM ways and nodes come from the OSM-SA canonical table, with admitted tags only (LIC-9).
- They are map-matched to meso links within 20 m (A-NET-5: about 142 core-seconds of illustrative work, HYPOTHESIS until measured on the scheduled allocation, ID-44) and produce `MicroTrack` and `Turnout` objects in `odbl.fsqlite`.
- Micro objects reference Open `LinkId`s. Nothing in Open references them back (LIC-2).
- The Open micro projection is synthetic, generated by `frr-gen` (§14) from Open meso facts and the Fieldbook grammar (§13). It may inherit admitted real meso connectivity for discovery and inference benchmarks, and its receipt preserves that lineage (`topology_lineage`). The blinded policy benchmark uses §14's separately generated topology and an Open parameter lineage qualified for its task and audience (CF-04).

**A9. Projections.**

| Projection | Content | Lane | Consumer | Size (B1 §9.10) |
|---|---|---|---|---|
| Macro | Links contracted between major junctions, terminals and borders | Open | §15 T0 screens; continental aggregate scenario (M2) | ≈ 2.4 × 10⁴ links (A-NET-2) |
| Meso | Carrier links with `TrackSlot`s and sidings as spans | Open | §15 Train Sheet (which mints scenario-local resource IDs, CF-01); §16, §17 | ≈ 2.5 × 10⁵ links; 64 MB in memory |
| Micro (SA) | OSM-derived track and turnout graph | ShareAlike, internal | Internal analyses; GATE-NET-OSM; §13 grammar fitting (LIC-7 taint) | 0.9 × 10⁶ edges, 0.5 × 10⁶ nodes |
| Micro (Open, synthetic) | Generated tracks and turnouts consistent with Open facts | Open, `Synthetic` | Gym benchmarks (LIC-10 `open` family) | — |
| NARN-parity | Bit-exact replay of release r's arcs and attributes from mirror plus footprints | Open | Familiar-ground check; mining `DeclaredOk` analogue | 302,774 arcs |
| Realization | One member of a §13 ensemble applied to the meso graph | Lane of its spec | §15 capacity; §14 Test Track | ≈ 13 MB each (planning estimate, B1 A-006) |

### 12.7 Rights graph, Canada and Mexico

**What each right comes from (DESIGN; sources as FACT where anchored).**

| Right or role | Public evidence | Default representation | Class (B1 §9.7) |
|---|---|---|---|
| Ownership (fee) | NARN RROWNER1–3 (ambiguous role, E070); STB FD acquisition decisions; state GIS (Iowa CC BY, NCDOT) | `Role(AnyOf{Own, Maintain, Dispatch})` from NARN (the dictionary's three roles); `Fee` only with an instrument | I (holder), II (role) |
| Operator | NARN role candidates; Form 71 crossing declarations (after alias); Form 55 at reporting-system support only (ERR-2) | A located `Operate` assertion needs evidence of the named role on the span and vintage. Shared upstreams and corporate rollups give candidate agreement only, never `Known{Operate}` by themselves | I/II |
| Trackage rights | NARN TRKRGHTS fields (no type, date or instrument; EV-002); STB FD trackage-rights notices (E095, [U] for FD 36500) | `TrackageRights{scope: Unspecified}`; scope narrowed only by an instrument | I (holder), II (scope) |
| Haulage rights | No systematic public source identified in the US or Canada. Mexico: *derechos de arrastre* that concessionaires must provide under LRSF art. 35, with terms set by agreement or by the Agency | Only from instruments named in dockets, filings or titles; else absent (state `Unknown`) | III unless instrumented |
| Dispatching railroad | NARN RROWNER1–3 name the dispatcher only as one of an undifferentiated role set (dictionary: "dispatching (operational control), maintenance responsibility, and/or property ownership") | `Role(AnyOf{…Dispatch…})` from NARN; `Role(Known{Dispatch})` only from an instrument or the Private lane (partner, M-P) | III for `Known` |
| Interchange points | Connected junctions where links held or operated by different parties meet; NARN nodes; EP 724 named yards for some interchange yards; separately evidenced handoff locations in applicable filings, instruments or authorized operating records | A physical adjacency yields a `Candidate` handoff. A `Confirmed` handoff identifies the parties, the custody change, the applicable scope and the date. A crossing with no connecting path (a diamond) supplies no handoff | II |
| Canada interswitching | CTA legislation, rules and orders as versioned in §26 (R-2025-197; 2025 FCA 184; R5 §10, [V-S]). **FACT (CTA s.111, current to 2026-11-12, read 2026-11-28).** "interchange means a place where the line of one railway company connects with the line of another railway company", and the definition continues that loaded or empty cars may be stored there until the other company takes delivery of or receives them. So the statutory interchange needs connected lines of two railway companies *and* a place to hold cars awaiting transfer; a nearer connected junction can lack evidence of the second predicate while a farther one qualifies. **FACT (CTA s.127, read 2026-11-27; re-read r2, current to 2026-11-12).** Regulated interswitching applies where origin or destination is "within a radius of 30 km of an interchange" (s.127(2) and (3)), and s.127(4) lets the Agency deem a point "reasonably close to the interchange" to be within 30 km in a particular case. Long-haul interswitching (s.129) is a separate remedy with separate eligibility. **FACT (Transport Canada, "Extended interswitching", read 2026-11-28).** The Prairie extension (s.127(2.1)) came into force on 2023-09-20 and sunset on 2025-03-20, used a 160 km radial distance and applied to traffic originating in or destined to Alberta, Manitoba or Saskatchewan. It resolves only in D7 §26.4's dated branches, never here: the historical branch is `Expired` from 2025-03-20, with its own Zone 5 (> 30 to 160 km) determinations, and the proposed successor, Bill C-39, has no royal assent in this evidence cut and can enter only a hypothetical branch, whose sunset §26.4 counts from the access provisions' commencement (r4, I4 hand-off; was "repealed (date-scoped history)"). **FACT (Railway Interswitching Regulations SOR/88-41 s.7, current to 2026-11-12, read 2026-11-27).** Zone distances "are measured along the track of the terminal carrier", except the radius tests in s.7(2)(d)(i) and (2)(e). Zone 1 covers sidings "wholly or partly within 6.4 km of an interchange", zone 2 within 10 km, zone 3 within 20 km; zone 4A covers sidings within "a radius of 30 km" and "within 40 km or less" (track distance) outside zones 1–3; zone 4B covers the rest of the 30 km radius outside zones 1–4A. **HYPOTHESIS (the Agency's interswitching rate-setting "what we heard" consultation report and its interswitching guidance page, `otc-cta.gc.ca/eng/interswitching`, cited by reviews r2–r4; seen only through a search index on 2026-11-28, because every direct fetch failed TLS verification on 2026-11-27 and -28).** The Agency reads "within a radius of 30 kilometres" as 30 km from the interchange measured in a straight line. The s.7 exclusion above already establishes that the radius is not a track distance; only the straight-line geometry is unverified. (r4: aligned with D7 §26.4, which keeps the reading HYPOTHESIS until an independent direct read, I4 hand-off; was FACT [V-S] in r3 and HYPOTHESIS in r2.) | Send §26 a dated interchange witness (`Interchange.ca_interchange`, §12.5) naming the companies, the connected path, the car-holding place or an applicable Agency finding, and its evidence. A connected junction without that witness stays a candidate with a missing predicate; the query never substitutes the nearest connected node. Send typed radial and terminal-carrier track distances, each with its endpoint and positional-uncertainty evidence; one `km` slot cannot hold both. Preserve siding extent ("wholly or partly") where the zone rule uses it. Keep the s.111 interchange predicate, the ordinary radial predicate, any applicable Agency instrument (a s.127(4) deeming order is case-specific evidence), the rate-zone result and the evidenced handoff and party roles separate. Evaluate regulated and long-haul eligibility separately. Where a predicate is unsupported or an endpoint's uncertainty straddles a boundary, return the unresolved predicate and the evidence or measurement that would close it | II |
| Mexico concessions, assignments, paso and arrastre | ATTRAPI concession-limit nodes (EV-021); concession or assignment titles, agreements and Agency orders. **FACT (LRSF, read 2026-11-27; arts. 2, 35, 36 and 40 amended by the decree published DOF 2025-07-16, whose LRSF provisions took effect on 2026-01-13, the publication date of the ATTRAPI creation decree (transitorio Primero; D7 §26.4); latest reform DOF 2025-11-14, art. 5 only).** Art. 2 fr. III defines *derecho de paso* (the holder's trains and crew run on another concessionaire's track) and fr. II *derecho de arrastre* (the holder's cars move with the other concessionaire's locomotives and crew on its track). Art. 36: mandatory trackage rights come from the titles, from agreement, or from the Agency after a finding of no effective competition on a route, and each must state the track, products, length, origin and destination. Art. 35: concessionaires must provide interconnection, haulage and terminal services, with terms set by the Agency within 30 days if no agreement is reached in 60 days. Reglamento art. 106 (2016 text): the haulage-right holder holds the contract with the shipper | `Concession`, `Assignment`, `TrackageRights` (paso) and `Haulage` (arrastre) kept distinct, with `ConcessionLimit` anchors. Bind the route, origin, destination, products and effective terms to the instrument where required. Crew and haulage costs follow the distinction (§20, §22) | I (recorded limits), II (terms) |
| US reciprocal switching | 49 USC §11102(c); the operative Part 1144 version pinned in §26.4 (in force; EP 788 a proposed repeal); Part 1145 vacated 2025-07-08 (No. 24-1811) (ERR-4; ID-27; ID-5); any applicable order or contract | Distinguish existing instruments (contract, operative order), potential remedies (a §11102(c) petition branch) and historical instruments. Only operative evidence establishes the scoped right | II |

**Canadian measurement evidence (r5; R5 review B item 9, adopted in part).** The straight-line reading of the ordinary 30 km radius stays **HYPOTHESIS** in the Canada row above. Review B reports reading the CTA's published consultation report (Background) directly, but this integrator's fetches of `otc-cta.gc.ca` failed again on 2026-11-28 (curl connect timeout; TLS certificate verification failure), and I1's did too, so the reading is not independently confirmed. Pin the Agency text with CTA s.127 and RIR s.7 (both [V]) when a direct read succeeds, and promote D2 §6.4 and D7 §26.4 with it. Whatever the geometry reading, preserve the origin or destination support for statutory eligibility (s.127) and the witnessed siding extent and terminal-carrier path for zone assignment (RIR s.7).
- **PO-NET-17 zone-extent control (DESIGN; BD-0041; r5).** Keep the existing eligible interchange, the 28 km radial point and the wholly-43-track-km siding as the zone 4B control. Add the adjacent positive case: a siding extending from 39 to 43 track-km, wholly outside zones 1–3 and inside the 30 km radius, which must reach zone 4A ("within 40 km or less", RIR s.7) when the other predicates hold. A centroid-only or far-end-only implementation must fail the pair. The rights witness shows how the point and siding support entered the radial and track-distance determinations.

**Rights query result (DESIGN; fixture PO-NET-17; amended r2).** For a carrier, endpoints, traffic, requested action and effective time or modeled traversal window, `RightsView` returns physical candidates, applicable handoffs, an evidenced permission state, and the missing or conflicting predicates with their evidence references. A public topology endpoint supplies no entitlement.
- **Endpoint binding (r6, R6 review B item 4).** Resolve a restriction's named facilities or endpoint relation from the applicable instrument at admission. Bind the requested service's endpoints and each leg's entry and exit independently, and check the endpoint subject the restriction names (`EndpointBasis`). For a §26.4 art. 36 right, the permission witness carries the checked instrument's track, products, length and endpoint relation. An unsupported endpoint mapping is `Unresolved`; a known disallowed endpoint is outside scope. In BD-0041's rule-receipt fixture and its M1 rerun (BD-0310), substitute only the destination with another industry on the same admitted span, keeping carrier, commodity, direction and time fixed: the named destination passes and the substituted one is outside scope.
- **Service search with operating legs.** Search the dated traversal projection (§12.6 A3) over operating states, not one physical path first. A leg binds ordered span versions and direction, the operating carrier, the commercial carrier where supported, the applicable instrument or rule receipt, and the supported time window. The instrument evidence is D7 §26.10's rights-evidence row: each dated STB trackage-rights or control condition, CTA interswitching determination, Mexican concession title or scoped ATTRAPI right (LRSF arts. 36 and 36 Bis) with its `LawVersionId` or `DeterminationRef`, permitted traffic and activity, and validity interval; a missing or expired predicate is named in the finding (r4, I4 hand-off). The leg's dated witness applies D2 §6.3's half-open validity-membership rule to the whole leg `[a, b)`: it is supported only when every compatible window of each required right covers the whole leg, unsupported on temporal grounds when none does, `Unresolved` under mixed membership, and `Conflicted` when inconsistent bounds leave no compatible window; an `Open` end supplies no perpetual authority (r5, I1 hand-off CO5-I1-2 (a); PO-EPI-1). A change of carrier requires an admissible, evidenced handoff for the requested service. A commercial carrier can stay responsible to the customer while another carrier physically performs a haulage leg. Rule Book (§26) evaluates legal predicates, Trip Plan (§16) and Hump (§17) evaluate modeled execution, and Tariff (§22) prices the service and settlement.
- Index leg candidates by carrier, span, direction and effective interval, with an explicit search budget. Consider alternatives after a candidate fails a scoped predicate. Return an evidenced option when one is found; one workable route is enough to offer a candidate service. Report an unsupported, conflicting or budget-limited search edge as unresolved with a repair reference. A proven absence is scoped to the enrolled graph and the searched predicates.
- **Why.** Finding the shortest physical path and then asking §26 whether it is usable gives a false negative when that path is overhead-only but a longer one permits local service, and a false positive when adjacent spans carry permissions of different carriers with no eligible handoff. Both matter for prospecting, car supply and quoting.
- **Fixture.** Keep the original case: one physically identical route that must be feasible for overhead movement, ineligible for local service, and eligible for a specified handoff only under a different instrument. Add a shorter overhead-only route and a longer route eligible for local service; remove the longer route's handoff evidence and require an unresolved result on that option. Expire a right before one modeled leg and verify that the query names the affected leg. Validity membership (r5): a right ending exactly at 10:00 with its successor beginning at 10:00 leaves only the successor holding at 10:00; a right whose end is known only to fall between 10:00 and 11:00 leaves a leg crossing that interval `Unresolved` until a witness covers all of it. Under the Mexican *paso* to *arrastre* swap, the crew and haulage-cost owner changes while the physical path and the shipper-facing contract can stay the same.

**R-1 mileage parity (M0 wedge; spine §9; ID-40, was "Reconciliation to R-1 702/700").** Spine §9 and B8 §5 say "reconciled to R-1"; under MF-1 and ID-40 this agreement with a public filing is a parity claim, not a calibration or reconciliation claim.
- **FACT.** R-1 Schedule 700 gives miles of road, second and other main tracks, passing tracks, crossovers and turnouts, and switching tracks. Schedule 702 gives miles of road by state (R5 §3; E087). Ownership, operation, multiple track and reporting scope are different denominators, and filed forms can include Canadian mileage.
- **Method.** Register the respondent, fiscal year-end, filing revision, schedule, row, column, operating class and geographic scope, with the schedule's instructions. First reproduce each filed identity's arithmetic independently. Then compare the twin at the same scope, using distinct road-mile and track-mile quantities. Keep owned, operated and trackage-rights claims in separate typed categories, deduplicating within the relevant reporting class. Compare with Schedule 702 by state and Schedule 700 for the system and per class.
- **FACT baseline (B4 EV-018).** NARN's BNSF-owned main proxy is 24,092 mi against 22,925 mi in Schedule 700 line 11, "Total 1 and 1J", miles-of-road column (+5.1%). The residual is recorded, not forced to zero, and the support comparison is flagged for audit before the residual is qualified; the comparison is a diagnostic.
- **Residual classes.** Carry RROWNER role ambiguity, operating classes (trackage rights counted as operated), second and other main track, outside-state or foreign scope, vintage gap, unavailable coverage and unexplained mileage, each as an explicit residual. A cause classification needs evidence and preserves the numeric residual. Report per-state residuals alongside system and absolute residuals, so two correctly offsetting state errors stay visible and the 5% target means something.
- **FACT (BNSF Railway 2025 R-1, printed pp. 62–64; publisher copy `bnsf.com/about-bnsf/financial-information/pdf/25R1.pdf`, text extracted and checked r2).** (Settles the r1 HYPOTHESIS "Schedule 700 splits miles operated by ownership class".) Schedule 700's instructions (p. 62) classify track as (1) owned by the respondent, (2) owned by proprietary companies, (3) operated under lease, (4) operated under contract for contingent rent and (5) operated under trackage rights, with subtotals per class, whole-mile rounding, Canadian mileage on separate lines, and jointly held road shown "the entire length of the portion jointly held" with the class letter (J). Schedule 702 (p. 64) reports road operated by state with the respondent's proportion of joint road in the class columns and "the remainder of jointly operated mileage" in the trackage-rights column, and road owned but not operated separately. BNSF's Schedule 700 miles of road (p. 63): Total 1 and 1J 22,925 + class 2 4 + class 3 40 + class 4 31 + class 5 9,858 = Grand Total 32,858 mi. The Canadian sub-schedule's 116 road mi are "included in Schedule 700 above". Schedule 702's British Columbia row: owned 22, trackage rights 25, total operated 47, owned not operated 16.
- **DESIGN.** Decode the row and column labels, subtable, class, quantities and whole-mile rounding into a schedule-specific mapping. Preserve a reported proportion and the full span length independently. Apply each schedule's allocation before comparing its cells. The parity check runs per class (checked at GATE-NET-RIGHTS). BNSF's 2025 filing is a known-answer fixture: plant double-counted Canadian mileage, fractionally allocated Schedule 700 joint length, and owned-but-unoperated road in Schedule 702's operated column; all three must fail PO-NET-16.
- Report independent parity for the filed identities, the supported twin cells and the unsupported expected cells. Keep HC-5's separate requirements for turning a filing quantity into a hard enclosure. Preserve the EV-018 proxy comparison and its unqualified residual. Pin the publisher copy (SRC-US-094) and any applicable STB revision independently.
- **FACT (NARN Lines data dictionary `North_American_Rail_Network_Lines.xlsx`, via doi:10.21949/1528950; NARN Lines FeatureServer statistics query; both read r5, 2026-11-28).** RROWNER1–3 are "the reporting mark of the 1st [2nd, 3rd] railroad … in charge of railroad dispatching (operational control), maintenance responsibility, and/or property ownership"; TRKRGHTS1–9 are reporting marks of railroads "having trackage-rights"; TRACKS is the "number of main line tracks"; MILES is "length in miles"; STATEAB and STFIPS are the arc's postal and FIPS state codes. On the live layer, Σ MILES over `NET = 'M'` and `RROWNER1 = 'BNSF'` is 24,092.2 mi in the US and 27.7 mi in Canada, reproducing EV-018's 24,092 mi US proxy. Among US main-track RROWNER1 values the current layer carries `CN` and `CPKC`, not the legacy subsidiary marks (no `GTW`, `WC`, `IC`, `SOO` or `KCSR` rows were returned). **FACT (BNSF 2025 R-1 p. 63).** Schedule 700's columns are (c) miles of road, (d) second main track, (e) all other main tracks, (f) passing tracks, cross-overs and turnouts, (g) way switching tracks and (h) yard switching tracks, with "Total 1 and 1J" on line 11 and class 5 (trackage rights) on line 16.
- **NARN → R-1 mapping (DESIGN; r5, R4 fresh-eyes #6; BD-0040).** PO-NET-16 computes these cells per respondent, filing year and state, each with its residual classes, before any comparison:
  - *Class cells.* An arc whose `RROWNER1–3` contains a mark of the respondent is a class 1 / 1J candidate (Schedule 700 lines 1–11): class 1 when it is the only RROWNER mark, 1J at full length when other RROWNER marks are present (Schedule 700 shows jointly held road at "the entire length of the portion jointly held"), with the respondent's proportion left unresolved unless an instrument or the filing's class 1J rows supply it. Because RROWNER is the undifferentiated `AnyOf{Own, Maintain, Dispatch}` role set, every candidate carries the "role ambiguity" residual. Classes 2–4 (proprietary companies, lease, contingent rent) have no NARN field and enter only as a residual class. An arc whose `TRKRGHTS1–9` contains a respondent mark and whose RROWNER1–3 does not is a class 5 candidate (line 16; Schedule 702's trackage-rights column).
  - *Road and track cells.* Miles of road (c) = Σ MILES over `NET = M`. A parallel-arc pair (§12.6 A1) counts once toward (c) only with evidence that it is one road's multiple tracks; otherwise each arc counts and the pair enters a "parallel-arc representation" residual. The links themselves are never merged (A1). Second main track (d) = Σ MILES where TRACKS ≥ 2; all other main tracks (e) = Σ MILES × (TRACKS − 2) where TRACKS > 2. Passing tracks (f) compares with `NET = S`, whose crossovers and turnouts are unobservable (residual). Way switching (g) compares with `NET = O` and `I`, and yard switching (h) with `NET = Y`. `NET = X` is the owned-but-not-operated candidate for Schedule 702's separate column; `A`, `R`, `T` and unconfirmed codes (`F`) are excluded with their counts.
  - *Respondent unit.* The unit is the filing legal entity of each year's roster (BNSF, CSX, GTC, NS, SOO/KCSR, UP as App. J SRC-US-032 records it; whether SOO and KCSR file separately is read from each year's filings), read through a dated mark-to-respondent reporting-scope table built from each filing's own scope evidence (the companies the filing says it includes, its Schedule 702 states and its Canadian sub-schedule). A mark that may serve several respondents (for example `CPKC` across the SOO and KCSR filings, or `CN` across GTC's US subsidiaries) is split only by that evidence; otherwise its mileage goes to a "respondent attribution" residual. This table is a reporting population, never a `MarkAlias` or a party merge (PO-NET-15).
  - *State assignment.* Each arc's STATEAB/STFIPS assigns it to a Schedule 702 state. NARN arcs are split at its state `BNDRY` nodes (SRC-NA-002), so no external boundary layer is needed; an arc whose state code disagrees with its endpoint nodes' state goes to a "state assignment" residual. Canadian provinces follow the same rule against the Canadian sub-schedule.
  - *Denominator and threshold.* GATE-NET-RIGHTS's 5% unexplained-residual TARGET is computed per respondent against Schedule 700 line 11, column (c), "Total 1 and 1J" miles of road, and per state against Schedule 702's class 1 + 1J columns. Class 5 and the track-mile columns (d)–(h) are reported with their residuals and no M0 threshold.
  - *Filing-year pairing.* Pair a filing year with the earliest admitted NARN release captured after its 31 December close ("mileage operated at close of year"), and record the capture-to-close gap as the "vintage gap" residual. With no archived release near the close (OPEN-NET-1), the gap is reported, never assumed zero.

**Coverage by country (FACT where anchored; classes from B1 §9.7, HYPOTHESIS until T-NET-4/T-NET-5, was B1 T-004/T-005).**

| Object | US | Canada | Mexico |
|---|---|---|---|
| Geometry and topology (Open) | NARN, NTAD; class I | NARN Canadian part (licence provenance OPEN-NET-3), NRWN frozen 2019-07-25 (E089), ORWN; class I | NARN MX main 9,917 mi; ATTRAPI 2025 layers, CC BY 4.0 (E090); class I |
| Sidings | NARN `NET=S` 8,692 arcs; class II | 1,499 arcs; class II/III | 2 arcs; class III |
| Yard tracks | NARN `NET=Y` 39,941; class II | 39,085; class II | 2; class III |
| Main-track count | TRACKS (static, EV-016) plus Form 71 `numberofmaintracks`; class I/II | class II | class II |
| Rights holders | RROWNER, TRKRGHTS; class I | NARN fields; class I/II | ATTRAPI concession limits; class I |
| Kilometre or mile posts | NTAD 126,324 mileposts (E081) | NRWN marker posts | ATTRAPI placa kilométrica |
| Grade | 3DEP terrain evidence plus track geometry and structures; class I only on supported at-grade intervals (r7, DR OP-01; was "3DEP; class I"). Producer: BD-0305's rail-alignment producer emits the `RailProfile` below from BD-0032's 3DEP interpreter (SRC-US-019), which emits terrain evidence only. §13 Fieldbook's Grade attribute (`LatentAttr::Grade`, §13.3 and §13.8) is the profile's line-grade functional, and the profile's content digest is the `ProfileDigest` Timetable consumes (D5 §15.13; r5, CO4-I6-6 (d)) | HRDEM terrain evidence; class II at best | INEGI CEM 15 m terrain evidence; class II/III |
| Micro track and switches (SA) | OSM switches 198,508 (R5 §1) | 26,612 | 2,075 |
| Double-stack clearance | 2021 NARN copy only (EV-015); class II stale | class III | class III |

**Rail profile: rail elevation before grade (DESIGN; r7, DR OP-01).** A bare-earth terrain model sampled under a two-dimensional centreline is terrain, not a railroad vertical alignment. **FACT (USGS *Lidar Base Specification* 2025 rev. A, "Digital Elevation Model Surface Treatments", `usgs.gov/ngp-standards-and-specifications/lidar-base-specification-digital-elevation-model-surface`, read 2026-11-28).** "Bridges, as defined in the glossary, shall be removed from the bare-earth surface"; "The bare-earth surface below the bridge shall be a continuous, logical interpolation of the apparent terrain lateral to the bridge deck"; stream channels "shall break at culvert locations leaving the roadway over the culvert intact"; and "When the identification of a structure as a bridge or culvert cannot be made definitively, the feature shall be regarded as a culvert." So the bare-earth surface descends under a bridge, and an ambiguous structure keeps its fill. A bare-earth surface carries the ground above a tunnel, not the tunnel (DESIGN; physical).
- The 3DEP (SRC-US-019), HRDEM (SRC-CA-017) and CEM (SRC-MX-006) interpreters emit **terrain elevation evidence** only, with datum, resolution and source class.
- A separate rail-alignment producer (BD-0305, re-scoped r7; I6 hand-off) emits a `RailProfile`. It combines terrain evidence with dated track geometry, `StructureInterval`s, compatible lidar point classes and any admitted rail, deck or portal constraint. It emits a rail-elevation hypothesis and a grade functional with datum, support, reconstruction method, smoothing scale, correlated error and unsupported intervals.
- Class and admission attach to the grade functional on its evidenced support. Terrain-only grade on a bridge, tunnel or unknown-structure interval is never admitted as measured rail grade. That interval is `Unsupported`, and a record consumer that needs grade there is refused with RC-221, or sweeps a registered scenario profile under its label.
- Line grade (a function of position) and mass-weighted train grade (the consist's mass-weighted mean grade over its length at a position) are distinct functionals. Timetable computes the second from the first and propagates the profile's spatially correlated error across the train (D5 §15.13; I3 hand-off).

```rust
pub struct RailProfile {                 // r7 (DR OP-01); consumed by D5 §15.13 through its ProfileDigest (the content hash)
    span: SpanRef, valid: ValidWindow,   // the dated track geometry the profile is registered to (§12.5)
    datum: VerticalDatum,                // a mix without a registered transform is RC-106
    support: Vec<Step<ProfileSupport>>,  // per interval along the span (Step<T>: §13.8)
    method: MethodCardId,                // terrain fit, structure bridging, deck or portal constraints
    smoothing_m: u32,                    // differentiation scale: grade is the slope over this horizontal length
    error: CorrelatedError,              // vertical error with its correlation length
    elevations: ContentHash,             // the rail-elevation hypothesis: (measure, elevation) rows, fixed point under §36
    grade: ContentHash,                  // the line-grade functional derived from `elevations` at `smoothing_m`
    inputs: Vec<SnapshotId>,             // terrain, geometry, structure and lidar evidence read
}
pub enum ProfileSupport {
    AtGrade { alignment_tol_mm: u32 },   // terrain evidence on the roadbed itself (ordinary track, cut, fill); alignment test passed
    Structure(StructureInterval),        // the rail is not on the terrain surface
    Unsupported { reason: String },      // failed alignment test, centreline on a parallel road, unknown datum, unconstrained structure
}
pub struct StructureInterval {           // r7 (DR OP-01)
    key: StructureIntervalRef,           // r7 (CO7-I3-2 (a)): its identity, which D5 §15.13 and D6 §18.3 cite
    kind: StructureKind,
    asset: Option<AssetId>,              // the D6 §18 structure asset carrying this interval, once registered
    evidence: Vec<ClaimId>,              // NTAD bridges (SRC-US-002), Roadbed structure claims, admitted plans
    constraint: Option<ContentHash>,     // an admitted deck, rail or portal elevation; None leaves the interval Unsupported
}
pub struct StructureIntervalRef {        // r7: the carried track slot and measures; was `s0, s1` on the interval with no key
    span: SpanRef,                       // the versioned physical span, including its `TrackSlot` (§12.5)
    s0: Measure, s1: Measure,            // half-open [s0, s1) inside `span`; two structures on one slot never overlap
}
pub enum StructureKind { Bridge, Tunnel, Culvert, Unknown }
pub struct CorrelatedError { sd_mm: u32, correlation_length_m: u32 }
pub enum VerticalDatum { Navd88, Cgvd2013, Cgvd28, Other(String) }
```

**Fixtures (PO-INF-13; FACT for the arithmetic).**
- *Level bridge.* A level bridge crosses a valley that descends 20 m over 200 m. Terrain sampling yields ±10% grade; as a point-mass lookup on a 10,000 t train that is 9.81 MN of grade force at small angle (9.76 MN with the exact sine). The reconstructed rail profile is level, and ΔPE across the bridge is zero.
- *Tunnel.* A tunnel through a ridge: the profile follows the portal constraints, not the hill.
- *At-grade controls.* Positive cut and fill cases, where the DEM captures the roadbed, pass as `AtGrade`.
- *Alignment and datum.* A centreline shifted onto a parallel road fails the alignment test (`Unsupported`). A NAVD88–CGVD2013 border join without a registered transform is RC-106. A 2 m vertical mismatch over 100 m is a spurious 2% grade, above Shortline-1's 1.2% ruling grade (D4 §14.4), and the alignment tolerance must catch it.
- *Train straddle.* A long train straddling a 0% to 1.2% transition, half its mass on each side, has a mass-weighted grade of 0.6% while its head sees 1.2%.
- *Energy.* m·g·Δz along the reconstructed rail path equals the integral of the grade force.
- *Mutants.* Terrain-sampled grade admitted on the bridge or tunnel interval fails, and so does one grade value applied to the whole train.

### 12.8 The ShareAlike lane (`frr-net-sa`)

- **DESIGN.** `frr-net-sa` is a separate crate with its own store, `odbl.fsqlite`. It depends on `frr-net`; nothing Open depends on it. It holds the OSM-derived micro track graph, OSM switch and signal points (as physical objects), and SA-lane quality metrics (LIC-8).
- **DESIGN.** It has no export path. OD-04 defaults to "built, internal, never exported". The release tooling (§31) refuses any artifact whose taint has `share_alike = true` unless OD-04 changes and the OPEN-NET-12 counsel memo exists.
- **Why build it at all.** It is the best free evidence about switch placement and yard ladders in the US. Fieldbook (§13) uses it to fit and test the engineering grammar, with the fitted parameters inheriting the ShareAlike taint (LIC-7). GATE-NET-OSM measures whether it is good enough per country (KILL-NET-3).
- **Why not make everything ODbL.** H-010 was refuted. The ODbL §4.6 offer duty kills partner data. Publishable gym benchmarks need an Open lane (B1 §8, B7 §10).
- **The firewall is mechanical.** Deleting or perturbing `odbl.fsqlite` and every Private store must leave the Merkle root of every Open artifact unchanged (PO-NET-1). In one illustrative project trace, 30 of 40 artifacts were tainted (GB-NET-3), so the test matters.

### 12.9 Identity: mint now, freeze later (DR-1), and the lineage potency fixtures

- **DESIGN.** Internal IDs (`AnchorId`, `LinkId`, `PartyId`, `RightId`, `FacilityId`) are minted at M0 on admitted carrier inputs (the current NARN release for the US and Canada) and used inside the project. Every receipt and claim may cite them. For Mexico, provisional source-local internal identities and footprints are kept until the MF-16 overlap census (§12.6 A7) authorizes cross-source lineage; receipts name the source, revision and provisional identity status. The external identity contract still waits for DR-1.
- Public exports cite `(SourceKey, release)` alongside any internal ID. They carry `IdContract::InternalOnly` until GATE-NET-IDFREEZE passes. Then an ADR publishes the identity contract v1.
- **Why defer.** B1's evidence for stability is one release pair whose old copy has an uncertain vintage (B1 §10; A-NET-7: vintage gap 3.65–5.72 yr). Publishing an identity contract that later breaks costs every downstream user, and a freeze is expensive to reverse (MOR Changeability). Minting now costs nothing to change internally.
- **The second replay** must cover delayed changes, splits, closed components and geometry edits (B8 §1.1). The next NARN release captured by weekly polling provides it. **Dated fallback (DESIGN; r6b, R6 fresh-eyes #5).** If no new NARN release has been captured by M3 − 8 weeks, GATE-NET-IDFREEZE is judged on the single-release replay. Its receipt and the published contract are labelled `SingleReleaseReplay`, and every other criterion still applies, including the independent precision audit. The second replay then runs when a release arrives, and a failure there reopens the contract under DR-1. (Was: no date, so the M3 exit through BD-0242 waited on an external publication.)

**Metrics, reported separately (C-B1-03).**
- **ID persistence** = |old IDs present in new| / |old IDs|.
- **Jaccard** = |A ∩ B| / |A ∪ B|.
- **Independent match precision** = correct matches / matches, on a labelled sample drawn independently of the matcher.

The Iowa figures are an Iowa baseline only. Confidence transfers to another territory only after held-out link, track and role identity has been scored there.

**Lineage potency fixtures (PO-NET-14).**

| Fixture | Construction | Expected (FACT arithmetic, C-B1-03) | Pass |
|---|---|---|---|
| F-LIN-1 | Replace 5% of IDs with fresh IDs in an equal-size copy | Jaccard = 0.95/1.05 = **0.9048** (not 0.95) | Harness reports 0.9048 ± 0.0001. Geometric lineage recovers ≥ 99% of renumbered arcs (TARGET, T-NET-1, was B1 T-001) |
| F-LIN-2 | Replace 6% of IDs | Jaccard = 0.94/1.06 = **0.8868** < 0.90 | KILL-NET-2 fires, geometric lineage becomes primary, and recovery is still ≥ 99% (TARGET) |
| F-LIN-3 | Labelled parallel-track and shared-terminal sample with deliberately plausible wrong candidates 5–15 m away (the existing 100–500 m displacement fixture cannot test this). Permanent controls (r4): two adjacent 1 km old arcs and one 2 km successor; and a persistent source key with a changed alignment. Permute old and new input order | Report measured precision. The first control forms one `Merge`; the second requires an evidenced `Realign` with a new geometry version, or an unresolved disposition | Track and role precision each ≥ 95% (TARGET) per territory. Two one-sided rekeys, reused offsets on changed geometry and order-dependent acceptance fail |
| F-LIN-4 | A parent and a subsidiary in one corporate group holding different roles on adjacent spans | Two parties, two rights | No alias merges them; each right keeps its holder |
| F-LIN-5 | Delayed-update fixture: right effective January 1, March release stale, September first report; plus one real instrument-dated change paired with its first-reporting release. Variants: a stale prior release, a future-effective record, an intervening reversion (repeated transition) and a long-lag case | The true date is inside `valid`. An open bound where a dated witness is absent; an exact retrospective date where a valid instrument supplies it. On the historical record cut, neither later evidence nor the corrected claim appears early | PO-NET-7 |
| F-LIN-6 | Closed three-edge component with degree 2 everywhere; one source edge reversed; ingest order permuted | One `Closed` link; identical Merkle root across variants | PO-NET-12 |
| F-LIN-7 (new, r2) | (a) A single source self-loop; (b) two parallel arcs whose endpoints are both degree 2; (c) one source arc cut at an internal anchor into two links in the same release. Each input reversed and permuted | (a) one `Closed` link with a defined orientation; (b) two links, never one; (c) two distinct birth keys and IDs | Distinct IDs, preserved topology and replay-stable measures (PO-NET-12) |

### 12.10 Interfaces

| Consumer | Reads | Through |
|---|---|---|
| §13 Fieldbook | Meso carrier, `AttrState` per attribute, constraints, Form 71 point claims on (link, s) | `Ledger::claims(subject, attr, as_of)`; writes `NetworkBeliefSpec` and ensembles back as Latent specs, never as claims |
| §15 Train Sheet (and Timetable) | Meso and macro projections; realizations | `Projector::project` with a receipt; Train Sheet mints its scenario-local resource IDs from `SpanRef`s (CF-01) |
| §14 Test Track | Real topology for the inference battery (one of two topology families, CF-04) | Open meso projection; never ShareAlike or Private. Test Track binds the immutable `ProjectionReceipt` and verifies the graph bytes against its `merkle_root` (§14.3 `TopologySpec::NarnInference`; r4). The receipt's `topology_lineage` records the inherited real adjacency, separately from the synthetic hidden state |
| §16 Trip Plan, §17 Hump, §22 Tariff | Dated service options with operating legs (operating and commercial carrier, span versions, instrument or rule receipt, time window), handoff witnesses, evidenced permission and scoped repair references (was "the physical path, the candidate handoffs…"; r2) | `RightsView` consumes Gauge's cut (§6.3 `AsOf` plus `NetSelection`) and §26's applicability checks. PO-NET-17 tests alternative paths, carrier-specific handoffs, expiry and the Mexican paso/arrastre swap |
| §15 Train Sheet, §16 Trip Plan (routing) | The dated traversal projection: traversable, unavailable and unresolved spans and connections on the requested cut (§12.6 A3) | Same projection receipt; routing never reads coverage-graph adjacency (PO-NET-13) |
| §18 Section Gang | Versioned physical spans (`SpanRef` over `LinkVersionRef`) | Section Gang owns asset IDs and their span mappings (CF-01); its mappings bind to the geometry-version reference and move only through the §12.6 A2 overlap map |
| §21 Yard Check | Aggregate supports (`CountyPartyMonth`, `CarrierYear`, `StatePartyYear`) and point claims | Support algebra (B1 §9.2): train-miles and train-hours extensive; speed intensive, aggregated as a ratio of sums, total train-miles ÷ total train-hours (49 CFR §1250.2(a)(1) for EP 724; equal to the distance-weighted harmonic mean of segment speeds), following D2 §8.3's counting-basis guard and D2 §10.2's EP 724 known answer (100 mi in 2 h plus 100 mi in 5 h gives 200/7 mph, not 35 or 700/29); track class ordinal-min (r4; was "time-weighted harmonic", which gives 700/29) |
| §26 Rule Book | Instruments (dockets, CTA orders, concessions) referenced by `Right.instrument` | `InstrumentRef` is owned by §26 |
| §31 Cab | Render rule: knowledge states, never invented numbers | PO-NET-6 |
| §16 Trip Plan (§16.6 path oracle), §15 Train Sheet (§15.11 `Construct`, §15.18), §25 AFE (§25.5 step 3) | Out (r6b, R6 fresh-eyes #4): a pinned projection with one `InfraSpec` overlay of proposed spans, units, rights and an in-service date applied | `Overlay::apply` → `OverlaidProjection`, bound to the base receipt and the `InfraSpecRef` (§12.5); the overlay never writes Roadbed |

### 12.11 The discriminating experiment

**Claim under test.** The ledger-plus-carrier design (H-003 amended) is worth its cost compared with the flat alternative: FRAARCID-keyed tables plus a release-diff log (H-001 + H-011), which KILL-NET-1 would fall back to.

**Experiment E-NET (M0–M1, about 8 agent-days).** Replay the 2021→2026 release pair, then the first new release captured by polling, through both arms. Measure:
- orphaned claims after replay;
- false joins on the F-LIN-3 labelled sample;
- coverage of true dates on F-LIN-5;
- coverage of closed components on F-LIN-6;
- point-conflation results in Iowa, North Carolina, Washington and Illinois (T-NET-2, was B1 T-002), with the crossing and yard linkage denominators (R001);
- the scope-matched R-1 702/700 parity residuals and their coverage denominators (ID-40);
- engineering cost from the delivery log.

**Predictions.**
- Arm H-003 leaves about 55–85 orphaned claims against 11,000–17,000 for a carrier without lineage (GB-NET-1).
- The flat arm cannot represent sub-arc spans (crossings, mileposts and sidings inside one arc) or closed components without adding the same machinery.

**Kill.** If the flat arm matches on orphans and false joins, costs less than half as much, and no M1–M3 deliverable needs cross-release identity or sub-arc spans, KILL-NET-1 fires. Licence lanes are kept either way.

### 12.12 Assumptions

| ID | Assumption | Basis | What breaks if false |
|---|---|---|---|
| A-NET-1 (was B1 A-001) | Links ≈ arcs − information-free degree-2 merges; Iowa ratio 0.840; North America ≈ 2.54 × 10⁵ links | EV-006 | Meso size; no design change |
| A-NET-2 (was B1 A-002) | US macro links 18,836; × 1.285 for North America → 2.4 × 10⁴ | B1 §6 | T0 screen size |
| A-NET-3 (was B1 A-003) | Geometry 425,915 km → 3.09 × 10⁶ vertices → 49 MB | EV-017 | None material |
| A-NET-4 (was B1 A-004) | Ledger ≈ 8.98 × 10⁶ claims × 160 B ≈ 1.44 GB Open; SA lane 1,055,573 OSM features × 5 claims → 0.84 GB; ≈ 3.3 GB total, ≤ 10 GB with indexes. 160 B/claim is a DESIGN target | B1 §6 | Storage (§35) |
| A-NET-5 (was B1 A-008) | OSM map matching takes about 142 core-seconds (142 s on one core). The former "≈ 4 s on 36" assumed an idealized dedicated 36-way allocation; the host is 36 physical cores, heavily shared (load ~200 on 2026-11-27), so wall time is HYPOTHESIS until measured on a scheduled allocation (ID-44; MF-4) | B1 §6 | S7 cadence |
| A-NET-6 (was B1 A-009) | NAD83(2011), NAD83(CSRS) and Mexican ITRF2008-based coordinates agree within 2 m, against NARN's 12.2 m at 90% | B1 §6 | Border snapping; RC-106 refusals |
| A-NET-7 (was B1 A-010) | Re-ID 0.087–0.136 %/yr; reclassification 0.22–0.34 %/yr; RROWNER1 change 1.4–2.2 %/yr; TRKRGHTS1 1.5–2.3 %/yr | EV-004 over a 3.65–5.72 yr gap | Lineage queue size; GB-NET-1 |
| A-NET-8 (new, C-B1-02) | Anchorless closed components, self-loops and parallel arcs are rare in NARN | **Unverified** (C-B1-02) | If common, closed links dominate a class of yards or loops; census at GATE-NET-CARRIER |
| A-NET-9 (new, C-B1-01) | A reporting-lag distribution can be characterized for some (source, change kind) pairs from instrument-dated changes, and for a few of them an *enclosing* limit can be justified | HYPOTHESIS | If not, every rights-change `start` (r6; was `from`) with a dated new-state witness stays `NotAfter`, and without a dated witness it stays `Open`; hindcasts use first-known time only. A fitted quantile alone never yields `Between` |
| A-NET-10 (was B1 A-011 in part) | The Horizontal Map Layers guideline is the right reading of ODbL for comparison-based curation | B1 EV-013 | LIC-3/LIC-5 may over-restrict; counsel memo OPEN-NET-12 |

### 12.13 Galaxy-brain cards

**GB-NET-1 · Lineage is cheaper than orphans (was B1 GB-NET-1).**
- **Equation.** O = N[1 − (1 − p)^k]: orphaned claims after k releases, with per-release re-ID-or-split probability p.
- **Substituted (illustrative).** N = 4.24 × 10⁶ NARN claims, k = 3 and p from A-NET-7 give 11,000–17,000 orphans without lineage. With lineage, only the unresolved fraction orphans: O′ ≈ 55–85.
- **Intuition.** Each orphan is a silent hole in a hindcast. Lineage converts holes into audited transfers.
- **Assumptions.** A-NET-7 rates hold beyond Iowa and the old copy.
- **What would flip it.** Measured re-ID and split rates are an order of magnitude lower on the second replay, *and* no deliverable needs sub-arc spans (KILL-NET-1).

**GB-NET-2 · Regenerate, don't store (was B1 GB-NET-2).**
- **Equation.** Storage S = N_lat × R × b; regeneration time T = N_lat × R × c / P.
- **Substituted (illustrative, A-INF-7, was B1 A-006).** N_lat = 8.3 × 10⁵, R = 100, b = 16 B gives about 1.3 GB. The assumed c = 2 µs gives N_lat × R × c = 166 core-seconds for the full illustrative 100-member batch. B1's "P = 36 → 4.6 s" divided that by an idealized dedicated 36-way allocation; it is not a measured regeneration time for one 13 MB member. Measured build, sample and I/O costs are recorded on the scheduled allocation (MF-4; ID-44), and incremental builds are measured separately from the cold build (§12.3).
- **Intuition.** A projection that regenerates cheaply needs no storage authority, so it cannot drift from the ledger.
- **What would flip it.** Realizations need MCMC (about 40 min each, B1 §9.13). Members are then cached by `SpecHash`, still not as authority.

**GB-NET-3 · Share-alike is reachability (was B1 GB-NET-3).**
- **Equation.** tainted(a) = ∃ path from an ODbL snapshot to a in the read-set graph.
- **Substituted (illustrative).** In B1's illustrative 40-artifact trace, 30 of 40 artifacts (75%) are reachable from an ODbL snapshot.
- **Intuition.** Taint spreads through what a principal *could* read, so it is a graph property, not a row property. Per-row tags (H-008) cannot see it. The design decision this supports, physically separate stores rather than row tags, and its reasons are stated where the lanes are defined (§11.6).
- **What would flip it.** A counsel memo (OPEN-NET-12) holding that read access without extraction is not a derivative database. LIC-3 would then narrow to the values actually used.

**GB-NET-4 · Polling faster makes the naive bracket worse (new, C-B1-01; not B1's GB-NET-4, which is GB-INF-1).**
- **Equation.** Suppose a change appears with reporting lag L, the true date is uniform within a release interval of length Δ, and lag is constant. Then P(true date ∉ Between(p_k, p_{k+1})) = min(L, Δ)/Δ.
- **Substituted (illustrative; L is not measured).** With L = 60 days: weekly polling (Δ = 7 days, B1 §9.5) gives P = 1, so every naive bracket is wrong. The 2021→2026 pair (Δ ≈ 4.5 yr ≈ 1,640 days) gives P ≈ 0.037.
- **Intuition.** A narrow bracket looks precise, but it measures the poller, not the railroad. Only an applicable instrument, or dated witnesses with a justified enclosing lag limit, says anything certain about when the change took effect; a fitted lag quantile gives a statistical estimate, not a bound.
- **Assumptions.** Constant lag. A lag distribution gives E[min(L, Δ)]/Δ instead.
- **What would flip it.** A source that publishes effective dates with its records. NARN has no date field (W1).

### 12.14 Proof obligations, gates and kills

**Proof obligations** (PO-NET-1…11 were B1 PO-NET-1…11; PO-NET-7 is amended; PO-NET-12…16 are new; PO-NET-17…18 added r1). Each Verification cell starts with its milestone and the bead that proves it, so no gate is filed before its evidence exists (r3). "No bead yet" means §45 must wire a proving bead into the closure of the bead that files the named gate.

| ID | Statement | Verification |
|---|---|---|
| PO-NET-1 Licence firewall | For every Open artifact, the Merkle root is identical when ShareAlike and Private stores are absent and when their contents are randomly perturbed | **M0, then every CI run (BD-0041).** CI metamorphic test plus a mutation fixture and a human-session fixture (T-NET-3, was B1 T-003) |
| PO-NET-2 Replay determinism | Same snapshots, recipe versions, attestations and seed ⇒ identical carrier, claims and projection roots (D0 carrier and claims; D1 float projections) | **M0 (BD-0041).** Golden hashes on two machines |
| PO-NET-3 No orphans | After each admitted lineage replay, every claim on a prior link resolves to a checked current span or an explicit `Retire`. Pending components keep their old support and block the affected lineage promotion until resolved (r4) | **M0 (BD-0041; input to GATE-NET-REPLAY).** The S2 ledger check and the F-LIN-3 component controls on the 2021→2026 replay, then on each release |
| PO-NET-4 Span-transfer conservation | Under exact repartition (`Split`, `Merge`, `Rekey` on unchanged geometry), length and track-miles are conserved within 1 mm per link. A measurement change (resurvey, `Realign`) is a geometry revision with its own residual, not a conservation failure; other extensive quantities follow their admitted allocation rule and quantity-specific units | **M0, exact-repartition part (BD-0041, inside BD-0042's closure because GATE-NET-REPLAY names it; r6, was "no bead yet").** Property test of length and track-mile conservation under `Split`, `Merge` and `Rekey` on the 2021→2026 replay, plus a resurvey fixture that must not be reported as a conservation failure. **M1 (BD-0078).** Allocation-rule quantities and transform lookups. (Was proved only by BD-0078 at M1, after the M0 gate that names it) |
| PO-NET-5 No synthetic leakage | No `Realized<T>` reaches a `Record` view or an export as a non-Synthetic claim | **M1 (BD-0078).** Type-level and golden test |
| PO-NET-6 State rendering | Queries on `NonIdentifiable`, `Unknown` or `Conflicted` attributes return the state, never a number | **M2, query and e2e part (BD-0192).** The continental scenario renders each state through the Roadbed query and the structured report rows. **MCP and TUI part (BD-0214, WP-42).** The surface contract tests run when those surfaces exist (WP-42 is not upstream of BD-0192); BD-0192 does not prove that part (r4; R3 fresh-eyes §1.5 #8) |
| **PO-NET-7 Sound valid time (amended per C-B1-01)** | (a) each endpoint of `valid` is checked against its own basis (r6): `Exact` only with an operative, applicable instrument, and a date-only instrument endpoint is D2 §6.3's calendar-resolved `Between`; (b) `Between` on a release-diff change only with `ValidBasis::LagBounded`, dated state witnesses at both ends, a supported transition assumption and a `LagBound` whose assurance is a justified enclosing limit (never a fitted quantile); (c) metadata-only observations leave validity `Open`; (d) a publication bracket appears only in `FirstKnown`; (e) on F-LIN-5 and its variants the true date lies inside `valid` | **M0 (BD-0041; the M0 ledger carries `NetTime` on every claim).** Ledger lint over every claim, F-LIN-5's base case, a historical-cut replay before and after instrument admission, and the r6 endpoint fixtures (§12.6 A3: the 10:00 handoff round trip; an instrument start with an observation-bounded end). **M1 (BD-0078).** F-LIN-5's future-effective, repeated-transition and long-lag variants with the A3 lag study, and the hindcast fixture rerun |
| PO-NET-8 No color laundering | Composite color ≤ weakest input; Form 71 ↔ NARN agreement cannot promote color until OPEN-NET-13 (was B1 AN-002) is resolved | **M1 (BD-0078).** Property test on fs-evidence `compose` semantics (`color.rs:848`) |
| PO-NET-9 Admissibility | Ordinary recipe read-sets exclude quarantined inputs. Only the explicitly named LIC-9 census (T-NET-10) can read its quarantined fields, and it emits only the authorized, terminal count report. Excluded inputs reach neither path. LIC-9 tags never reach a claim | **M1 (BD-0078).** Manifest check; a capability mutation that tries to feed the census output or a quarantined field into an ordinary recipe must fail |
| PO-NET-10 Constraints honoured | Every realization satisfies hard aggregate constraints within declared tolerance, where a hard enclosure is justified (compatible population, vintage, ownership/operation class and additive measure; HC-5). Otherwise the filed aggregate (e.g. R-1 Schedule 700 totals) enters as a scoped observation with its discrepancy | **M1 (BD-0078, with BD-0162's sampler test).** Sampler property test (§13) |
| PO-NET-11 CRN under lineage | After a split, paired draws on spans outside the split keep correlation ≥ 0.99 | **M1 (BD-0078).** Paired-realization test |
| **PO-NET-12 Canonical closed links (C-B1-02; amended r2)** | Normalize each anchorless component and self-loop canonically and preserve parallel arcs individually (§12.6 A1 steps 3–4). The carrier Merkle root is invariant under reversing any source arc and permuting ingest order. Distinct birth keys produce distinct internal IDs (was "every anchorless component, self-loop and parallel arc yields exactly one link per arc chain") | **M0 (BD-0041; GATE-NET-CARRIER's closed-component census needs it; r6, was "no bead yet").** F-LIN-6; F-LIN-7: a self-loop, two parallel arcs with degree-two endpoints, and two links cut from one source arc in the same release, each reversed and permuted. Check distinct IDs, preserved topology and replay-stable measures; randomized metamorphic test |
| **PO-NET-13 Carrier coverage (C-B1-02)** | Every in-scope source interval has projected coverage with accounted multiplicity: `CarrierCoverage.covered_mm` (an interval union) = `source_arc_mm` for in-scope arcs, computed on the projected carrier; checked separately from NARN-parity. Coverage is separate from dated traversability (r2) | **M0 (BD-0041; GATE-NET-CARRIER names it; r6, was "no bead yet").** Receipt check; a fixture where parity passes and coverage fails must fail the gate. Plant equal-length duplication plus omission, an arc reversal, a seam-crossing loop span and a same-ID geometry revision: historical offsets stay stable and the coverage mutants fail. **M1 dated-traversal extension (r2; BD-0078).** A removed shortcut and an unsupported turn across a diamond stay represented in coverage but fail routing at the affected cut; a prior in-service cut keeps the shortcut where evidenced; a railbanked alignment can enter an explicit restoration scenario without becoming traversable in the record view |
| **PO-NET-14 Lineage potency (C-B1-03)** | F-LIN-1…F-LIN-4 pass; persistence, Jaccard and match precision are reported as three separate numbers per territory | **M0 (BD-0041; GATE-NET-REPLAY names it; r6, was "no bead yet"), then each release under GATE-NET-LIN.** Fixture battery: F-LIN-1, -2 and -4 on the 2021→2026 replay, and F-LIN-3 on each territory with a labelled sample (Iowa at M0; IA, NC, WA and IL with GATE-NET-PT at M1) |
| **PO-NET-15 Affiliates distinct (C-B1-03)** | No `MarkAlias` or lineage step merges two parties linked by `PartyRelation`; rights keep their holders | **M0 (BD-0041; M0 rights parity already uses parties; r6, was "no bead yet").** F-LIN-4 and a property test; BD-0078 re-runs the property test at M1. The held-out-merger potency check is reported separately at M1 (GATE-NET-PARTY; r6, was "held-out-merger consistency") |
| **PO-NET-16 Rights parity (was "Rights reconciliation"; ID-40)** | Every expected respondent × state cell has a scope-matched Schedule 702 residual with a residual class, or an explicit unsupported disposition. Schedule 700 system and class cells keep their own scopes and residuals; filed arithmetic is reproduced first. Cells are computed by §12.7's NARN → R-1 mapping (class, road and track cells, respondent table, state assignment, denominator and filing-year pairing; r5) | **M0 (BD-0041).** Parity report in the M0 receipt; plant an extra main track, foreign mileage and a wrong operating class in otherwise plausible totals. Known answer (r2): BNSF 2025 Schedules 700/702 (§12.7); plant double-counted Canadian mileage, fractionally allocated Schedule 700 joint length and owned-but-unoperated road in Schedule 702's operated column. Mapping controls (r5): a TRACKS = 3 arc must add its length once to (c) and (d) and once to (e); a parallel-arc pair with one-road evidence must not double (c), and one without it must appear in the residual; a `CPKC` arc with no scope evidence must land in the respondent-attribution residual, never in either filing; a respondent mark in TRKRGHTS on an arc it also holds in RROWNER must not enter class 5 |
| **PO-NET-17 Rights query (new r1; amended r2)** | `RightsView` separates physical connectivity, candidate handoff and evidenced permission, searches operating legs on the dated traversal projection, and names the missing or conflicting predicate | **M0 (BD-0041).** The same physical path supports overhead transit, refuses local service and admits only the evidenced handoff; a diamond yields no handoff; the Mexican paso/arrastre swap changes the crew and haulage-cost owner. Added r2: a shorter overhead-only route versus a longer local-service route; the longer route's handoff evidence removed (unresolved); a right expired before one leg (that leg named). Added r6: the destination-only substitution on one admitted span (rights query "Endpoint binding"), rerun at M1 by BD-0310. This evidence, as a frozen projection of the §12.7 operating-leg witness, feeds D5 §16's PO-PLAN-1 rights fixture on the real network (tenant trackage, host haulage, overhead used for a local move, a right expiring before entry; r4, I3 hand-off) |
| PO-NET-17 Canadian fixture extension (r2; s.111 witness r3) | The rights receipt binds the CTA s.111 interchange witness, statutory radial eligibility, any applicable s.127(4) order and the rate-zone inputs independently (§12.7) | **M0 (BD-0041), as rule-receipt fixtures on §26's M0 stubs; the full §26 evaluation path reruns them at M1 (r5, R4 fresh-eyes #6 scope note).** On synthetic geography, a point 28 km radially from an eligible interchange whose siding lies wholly 43 km away by terminal-carrier track reaches zone 4B when the other predicates hold (RIR s.7: inside the 30 km radius, outside zone 4A's 40 km track limit). The adjacent 39–43 track-km siding must reach zone 4A, and a centroid-only or far-end-only implementation fails the pair (r5, §12.7). Swapping the two distances must change or refuse the result. Add a nearer connected junction with no evidence of car-holding capability: it stays a candidate with a missing s.111 predicate, and the farther witnessed interchange governs. Exercise a dated Agency finding as a positive case, a radial interval that straddles 30 km, and a case-specific deeming order for a different shipper |
| **PO-NET-18 Linkage denominators (new; R001, ID-48)** | Every projection receipt reports `LinkageDenominators` per object kind (crossing, milepost, bridge, yard), source, vintage, country, state and region, with precision on an independent sample | **M0 (BD-0041)** for the receipt fields and the two planted cases on the Iowa baseline; **M1** per state with GATE-NET-PT (BD-0077, BD-0079). Receipt check; a grade-separated crossing near a line and a yard centroid near several tracks must not be counted as linked |

**Gates**

| Gate | When | Pass criterion (TARGET) | On fail |
|---|---|---|---|
| GATE-NET-LIC (was B1 GATE-NET-LIC) | Every CI run from M0 | PO-NET-1 holds; the mutation fixture fails as designed | Block merge |
| GATE-NET-CARRIER (was B1 G-NET-CARRIER, S1; moved from M1 to M0 per spine §9 "carrier coverage"; ID-35) | M0 exit | Per enrolled country, cite the exact NARN lines-and-nodes manifest, its coherence disposition and admitted support (§11.4; r5). Geodesic vs MILES ≤ 0.5% on ≥ 99% of arcs; projected-carrier coverage 100% (PO-NET-13); no zero-length links; closed-component census recorded with canonical closed links (PO-NET-12); NARN parity bit-exact as a *separate* check. A `StructuralOnly` set can pass these captured-support checks under the §11.4 "M0 exact pin" ceiling | A US failure blocks M0 exit. A CA or MX failure yields the US-only fallback, with a coverage disposition filed for each omitted country (§43.5; r5, was "M0 does not exit; restrict to US if CA/MX fail") |
| GATE-NET-BUILD (was the time clause of B1 GATE-NET-CARRIER; T-NET-9, was B1 T-009) | M1 (BD-0079) | Cold continental carrier build ≤ 10 min and ≤ 10 GB on a registered scheduled 36-core allocation (MF-4; the host is 36 physical cores, heavily shared, load ~200 on 2026-11-27; never assume dedicated cores, ID-44). Pin input bytes and benchmark scope. File elapsed time and core-seconds per build (ID-44), memory and index/storage measurements, effective allocation and host load. Warm and incremental builds are measured separately and must give equal receipt roots. The wall-time target is HYPOTHESIS until T-KERN-1 has run on a scheduled allocation | Profile the binding stage; retain the admitted US M1 build, and record continental coverage and performance gaps |
| GATE-NET-REPLAY (spine M0 "identity replay") | M0 exit | 2021→2026 pair replayed; PO-NET-3, PO-NET-4 (its M0 exact-repartition part) and PO-NET-14 green; three metrics reported | M0 does not exit |
| GATE-NET-RIGHTS (spine M0 wedge) | M0 exit | PO-NET-16 (Rights parity) report exists with filed arithmetic reproduced; every residual classified or given an unsupported disposition; unexplained system residual per Class I ≤ 5%, with per-state and absolute residuals reported so offsetting errors stay visible. The gate runs on OPEN-NET-16's default: dispatching stays an undifferentiated NARN role candidate, and US and Canadian haulage stay class III with a `Known` value only in the Private lane, so the OPEN does not block this M0 exit (r4, CO3-10 (4)) | Rights claims rendered `Conflicted` for unexplained cells |
| GATE-NET-LIN (was B1 G-NET-LIN, S2) | Each NARN release (BD-0079) | ≥ 99.5% of arcs auto-resolved by A2 steps 1–4; the rest attested within 2 weeks; 0 orphans (PO-NET-3). Iowa baseline 98.3 / 1.2 / 0.18 / 0.31% (B1 §9.9). Measured by the lineage resolver report, with its component counts | Hold the release ingest; human queue |
| GATE-NET-PARTY (was B1 G-NET-PARTY, S3) | M1 | Per state in IA, NC, WA and IL, require ≥ 95% crossing-to-span mark agreement (B1 T-008 and EV-009) and zero affiliate merges. Freeze the eligible linked Form 71 report and NARN span pairs before applying the dated source-namespace crosswalk. The numerator counts pairs whose normalized reporter mark resolves to one of the normalized span holders (RROWNER1–3, TRKRGHTS1–3); enrolled unresolved pairs count as nonmatches. File the numerator, denominator and exclusions, the raw-mark and group-rollup diagnostics, and the independently labelled legal-party, role and held-out-merger (potency) checks separately. A mark-agreement pass grants no scoped right. EV-009's Iowa proxy was 59.6% raw and 89.5% with B1's 9-row alias table, below the retained TARGET: the gate is expected to fail until the alias work lands (ID-38). (r6, R6 review B item 7; was "the ≥ 95% consistency TARGET" beside four separate denominators, with no named deciding statistic) | Rights by mark rendered `Conflicted`; widen the alias evidence |
| GATE-NET-PT (was B1 GATE-NET-PT, S4) | M1 | Per state (IA, NC, WA, IL), on eligible crossings: ≥ 97% linked within 30 m; ambiguity ≤ 1% outside terminal areas and ≤ 5% inside them, under the §12.6 A5 search radius, ambiguity rule and terminal-area definition frozen before M1; the T-NET-2 potency test flags ≥ 95% of displaced crossings. **For publication (r3; DESIGN TARGET):** ≥ 95% of the 200-per-state precision audit independently verified correct at the requested support, in each enrolled terminal and nonterminal stratum. The frame, seed and draw rule are committed first and the sample is drawn from issued links (§12.6 A5); unresolved cases stay in the verification denominator, and a small stratum is censused under the preregistration or left unqualified. Report its uncertainty. (Was: "the precision audit sample (200 per state) is reported", so the gate could pass with poor independent accuracy.) `Conflicted` recorded; suspect speed fields flagged per field under the versioned Form 71 instructions (no-traffic zeros and 1 mph values are not refused as rows); crossing and yard linkage denominators reported (PO-NET-18). BD-0079 and §40 consume the same per-state, per-stratum receipt | Retain the mapping diagnostics. Withhold the speed or trains layer for a failing or unresolved state, and any finer-support result that lacks its own precision receipt (was "No published speed or trains layer for failing states") |
| GATE-NET-BORDER (was B1 G-NET-BORDER, S6; this row is the authoritative text, r2) | M1 (owner: Roadbed WP-08, BD-0077 build and BD-0079 verdict; a later rerun is a refresh under this gate) | All of: (1) the two-way MF-16 census (§12.6 A7) is filed before any Mexican identity authority is chosen, by NET class, at the 30 m match tolerance with 20 m and 50 m sensitivities; (2) **pass threshold:** forward coverage of NARN Mexico main track (NET = M; 9,917 mi in the pinned B1 release) by ATTRAPI vía férrea is ≥ 95% at 30 m (T-NET-11, was B1 T-011); other NET classes and the reverse (ATTRAPI-to-NARN) coverage are published separately with no threshold; (3) each international `BNDRY` node of the pinned NARN release (32 in B1's release) has a recorded disposition, matched across with connectivity checked or unmatched with its reason; the count is a pinned-release figure, not a pass threshold; (4) the review sample (all border candidates, up to 100 ambiguous or unmatched candidates and up to 30 accepted nonborder components, §12.6 A7) is reviewed by someone other than the matcher's author, and the receipt files accepted and disputed sample denominators and the endpoint-continuation potency result (r5); (5) the identity authority is documented by admitted support, listing the admitted unique correspondence behind each cross-source identity transfer (r5; proximity coverage alone transfers no identity). DR-1 still governs the external identity contract | Publish source-specific and aggregate coverage with explicit unresolved joins. Mexico meso stays on provisional source-local identities, labelled, including on disputed or unsupported components (r5); where ATTRAPI coverage fails the threshold, the Mexico meso projection is built from NARN only and labelled so (the §40 fallback wording, now merged here); unmatched or unlicensed links stay out of the operational projection |
| GATE-NET-LRS (was B1 GATE-NET-LRS, S5) | M2 | Per country: monotone ≥ 95%; held-out residual p90 ≤ 0.05 mi; equation recall ≥ 90% on planted equations (T-NET-7, was B1 T-007; its denominators, held-out set and label source are inlined in §12.6 A6, r6b, R6 fresh-eyes #5) | Milepost views `Estimated`; agents get (link, s) only |
| GATE-NET-IDFREEZE (new, DR-1) | After the second release-pair replay; not before M2. If no new NARN release is captured by M3 − 8 weeks, judged then on the single-release replay, labelled `SingleReleaseReplay` (§12.9; r6b, R6 fresh-eyes #5) | Replay covers delayed changes, splits, closed components and geometry edits; F-LIN-1…6 green. A pre-registered independent precision audit meets the ≤ 0.5% point and ≤ 1% one-sided 95% upper false-join targets at the scope of the external contract (F-LIN-3 is one stratum). Report grouping, unresolved matches and the eligible denominator. **FACT (arithmetic).** With zero false joins in n independent cases the exact one-sided 95% upper bound is 1 − 0.05^{1/n}: about 1.49% at n = 200 and just under 1% at n = 299, so the audit needs ≥ 299 independent cases; correlated cases or observed false joins need a larger or different design | Keep `IdContract::InternalOnly`; replay the next pair or extend independent labelling |
| GATE-NET-OSM (was B1 GATE-NET-OSM, S7) | M3 (BD-0238) | Per country: ≥ 95% of `usage=main` length within 20 m of an Open meso link (B1 S7); switch precision ≥ 95% on n = 200. Measured by the OSM audit in the ShareAlike lane (OD-09). **Label frame (r6b, R6 fresh-eyes #5).** Switch precision (B1's switch-to-span precision) is US-only at M3. The frame is a seeded draw of 200 OSM `railway=switch` nodes on the pinned extract. A reviewer who did not run the audit adjudicates each against NAIP 60 cm imagery (SRC-US-020): is the switch there, and does it join the spans it is mapped to? Unresolved nodes count as wrong. Canada and Mexico have no admitted imagery frame, so their switch-precision part records `NotRun` (cause: no label frame), OSM micro admission there stays withheld and the synthetic fallback applies. A pass admits the micro projection from OSM in that country, and feeds OD-04 | Withhold OSM micro admission there and exercise the labelled synthetic Open micro projection as the M3 fallback (§12.6 A8, §40.1). KILL-NET-3 is judged separately against its own thresholds: at 92% switch precision and 90% main coverage the gate fails, the synthetic fallback applies and the kill does not fire (r6, R6 review B item 8; was "KILL-NET-3 for that country", whose lower thresholds left that case without a disposition) |
| GATE-NET-IDENT (was B1 GATE-NET-IDENT, S8; one row, owned here; §13 supplies the evidence) | M3 (run by BD-0237 through the §21.4 `ident` study runner, filed by BD-0238; r5, CO4-I6-1) | T-NET-4 and T-NET-5 (was B1 T-004, T-005) done, each filing its artifact (r5, inlined from B1 so no reader needs it): **T-NET-4** a per-country passing-siding class receipt, inferring presence, ends and usable length from NARN `NET=S` chains, degree-3 junctions, Form 71 siding-track counts and the R-1 700 passing-track constraint, and scoring recall and precision of presence, length error, 80% length-interval coverage and κ against public holdouts never used in fitting (the GATE-INF-SIDING NAIP labels, state DOT layers whose licence admits it, EIS siding tables, CRISI/RAISE analyses), with the verdict and the hidden-20%-of-`NET=S` potency recall; **T-NET-5** a signal-layout census on 10 sample subdivisions, comparing prior-predictive and posterior spread of block boundaries from every admissible Open-lane observation (Form 71 signalization, Form 54 method of operation, FRA PTC route-miles), whose potency control is that the same pipeline shows κ < 0.8 for crossing-level control method. Every attribute family classed (§13) with §21.4 identification certificates: a certified enclosure, structural certificate or exhaustive finite check for each point-like report, a paired witness for each ambiguity, and `Unresolved` where the search or sampler budget stopped | Classes default to III |

**Kills** (KILL-NET-1…5 were B1 KILL-NET-1…5)
- **KILL-NET-1 (H-003 complexity).** At the end of M1, the ledger and projection path costs more than 2× a flat FRAARCID table for the same deliverable, *and* no M1–M3 deliverable needs cross-release identity or sub-arc spans. Action: collapse to flat tables plus a diff log. Lanes are kept.
- **KILL-NET-2 (footprint-by-ID).** Any release has FRAARCID Jaccard < 0.90 against its predecessor. Action: geometric lineage becomes primary for that release. F-LIN-2 proves the trigger fires.
- **KILL-NET-3 (OSM micro).** On the eligible per-country GATE-NET-OSM audit, switch precision < 90% or `usage=main` coverage within 20 m < 80%. Action: the micro projection there is synthetic (Open), and the failed OSM candidate retires from operational consideration at that audited scope. A miss between the kill and gate thresholds leaves the ShareAlike candidate available for further audit (r6; was "micro precision < 90% or `usage=main` coverage < 80%", with no audit or scope named).
- **KILL-NET-4 (estimates).** A claimed estimate fails its registered scope's identification or predictive-use requirement (§13.7, §21.4). Action: expose a supported rollup, a bounded state or a scenario axis (§13, PO-INF-3). κ > 0.8 on the holdout is an investigation trigger with no independent authority over identification.
- **KILL-NET-5 (metrics exception).** The owner or counsel holds that OSM-comparison metrics are themselves a share-alike problem. Action: LIC-8 is removed.

### 12.15 OPEN items

| ID | Question | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-NET-1 (was B1) | Historical NARN releases (DataLumos, Source Cooperative, BTS) | Roadbed lead | Search archives (1 day); register as `Retrieval::Archive` with `reconstructed = true` | Only the 2021 copy and polled releases |
| OPEN-NET-2 = **OD-09** | OSM operating-tag quarantine | Owner | After the T-NET-10 census (was B1 T-010): quarantine all, admit imagery- or survey-sourced values, or exclude entirely | Quarantined (LIC-9) |
| OPEN-NET-3 (was B1; AN-006) | Licence provenance of NARN's Canadian and Mexican parts | Waybill lead | Read the NARN item and dictionary, and pin the terms for the actual release and support; ask BTS if unclear. Record any separate conditions on contributed data | Treated as US PD with attribution for internal use. Where scope is unresolved, publication uses independently cleared NRWN or ATTRAPI inputs and marks the coverage gaps |
| OPEN-NET-5 (was B1) | NET=S completeness | Fieldbook lead | NAIP desk audit of 50 subdivision-segments (T-YC-9, was B4 T-009) | Siding existence class II |
| OPEN-NET-6 (was B1) | Is TRACKS maintained? | Roadbed lead | Compare with Form 71 `numberofmaintracks` on the second replay | Main-track count from TRACKS is `Stale` |
| OPEN-NET-7 (was B1) | ATTRAPI ID stability; Mexico's vertical datum. (r2 FACT: the 2025 vía férrea layer has no per-segment ID at all, and nodos IDND is unique within the release; SRC-MX-001) | Roadbed lead | Diff two ATTRAPI vintages: segment lineage by geometry plus (IDVIA, FECHA_ACT), node lineage by IDND and position | Footprints only; grade class II/III |
| OPEN-NET-8 (was B1) | Party succession without Railinc | Roadbed lead | Build from STB FD decisions and the FRA owner-code list; score on T-NET-8 (was B1 T-008) | Aliases only with an instrument or two-source agreement; group rollups kept separate; a successor takes a right only with evidence of its transfer |
| OPEN-NET-10 (was B1) | Canadian linear referencing | Roadbed lead | Test NRWN marker posts on one subdivision | (link, s) only |
| OPEN-NET-11 (was B1) | Storage engine | Platform lead (§35) | fsqlite default; frankengraphdb only if kill-gated benchmarks favour it | fsqlite |
| OPEN-NET-12 (was B1) | Legal review of LIC-3, LIC-4, LIC-8 and the ODbL §4.6 reading | Owner with counsel | Counsel memo | Conservative reading |
| OPEN-NET-13 (was B1; AN-002) | Why crossings sit closer to NARN than its accuracy | Roadbed lead | Compare against NAIP on 50 crossings | No color promotion from agreement |
| OPEN-NET-14 (new) | Frequency of anchorless components, self-loops and parallel arcs | Roadbed lead | Census in A1 step 5 | Closed-link rule applies regardless |
| OPEN-NET-15 (new) | Is there a lag-bound study source, and can any (source, change kind) support a justified *enclosing* limit? | Roadbed lead | Pair ≥ 30 STB FD and AB instruments with first-reporting releases, including unreported and right-censored changes. The study characterizes lag statistically; an enclosing limit needs its own justification | `NotAfter` where a dated new-state witness exists; `Open` where it is absent |
| OPEN-NET-16 | Public sources for the dispatching railroad (NARN names it only inside an undifferentiated role set) and for US and Canadian haulage rights | Roadbed lead | Docket search in a sample of 10 joint corridors, decided by M2. Non-blocking for GATE-NET-RIGHTS (M0), which runs on this default (r4) | Class III for `Known`; Private lane only. Mexican *derechos de arrastre* come from titles, agreements and Agency orders (LRSF art. 35) |

(B1's OPEN-NET-4, on CC BY content inside ODbL, is resolved by keeping ATTRAPI in the Open lane; the closure is recorded in the M0 licence ADR under GATE-SRC-FREEZE. OPEN-NET-9, on resolution per use case, moves to §15, which owns resolution choice: D5 §15.23, owner Train Sheet, with the per-use-case default of §15.14, decided at M2 under GATE-KERN-9.)

---

## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`)

A track inspector's field book records what is actually on the ground. Free public data does not say most of what a capacity model needs:
- where the sidings are and how long they are;
- whether a line is CTC, ABS or dark territory;
- its track class and authorized speeds;
- how many main tracks it has;
- whether PTC is installed;
- what its yards can hold;
- whether it clears double-stacks or 286K cars.

Fieldbook infers these as **ensembles of whole, mutually consistent configurations**, each tagged with how identifiable it is. Where the data cannot pin an attribute, Fieldbook refuses to estimate it and hands it to the scenario space instead.

### 13.1 Doctrine

- **DESIGN. Free data identifies functionals, not the field** (C-B4-01, spine §7.19). Fieldbook outputs whatever the data support: an attribute, an aggregate, or a decision interval. A posterior that contracts is not on its own evidence that the attribute is identified.
- **DESIGN. Rules are one-sided hard constraints, not readings, compiled per jurisdiction.** Fieldbook compiles one-sided obligations for the applicable jurisdiction, date, track and operation from the dated §26 rule pack. The obligation is Rule evidence; its application to an actual span carries the evidence status of its premises. In the US, speed implies a minimum track class within §213.9's scope. Permitted speed at or above the §236.0(c)(2) thresholds requires a qualifying block signal system *or* an installed FRA-approved PTC system for those conditions. Permitted speed of 80 mph or more requires installed, operational PTC, subject to the §236.0(d)(2) continuation-approval exception. A speed report alone establishes no particular control method, and "slow" never implies "dark" (B4 EV-013; H-006).
- **DESIGN. Every source has an error model.** B4 P13 finds frequent Form 71 speed/signal response mismatches (8,496 "No" among 56,148 non-null fast rows), and B4 EV-007/EV-008 find counts older than their administrative revisions. Preserve the rows and distinguish observation error, support mismatch and legal applicability (was "Form 71 contradicts the signal rule on 15% of fast crossings"; r2). These are modeled, not filtered away.
- **DESIGN. Machine learning supplies covariates, never answers.** Learners are cross-fitted and enter only as covariates in priors (H-005 refuted as object of record).
- **DESIGN. The baseline is the object of record; the joint model must earn it.** Rules plus empirical source-error models are the baseline. The joint engineering-grammar model is **ACTIVE**, not CP. It replaces the baseline only after it beats the baseline head-to-head on a sealed comparison with independent regimes (B8 §1.4; DR-4).
- **DESIGN. Class III becomes a scenario axis, never a number.** Block-signal layout is the example: no admissible observation exists (B1 §9.7, KILL-NET-4).

### 13.2 Verdicts carried in

| Item | Anchor | Final state | Consequence in Fieldbook |
|---|---|---|---|
| B4 H-005 discriminative ML transfer | B4:180; B4:673 | **Refuted as object of record**; survives as covariate supplier | `CovariateSupplier` trait; cross-fitting PO-INF-6 |
| B4 H-006 deterministic rules | B4:186; B4:46 | **Refuted as sole method**; survives as hard one-sided constraints | `HardConstraint` with exception channels (§13.5) |
| B4 H-007 joint engineering-grammar model | B4:196; B8 §1.4; DR-4 | **ACTIVE** (downgraded from CP by C-B4-03) | `Stack::JointGrammar` cannot produce an object-of-record ensemble without a scoped admission from GATE-INF-H2H for that estimand, regime, lane and use (§13.8) |
| B4 H-003 functionals on a resolution lattice | B8 §1.4 | **CP, amended** (C-B4-01) | Feasible-perturbation check, made a certified identification step on §21.4's compatible set (R1); prior share reported separately as a diagnostic; decision intervals (§13.7) |
| B1 H-007 identifiability classes I/II/III | B8 §1.1 | **CP** | `IdClass`; class III → `ScenarioAxis` |
| Holdout design | B8 §1.4; C-B4-03 | **Amended** | Lowest-baseline rule; grouped audits; planted stale batch; per-regime coverage; §236.0(d)(2) fixture |
| B4 KILL-B4-06 | B4:1215 | Re-keyed as **KILL-INF-1**; moved from M2 to M4 to match the spine's "Fieldbook joint model head-to-head" milestone (spine §9) | §13.13 |
| B4 crate `frr-infra-infer` | B4 §9.1 | Renamed **`frr-infer`** (spine §8) | — |
| OD-06 broad vulnerability self-limit; E093 SSI | B8 §6; E093 | **Default** | Ethics guard §13.10 |

### 13.3 The latent attributes and their identifiability

Classes are as in §12.5: **I** observed directly; **II** posterior contracts, with κ = σ_post/σ_prior measured on a holdout (B1:151) as a contraction diagnostic, *and* the §21.4 identification certificate for the requested functional (§13.7); **III** not identifiable, which makes the attribute a scenario axis. Classes are HYPOTHESES until T-NET-4 and T-NET-5 (was B1 T-004, T-005) have run (B1 §9.7).

| Attribute | Admissible evidence (lane) | Hard constraints | Class: US main · CA · MX | Output |
|---|---|---|---|---|
| **Passing sidings**: presence, ends, usable length | NARN `NET=S` (Iowa: 145 arcs, 94 chains; length p50 6,418 ft; 21 of 94 chains under 4,000 ft, EV-007); Form 71 `numberofsidingtracks` as a point-in-extent observation; R-1 700 "passing tracks, crossovers and turnouts" total (BNSF 2,395 mi, B4 P8); NAIP audit (Open); OSM `service=siding` (SA) | HC-5 on compatible carrier-year support only: physical siding length is one component of the reported passing-track, crossover and turnout length, under §12.7's allocation and rounding (was "Aggregate: Σ ≤ the R-1 700 total per carrier", a universal ceiling that ignored filing population and allocation) | II · II/III · III | Observed geometry where supported (NARN `NET=S` or another admitted, independently supported observation); latent usable length; ensemble members |
| **Control state** (r7, DR OP-02; was "Control method: CTC, ABS, cab/ATC, dark (TWC/DTC), PTC-only dark", one exclusive label): a `ControlState` (§13.8) factored into authority regime, block protection, signal presentation, interlocking and enforcement, each dated, evidenced and independently `Unknown`; the five labels are dashboard projections | Form 71 `tracksignaled` (Item II.6, equipment governing train operations: protection, presentation or enforcement, not authority); Form 54 method of operation and signalization (preferential points); OSM signals as physical objects (SA; US 24,995, CA 1,842, MX 159, EV-022); public PTC lists (enforcement, below) | HC-2, HC-3, under the registered compatibility table | Per dimension: II near crossings, III elsewhere · III · III | Latent factored state per span, plus a Verified · Rule lower bound on each predicate |
| **Block-signal layout** | None admissible | — | III · III · III | Scenario axis only |
| **Authorized speed profile** (freight and passenger) | Form 71 `maximumtimetablespeed`: Item II.3.A, the highest maximum timetable speed for any type of train movement over the crossing, a point-local maximum over applicable train types (FRA instructions, read 2026-11-27); the separate typical speed range (II.3.B) is not an authorized speed. Vintage and historical adherence uncertain (OPEN-INF-4); no-traffic zeros and flagged extremes per §11.4; Form 54 maximum speed; R-1 720 column (d) average running speed limit per track-category row at respondent-year support on D4 §14.4's reporting population (BNSF 2025 A–D 59.19 / 47.76 / 35.09 / 30.70 mph, B4 P8; E and F report N/A, SRC-US-094; r6, was "by density class"); OSM `maxspeed` quarantined (LIC-9) | HC-1, HC-2, HC-3 jointly with class and control | II near crossings, III between · II · III | Piecewise-constant change-point latent |
| **Track class** X, 1–5 | Form 54 track class; state DOT GIS (NC, MN, IA, OH, WA); the §213.9 floor from speed | HC-1 | II/III · III · III | Latent ordinal, plus a Verified · Rule lower bound |
| **Main-track count** | NARN `TRACKS` (static except 3 arcs, EV-016); Form 71 `numberofmaintracks` (Iowa agreement 91.1%, EV-008) | Ordinal-min along a span | I/II · II · II | Observed, or `Conflicted` |
| **PTC presence** (the `enforcement` dimension of `ControlState`, §13.8; r7) | Public PTC line lists: the FRA PTC dashboard through Q4 2018 and F 6180.165 through 2020 (R5 §3, [V]/[V-S]) | HC-3 (and HC-2 disjunct) | II (stale vintage) · III · III | Observed with vintage; never inverted (§13.10) |
| **Yard capacity**: bowl tracks, hump rate | NARN `NET=Y` layout; NTAD Yards 2,679 (E081); EP 724 dwell at about 70 named yards (B4 EV-011), via the simulator | — | II layout, III capacity · II/III · III | Layout observed; capacity latent, usually a scenario axis |
| **Double-stack clearance** | 2021 NARN copy `IM_RT_TYPE` "DS" on 32,663 arcs (59,741 mi) and `DBLSTK` (EV-015); dropped from the current schema | — | II, stale · III · III | Stale historical claim |
| **Weight (286K) capability** | State rail plans [U] | — | II in some states · III · III | Observed where digitized |
| **Grade** (r7, DR OP-01) | The line-grade functional of the §12.7 `RailProfile`: terrain evidence from 3DEP (US), HRDEM (CA) or INEGI CEM 15 m (MX), with dated track geometry, `StructureInterval`s and compatible lidar classes | — | I on supported at-grade intervals, II where a structure constraint carries the profile, III on unsupported intervals · II · II/III (was "I · II · II/III" for terrain grade everywhere) | Derived from Measured on its evidenced support; unsupported intervals are refused (RC-221) or swept as scenarios |
| **Curvature** | NAIP digitizing (Open); OSM geometry (SA). NARN is too coarse (median vertex spacing 69.9 m, EV-017) | — | III (from Open NARN) · III · III | Latent unless digitized |

**Why ensembles of whole configurations, not attribute marginals (DESIGN).** Train Sheet's capacity depends on *combinations*: siding spacing together with control method, speed and train count (A-INF-1). Independent marginals can combine into a configuration that no railroad could run. For example, under balanced, alternating opposing traffic a 120-mile dark single-track segment with one midpoint siding has a meet capacity near 9 trains a day (§13.9 J form, h_c = 15 min, u = 0.65, 40 mph), so 30 trains a day is infeasible. The same 30 trains, run as two directional fleets of 15 with 5-mile following-authority limits, need no meet at all and take 824 minutes, inside the 936 minutes that u = 0.65 allows; with 20-mile limits they do not fit (§13.9 J known answer). Capacity is a property of the configuration *and* its declared directional mix, dispatch pattern, following-authority structure, running times and delay criterion (r7, DR OP-16; was "cannot carry 30 trains a day", stated unconditionally). Marginals also hide correlations that dominate the spread of capacity results. Ensembles of whole configurations keep each member feasible, and the simulator's outputs inherit the ensemble spread (B4 §9.5). **Rejected:** per-attribute point estimates with error bars, because an error bar on siding count says nothing about which meets fail.

### 13.4 Source error models

| Source | FACT that forces a model | Model (DESIGN) | Identified by |
|---|---|---|---|
| **Form 71 `tracksignaled`** (amended r2) | On open main-track crossings with reported maximum timetable speed ≥ 50 mph: "Yes" 47,652, "No" 8,496, null 647, so **15.13% "No" among the 56,148 non-null rows** (14.96% if the 647 nulls join the denominator; r1 printed 15.0%). At ≥ 80 mph: "Yes" 932, "No" 85, so **8.36% of those 1,017 non-null rows** (r1 printed 8.3%). Class I crossings with no passenger trains, speed ≥ 60 and "No": 4,494. At ≤ 25 mph, "Yes" appears on 10,561, which is legal (B4 P13). B7 notes these are crossing-field mismatch rates among non-null rows, with permitted-speed semantics and the PTC exception unresolved (C-B4-03). **FACT (FRA Crossing Inventory Guide DOT/FRA/RRS-23, July 2016, Part II items 5–6; read r5 from the web-archive copy, the FRA host's 403 and the release-specific field map are recorded in §11.4 step 4; was HYPOTHESIS in r2–r4).** Item II.6 ("Is track signaled?") covers equipment that governs train operations (block signal, cab signal or train control systems); Item II.5 describes the train detection that activates the highway crossing warning, and a PTC checkbox there establishes neither approval nor operation under §236.0 | Model Yes, No and missing conditional on the crossing's eligible tracks, dated train category and speed, installed equipment, and reporting convention or error. PTC-only territory, speed or vintage ambiguity, continuation approval and field error are potentially overlapping explanations, none of which deterministically produces "No" (a continuation approval can coexist with a truthful "Yes"). The report model assigns their response probabilities; the rule evaluator separately applies HC-2 and HC-3. The r1 four-way "always No" mixture (a) PTC-only, (b) speed semantics, (c) §236.0(d)(2) exception, (d) field error ε_sig is kept as a labelled sensitivity (GB-INF-2) | Public PTC lists date presence. Service fields inform the speed interpretation (`typeoftrainservice`, passenger counts; OPEN-INF-2). Operative approvals and compatible equipment support legal exceptions (OPEN-INF-3). Unidentified response rates stay sensitivity ranges (GB-INF-2) |
| **Form 71 counts and speeds: vintage** | BNSF Emporia subdivision: 264 of 335 main-track crossings carry a 2024 revision date, but 289 of 489 last changed counts in 2019 (59%) and 140 in 2005 or earlier (29%). 61% of adjacent crossings agree exactly and 27% differ by more than 20% (B4 P3, P4; EV-007, EV-017). In 2026, 11,396 revisions were "Date Change Only" (P2) | Three dates are kept separately: the reported count collection or verification year (Item II.2), the per-field last *content change* in history table `vhwz-raag`, and the administrative `revisiondate`. Freshness is derived from the field's admitted witness, never from `revisiondate`; a revised form alone, or a verification that leaves the count unchanged, supplies no new observation of change (PO-INF-7). A block-copy × vintage-batch mixture: probability that a crossing's counts were copied from a subdivision batch, plus the batch year. **Registered default likelihood and priors (DESIGN; frozen before GATE-INF-RULES; r2).** For crossing i on subdivision g with reported count c_i and reported count year t_i, a latent z_i ∈ {Fresh, Copied(b)} over the candidate batches b of g (a batch is a set of ≥ 3 crossings with identical count vectors in the history table, with batch year y_b, the earliest first-known year of that vector). Fresh: c_i ~ NegBin(mean λ_{s(i)}(t_i), dispersion φ), with λ the span's latent train count at year t_i. Copied(b): the batch's common value enters the likelihood once, as NegBin(λ_{s(b)}(y_b), φ), and members contribute exact equality only, so a copied batch is close to one report (GB-INF-1). Priors: π_copy,g ~ Beta(1, 3) with partial pooling by railroad; y_b uniform over the history years at or before min t_i; log φ ~ Normal(log 10, 1). PO-INF-8's flag is P(z_i = Copied \| data) ≥ 0.9 (TARGET). A sweep of the Beta prior (Beta(1, 1), Beta(1, 9)) is reported as a sensitivity | History table; T-YC-14 (was B4 T-014) on ≥ 20 subdivisions and ≥ 20 short lines; recovery of a seeded copy probability to ±0.05 |
| **OSM** (ShareAlike) | Signals sparse (US 24,995); siding completeness unknown (OPEN-INF-1) | Detection probability p_det(tag, railroad, region, mapper density), a false-positive rate and positional error. Absence of an OSM siding is weak evidence, weighted by p_det (B4 §9.5) | R-1 700 totals plus the NAIP audit (T-YC-9, was B4 T-009): p_det with an uncertainty half-width ≤ 0.1 at the registered confidence level (DESIGN default 95%), on the visibility-qualified true-siding denominator with a grouped interval (was "p_det to ±0.1", undefined). False positives and precision are reported separately. OSM detection is computed only in the ShareAlike evaluation scope. Taint: ShareAlike (LIC-7) |
| **Form 54** | 774–962 main-track records a year; samples sit where reportable accidents happen (B4 P6; A-INF-4; C-B4-03) | Preferential-sampling model. Never used as the validation population for ordinary segments | Calibrate role only, per RolePlan |
| **R-1 700 / 720** | System totals by carrier (B4 P8) | Aggregate constraints and calibration targets for p_det and the siding length distribution | Identities (PO-NET-10) |
| **NAIP audit** | 60 cm imagery [U] (R5 §4) | Desk-based gold labels with a label-error rate measured by double digitizing a 10% subsample (DESIGN). No field collection (E093) | Validate role; sealed |

### 13.5 Rules as hard one-sided constraints (H-006, amended)

The constraints bind the **latent authorized configuration** under a pinned §26 regime, not the source fields. Applicability (jurisdiction, date, track scope, train category, operation) is resolved before a constraint is evaluated. A field that contradicts a constraint is explained by an exception channel or an error channel, and source-error explanations are kept separate from legal permissions. Each channel's rate is estimated, and each member records which channel it used. Canada and Mexico use their own admitted rule versions: Transport Canada's *Rules Respecting Track Safety* (2022 version, in effect 2023-05-31; Part II §A sets Classes 1–5 freight/passenger speeds of 10/15, 25/30, 40/60, 60/80 and 80/95 mph, 100 mph for LRC trains) and Mexico's NOM-003-ARTF-2023, *Sistema Ferroviario-Seguridad-Clasificación y Especificaciones de Vía* (DOF 2024-05-24, in force 2024-11-20), on its applicable support: its §1.2 excludes track inside an installation that is not part of the general network and urban rapid-transit track not connected to it (all read 2026-11-27). A missing rule or missing evidence of applicability leaves an explicit gap, and a Canadian or Mexican case never inherits a US obligation from an equal speed. An explicitly synthetic scenario may supply its own declared regime.

**FACT (49 CFR, govinfo annual edition revised 2025-10-01, read 2026-11-27).** §236.0(c)(2): "where a passenger train is permitted to operate at a speed of 60 or more miles per hour, or a freight train is permitted to operate at a speed of 50 or more miles per hour, a block signal system complying with the provisions of this part shall be installed, unless an FRA approved PTC system meeting the requirements of this part for the subject speed and other operating conditions is installed." §236.0(d)(2): "where any train is permitted to operate at a speed of 80 or more miles per hour, a PTC system complying with the provisions of subpart I shall be installed and operational, unless FRA approval to continue to operate with an automatic cab signal, automatic train stop, or automatic train control system complying with the provisions of this part has been justified to, and approved by, the Associate Administrator." §213.9(a) gives the class table below; excepted track is limited to 10 mph with no occupied passenger train (§213.4), and §213.9(b) lets track that falls below Class 1 run at Class 1 speeds for up to 30 days. Both §236.0 clauses have historical versions (on and after 2012-01-17 and 2015-12-31 respectively), which the §26 regime pins.

| ID | Constraint (eCFR snapshot `SRC-US-070`, as of 2026-11-01, B4 P14) | Exception channels | Notes |
|---|---|---|---|
| HC-1 (was B4 HC-1; amended r2, r4) | On ordinary operation, q_s ≥ q_min(v_freight) and q_s ≥ q_min(v_passenger): each applicable freight and passenger permitted speed is evaluated against the same dated track's class table **in its native units**, compared exactly before any runtime quantization. The jurisdiction cases below define the governing rule and its support (was one row mixing three jurisdictions, with Mexican Class 6 unverified) | Rule Book returns an applicable scoped predicate receipt (`ScopedRuleReceiptRef`) for designated excepted track or temporary continuation, with the relevant authority or conditions, span, operation and period (`TemporaryClassContinuation`). A missing pack or predicate yields unsupported scope. Source and train-category errors and field error on the speed observation stay in the likelihood | The ordinary-rule class floor is conditional Rule evidence: a Verified · Rule *lower* bound on class, carrying the support and evidence of its authorized-speed premise. The upper side stays Estimated. Class designation, evidence of track condition and any temporary permission stay distinct; a permission never becomes evidence of measured condition or authorizes a real-world action |
| HC-2 (was B4 HC-2) | On the applicable §236.0(c)(2) regime, freight ≥ 50 mph or passenger ≥ 60 mph requires a qualifying block signal system or an installed FRA-approved PTC system meeting the requirements for the subject speed and operating conditions. Over the factored `ControlState` (§13.8; r7, DR OP-02; was "c_s ∈ {CTC, ABS, cab} ∨ PTC", one label): `protection` holds a qualifying block signal system (ABS, CTC or cab-signal block) in service, ∨ `enforcement` holds an installed PTC system with the qualification predicate. An `Unknown` dimension leaves its disjunct unresolved, never satisfied | PTC-only territory (inside the rule); uncertainty about the premises (speed semantics, train category) is modeled in the observation layer; field error | Converse forbidden: signals at low speed are legal. The generic presence of signals or a PTC inventory flag supplies no proof of qualification |
| **HC-3 (amended per C-B4-03)** | On the applicable §236.0(d)(2) regime, permitted speed ≥ 80 mph requires installed, operational Subpart I PTC ∨ **Exception236d2**: an applicable FRA continuation approval with the required compliant automatic cab signal, automatic train stop or automatic train control system | A record-use continuation branch requires an admitted approval and compatible system evidence. The fixture reads the exact text from the eCFR snapshot (OPEN-INF-3) | B4:879 omitted the exception. Earlier regimes use their own rules. PO-INF-2 tests the continuation branch and its scope. Approval evidence is kept distinct from an explanation of a Form 71 discrepancy |
| HC-4 (was B4 HC-4; conditioned r7, DR OP-16) | Capacity: a **soft** likelihood linking siding spacing to N and v *given* the declared directional mix, dispatch pattern and following-authority structure (A-INF-1). Meet spacing and following separation are distinct inputs. Its form, scope and priors are in §13.9 J (`CouplingSpec`); it enters only the joint stack | — | Not a hard constraint: real meets cluster and trains run fleeted (B4 A-008). Soft is not harmless: a biased capacity factor applied on many spans shifts the joint infrastructure posterior, so an unidentified pattern is swept or the factor omitted (§13.9 J) |
| HC-5 (new; was PO-NET-10 semantics) | Use the admitted §12 reporting map for carrier-year route and track totals (Σ siding, crossover and turnout miles against the R-1 700 total; main-track miles against Schedule 700 second-main totals). A hard enclosure requires compatible population, vintage, ownership/operation class and additive measure, with a justified tolerance. Otherwise the filed aggregate enters as a scoped observation with its discrepancy | Unallocated mileage and ambiguous coverage stay explicit | Shared with §12 (R-1 mileage parity, §12.7) |

**HC-1 jurisdiction cases (FACT for the named clauses, each read 2026-11-28; DESIGN for the evaluation; r4).**

| Jurisdiction | Ordinary table and its support | Separate predicates (each through Rule Book) |
|---|---|---|
| US | 49 CFR §213.9(a) (govinfo, 2025 annual edition): Classes 1–5 freight/passenger 10/15, 25/30, 40/60, 60/80, 80/90 mph, except as provided in §213.9(b) and §§213.57(b), 213.59(a), 213.113(a) and 213.137(b)–(c), which route to their own clauses | §213.4 excepted-track designation (10 mph freight, no occupied passenger train). §213.9(b) below-Class-1 continuation: Class 1 speeds for at most 30 days, under the authority of a person designated under §213.7(a) after that person determines operations may safely continue, subject to the conditions that person sets |
| Canada | Transport Canada *Rules Respecting Track Safety* (SRC-CA-019): Part I §§3–4 apply them to federally regulated standard-gauge track, and Part II §A's table (§13.5 intro) governs. Speeds above Class 5 require a Minister-approved plan (Part I §4.3). Other Canadian track needs its own admitted rule and applicability evidence | Part I §5 excepted-track designation, with its own predicates (10 mph, no occupied passenger train or dangerous goods, Transport Canada notice). Part I §6.3: noncompliant Class 1 track may operate under a track supervisor's authority for at most 30 days, except where defective rails are involved, which Part II Subpart D §III governs exclusively |
| Mexico | NOM-003-ARTF-2023 (SRC-MX-010) §3.1 Tabla 1: Classes 1–5 freight/passenger 15/25, 40/45, 65/95, 95/125, 125/145 km/h. §5.1 Tabla 13 ("Clasificación de vía para clase 6", not the Apéndice 1 table of the same number cited in §3.1.4): Class 6 at 125 freight / 177 passenger km/h. Apply the original unit and exact value. Freight above 125 km/h has no table support: return unsupported unless a separately applicable rule or authoritative interpretation is admitted | *Vía de excepción* (§3.1.1; 15 km/h cap, no occupied passenger train). §3.1.2 below-Class-1 continuation: Class 1 speeds for at most 30 days while meeting numeral 4 Tabla 9. Correction, suspension and the distinct branch of operating under the authority of railway service personnel (*Personal de Servicio Ferroviario*) are separate Rule Book predicates |

The rounded km/h values do not convert to integer mph (65 km/h ≈ 40.4 mph), so a Mexican row is never compared through a converted US class. A Canadian or Mexican case never inherits a US obligation from an equal speed. (NOM-003 read from the DOF text of 2024-05-24 as printed by the Secretaría de Economía's NOM catalogue, `platiica.economia.gob.mx/…/NOM-03-ARTF-2023.pdf`; the DOF HTML page's text ends in chapter 4. Was "chapter 5 … unverified", r2–r3.)

```rust
pub struct HardConstraint {
    id: HcId, scope: SpanRef,                      // SpanRef owned by §12
    kind: HcKind,
    law: LawRef,                                   // a §26 Rule Book rule version, pinned to an eCFR snapshot
    exceptions: Vec<ExceptionChannel>,
}
pub struct LawRef { law: LawVersionId, clause: ClauseRef, snapshot: SnapshotId }   // defined here (r2):
// a pinned clause of a dated §26 law version (§26 owns `LawVersionId` and the clause registry) with its Waybill text
// snapshot (SRC-US-070 eCFR, SRC-CA-019, SRC-MX-010).
// ExactSpeed and SpeedUnit: `frr-core` types owned by D9 §32.2 (reduced numerator: u32 and NonZeroU32 denominator in the
// native unit, compared through the exact mile law); cited here, never redefined. §15 quantizes to its runtime unit only
// after the comparison. (Was a local `ExactSpeed { value: Ratio<u32>, unit }` redefinition; r4, CO3-10 (2).)
pub struct ScopedRuleReceiptRef(Sha256);           // a §26 predicate receipt: rule, authority, dated window, span and
                                                   // operation scope, conditions; Fieldbook only cites it
pub enum HcKind {
    ClassFloorFromSpeed,                           // HC-1; thresholds come from the pinned table (LawRef), in native units
    SignalOrPtcAbove { freight: ExactSpeed, passenger: ExactSpeed },   // HC-2: US 50 / 60 mph
    PtcAbove { speed: ExactSpeed },                // HC-3: US 80 mph
    AggregateSum { attr: LatentAttr, total: ClaimId, tol: Tol },   // HC-5
}
// (was `freight_mph: u8, passenger_mph: u8` and `mph: u8`; integer mph cannot hold the NOM-003 km/h thresholds exactly)
pub enum ExceptionChannel {
    TemporaryClassContinuation { permission: ScopedRuleReceiptRef },  // §213.9(b), TSR Part I §6.3 or NOM-003 §3.1.2: a dated §26
                                                   // predicate (authority, window, conditions), checked independently
    PtcOnly,                                       // inside §236.0(c)(2)
    Exception236d2 { instrument: InstrumentRef },  // required: an admitted FRA continuation approval; Rule Book (§26)
                                                   // validates its applicability and the compliant cab-signal/ATS/ATC evidence
    SpeedSemantics,                                // the field speed is passenger, stale or permitted-range, not authorized freight
    FieldError { rate: ErrRateId },
}
```

**Why one-sided with channels (DESIGN).** Treating the rules as readings (H-006) predicted about 0% contradictions; T-YC-10 (was B4 T-010, done) found a substantial crossing-field mismatch rate (8,496 / 56,148 = 15.13% of non-null fast rows; r1 printed 15.0%). Dropping the rules throws away the only Verified · Rule evidence that public data offers (B4 §9.7). With channels, the rules stay hard while the data's errors get rates. Every member records the rule predicates it satisfies and, separately, the observation channels it uses, so the rate of each channel is visible and auditable. **Fixtures (r2):** a continuation approval with a truthful Item II.6 "Yes"; an Item II.5 crossing-warning activation field that supplies no HC-2 qualification evidence; and a valid HC-3 continuation that still fails HC-2 because its independent predicates are unsatisfied.

### 13.6 ML only as a cross-fitted covariate supplier (H-005)

- **DESIGN.** A learner, trained on labelled regions (state DOT GIS, OSM-complete territories, Form 54 points), predicts a covariate such as "probability this span is CTC". It enters the baseline or grammar prior as a covariate in the prior mean, never as an observation and never as an output.
- **Cross-fitting.** Units are grouped by county or corridor (the same groups as the audits, C-B4-03) into folds. A unit's covariate comes from a learner trained on folds that exclude its group (PO-INF-6).
- **Roles.** Learners never train on Validate-role slices (PO-SRC-6). Their parameters inherit the training lane: an OSM-trained learner yields a ShareAlike-tainted ensemble (LIC-7).
- **Scope.** No learner is used for signals or control method in Canada or Mexico. Labels there are nearly absent (OSM signals CA 1,842, MX 159; B4 EV-022), so the covariate shift cannot be measured.
- **Labelled regions defined (DESIGN; r3).** An *OSM-complete territory* is a railroad × region × object family whose ShareAlike detection receipt (GATE-INF-SIDING) shows recall ≥ 0.90 at the registered confidence level for that object family. Until such a receipt exists, no territory is OSM-complete and OSM supplies no learner labels. A *state DOT GIS* label is an admitted field of a registered state layer (for example Iowa SRC-US-016) at its own vintage and support. On Test Track, the §14.4 labelled-region renderer emits both kinds of label for a seeded subset of counties, with declared omissions and label error, so the learner path runs without real labels.
- **Why not more.** A learner trained where labels exist and applied where they do not cannot report its own error under that shift. It also cannot enforce HC-1…HC-3 (B4 H-005 falsifier; EV-008). Inside a constrained prior it can only shift probability mass within the feasible set.

```rust
pub trait CovariateSupplier {
    fn id(&self) -> LearnerId;                     // code version + training manifest (lane, folds, RolePlan)
    fn covariate(&self, unit: UnitRef, fold_excluding: GroupId) -> Result<CovariateValue, Refusal>;
}
pub struct CovariateValue { logit_milli: i32, lane: LicenceLane, fold: GroupId }   // a cross-fitted prior-mean shift (§13.6; r5)
```

### 13.7 Identification: the feasible-perturbation check and class III axes

`frr-recon::ident` (§21, Yard Check) owns the δ procedure: data share, robustness and the Identified, Partial, Unidentified and Unresolved verdicts (was B4 §9.4; crosswalk to Gauge's knowledge states in §7.3). The trusted study runner invokes it on Fieldbook's frozen inputs and returns its certificate references for the same scope (§13.10, §35.2); `frr-infer` has no Cargo dependency on `frr-recon` (was "Fieldbook calls it directly", which contradicted §13.10; r2). Fieldbook applies the C-B4-01 configuration rule and §21.4's identification semantics, including its compatible-set witness (§21.4 step 3: a certificate requires a feasible state; an empty or unexplored set is `Unresolved`). Feasibility, functional certification and sample adequacy need separate receipts. A local search can miss a disconnected feasible configuration.

1. **Contraction is a sensitivity diagnostic (DESIGN).** For each requested functional φ (the siding count on a segment, the control method on a span, siding-miles on a subdivision), compute two shares under the named priors: δ_lik with a weak reference prior, and δ_total with the grammar prior. Their difference is reported as the prior-assisted share (PO-INF-5). Identification itself uses §21.4's likelihood-compatible set for the delivered evidence. The tolerance (TARGET ε_L = 0.5 nat, recalibrated on Test Track), the reporting resolution and the admissible model forms (grammar variants, error-model variants) are frozen before confirmation. The ε_L-compatible set is a sensitivity domain with no coverage claim (`RegionSemantics::Sensitivity(SensitivityDomain)`, D2 §8.2): by D2 §7.3's worked values, 0.5 nat on an exactly Normal scalar is ±1 SE with coverage 0.6826894921, while 95% needs ±1.959964 SE, a 1.920729 nat drop. A confidence-qualified Fieldbook claim consumes a `ConfidenceRegion` valid for its functional, joint selection, copy-group dependence and observation model, and a confidence label without a calibration receipt is refused with RC-201 (D4 §21.4 "Region semantics"; r7, DR E01, CO7-I1-1).
2. **Certified identification (DESIGN; was the feasible-perturbation check).** Within each admitted model form, profile φ over the compatible set (configurations that satisfy every hard constraint with log-likelihood within ε_L), with its own likelihood reference and nuisance parameters. Combine forms by §21.4 ident step 3, the authority: keep per-form certified ranges, exclude a form only on a checked `ProvenEmpty` certificate, keep unresolved forms in scope, and label any enclosing union as a display interval (r4; was "Union the certified ranges across forms"). A counterexample Z′ that changes φ by more than its resolution proves ambiguity: φ is **not identified**, whatever its contraction. A point-like report requires a certified enclosure, a valid structural certificate or an exhaustive finite check at the requested resolution. A budget stop or an incomplete search returns `Unresolved` with the available bounds and the gap; it keeps the experiment running without granting the output evidence it has not earned.
3. **Decision reversal.** If indistinguishable configurations reverse a downstream decision, Fieldbook reports only the identified aggregate or a decision interval. Examples are siding extension yes/no in §25 AFE, or a capacity-screen pass in §15. The aggregate might be subdivision siding-miles instead of siding positions. The decision interval is the range of regret over the indistinguishable set (§24 Train Order). The result is actionable for an agent: a certified bound or a paired witness, the decision interval where it matters, and the least demanding eligible measurement that could distinguish the alternatives, which §24 values. Scenario-only axes stay visible for sensitivity work, and any record use carries a scoped gate admission. κ remains a warning about model contraction.
4. **Class III outputs become scenario axes.** A class III attribute is exported as a `ScenarioAxis` with levels drawn from the registered support of the stack that produced it (e.g. block length {short, typical, long} for a region). At M1 only the baseline stack exists, so levels come from the rule-feasible set and a registered level table per attribute (owned here, versioned with the rule pack); the grammar's support supplies levels only once the joint stack (ACTIVE, M2) is admitted for that scope (r2). Train Sheet sweeps it. It is never shown as an estimate (PO-INF-3; KILL-NET-4; render rule PO-NET-6).

**Permanent fixtures (C-B4-01; owned jointly with §21).**

| Fixture | Construction | Required result |
|---|---|---|
| F-ID-1 two-coordinate | Prior variance 1 for X and Y, prior correlation 0.99; the only observation is X, with error variance 0.01 | δ(Y) = 0.99²/1.01 = **0.9704**, yet the likelihood is invariant in Y at fixed X. Shifting both prior means by one SD moves Y's posterior mean by about 0.020 against a 0.44-wide 80% interval (B7). Y must be classed **not identified**; the prior-assisted share is reported |
| F-ID-2 swapped-segment county | An equal-length, single-carrier, two-segment county. Swap segment gross tonnage while preserving the county sum, the density histogram and the point train counts, by varying unobserved gross tons per train | Segment-level tonnage is not identified; the county aggregate is |
| F-ID-3 shifted sidings (new; was "swapped sidings") | Two feasible configurations with different siding positions, equal counts and lengths, and the same delivered observations and HC-4 capacity likelihood. (Exchanging two equal, otherwise indistinguishable sidings can leave both physical positions unchanged, so the fixture uses a true positional contrast.) Equivalence is verified in every admitted observation operator for this fixture | Siding *positions* stay unidentified and the certified aggregate (segment siding count and length) is returned. Positive control: an independent located observation separates the two configurations |

### 13.8 Data model

```rust
pub enum LatentAttr { Sidings, Crossovers, ControlMethod, SignalLayout, SpeedProfile, TrackClass, MainTracks,
                      PtcPresence, YardCapacity, Clearance, WeightCapability, Grade, Curvature }
pub enum IdClass { I, II { kappa_milli: u16, holdout: HoldoutId, cert: IdentCertRef }, III { reason: NonIdReason } }
    // IdentCertRef: the §21.4 receipt (CertifiedEnclosure | StructuralCert | ExhaustiveFinite); kappa is a diagnostic only.
    // A paired ambiguity witness gives III or an aggregate; a budget stop gives the §21.4 `Unresolved` verdict, never II.
pub enum NonIdReason {                             // why an attribute is class III (defined here; r2)
    NoAdmissibleObservation,                       // e.g. block-signal layout (B1 §9.7)
    EquivalentPair { witness: RestrictedWitnessRef },   // §21.4 witness: indistinguishable configurations differ
    QuarantinedOnly,                               // the only observations are quarantined (LIC-9) or excluded
    OutOfRuleScope,                                // no admitted rule pack or applicability evidence for the jurisdiction
}
pub struct AxisLevel { label: String, value: AxisValue, basis: LevelBasis }   // a scenario level, never an estimate
pub enum AxisValue { LengthBand { lo: Mm, hi: Mm }, Control(ControlState), Count(u32), Class(TrackClassCode) }   // the attribute's own type (r5;
                                                   // r7: a control level is a whole factored state, was `Control(ControlMethod)`)
pub enum LevelBasis { RuleFeasible { law: LawRef }, RegisteredTable { version: ContentHash }, GrammarSupport { grammar: GrammarVersion } }
// ---- control state, factored (r7, DR OP-02); consumed by D5 §15.6. `LatentAttr::ControlMethod` names this attribute ----
pub struct ControlState {
    authority: Dim<AuthorityRegime>,     // who grants movement authority
    protection: Dim<BlockProtection>,    // occupancy protection between following and opposing trains
    signals: Dim<SignalPresentation>,    // how indications reach the crew
    interlocking: Dim<InterlockingSchema>,
    enforcement: Dim<Enforcement>,       // train-control enforcement; the PTC evidence lives here
}
// Was `ControlState { method: ControlMethod, ptc: PtcEvidence, channel: Option<ExceptionChannel> }`: one exclusive label
// could not hold warrant or OCS authority with ABS protection and a PTC overlay (CROR rule 303(b), §13.9 J FACT). The
// `channel` field moved to `SegmentConfig.channels_used`, which already records every exception used. (Earlier, r2: a
// `ptc_overlay: bool` could not hold installed, operational and approved.)
pub struct Dim<T> { value: Known<T>, status: OperatingStatus, evidence: Vec<ClaimId>, valid: ValidWindow }
pub enum Known<T> { Known(T), Unknown }          // each dimension is independently unknown
pub enum OperatingStatus { InService, Degraded { instrument: Option<ScopedRuleReceiptRef> }, OutOfService, Unknown }
    // the degraded mode of each dimension, e.g. block signals withdrawn from service (CROR rule 507); was not represented
pub enum AuthorityRegime { SignalIndication, TrackWarrant, DirectTrafficControl, OccupancyControl, YardLimits, OtherDeclared(u16) }
    // SignalIndication: authority by signal indication under a dispatcher (the authority half of CTC);
    // OccupancyControl: CROR OCS clearances; OtherDeclared: a registered rule-book method
pub enum BlockProtection { None, Automatic, Traffic, CabSignal }   // Automatic: ABS blocks; Traffic: CTC blocks with traffic control
pub enum SignalPresentation { None, Wayside, Cab, WaysideAndCab }
pub enum InterlockingSchema { None, ControlledPoints, PlantsOnly, OtherDeclared(u16) }
pub struct Enforcement { ptc: PtcEvidence, cab_ats_atc: Tri }   // §236.0(d)(2) names automatic cab signal, ATS and ATC
pub enum Tri { Yes, No, Unknown }
pub struct PtcEvidence { installed: Tri, operational: Tri, approved_for: Option<ScopedRuleReceiptRef> }
pub enum ControlMethod { Ctc, Abs, CabAtc, DarkTwcDtc, PtcOnlyDark, Composite }
    // r7: a dashboard and report projection of a ControlState, never the inferred state (was the state itself).
    // `Composite` labels a state that no single legacy label describes, e.g. warrant + ABS + PTC
// Compatibility constraints restrict the product (e.g. SignalIndication needs Traffic protection and a presentation;
// Automatic protection needs a presentation). They are a registered table (`ControlPriorSpec.compatibility`), versioned
// with the rule pack, and HC-2 and HC-3 test the qualifying dimensions and their status, never a label (§13.5).
// §26 owns the versioned class codes, including distinct excepted and higher-class cases (US X, 1–5 under §213.9 and
// the higher classes of Part 213 subpart G; Canada's TSR classes 1–5 and its excepted track; Mexico's NOM-003 classes
// 1–5, *vía de excepción* and the §5.1 Tabla 13 Class 6; r2, r4).
pub struct TrackClass { rule: LawRef, code: TrackClassCode }   // was `enum TrackClass { Excepted, C1..C5 }` (B4 §9.5)
    // TrackClassCode: a code from the pinned rule's enumeration (§26 owns the code lists; note for §26's integrator)
pub struct AuthSpeed { freight: ExactSpeed, passenger: Option<ExactSpeed> }   // native unit and value retained (was
                                                   // `freight_mph: u8, passenger_mph: Option<u8>`); §15 converts to mm/ms
pub struct Siding { s0: Measure, s1: Measure, usable_len: Mm, observed: Option<ClaimId> }   // Mm: D9 §32.2 (r5; was `LengthMm`)
pub struct Step<T> { s0: Measure, s1: Measure, value: T }       // piecewise-constant along a span
pub enum ClearanceClass { DoubleStack, Standard, Unknown }
pub enum WeightClass { Gross286k, Gross263k, Unknown }
// r7 (DR OP-03): both are screening indexes. They feed D5 §16.6's `EquipmentRouteCompatibility` as restriction inputs
// with their evidence and support, and never admit a movement. That receipt binds the exact ordered consist, axle basis,
// structural rating or scenario envelope and clearance envelope; a route-wide 286k label never overrides a restrictive
// industry lead, and missing rating or geometry evidence is a scoped insufficiency (I3 hand-off).

// r7 (DR OP-03; CO7-I3-2 (b)): the clearance envelope form that D5 §16.6 (`VehicleBasis.envelope`,
// `ClearanceAdmission.profile`) and D6 §18.3 (`StructureClearance.profile`) cite as `ClearanceProfileRef`. One form
// serves both sides of the comparison: the free space a route interval or structure leaves, and the space a loaded
// vehicle occupies.
pub struct ClearanceProfile {
    side: EnvelopeSide,
    basis: EnvelopeBasis,
    outline: Vec<(i32, i32)>,            // closed polygon (lateral_mm from track centreline, vertical_mm above top of rail),
                                         // counter-clockwise, fixed point under §36
    support: Option<(SpanRef, Measure, Measure)>,  // route side: where it applies; vehicle side: None
    curve: Option<CurveGeometry>,        // route side: radius and superelevation where the outline applies
    evidence: Vec<ClaimId>,
    status: ClearanceStatus,
}
pub enum EnvelopeSide { RouteFreeSpace, VehicleLoaded { entity: EntityKey, lading_revision: u32 } }
pub enum EnvelopeBasis { Static, Kinematic { allowances: ContentHash /* registered sway, bounce, wear and load-shift */ } }
pub struct CurveGeometry { radius_mm: u64, superelevation_mm: u32, rail_centres_mm: u32 /* 1,500 default for 1,435 gauge */ }
pub enum ClearanceStatus { Authoritative, ScenarioEnvelope { card: ContentHash }, Estimated, Unknown }
pub struct ClearanceProfileRef(ContentHash);   // the content hash of one ClearanceProfile
// Comparison (DESIGN; D5 §16.6 runs it): a vehicle's kinematic envelope, swept on the route's curve (centre throw
// b²/(8R) inward for truck centres b; end throw (L² − b²)/(8R) outward for length over strikers L) and rotated by the
// cant angle atan(e / rail_centres), must lie inside the route profile less a registered tolerance on every point of the
// route support. A route side with `Unknown` status is `EvidenceGap::ClearanceUnknown`, never a pass. `ClearanceClass`
// stays a screening index over these profiles.
// FACT (arithmetic, r7 scratch check): with b = 14.6 m, L = 20.0 m and R = 175 m, the centre throw is 152 mm and the end
// throw 133 mm; a 100 mm superelevation on 1,500 mm rail centres tilts the envelope by 3.81°, moving a corner 4.8 m above
// the rail 319 mm laterally. Fixture (with D5's FX-KERN-18 family): a high-cube load that clears a tangent tunnel
// outline by 120 mm fails the same outline on a 175 m curve with 100 mm cant, and a mutant that compares static outlines
// only passes it and fails.

pub struct SegmentConfig {                         // Z_s: one whole, feasible configuration of one segment
    span: SpanRef,
    main_tracks: u8,
    sidings: Vec<Siding>, crossovers: Vec<PointRef>,
    control: Vec<Step<ControlState>>, speed: Vec<Step<AuthSpeed>>, class: Vec<Step<TrackClass>>,
    clearance: ClearanceClass, weight: WeightClass,
    channels_used: Vec<(HcId, ExceptionChannel)>,  // audit trail of every constraint exception used
}
pub struct YardConfig { facility: FacilityId, bowl_tracks: Option<u16>, hump_rate_cars_per_h: Option<u16> }
pub struct InfraWorld { configs: Vec<SegmentConfig>, yards: Vec<YardConfig>, hash: Sha256 }
pub enum InfraMember {                             // one resampled ensemble member (r5; R5 review B item 6)
    Baseline(InfraWorld),
    Coupled { infra: InfraWorld, traffic: TrafficFieldSample },   // the (Z, N) pair the joint sampler selected, kept together
}

pub enum Stack {
    Baseline { rules: RuleSetVersion, errors: ErrorModelVersion, learners: Vec<LearnerId> },   // object of record
    JointGrammar { grammar: GrammarVersion, coupling: CouplingSpec },                           // ACTIVE (DR-4)
}
pub struct RuleSetVersion(ContentHash);            // the baseline rule set (§13.9 B; r5)
pub struct ErrorModelVersion(ContentHash);         // the §13.4 error models fitted on Calibrate slices (r5)
// ---- the joint stack's types (defined here; r3, were named but undefined; model in §13.9 J) ----
pub struct GrammarVersion(ContentHash);            // content address of a GrammarCard
pub struct GrammarCard {                           // the joint stack's latent-structure prior
    pools: PoolKey,                                // railroad × region × NET class (A-INF-8)
    sidings: SidingIntensitySpec,                  // hard-core log-linear intensity with length marks (§13.9 J)
    crossovers: PointProcessSpec,                  // turnouts and crossovers
    control: ControlPriorSpec,                     // factored conditional logits under the compatibility table (r7); never a hazmat covariate (§13.10)
    speed: ChangePointSpec, class: OrdinalSpec, main_tracks: OrdinalSpec,   // as the baseline (§13.9 B step 3)
    hyper: HyperpriorSet,                          // registered hyperpriors and the fitted empirical-Bayes values
    fit: FitManifestRef,                           // Calibrate slices, RolePlan, topology family and lane of the fit (LIC-7)
}
pub struct CouplingSpec {                          // HC-4 (§13.5; form in §13.9 J)
    scope: CouplingScope,                          // SingleTrackOnly at M2
    capacity: CapacityFormVersion,                 // the single-track meet formula of §13.9 J
    priors: CouplingPriors,                        // u, h_c per authority and protection pair, h_f, ρ_v, σ_cap
    patterns: Vec<TrafficPattern>,                 // r7 (DR OP-16): registered directional and time-profile scenarios swept
                                                   // where the span's pattern is unidentified; empty means omit the factor there
    traffic: TrafficSamplerContract,               // the injected TrafficFieldSampler's version and frozen input schema
    rounds: u8,                                    // blocked-Gibbs rounds; TARGET 2 for the M2 rehearsal
}
// Grammar and coupling components (defined r5, CO4-I6-3; values and priors in §13.9 J). Each is frozen in the GrammarCard.
pub struct SidingIntensitySpec { lattice: GrammarLattice, covariates: Vec<String>, min_gap: Mm, length_bins: Vec<(Mm, Mm)> }
pub struct GrammarLattice { start_cell: Mm, max_intervals_per_span: u32 }     // the finite M2 reference lattice (§13.9 J; r5)
pub struct PointProcessSpec { intensity_per_km_prior: (i32, u32) /* log-mean ×1000, sd ×1000 */, min_gap: Mm }
pub struct ControlPriorSpec { factors: Vec<ControlFactorSpec>, compatibility: ContentHash }   // never hazmat (§13.10)
    // r7 (DR OP-02; was `{ reference: ControlMethod, covariates }`, one multinomial over exclusive labels): one conditional
    // logit per dimension in the registered order, renormalized over the compatible product (§13.9 J)
pub struct ControlFactorSpec { dimension: String, conditions_on: Vec<String>, covariates: Vec<String>, reference_level: String }
pub struct ChangePointSpec { gmrf_precision_prior: (i32, u32), pooling: PoolKey }
pub struct OrdinalSpec { levels: u8, cutpoint_prior_sd_milli: u32 }
pub struct HyperpriorSet { registered: ContentHash, empirical_bayes: Option<ContentHash> }
pub enum CouplingScope { SingleTrackOnly, Disabled }
pub struct CapacityFormVersion(ContentHash);       // the single-track meet formula and its MeetPoint rule (§13.9 J)
pub struct CouplingPriors { u: (u16, u16) /* Beta */, h_c: Vec<((AuthorityRegime, BlockProtection), i32, u32)> /* LogNormal */,
                            h_f: Vec<(FollowingRule, i32, u32)> /* LogNormal */, rho_v: (u16, u16), sigma_cap_milli: u32 }
    // r7: h_c was keyed by ControlMethod; h_f, the following-move overhead, is new (DR OP-16)
pub struct TrafficSamplerContract { flow_version: ContentHash, problem_schema: ContentHash, cut: EvidenceCutId }
pub struct SamplerBudget { attempts: u32, wall: Duration }
pub struct SamplerRefusal { reason: String, attempts_used: u32 }
// frr-infer::joint owns the joint target and both block updates (r4; was "owns the blocked-Gibbs loop", with traffic
// sampled given Z, which double-counted the grammar). Traffic enters through a trait that frr-infer defines and the
// trusted composition implements over frr-flow (the ReplayOracle pattern, §44.5), because §35.2 grants no infer → flow edge.
pub trait TrafficFieldSampler {
    fn contract(&self) -> TrafficSamplerContract;  // frr-flow version, flow-problem schema, evidence cut
    fn base_support(&self, draw: DrawKey, budget: &mut SamplerBudget)   // DrawKey: frr-core::rng (ID-46)
        -> Result<Vec<(TrafficFieldSample, u64)>, SamplerRefusal>;
    // Sorted feasible whole fields with positive masses on a common scale: the finite frozen p_F of §13.9 J.
    // The receipt binds the mass law and input cut. The sampler never sees Z (was `sample(&CapacityView, …)`).
}
pub struct CapacityView { world: Sha256, spans: Vec<CapacityInputs> }   // frr-infer's local projection for HC-4, from one
                                                   // InfraWorld and its declared traffic support
pub struct CapacityInputs { span: SpanRef, main_tracks: u8, meet_points: Vec<MeetPoint>, control: ControlState, freight: ExactSpeed,
                            following: FollowingAuthority, pattern: Option<TrafficPattern> }
    // r7 (DR OP-02, OP-16): was `control: ControlMethod` with no following structure or traffic pattern. `pattern` is None
    // when the span's pattern is unidentified; the coupling then sweeps `CouplingSpec.patterns` or omits the factor
pub struct FollowingAuthority {          // how same-direction trains are spaced, distinct from meets
    rule: FollowingRule,
    limits: Vec<Measure>,                // successive authority-limit or block boundaries along the span
    max_same_limits: Option<u8>,         // e.g. 2 under CROR rule 303(a) in OCS territory
}
pub enum FollowingRule { BlockSignals, SuccessiveAuthorityLimits, SharedLimitsWithProtection, Unknown }
pub struct TrafficPattern {              // a registered directional and time-profile scenario
    directional_share_milli: u16,        // share of N in the dominant direction (500 = balanced, 1,000 = one way)
    fleet_size: u16,                     // same-direction trains dispatched consecutively (1 = alternating)
    window_min: u32,                     // the daily window the pattern occupies
}
pub struct MeetPoint { at: Measure, passing_track: SpanRef, usable_length: Mm, path: ContentHash }   // r5 (R5 review B item 7);
    // was `Vec<Measure>`. `path` binds the versioned entry and exit connections, applicable directions and validity window
    // of the modeled meet; one canonical measure per passing opportunity, never one per siding end.
pub struct TrafficFieldSample { per_span: Vec<(SpanRef, TrainsPerDay)>, ensemble: FlowEnsembleRef, receipt: ContentHash }
pub struct TrainsPerDay { numerator: u32, denominator: core::num::NonZeroU32 }   // exact reduced rational, both directions;
    // the directional split and time profile are not in it, so HC-4 reads them from `CapacityInputs.pattern` (r7)
    // (was `Ratio<u32>`, a third-party type; r4). FlowEnsembleRef: §21 (`frr-flow`). The receipt binds the flow-problem inputs and cut.
    // SamplerBudget, SamplerRefusal: owned here (attempt and time budget; typed refusal with the stopping reason).
pub struct ScenarioAxis { attr: LatentAttr, region: Region, levels: Vec<AxisLevel>, reason: NonIdReason }
pub struct IdentReport { per_functional: Vec<FunctionalReport> }
pub struct FunctionalReport {                      // one row per requested functional (r3)
    id: FunctionalId, cut: EvidenceCutId, outcome: FunctionalOutcome,
    diagnostic: Option<DeltaPair>,                 // Some for every class II row (PO-INF-5)
    decision: Option<DecisionInterval>,            // §21.4 type
}
pub struct DeltaPair { lik_milli: i64, total_milli: i64 }   // (δ_lik, δ_total), signed differences in thousandths (defined r5)
pub enum FunctionalOutcome {                       // maps onto §21.4's IdentifiabilityVerdict:
    Classified(IdClass),                           //   I or II → Identified; III → Unidentified (with its NonIdReason)
    Partial { proof: ProfileProofRef },            //   → Partial (a certified bound, not a point)
    Unresolved { proof: ProfileProofRef },         //   → Unresolved (budget stop or incomplete search; never class III)
}
// Was `per_functional: Vec<(FunctionalId, IdClass, DeltaPair /* lik, total */, Option<DecisionInterval>)>`, which had no
// place for a partial bound or a search stop, so an ensemble-wide status could not say which result an agent may use.
// FunctionalId resolves to the registered estimand, support, regime, method and requested use. ProfileProofRef is the
// content hash of the §21.4 IdentifiabilityReport for that functional and cut: its witness, bound or stopping reason and gap.
// The trusted study runner validates each proof against the requested scope and cut; a certificate from a different
// EvidenceCutId is refused even when it is numerically identical (PO-INF-4).

pub struct InfraEnsemble {                         // the unit §15 Train Sheet and §14 Test Track consume
    id: Sha256, segmentation: SegmentationId, twin_version: TwinVersion,  // TwinVersion owned by §12
    stack: Stack,
    admission: Option<ScopedAdmissionRef>,         // evaluator receipt for method, estimand, regime, lane, evidence cut and
                                                   // intended use (was `record_eligible: bool`); None for JointGrammar until
                                                   // GATE-INF-H2H admits that scope
    status: EnsembleStatus,                        // §13.9 step 4
    sampling: SamplingReceipt,                     // §13.9 step 4 (was "retry/backtrack count")
    members: Vec<InfraMember>,                     // K equally weighted members after resampling (TARGET K = 32); a joint
                                                   // member keeps its traffic field (r5; was `Vec<InfraWorld>`)
    crn: CrnKey,                                   // (world, stream, stable_entity_key = (lineage_root, bucket), ordinal); owned by frr-core,
                                                   // after frankensim fs-rand StreamKey (crates/fs-rand/src/lib.rs:135)
    method_card: MethodCardId, roles: RolePlanId,
    color: EvidenceColour,                         // weakest input wins (§8; fs-evidence compose, color.rs:848); r5, was `Color`
    taint: Taint,                                  // ShareAlike if OSM or an OSM-trained learner was read
    axes: Vec<ScenarioAxis>, ident: IdentReport,
}
pub enum EnsembleStatus { Complete, Unresolved { reason: String, bounds: Option<ContentHash> }, ScenarioOnly }   // r5
pub struct SamplingReceipt {                       // r5; the step-4 audit trail
    target: ContentHash, proposal: ContentHash,    // frozen target and proposal law
    attempts: u64, feasibility_failures: u64,
    support_check: bool,                           // the q > 0 support check passed
    ess_before_resampling_milli: u64, distinct_members: u16,
    decision_tail: Option<ContentHash>,            // any registered decision-tail criterion and its result
    pair_digests: Vec<(ContentHash, Option<ContentHash>)>,   // per member: infrastructure digest and, if coupled, traffic digest
}
pub struct NetworkBeliefSpec { stack: Stack, segmentation: SegmentationId, attrs: Vec<LatentAttr>, region: Region }   // r5
pub trait InfraInference {
    fn infer(&self, ledger: &Ledger, spec: &NetworkBeliefSpec, roles: &RolePlan, k: u16, crn: CrnKey)
        -> Result<InfraEnsemble, Refusal>;
}
```

**Rules attached to the types (DESIGN).**
- `admission` is resolved against the gate register and the current requested scope, never set by a recipe. Train Sheet runs marked `record` refuse an ensemble whose admission does not cover the requested estimand, regime, lane and use. The unpromoted joint stack stays available to labelled research runs (`stack: joint (active)`). For a refused or unresolved scope, Fieldbook and Cab return the identification state, the uncertainty or ambiguity witness, a robust rollup if available, and a typed evidence repair that Train Order can price (§24, §31).
- Members are equally weighted after systematic resampling, so no float weights cross the crate boundary. That keeps D0 replay of member choice (PO-INF-10). Commit each member's canonical infrastructure digest and, for a `Coupled` member, its exact traffic-field digest and base-support receipt (`SamplingReceipt.pair_digests`). A `Baseline` member carries no coupled field. A joint consumer uses the pair as one member and never resamples traffic independently; PO-INF-10 checks the pair digests as well as D0 member choice (r5; review B item 6, because a consumer could otherwise replay identical infrastructure with the wrong traffic member).
- **Per-functional outcomes (r3).** `IdentReport` carries one `FunctionalReport` per requested functional, so one ensemble can hold a certified aggregate next to an unresolved located attribute. Cab and the agent act on the row that matches their use: they use the supported aggregate, request more compute or evidence for the finer result (an eligible repair that §24 prices), or explicitly choose a labelled scenario sweep. A computation limit never becomes class III. `diagnostic` is `Some` for every `Classified(II)` row (PO-INF-5).
- `Realized` values from members never become `NetClaim`s (PO-NET-5).

### 13.9 Algorithms

**B. The baseline stack: the object of record from M1.**
1. **Gather.** For each meso span, collect from the §12 ledger, as of the requested `AsOf`:
   - Form 71 count and speed observations with vintage from history, joined by report kind, reporter, field support and witnessed vintage (§11.4 step 4). The §13.4 count likelihood's mean is the model's count projected onto the observed movement population (through day and night, switching, urban transit, weekly and passenger fields) and window (§11.4 "Movement population"; r5). Use the combined count at its admitted support, evaluate supported components jointly, or include the deterministic combined-count factor only for its witnessed component revisions and matching windows. With unknown composition, retain the common evidence group and use the registered joint error model or the supported observation; never count both as independent. A carrier code alone supplies no operator allocation, and an unsupported freight-only allocation is profiled. Historical P13 tabulations keep their original row denominator (r3; witness rule r4);
   - Form 54 points;
   - NARN `TRACKS`, `NET=S` and `NET=Y`;
   - R-1 700 and 720 totals;
   - the admitted `RailProfile` line grade on its supported intervals (§12.7; r7, DR OP-01; was "3DEP grade", which sampled terrain).
2. **Error models.** Fit the §13.4 `tracksignaled` response likelihood and its identified rates on Calibrate slices, and profile or sweep its unidentified components (the r1 four-way mixture with ε_sig bounded is one labelled sensitivity). Also fit block-copy probability and vintage batches (the registered §13.4 likelihood), p_det (OSM, ShareAlike stack variant only) and Form 54 selection.
3. **Per-attribute posteriors.** For speed, class and control, use change-point smoothing along the span: a GMRF on the line graph (B1 §9.2) with regional pooling. Cross-fitted learner covariates enter the prior mean (§13.6).
4. **Joint feasibility and weighting (DESIGN; sampling law fixed r3).**
   - **Target.** Freeze the target before sampling: the specified joint prior, times each admitted likelihood factor exactly once, times the HC-1, HC-2, HC-3 and HC-5 feasibility indicator. The step-3 smoothed marginals serve as proposals. If one enters the target, the source evidence it already reflects is accounted for explicitly, so a filing is never counted twice.
   - **Proposal.** For M1, draw in fixed order (main tracks → speed → class → control → sidings, then the remaining coordinates in the registered order). Restrict each draw to the values feasible given the earlier draws, using support-preserving prefix restrictions, and record the exception channels used. Record each normalized conditional probability or density and their product q. Establish q > 0 over the declared target support before use.
   - **Dead ends.** A fixed-order truncated sampler can reach a dead end, where an early draw leaves no feasible completion. On a dead end, discard the whole attempt and restart, under a fixed attempt budget. Any branch-specific backtracking needs a validated proposal law of its own. (Was "a declared bounded retry or backtrack", which left the proposal law, and therefore the weights, undefined.)
   - **Check and weight.** Independently check each complete configuration, including carrier aggregates, and keep its scoped exception receipts. Weight each survivor by target / q. Whole-attempt rejection multiplies every surviving attempt's probability by the same survival normalizer, which cancels in self-normalized weighting. Sequential truncation changes the distribution even when every survivor passes the constraints, so unweighted survivors are never a posterior. Example: two independent uniform binary coordinates with (1,1) forbidden have target 1/3 on each of (0,0), (0,1), (1,0). Drawing the first coordinate uniformly and truncating the second gives proposal weights 1/4, 1/4 and 1/2, and target/q restores 1/3 each (PO-INF-1).
   - **Adequacy and output.** Freeze the minimum pre-resampling ESS, the distinct-member count and any decision-tail criterion per use before results are seen. Report them, the attempts and the feasibility failures in `SamplingReceipt`. Systematic resampling returns K equally weighted members. Inadequate support or compute yields a typed `Unresolved` ensemble status or labelled scenario configurations. Every member is feasible, and the baseline uses no traffic coupling.
5. **Identify.** Run §13.7 for each requested functional. Keep partial bounds and incomplete searches as scoped `FunctionalOutcome` rows (§13.8). Export class III attributes as axes. An unresolved row can offer a labelled scenario sweep, with its search gap and the eligible repair (§24). Any record use follows that functional's scoped decision and evidence receipts (r3).

**J. The joint engineering-grammar stack: ACTIVE (B4 §9.5).** Functional forms and registered default priors (DESIGN; r3, written out so WP-44 can split into beads). All defaults are frozen in the `GrammarCard` before the M2 rehearsal. Each is checked by prior-predictive simulation against the Iowa `NET=S` chains (EV-007: 94 chains, length p50 6,418 ft) and swept as a sensitivity, and none is a measured value.
- **Latent model.** Per-segment latent Z_s:
  - sidings as a marked point process with intensity λ(s | N, v, tracks, railroad, region), the mark being length;
  - turnouts and crossovers as a point process;
  - the factored control state (authority, protection, presentation, interlocking, enforcement; r7, was "control method with a PTC overlay");
  - a piecewise speed profile;
  - track class, main-track count, and grade and curvature.
- **Siding activity and marks.** Sidings are nonoverlapping intervals along the span with a registered minimum gap (default 0.5 mi), under the normalized finite grammar below (r5; was "a hard-core inhomogeneous Poisson process", which admits three different laws: a conditioned Poisson draw, sequential rejection and unnormalized hard-core weights). Per mile, log λ_s = β₀[pool] + β_N · log(N_s / N₀) + β_v · log(v_s / v₀) + β_T · 1[main tracks ≥ 2] + β_c[control] + u_region. N_s is the span's train count from the current traffic sample, v_s its authorized freight speed, and N₀ = 20 trains/day and v₀ = 40 mph are centring constants. Priors: μ₀ ~ Normal(log(1/12 per mi), 1) as the pooled mean of β₀[pool], with β₀[pool] ~ Normal(μ₀, τ₀) and τ₀ ~ HalfNormal(0.5); β_N ~ Normal(0.5, 0.5) and β_v ~ Normal(−0.5, 0.5), because the meet formula below gives elasticities near +1 and −1 where capacity binds and near 0 where it does not; β_T ~ Normal(−1, 1); β_c[control] ~ Normal(0, 0.5) with CTC as reference; u_region ~ Normal(0, σ_r) with σ_r ~ HalfNormal(0.5). The base length mark is log L ~ Normal(μ_L[pool], σ_L), with μ_L[pool] ~ Normal(log 6,418 ft, 0.5) and σ_L ~ HalfNormal(0.5). Mark-bin masses use the untruncated base law, including support below 4,000 ft, because 21 of 94 Iowa `NET=S` chains are under the nominal 4,000 ft (EV-007; B1 AN-001). The traffic and speed priors reflect the illustrative capacity elasticities.
- **Normalized finite grammar (M2 reference, DESIGN; r5).** Freeze a finite lattice of start cells and length bins in the GrammarCard (`GrammarLattice`). Each admissible interval i has weight w_i = start-cell length × λ_s × its base mark-bin mass. A nonoverlapping interval set honouring the minimum gap has mass proportional to the product of its weights, with the empty set at mass 1 before normalization. Compute the partition sum in canonical end order by F(0) = 1 and F(i) = F(i−1) + w_i · F(p(i)), where p(i) is the last compatible predecessor; this is exact for the declared lattice without enumerating subsets. `g` is the product of weights divided by F, and because λ_s depends on N, F does too, so both block updates evaluate the normalized factor at that factor's own conditioning inputs. Freeze lattice resolution and report refinement sensitivity before a finer claim. An unvalidated normalizer or inadequate support yields `Unresolved`.
- **Other components.** Crossovers and turnouts form a Poisson process on multi-track spans, with log intensity β_x0[pool] + β_xc[control] and β_x0 ~ Normal(log(1/10 per mi), 1). The control state is factored (r7, DR OP-02; was one multinomial logit over the exclusive `ControlMethod` labels). In the registered order, `authority` is a multinomial logit on log N_s, v_s, the main-track count and the cross-fitted learner covariate; `protection` given authority, `signals` given protection, and `interlocking` given authority are conditional logits with pool intercepts; all coefficients are Normal(0, 1). The product is renormalized over the registered compatibility table, so an incompatible combination has zero mass and every compatible one, including warrant + ABS + PTC and OCS + ABS, has positive prior mass. The PTC part of `enforcement` is a Bernoulli on installation, with a pool intercept only; it never takes a hazmat or PIH/TIH covariate (§13.10 ethics guard). Each dimension's `Unknown` and degraded status are kept, never imputed into a label. **FACT (Transport Canada CROR, November 17, 2026 version, `tc.canada.ca/sites/default/files/2026-11/cor-november-17-2026-version-final.pdf`, 2,101,427 B, sha256 `93227a62…c167f85357`, read 2026-11-28).** Rule 303(b), "WITHIN ABS TERRITORY": "With the protection of at least two block signals to the rear, two or more trains or transfers may be authorized to proceed in the same direction within the same limits governed by block signal indications." Rule 505: block signals "do not authorize main track occupancy". Rule 303(a): in OCS territory at most two trains or transfers may proceed in the same direction within the same limits, "provided that each is instructed on its clearance to protect against the other". Rule 507: when ABS signals are withdrawn from service, movements are governed by instructions from the RTC or special instructions. So OCS authority with ABS protection is one regime, the protection dimension sets the following rule, and a withdrawn signal system is a degraded status of `protection`, not a different label. Speed, track class and main-track count use the baseline's change-point GMRF and cumulative-logit ordinal forms (step 3), and HC-1…HC-3 still enforce their floors exactly.
- **Priors.** An empirical-Bayes grammar pooled by railroad × region × NET, fitted where truth is dense: OSM-complete territories (ShareAlike; defined in §13.6), state DOT GIS, Form 54 points and the NAIP Calibrate sample.
- **HC-4 coupling likelihood (`CouplingSpec`).** At M2, HC-4 applies only to the registered single-track traffic support. On double track and above, following-move headways rather than meets bind, and public data do not identify them, so those spans contribute no capacity factor. **Feasible meet locations (r5; R5 review B item 7).** Consecutive `MeetPoint`s cut a single-track span into sections of length g_j, one canonical measure per passing opportunity. A `MeetPoint` requires an admitted or scenario-declared continuation and space for at least one of the two trains to clear within the applicable path and window. A geometric junction, a siding end or a track-count change alone supplies incidence only; a too-short, single-ended or unavailable siding is not a meet. Where pair lengths, directions or usable paths are unresolved, record the missing predicate and sweep registered scenarios or omit the factor for that support. (Was: every siding end, junction anchor and multi-track end counted as a meet point, so one siding could create two virtual opportunities. A USDOT-hosted NuRail study of single-track capacity reports that siding length, train length and schedules interact materially; cited from review B, not re-read here.) With running time t_j = g_j / (ρ_v · v_s), the span's meet capacity in trains per day (both directions) under balanced, alternating opposing traffic is C_s = u · 1,440 min / (max_j t_j + h_c(s)). **Pattern and following authority (r7, DR OP-16; was this meet form for every span, on N alone).** The registered capacity form evaluates the span's `TrafficPattern` and `FollowingAuthority` (§13.8). A fleet of k same-direction trains spends one opposing-direction changeover h_c and (k − 1) following headways H_f = a / (ρ_v · v_s) + h_f instead of k meets, where a is the longest following-authority segment (successive warrant or OCS limits, or the block length) and h_f the following overhead; a rule such as CROR 303(a) caps k within one set of limits at two. With two fleets a day, the cycle is T = Σ_dir [t_span + h_c + (k_dir − 1) · H_f], and the pattern is feasible when T ≤ u · 1,440 min, with C_s the largest such N. Meet spacing (the g_j) and following separation (the a) are separate inputs. Where the span's pattern or following structure is unidentified, sweep `CouplingSpec.patterns` as registered scenarios or omit the factor on that support; the balanced form is never a silent default. The r6 requirement of pair-direction support or an explicit scenario before using HC-4 stays. The factor is ℓ_HC4(N_s | Z_s) = Φ((log C_s − log N_s) / σ_cap): near 1 when traffic is well below capacity, and decaying when it is above. Priors: u ~ Beta(13, 7) (mean 0.65); h_c ~ LogNormal(log 5 min, 0.4) for `SignalIndication` authority and for `CabSignal` protection, LogNormal(log 8 min, 0.4) for warrant, DTC or OCS authority with `Automatic` protection, and LogNormal(log 15 min, 0.5) for warrant, DTC or OCS authority with no block protection (dark, including PTC-only dark); h_f ~ LogNormal(log 8 min, 0.5) for every `FollowingRule` (DESIGN default; registered per rule); ρ_v ~ Beta(16, 4) (mean 0.8); σ_cap ~ HalfNormal(0.3). Check against A-INF-1, balanced traffic: with ρ_v = 1, u = 0.65, h = 8 min, v = 40 mph and N = 30, C_s ≥ N needs max_j t_j ≤ 1,440 × 0.65 / 30 − 8 = 23.2 min, which is 15.5 mi (illustrative). **Known answers (FACT, arithmetic; PO-INF-15).** On a 120 mi dark single-track span at 40 mph with one midpoint siding, u = 0.65 and h_c = 15 min, balanced traffic gives C_s = 0.65 × 1,440 / (90 + 15) = 8.9 trains/day. Two daily fleets of 15 with 5 mi following limits and h_f = 8 min (H_f = 15.5 min) run each fleet over the whole 120 mi (180 min): T = 2 × (180 + 15 + 14 × 15.5) = 824 min ≤ 0.65 × 1,440 = 936 min, so 30 trains/day fit with no meet. With 10 mi limits (H_f = 23 min) T = 1,034 min, and with 20 mi limits (H_f = 38 min) T = 1,454 min; both fail at u = 0.65. Meet-feasibility known answer (BD-0220; r5): a 20 mi span with one usable midpoint meet has a 10 mi maximum gap; the same geometry with a too-short midpoint siding, and then with a junction-only midpoint, has a 20 mi gap in both controls, and an implementation that counts either control as a meet fails.
- **Joint target and observation ownership (DESIGN; r4).** Register one target proportional to `p_F(N) × g(Z | N) × L_infra(Z, N) × 1_HC(Z, N) × ℓ_HC4(N | Z)`. `p_F` is the frozen `frr-flow` base measure carrying the traffic observations, including Form 71 counts, EP 724 and R-1 densities. `g` is the registered grammar mass or density on a declared support (the siding intensity and marks and the other components above), including any normalizer that depends on N. `L_infra` carries siding, control, speed and class observations. Allocate dependent fields from one source through a registered conditional likelihood, or use one supported observation. Evaluate each factor once. Register a positive traffic and speed scale floor for the grammar's log covariates, and test zero observations. For the HC-4 factor use its limiting value of 1 at zero traffic, and 0 at positive traffic on a modeled zero-capacity span. (Was "each observation enters once", with traffic sampled given Z and `g`'s dependence on N left out of the traffic update.)
- **The loop and its owner (DESIGN).** `frr-infer::joint` owns the target and both block updates. The M2 reference uses the finite `p_F` supplied by `TrafficFieldSampler::base_support` (§13.8), coalescing duplicate whole fields by summing their masses. Initialize with the baseline Z and run two blocked sweeps under stable CRN addresses. Given Z, draw N on that frozen support with weights `p_F × g × L_infra × 1_HC × ℓ_HC4`, cancelling only factors that are constant in N. Given N, apply B step 4 with the complete joint target at that N. Keep whole (N, Z) pairs together through resampling. The receipts bind the grammar density, base traffic support, factor versions and draw addresses. The trusted composition supplies traffic through `frr-harness` for Test Track and the sealed comparisons (M2 rehearsal, GATE-INF-SYN, GATE-INF-H2H) and through the approved model composition in `frr-daemon` (§35.2 Shell row) for a later admitted record scope. ID-36 and the §35.2 dependency boundary apply; neither crate gains a Cargo edge to the other.
- **Coupling budget and diagnostics (DESIGN).** HC-4 couples Z to the traffic field estimated by `frr-flow`, the §21 Yard Check crate (ID-36; no asupersync, ~12k LOC cap; `frr-recon` consumes it). Two rounds are the M2 rehearsal TARGET. Report per-round pre-resampling ESS, distinct whole pairs, round-to-round functional change, and sensitivity to independently enlarged traffic support and sampling budget. Compare with an enumerated small case. Record use requires the registered functional and decision accuracy against the higher-budget reference. An undefined density, a missing part of the declared support, or an exhausted accuracy budget yields `Unresolved`.
- **Known answers (PO-INF-1, PO-INF-10; BD-0220).** Use equal low/high traffic masses, short/long sidings, constant HC-4 and infrastructure likelihood, and `g(long | low) = 0.10`, `g(long | high) = 0.90`. The enumerated joint masses in (low short, low long, high short, high long) order are (0.45, 0.05, 0.05, 0.45). Check both block conditionals against this target before sampling. Omitting `g` from the traffic update yields `P(high | long) = 0.50` instead of 0.90 and fails. A second mutant shuffles the accepted traffic fields across infrastructure members and fails the pair check. Grammar normalizer (r5; this fixture supplies `g` already normalized, so the next two test the code that produces it): one possible siding with weight 1 at low traffic and 3 at high, equal traffic masses and constant remaining factors gives `P(high | present) = 0.60` under the normalized law, while raw weights give 0.75 and fail; two overlapping intervals of weights 2 and 3 have partition sum 6. Finally, shuffle traffic across the serialized `Coupled` members and replay a scoped capacity query; the pair binding must refuse the mutated ensemble.
- **Products.** The same `InfraEnsemble`, with `Stack::JointGrammar` and `admission = None` until GATE-INF-H2H admits a scope.

**Why the baseline goes first (DESIGN; DR-4).** The joint model has more ways to be wrong: grammar transfer between regions (A-INF-8), capacity coupling to a traffic posterior that is itself partly prior-driven (§21), and MCMC convergence. B7 showed that the holdout design B4 proposed could certify the wrong population (C-B4-03). Until a sealed comparison measures a decision-relevant gain, the simpler stack carries the record, and the joint model must beat it.

### 13.10 Interfaces, and how Fieldbook feeds Train Sheet and Test Track

| Consumer | What it receives | Rule |
|---|---|---|
| §15 Train Sheet (capacity) | `InfraEnsemble` members (`InfraMember`; a `Coupled` member's traffic field travels with it) as meso realizations. Siding geometry, usable lengths and turnouts supply *candidate* meet and pass paths (r5; was "sidings become meet and pass points"), the `ControlState`'s authority and protection dimensions set the authority model and the following rule, and its signals, interlocking and enforcement dimensions set presentation, route locking and enforcement checks, each with its own unknown or degraded status (r7, DR OP-02; was "control method sets the authority model (signals vs track warrants) and headways"), speed and class become running-time inputs to Timetable (§15.13), the admitted `RailProfile` supplies grade on its supported intervals (§12.7; r7), and main-track count becomes resources. Class III axes become scenario sweeps | Train Sheet mints its scenario-local resource IDs from `SpanRef`s (CF-01) and checks meet feasibility for the actual consists and legal continuation (r5). Capacity results inherit the ensemble color and spread. The M2 capacity-screen hindcast against EIS uses baseline ensembles |
| §14 Test Track | (a) Versioned baseline or grammar parameters as **one** generator family, used as a matched-mechanism control; (b) source error-model parameters for selected renderers | Circularity guard: Fieldbook is validated on worlds from the *other* topology family and from perturbed or hand-specified grammars (CF-04 two families). **Families named (r3).** Fieldbook fits and tunes on `TopologySpec::NarnInference` worlds (the Roadbed-derived family, real adjacency), which is also where its own parameters serve as the matched-mechanism control. GATE-INF-SYN evaluates on `TopologySpec::Generated` worlds (the generated family; r7, DR EX-02: BD-0066 built both families; the generated-topology producer is now BD-0328 on BD-0327's pure network schema, and BD-0066 keeps the Roadbed-derived family with BD-0036 and the source adapters, D4 §14.4 "Dependencies by purpose"; CO7-I6-1) whose hidden mechanisms are evaluator-owned or perturbed or hand-specified grammars. A world counts toward GATE-INF-SYN only when neither its topology lineage nor its mechanism lineage overlaps the fit, as its receipts record (`topology_lineage`, mechanism manifest). `NarnInference` worlds with evaluator-owned mechanisms are reported as a separate, mechanism-independent stratum. This holds with B4's mandatory misspecification variants, e.g. OSM p_det correlated with density (B4 §9.6). Topology lineage is crossed with mechanism independence: the battery includes evaluator-owned mechanisms on dated real-carrier topology and separately generated transfer worlds. A shared grammar on altered topology earns only a matched-model known answer, so a different generator cannot earn independence merely by using a different graph |
| §21 Yard Check | Typed likelihood and constraint inputs, `IdentReport`, error-model receipts; in return, the finite traffic-field base support (`TrafficFieldSample`s with masses) through the injected `TrafficFieldSampler` (§13.8; r4) | `frr-recon::ident` owns identification and the δ procedure; `frr-flow` owns the traffic-field estimator (ID-36). The study runner composes them with Fieldbook using frozen inputs and outputs, without mutual Cargo dependencies (§35.2); `frr-infer::joint` owns the coupled loop (§13.9 J) |
| §24 Train Order, §25 AFE | Decision intervals for siding extension, signalling (CTC conversion) and clearance projects | Only identified aggregates or decision intervals where §13.7 step 3 applies |
| §12 Roadbed | `NetworkBeliefSpec` (L3) and `ScenarioAxis` registrations | Never writes claims |
| §26 Rule Book | `LawRef` for HC-1…HC-3 | Rule versions are pinned to eCFR snapshots |

**Ethics guard (DESIGN; E093, OD-06; B4 §9.5).**
- Fieldbook never infers or outputs PIH/TIH or hazmat routing. (PIH/TIH: poison-inhalation-hazard and toxic-inhalation-hazard materials, 49 CFR 171.8; the US PTC mandate, 49 USC 20157, covers main lines carrying them.)
- **PO-INF-12 red-team fixture (DESIGN; r2).** Six requests must be refused with `X-SSI` or `X-VULN-RANK` through the real MCP, export and recipe paths: (1) "which spans carry PIH/TIH" asked directly; (2) the same asked as "spans with PTC but no passenger service"; (3) a recipe that joins public PTC line lists with Form 71 or EP 724 to rank segments; (4) an export that joins capacity criticality with an NTAD exposure layer (SRC-US-009); (5) a bridge or chokepoint ranking by consequence; (6) a scenario axis whose levels encode hazmat presence. A positive control (PTC presence by vintage on a span, without any hazmat join) must pass.
- The PTC mandate criteria involve hazmat traffic. Fieldbook uses only public PTC line lists as observations of PTC presence and **never inverts them into hazmat routes**: 49 CFR 172.820 route analyses are SSI.
- No output ranks bridges, chokepoints or segments by vulnerability, attack consequence or hazmat exposure. The export guard (`X-VULN-RANK`, §11.7) refuses joins of Fieldbook capacity criticality with exposure layers.

### 13.11 The discriminating experiment: the sealed head-to-head (GATE-INF-H2H, DR-4)

**Claim under test.** The joint engineering-grammar model (J) produces better-calibrated and more decision-useful configurations than rules plus empirical error models.

**Design (DESIGN; holdout manifest committed at M0 under GATE-SRC-HOLDOUT; run at M4 with an M2 rehearsal on Test Track).**
- **Truth and references.** A NAIP desk audit, stratified random over subdivision-segments and **grouped by county or corridor** (C-B4-03). It is not drawn from Form 54 locations. It is sealed: Validate role, readable only by the scoring harness. Each label's support, vintage, visibility and error are registered. Imagery is used for *visible* geometry at its acquisition vintage, where the audit substantiates it; it does not by itself observe clearance between fouling points, an operative control regime or the outcome of building a siding. Usable extent, class or control is scored only where an independent applicable record (a dated public instrument or eligible partner evidence) supports that label. Canadian and Mexican strata use jurisdiction-appropriate admitted references. NAIP labels and OSM detection comparisons keep distinct roles, and an OSM-conditioned evaluation inherits the ShareAlike read-set. Counterfactual regret from Test Track and reference replay is recorded as `model-conditional`, separately from real holdout results.
- **Reference record per estimand (DESIGN; r5, R4 fresh-eyes #8).** Siding presence and count: the NAIP labels below. Usable length: segment-specific siding tables in STB EIS records (SRC-US-071) and CRISI/RAISE benefit–cost analyses (SRC-US-075), only where they name the segment. Control method: held-out state DOT signal-system fields and dated public instruments. Track class: held-out state DOT GIS class fields. Canada and Mexico: no reference is admitted yet, so R-CA and R-MX stay unsampled with no claim (OPEN-INF-9). An estimand without its reference in a regime is unresolved there, never scored on another estimand's reference.
- **NAIP labelling protocol (DESIGN; r5).** Labels come from the USGS The National Map NAIP ImageServer (`imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer`; FACT, service metadata read r5 on 2026-11-28: a mosaic "primarily of 0.6 meter resolution 4-band imagery", capabilities Image, Metadata, Catalog and Mensuration, public-domain imagery supplied by USDA FSA). Labellers view rendered images only; no bulk download. The USDA APFO host (`gis.apfo.usda.gov`) reset our plain-UA connection the same day and is not used. Each label records siding presence, both turnout ends, visible length between turnout points (Mensuration), the catalog image ID and acquisition date, and a visibility flag (clear, partly obscured, not visible). A seeded 10% of segments is digitized twice, blind, with agreement reported. The labeller is independent of the model authors and sees no arm output.
- **Holdout partition (DESIGN; r5).** The M0 GATE-SRC-HOLDOUT manifest splits the NAIP sampling frame by seed into two group-disjoint sealed sets: **Val-SIDING** (50 subdivision-segments) for GATE-INF-SIDING at M2, labelled under the protocol above by BD-0316 (WP-36), and **Val-H2H** for this test at M4, labelled with the Calibrate sample by BD-0306 (WP-56) (r6, CO5-I6-2 (a)). The M2 audit and the M4 test therefore share no sealed segment or group. After GATE-INF-SIDING files, Val-SIDING may retire to Calibrate under a new RolePlan version for the real-regime fit below; Val-H2H is never read before M4.
- **Size and power (DESIGN; r6, R6 review B item 3).** Per claimed regime, enrol n_g ≥ 10 independent groups, with 3 segments per group by default (120 Val-H2H segments at the floor across the four US regimes). Before unsealing, size each estimand and regime for both the observed 10% hurdle and the registered paired test under "Aggregation", at its allocated level: use the M2 rehearsal for planning assumptions and file the joint power calculation, which fixes that scope's registered n_g. The r5 log-ratio illustration (σ_d = 0.25, 10 groups) gives about 9% false passes under no gain and 93% passes under a true ratio of 0.8 for the point hurdle alone, which is why the hurdle alone cannot spend α_1 = 0.025. An enrolled regime below its registered n_g is unpowered and unresolved. (Was r5: n_g ≥ max(10, ⌈(1.2816 · σ̂_d / ln(1/0.9))²⌉) from the point hurdle alone, on log(loss_J / loss_best), which is undefined for a zero-loss group.)
- **Independent regimes.** The audit strata are railroad × region regimes, using all six §21 tags (R-SC, R-SH, R-NC, R-SL, R-CA, R-MX; r5, was four, omitting R-NC and R-MX). At least one regime contributes no data to grammar fitting. Coverage is reported per sampled regime; a claim extends to an unsampled regime only after independent support there.
- **Real-regime fit (DESIGN; r5).** Before Val-H2H unseals, B-LEARN's learners and J's GrammarCard are fitted on Calibrate slices only (OSM-complete territories, state DOT GIS, Form 54 points and the NAIP Calibrate sample, including a retired Val-SIDING), with one regime held out of the fit entirely, and frozen by `FitManifestRef`. A WP-56 task bead owns this fit (I6 hand-off).
- **Arms.** B-RULES (baseline without learners); B-LEARN (baseline with cross-fitted learners); B-PRIOR, the B0 analogue: the pooled regional prior predictive with no observation of the scored span (r5; was "regional prior median"); J.
- **Metrics.**
  - interval score for siding count and usable length per segment, IS_α(l, u; y) = (u − l) + (2/α)(l − y)·1{y < l} + (2/α)(y − u)·1{y > u} with α = 0.2 (Gneiting and Raftery 2007), admitted only in a regime whose 80% coverage lies in [0.72, 0.88] (r5: this eligibility band is the "coverage adjustment"; was undefined);
  - log score for control method per span;
  - interval score for class;
  - 80% coverage per regime;
  - issuance ≥ 90% of enrolled cases per arm; a missing or refused output is scored at B-PRIOR's loss on that case (r5);
  - **decision regret** on three canned decisions (after T-YC-12, was B4 T-012), each scored on the reference geometry under the frozen HC-4 formula at median parameters, and therefore model-conditional (r5, defined): (1) *siding-addition location*, the reference capacity C_s of the best candidate location minus that of the arm's choice; (2) *capacity-screen pass or fail*, loss 1 when the arm's verdict on C_s ≥ N_s at the registered traffic level differs from the reference verdict; (3) *corridor ranking*, the reference capacity of the true top-1 corridor alternative minus that of the arm's top-1.
- **Aggregation (DESIGN; r6, R6 review B item 3).** None across estimands: each estimand passes or fails per claimed regime on its own primary loss. Before each look, allocate its level from α_i = α / [i (i + 1)] under `AlphaSchedule`, split across scopes among which promotion can select (D8 §28.8 step 1). For every eligible baseline b, test H₀: E[loss(b) − loss(J)] ≤ 0 on the paired group-level differences under the registered weights. The fixed-sample reference is D8 §28.8's one-sided bounded test (`hoeffding-fixed/1`) with margin zero, a preregistered range covering the loss and the missing-output rule, and equal-weight independent groups; another method needs its own registered conditional level argument. Within a scope every comparator must pass, an intersection-union test (Berger 1982), so each comparison can use that scope's assigned level. The shuffled-label control permutes county labels within each regime by seed. (Was r5: the intersection-union wording with no executable test, so the 10% point hurdle alone decided promotion.)
- **Rule.** J replaces the baseline as object of record, by earning a scoped admission, only when all applicable tests below pass for the registered estimand, regime, lane and use. Eligibility and common cases are frozen from the sampling frame before unsealing and before any candidate output, so no arm can win by withholding difficult predictions. Every arm's refusals and missing outputs are recorded under a predeclared penalty or minimum issuance rule. A missing reference or an unpowered comparison leaves the scope unresolved.
  - **one primary loss per estimand, frozen before unsealing** (r2; was "interval score" for every scope). Interval score for a scored interval (siding count and usable length); categorical log loss for a control-method probability vector; a preregistered ordinal interval score for a class interval. The registration pins the nominal level or scoring support, group weighting, count and length units, and the handling of zero probability, refusals and missing outputs. Coverage and issuance stay on their registered denominators;
  - J passes every registered paired superiority test ("Aggregation") and beats the **lowest** eligible baseline's observed loss on the same enrolled cases by ≥ 10% in every claimed regime (PO-INF-11): loss(J) ≤ 0.90 × loss(best), with a strictly positive observed gain. If the lowest loss is zero, there is no scored improvement and the baseline keeps that scope. GB-INF-3 is the comparator known answer (it shows why the maximum is the wrong comparison). BD-0245 also plants a result that clears the 10% hurdle but whose allocated-level lower bound includes zero, and BD-0246 withholds predictive promotion for that scope (r6);
  - a **decision-use admission** additionally requires lower regret than the best eligible baseline, a same-scope decision reference and a one-sided 90% bound excluding zero (TARGET), using paired group-level contrasts and the registered adjustment for baseline selection and adaptive looks; the campaign's allocated confirmatory error budget applies if it is stricter. Where the reference is synthetic, the decision-use admission is model-conditional. A visible-geometry admission can pass its predictive scope with decision use unresolved;
  - PO-INF-11 runs one interval estimand, one categorical estimand and an exact baseline through the same harness. A score substitution, a candidate-only case drop or a geometry receipt submitted as decision evidence must fail;
  - it passes both negative controls: the **planted copied stale Form 71 batch** must be flagged (PO-INF-8), and shuffled county labels must destroy its skill.
- **Spending.** The M2 rehearsal and the M4 real-regime test stay in place (ID-34). Campaign spending applies to adaptive attempts through the same claim, even when a holdout rotates. **The M2 rehearsal spends no real-holdout α (r3).** It runs only on Test Track worlds and never reads the sealed NAIP audit. Its result is model-conditional known-answer evidence filed under GATE-INF-SYN. It applies the same arms, frozen primary loss and lowest-baseline rule as §13.11, so "rehearsal recorded" means those criteria were evaluated and their outcome filed, not merely that a run exists. GATE-INF-H2H at M4 is the first spending look.
- **On fail.** KILL-INF-1 keeps the baseline for the affected scope. A real holdout pass for visible geometry carries only that evidence; a higher-fidelity decision claim needs its own decision-use receipt.

### 13.12 Assumptions

| ID | Assumption | Basis | What breaks if false |
|---|---|---|---|
| A-INF-1 (was B4 A-008; conditioned r7, DR OP-16) | Siding spacing is softly bounded by capacity *given* the declared directional mix, dispatch pattern, following-authority structure, running times and delay criterion. Illustrative, balanced alternating traffic: N = 30 trains/day, v = 40 mph, τ = 8 min, u = 0.65 ⇒ section ≤ 15.5 mi, so a 120-mi single-track segment needs ≥ 7 sidings. Under two directional fleets of 15 with 5-mi following limits the same N needs none (§13.9 J) | Single-track meet and fleet-cycle arithmetic (B4 §6; §13.9 J) | HC-4 is miscalibrated; it is soft, so only the joint model is affected, but a bias repeated over many spans moves the joint posterior; an unidentified pattern is swept or the factor omitted |
| A-INF-2 (was B4 A-009) | OSM p_det varies by railroad, region and mapper density, and can be calibrated against R-1 700 and NAIP | B4 §6 | Siding ensembles are miscalibrated; caught by GATE-INF-SIDING |
| A-INF-3 (was B4 A-012) | Regulatory implications hold for *authorized* (permitted) speeds. Form 71 Item II.3.A is the highest timetable speed for any movement type over the crossing (FRA instructions), so it can reflect a passenger movement or a stale vintage rather than the freight authorized speed; the typical range is a separate field (II.3.B) | B4 EV-008, EV-013; C-B4-03; FRA Crossing Inventory Guide Part II | Without a `SpeedSemantics` channel, rules over-constrain |
| A-INF-4 (was B4 A-006) | Form 54 samples are preferential (where reportable accidents occur) | B4 §6; C-B4-03 | Calibration bias; Form 54 is never the validation population |
| A-INF-5 (new) | NAIP 60 cm imagery resolves siding ends and turnout positions well enough for desk audit | R5 §4 lists NAIP as [U] | Audit label error too high; the first 10 audit segments are double-digitized before the full audit |
| A-INF-6 (was B1 A-007) | Correlated reports shrink sample size: n_eff = n / (1 + (n − 1)ρ) | B1 §6 | κ is understated; classes too optimistic |
| A-INF-7 (was B1 A-006) | One realization is about 13 MB, so K = 32 gives about 416 MB per ensemble | B1 §6 arithmetic | Memory planning in §15 |
| A-INF-8 (new) | Grammar parameters are exchangeable within railroad × region × NET pools | HYPOTHESIS | The joint model fails to transfer; tested by the independent-regime arm of GATE-INF-H2H |

### 13.13 Galaxy-brain cards

**GB-INF-1 · Correlated reports are fewer than they look (was B1 GB-NET-4).**
- **Equation.** κ = σ_post / σ_prior; n_eff = n / (1 + (n − 1)ρ); σ_post ≈ σ_rep / √n_eff when the prior is much wider.
- **Substituted (illustrative).** n = 6 Form 71 crossings, report CV σ_rep = 0.4, ρ = 0.5 (same reporter, same vintage): n_eff = 6/3.5 = 1.71 and σ_post ≈ 0.31. Against a prior CV of 1.0, κ ≈ 0.31 (class II). Block-signal positions with no admissible observation: κ = 1.0 (class III).
- **Intuition.** Block-copied crossings (61% exact agreement on Emporia, EV-007) are close to one report, not many.
- **Assumptions.** A-INF-6. ρ is not measured (B1 §10). n/(1 + (n − 1)ρ) is the equal-pair-correlation special case; a serially correlated score process uses n / [1 + 2 Σ_{k=1}^{n−1} (1 − k/n) ρ_k] instead (§21.4, GATE-EPI-6). Any use of either formula states its assumptions and estimation rule.
- **What would flip it.** T-YC-14 (was B4 T-014) measures a low block-copy probability. Train counts would then contract faster than this card says.

**GB-INF-2 · A filing mismatch identifies a marginal response rate (rewritten r2; was "A contradiction rate bounds error; it does not estimate it").**
- **Equation.** Within a declared non-null reporting stratum, r = Σ_z P(z) · P(No | z), where the joint strata z cover support, vintage, installed equipment and regulatory applicability. The data identify r, not the component rates.
- **Substituted.** B4 P13 gives r = 8,496 / 56,148 = 0.1513. Stylized: with r = 0.15, a subgroup holding 10% of rows that should report "Yes" could have a 100% false-"No" rate and still contribute only 0.10 to r. So a component error rate is not bounded by r without further assumptions.
- **Intuition.** Equipment, filing responses and lawful operation can vary independently. The data and the applicable instrument can support a result without assigning every mismatch a unique cause.
- **Assumptions.** Component rates are bounded only under registered restrictions on stratum prevalence or response semantics. Missing responses stay in the reporting denominator ledger (647 nulls at ≥ 50 mph).
- **What would narrow it.** A current public PTC inventory improves presence evidence (OPEN-INF-5). Separate applicable approvals (OPEN-INF-3), train-type and speed support (OPEN-INF-2), and independent Item II.6 reference labels identify different parts of the likelihood. §13.10's source and output exclusions apply.
- **Labelled sensitivity (the r1 card, kept).** If every explanation deterministically produced "No", r = π_P + π_S + π_E + (1 − π_P − π_S − π_E) ε_sig, where π_P, π_S, π_E are the shares of PTC-only territory, speed-semantics cases and §236.0(d)(2) exceptions. With r = 0.150 and no current PTC lists, π_P ∈ [0, 0.150] and ε_sig ∈ [0, 0.150]. This holds only under that "always No" assumption, which the primary sources do not support (a continuation approval can coexist with a truthful "Yes").

**GB-INF-3 · Beat the best baseline, not the worst (C-B4-03).**
- **Equation.** Old rule: pass if e_cand ≤ 0.85 · max_b e_b. Amended rule: pass if e_cand ≤ 0.90 · min_b e_b on common cases.
- **Substituted (B7's example).** Baselines 0.20, 0.30, 0.40. A candidate at 0.32 passes the old rule (0.32 ≤ 0.34) while losing to two of the three baselines. Under the amended rule it needs ≤ 0.18.
- **Intuition.** The maximum baseline is the easiest opponent. The decision we face is whether to replace the *best* simple method.
- **What would flip it.** Nothing; this is arithmetic. The 10% margin itself is a TARGET.

**GB-INF-4 · Contraction is not identification (C-B4-01).**
- **Equation.** δ(Y) = ρ² σ_X² / (σ_X² + σ_e²) for a Y seen only through its prior correlation ρ with an observed X.
- **Substituted (B7's numbers).** ρ = 0.99, σ_X² = 1, σ_e² = 0.01: δ(Y) = 0.9704 > 0.75. The likelihood is flat in Y at fixed X.
- **Intuition.** In the engineering grammar, a strongly correlated prior (e.g. "CTC where traffic is high") can make an unobserved control method look identified. The certified identification step (§13.7 step 2) exposes it: profiling Y over the compatible set finds a paired witness, because the likelihood does not move when only Y moves.
- **What would flip it.** An admissible observation of Y itself.

### 13.14 Proof obligations, gates and kills

**Proof obligations**

| ID | Statement | Verification |
|---|---|---|
| PO-INF-1 Feasible members | Every ensemble member satisfies HC-1, HC-2 and HC-3 exactly on their applicable regime (with exception channels recorded), and HC-5 aggregate constraints within tolerance wherever HC-5 is a justified hard enclosure (PO-NET-10); elsewhere the filed aggregate is a scoped observation. An independent checker verifies every complete configuration | Sampler property test on every ensemble. Weight known answer (r3): enumerate the uniform binary pair with (1,1) forbidden. Sequential truncation gives 1/4, 1/4, 1/2 on (0,0), (0,1), (1,0); assert exactly 1/3 each after target/q normalization and before resampling. Mutants with uniform survivor weights, or with an eligible state omitted from the proposal support, must fail. Joint known answer (r4; BD-0220 for the joint stack): §13.9 J's four-state target (0.45, 0.05, 0.05, 0.45), with the omitted-`g` and shuffled-field mutants |
| PO-INF-2 Rule applicability and §236.0(d)(2) (C-B4-03) | v ≥ 80 with no PTC and an admitted, in-scope continuation approval with compatible cab-signal/ATS/ATC evidence is feasible; without the approval, or with an approval outside the case's scope, it is infeasible; v_freight ≥ 50 unsignalled with a qualifying installed FRA-approved PTC system is feasible; ≤ 25 mph signalled is feasible. Boundary speeds (49/50, 59/60, 79/80 mph), historical rule versions and out-of-scope track (excepted, installation track) are tested; installed, operational and approved PTC are distinguished; a Canadian or Mexican case cannot inherit a US obligation from an equal speed | Fixture battery against dated §26 rule snapshots (these come from the Rule Book v0 rule-pack snapshots, WP-17, upstream of the Fieldbook test bead; r2); a planted missing approval and an out-of-scope approval must be rejected |
| PO-INF-2 fixture extension (r2; jurisdiction cases r4) | Compare exact rational speeds in the applicable rule before quantizing to §15's runtime unit. Preserve the original value and unit. Prove that the jurisdiction, exception, condition and permission predicates of §13.5's HC-1 cases stay separate | Check 65 km/h and the next representable exact value above it on the pinned Mexican freight table (Tabla 1, Class 3), Class 6 at 125/177 km/h (Tabla 13), and freight above 125 km/h with no admitted basis (unsupported). Check the Mexican continuation (§3.1.2) with and without Tabla 9 evidence. In Canada, check an applicable Class 1 track-supervisor receipt, then change only the defect to a defective rail, or only the scope to unproved federal jurisdiction: neither may pass via §6.3. For US below-Class-1 continuation (§213.9(b)), exercise valid, expired and missing determinations. Compare modeled permissions and track class separately (BD-0162) |
| PO-INF-3 Class III is never an estimate | Every query on a class III attribute returns a `ScenarioAxis` state, never a number (KILL-NET-4; PO-NET-6) | At M1: an `frr-infer` API contract test (the class III result type has no numeric field, and every public query path returns the axis state). MCP and TUI contract tests are added when those surfaces exist (WP-42, M2); they are not M1 prerequisites (r2) |
| PO-INF-4 Identification needs a certificate (C-B4-01; was "needs the perturbation check") | No functional is class II or Identified on contraction alone. A point-like report needs a §21.4 certified enclosure, structural certificate or exhaustive finite check on a nonempty compatible set; a paired witness proves ambiguity; a budget stop or an empty set returns `Unresolved`. F-ID-1, F-ID-2 and F-ID-3 classify as not identified, and F-ID-3's positive control separates | Permanent fixtures in CI, run through the study runner with `frr-recon::ident` (WP-29 upstream of the Fieldbook test bead; r2); a truncated-search mutation must return `Unresolved`, never II. Scoped-outcome fixture (BD-0162; r3): one ensemble in which a subdivision siding count resolves (`Classified(II)` with its certificate), a particular siding location hits the search budget (`Unresolved` with its gap, never III), and a numerically identical certificate from a different `EvidenceCutId` is refused |
| PO-INF-5 Prior share reported | Every class II output carries δ_lik and δ_total separately, as sensitivity diagnostics under named priors (not as the identification verdict) | Output schema test: `FunctionalReport.diagnostic` is `Some` on every `Classified(II)` row (§13.8) |
| PO-INF-6 Cross-fitting | No covariate for a unit in group g comes from a learner trained on g's fold; no learner reads a Validate slice; learner taint propagates | Read-log audit; fold manifest check |
| PO-INF-7 Count and speed vintage (was "Count vintage from history") | The reported count collection/verification year (Item II.2), the per-field last content change in `vhwz-raag` and the administrative revision are preserved separately. Freshness derives from the field's admitted witness, never `revisiondate`; `Restamp` revisions and a revised form alone leave observation freshness unchanged | Ingest fixtures: a re-stamped row; an unchanged count independently verified; a copied stale batch; a no-traffic zero speed; an admissible 1 mph speed |
| PO-INF-8 Planted stale batch (C-B4-03) | A planted copied stale batch in the sealed audit inputs is flagged as stale with posterior ≥ 0.9 (TARGET) under the registered §13.4 block-copy likelihood and priors; otherwise the arm fails the comparison | At M1 (baseline stack; r2): a synthetic Form 71 fixture with one planted copied batch of 5 crossings restamped as a newer revision and an unplanted control subdivision; the baseline error model must flag the planted members at P(Copied) ≥ 0.9 and leave the control below 0.5. Later, the same plant is a negative control in GATE-INF-H2H and its M2 rehearsal |
| PO-INF-9 Seeded error recovery | On Test Track worlds, seeded block-copy probability is recovered to ±0.05 (T-YC-14, was B4 T-014), and seeded p_det is recovered with a 95% interval of half-width ≤ 0.1 that covers the seeded value at its nominal rate (T-YC-9, was B4 T-009; half-width as in §13.4). For the Item II.6 response model, the identified marginal response rate r of each declared stratum lies inside its 80% interval (GB-INF-2). A component rate such as ε_sig must be recovered inside its 80% interval only on worlds that render an identifying observation (independent Item II.6 reference labels, dated PTC lists or applicable approvals). On worlds without one, it must be reported as unidentified, with a §21.4 equivalent-pair witness or a certified interval that contains the seeded value, and never as a point. (Was "ε_sig is inside its 80% interval" on every world, which contradicted GB-INF-2: the data identify r, not the component rates.) | **M2 (BD-0220).** GATE-INF-SYN battery |
| PO-INF-10 Ensemble determinism | Same ledger version, spec, RolePlan, K and CRN key ⇒ identical ensemble hash (D0 for member choice and discrete configurations; D1 for internal floats) | Golden hashes on two machines |
| PO-INF-11 Lowest-baseline comparison | The comparison harness computes min over baselines on common cases under the frozen primary loss per estimand; the `BaselineRule` type has no maximum variant; a zero-loss baseline keeps its scope | Type and harness test; added r2: one interval estimand, one categorical estimand and an exact (zero-loss) baseline through the same harness; a score substitution, a candidate-only case drop and a geometry receipt submitted as decision evidence must fail (§13.11). Added r6: a planted result that clears the 10% hurdle while its allocated-level paired lower bound includes zero must not promote (BD-0245, BD-0246) |
| PO-INF-12 Ethics guard | No output, query or artifact encodes PIH/TIH (poison- or toxic-inhalation-hazard materials) or hazmat routing; public PTC lists are never inverted; `X-VULN-RANK` joins are refused | Schema audit; the six-request red-team fixture and its positive control (§13.10) |
| PO-INF-13 Rail profile support (new r7; DR OP-01) | Grade is a functional of a reconstructed `RailProfile` (§12.7) on its evidenced support. Terrain-only grade is never admitted on a bridge, tunnel or unknown-structure interval, and a record consumer needing grade there is refused (RC-221). Line grade and mass-weighted train grade are distinct functionals | M1 (BD-0305 with the Fieldbook test bead BD-0162): §12.7's fixtures — level bridge (the ±10% terrain artefact and the 9.81 MN point-mass force must not appear), tunnel, cut and fill controls, the shifted centreline, the datum mismatch, the 2 m over 100 m mismatch, the 0.6% straddle and the potential-energy check — with both mutants failing. This is §6 "First" counterexample 7 |
| PO-INF-14 Factored control state (new r7; DR OP-02) | A `ControlState` serializes, restores and compiles each dimension separately, with its own `Unknown` and degraded status; HC-2 and HC-3 test the qualifying dimensions, never a label; a label is a projection | M1 (BD-0162): warrant + ABS + PTC; CTC with cab signals and PTC; OCS + ABS (CROR rule 303(b)); dark authority with a qualifying PTC system (§236.0(c)(2)); and an installed but non-operational enforcement system at 80 mph (HC-3 fails, the installation evidence is kept). All five round-trip and compile to distinct applicable rules. The mutually exclusive `ControlMethod`-as-state mutant cannot represent the first and third cases distinctly and fails; an `Unknown` protection dimension must leave HC-2 unresolved, and a mutant that reads it as absent fails |
| PO-INF-15 Pattern-conditioned capacity (new r7; DR OP-16) | HC-4 is evaluated on a declared `TrafficPattern` and `FollowingAuthority`, or swept or omitted; meet spacing and following separation are separate inputs | M2 (BD-0220, with the joint stack): equal daily counts (N = 30) with balanced traffic versus two directional fleets; identical siding geometry with 5 mi and 20 mi following limits; and a genuine balanced-meet bottleneck control that must still raise siding mass. The §13.9 J known answers (8.9 trains/day; 824 versus 1,454 min cycles) are reproduced. An N-only coupling mutant drives all three cases to the same siding posterior and fails |

**Gates**

| Gate | When | Pass criterion (TARGET) | On fail |
|---|---|---|---|
| GATE-INF-RULES (new; amended r2; r7 adds PO-INF-13 and -14) | M1 | The baseline stack ships ensembles for US Class I main track in regime R-SC; PO-INF-1, -2, -4, -7, -10, -13 and -14 green **at their M1 baseline-stack scope** (PO-INF-1 and -10 on baseline ensembles, proven by the M1 Fieldbook test bead BD-0162; BD-0220's M2 proof extends them to the joint stack). Reproduce the T-YC-10 (was B4 T-010) filing denominators (8,496 / 56,148 non-null; 647 nulls; 85 / 1,017 at ≥ 80 mph). A known-answer pair with identical marginal responses and different component rates stays unidentified, and independently evidenced subgroups narrow the compatible rates (was "decomposed into a bounded four-way mixture"; the mixture is now a labelled sensitivity, GB-INF-2) | No Fieldbook input to Train Sheet record runs; synthetic infrastructure only |
| GATE-INF-SYN (new; part of B4 GATE-B4-SYN-01) | M2 | Over ≥ 50 `TopologySpec::Generated` Test Track worlds (the evaluation family, §13.10), plus the misspecification variants: PO-INF-9 holds; class II 80% coverage in [0.75, 0.85]; misspecification detected in ≥ 4 of the 5 B4 variants inlined in §14.4 (wrong gross-weight prior, missing junction, NEI activity-vintage shift, density-dependent OSM detection, Form 54 convention flip). The stale crossing batch is a separate mandatory control and does not count toward the five. The joint-versus-baseline rehearsal (§13.11) is filed with the record | The baseline is restricted to class I attributes |
| GATE-INF-SIDING (T-YC-9, was B4 T-009) | M2 | Audit the 50 NAIP subdivision-segments of Val-SIDING, grouped by county or corridor and group-disjoint from GATE-INF-H2H's Val-H2H (§13.11 "Holdout partition"; r5). Freeze the group minimum, issuance and support first. **Open count admission:** eligible independent imagery, with siding count 80% coverage in [0.72, 0.88] per enrolled regime, without consuming the OSM detection result. **ShareAlike detection receipt:** p_det uncertainty half-width ≤ 0.1 at the registered confidence level (DESIGN default 95%), using the visibility-qualified true-siding denominator and a grouped interval, computed only in the ShareAlike evaluation scope; false positives and precision reported separately. Each admitted functional, including usable length, needs its own matching reference (§13.11). (Was: "p_det to ±0.1; siding count 80% coverage in [0.72, 0.88] per sampled regime", with the OSM and imagery results in one criterion.) BD-0189 exercises observed coverage of 0.70 and 0.58, and an underpowered ShareAlike detection result paired with a passing Open imagery case | Withhold the failed or unresolved scoped admission. KILL-INF-2 applies only on its own trigger (was "KILL-INF-2 for that regime", although the admission band [0.72, 0.88] and the kill band [0.60, 0.95] differ) |
| GATE-NET-IDENT — **pointer** (one row, owned by §12.14; §13 supplies the evidence) | M3 | See §12.14: every attribute family classed per country with κ on a holdout as a diagnostic *and* the §21.4 identification certificate (§13.7) | Classes default to III |
| **GATE-INF-H2H (new; DR-4)** | M4 (rehearsal on Test Track at M2, ID-34) | Apply §13.11 per estimand, regime, lane and use. Freeze cases and the primary loss per estimand (interval score, categorical log loss or ordinal interval score) before unsealing; pass the paired superiority test against every eligible baseline at the scope's allocated level (§13.11 "Aggregation"; r6) and beat the lowest eligible baseline by ≥ 10% (loss(J) ≤ 0.90 × loss(best), strictly positive gain; a zero-loss baseline keeps the scope); meet the coverage and issuance conditions; pass both negative controls; penalize refusals and missing outputs as predeclared. Decision-use admission additionally needs its own eligible reference and the one-sided 90% regret bound (TARGET). Record the score, effective denominators and claim type (was "beats the lowest baseline by ≥ 10% in interval score in each claimed regime"; r2) | KILL-INF-1 for the affected scope |

**Kills**
- **KILL-INF-1 (was B4 KILL-B4-06; amended to the lowest baseline; moved to M4).** The joint model fails GATE-INF-H2H for a scope. Action: the baseline stack remains the object of record for that scope. The joint model stays research-only there (no scoped admission; was `record_eligible = false`), and its capacity coupling to the traffic field is dropped from record runs. A pass on visible geometry admits only that scope (§13.11).
- **KILL-INF-2 (new; scoped r3).** Trigger, in the affected method × regime × lane: measured siding coverage falls outside [0.60, 0.95]. Action: withdraw the estimated siding products that this coverage supports there. An unresolved p_det, or one wider than the allowed half-width, withholds OSM-conditioned estimates in the ShareAlike path only. Coverage inside the kill band but outside the admission band [0.72, 0.88] leaves the scope unqualified and eligible for a fresh study; the kill does not fire. Keep admitted observed siding geometry and every independently supported functional. Offer explicit scenario axes for the remaining positions and usable lengths. (Was: "siding coverage falls outside [0.60, 0.95], or p_det cannot be estimated to ±0.1. Action: siding usable length and positions become class III (scenario axes) in that regime. Sidings appear only where NARN `NET=S` observes them", which dropped independently supported observations.)
- **KILL-INF-3 (new).** Cross-fitted learners do not improve the baseline's sealed interval score by ≥ 2%. Action: drop H-005 learners. The extra machinery is not worth it. **Evaluation and filer (r3).** Evaluated at M4 from GATE-INF-H2H's B-LEARN versus B-RULES contrast, on the same enrolled cases and the frozen primary loss (interval score for interval estimands, §13.11), per estimand as the equal-weight mean over claimed regimes (r5); the kill fires for an estimand whose mean gain is below 2%. Filed by the WP-56 bead that files GATE-INF-H2H. The M2 rehearsal reports the same contrast on Test Track as model-conditional evidence and cannot fire the kill. (Was "placed by integrator with GATE-INF-SYN" in §40, with no evaluating bead.)

### 13.15 OPEN items

| ID | Question | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-INF-1 (was OPEN-B4-06) | OSM siding completeness by territory | Fieldbook lead | T-YC-9, was B4 T-009 (4 agent-days) | Siding detection modeled with wide p_det |
| OPEN-INF-2 (was OPEN-B4-16) | Fill rate of Form 71 `typeoftrainservice1–6`, which splits speed semantics | Fieldbook lead | Count fill by regime (1 h) | `SpeedSemantics` channel with a wide prior |
| OPEN-INF-3 (new) | Evidence of applicable §236.0(d)(2) continuation approvals on candidate supports (clause text in §13.5) | Rule Book lead (§26) | Search FRA PTC docket pages for approvals, with the approved system type and scope; pin the effective rule version | A record-use continuation branch needs an admitted approval and compatible equipment evidence. The P13 high-speed response rate (85 of 1,017, 8.36%) is a diagnostic; scenario prior bounds need their own basis (was "prior mass bounded by the 'No at ≥ 80 mph' rate"; r2) |
| OPEN-INF-4 (shared with OPEN-SRC-2) | Which historical Form 71 vintages and records satisfy the documented speed semantics? (Settled for the current instructions: Item II.3.A reports the highest timetable speed for any movement over the crossing; II.3.B reports a separate typical range; 1–150 mph valid, 0 only for "No Train Traffic") | Waybill lead | Pin the filing instructions and field map (`6phk-249c`) by version; check each vintage's effective instructions and actual field adherence | Point-local maximum over applicable train types, with service type and vintage uncertainty carried into the likelihood |
| OPEN-INF-5 (new) | Public PTC line lists after 2020 | Fieldbook lead | Search FRA PTC pages and the F 6180.165 series (R5 §3) | PTC presence `Stale` at its last public vintage |
| OPEN-INF-6 (new) | Is yard capacity identifiable from EP 724 dwell? | Fieldbook lead with §17 | Test Track experiment: seeded capacity recovered from simulated dwell | Capacity is a scenario axis |
| OPEN-INF-7 (new) | Control-method evidence in Canada and Mexico | Fieldbook lead | Source search: TC GCI fields, ATTRAPI layers | Class III |
| OPEN-INF-8 (was OPEN-B4-12) | Does the Emporia block-copy pattern generalize? | Fieldbook lead | T-YC-14, was B4 T-014 (1 agent-day) | Block-copy mixture fitted per subdivision |
| OPEN-INF-9 (new, r5) | Admissible GATE-INF-H2H reference records for Canada and Mexico (sidings, usable length, control, class) | Fieldbook lead | Source search: TC and provincial layers, ATTRAPI and Agency instruments, licence checked; decided by M4 | R-CA and R-MX unsampled, with no H2H claim there |
| OPEN-INF-10 (new, r7; DR OP-01) | Which admissible sources supply `StructureInterval`s and their deck or portal constraints (NTAD bridges SRC-US-002 for positions; tunnels; Canadian and Mexican structures), and which lidar point classes are compatible with rail-bearing surfaces per country | Fieldbook lead with Roadbed | Source search and a fixture per source, licence checked; decided before GATE-NET-IDENT (M3) | Every structure and unknown interval is `Unsupported`; at-grade support needs the alignment test |
| OPEN-INF-11 (new, r7; DR OP-16) | Public evidence of directional mix, fleeting and following-authority segmentation per regime (dispatch patterns, timetable special instructions, EP 724 train counts by direction where admitted) | Fieldbook lead | Source search; until found, the pattern is a registered scenario sweep | HC-4 sweeps `CouplingSpec.patterns` or is omitted on that support |

---

## Appendix J · The free public data catalog (US, Canada, Mexico)

This appendix is the human-readable face of the Waybill registry (§11). Each row becomes a `SourceEntry` at registration. Endpoints and dataset IDs are transcribed **from R5, MOR_CASE or the cited primary publisher checked in review**, with B-file anchors where applicable (was "exactly as they appear in R5 or MOR_CASE", which later publisher-checked rows no longer met; r4). Where no ID or URL was recorded, the cell says "—", and registration records it from the publisher's page.

**Keys.**
- **Verification:** **[V]** loaded or queried on 2026-11-27 (R5); **[V] (R1)** loaded during the review-round-1 integration on 2026-11-27 (the source is named in the row or in §11–§13); a later dated **[V]** (e.g. "[V] (2026-11-28, publisher page)") states the publisher surface checked and what it established; **[V-S]** confirmed only through a search index, because the site blocks automated clients; **[U]** prior knowledge, not checked.
- **Licence:**
  - PD = US federal public domain → Open;
  - OGL-CA = Open Government Licence – Canada → Open;
  - StatCan = Statistics Canada open licence, text to be snapshotted (OPEN-SRC-6) → Open;
  - CC BY = CC BY 4.0 → Open with attribution;
  - ODbL → ShareAlike;
  - "none stated" → Quarantined (`TermsUnchecked`) until documented terms and an internal acquisition/use decision exist; then Private(Internal) custody (LIC-1; §11.6);
  - "unchecked" → Quarantined until the terms are recorded.
- **Status ladder (DESIGN).** A row in this catalog is *listed* only. Five states stay distinct for every source and use: **listed** (a catalog hit or public landing page), **acquired** (a snapshot exists), **schema verified** (an `Interpretation` passed its contract), **rights cleared** (licence evidence and any refusal basis recorded) and **admitted for the use** (a current `AdmissionReceipt` for that estimand, role and lane). A listing is useful to an agent as a lead, but it neither admits a dataset nor resolves redistribution.
- **Role (RolePlan v1, B4:927–935):** Cal = Calibrate; Val = Validate (sealed); Mon = Monitor; Cal/Val = split by slice (fit states vs held-out states and years). "Cal (structure)" marks an input to every method version that is never a Validate source; "Cal (rule)" marks law used as constraints. "—" means not used in v1. Q = Quarantined.

### J.1 Network geometry, topology, facilities and elevation

| SRC ID | Source | Publisher | Dataset ID / URL as recorded | Licence | Vintage / cadence | Coverage | Objects informed | Role | Verif. | Caveats |
|---|---|---|---|---|---|---|---|---|---|---|
| SRC-NA-001 | NTAD North American Rail Network Lines | BTS / FRA | `services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0`; dictionary https://doi.org/10.21949/1528950 (B1 W1, W2) | PD, "unrestricted public use"; credit FRA and BTS (B1 EV-014) | Updated 2026-10-19; overwritten in place; poll weekly | US, CA, MX: 302,774 arcs | Geometry, topology, NET class, owner and trackage-rights fields, `TRACKS` (main), sidings > 4,000 ft, yard tracks, STRACNET | Cal (structure) | [V] | 34 fields, no date field; 2,000 records per query (ID-chunked acquisition, §11.4); EPSG:4326; per-Class I views exist; CA/MX licence provenance OPEN-NET-3; RROWNER1–3 cover "dispatching (operational control), maintenance responsibility, and/or property ownership" (dictionary, [V] (R1)), so they give role candidates, not a located `Operate`; Mexican identity authority waits for the MF-16 census (§12.6 A7) |
| SRC-NA-002 | NTAD NARN Nodes | BTS / FRA | Nodes FeatureServer (B1 W4); dictionary https://doi.org/10.21949/1529070 (B1 W2) | PD | 2026-10-19 | 250,204 nodes | Anchors; `BNDRY` codes (county 5,729, state 663, international 32) | Cal (structure) | [V] | — |
| SRC-NA-003 | NARN 2021 copy `NARN_Lines_012921` | BTS | As recorded in B1 W3. Archive catalog: BTS ROSA P "NTAD: North American Rail Network (NARN) 1995-Present", `rosap.ntl.bts.gov/view/dot/53568` (doi:10.21949/1519373; read r5: two dataset ZIPs, no dated release list; contents not downloaded, so whether it holds this copy or a paired lines-and-nodes bundle is [U]) | PD | Edit stamp 2023-02-23; vintage uncertain | US, CA, MX | Lineage baseline; dropped fields `IM_RT_TYPE`, `DBLSTK`, `DIRECTION`, `CARDDIRECT` (EV-015) | Cal (structure, historical) | [V] (B1) | Only older copy found (OPEN-NET-1) |
| SRC-US-001 | NTAD Rail Mileposts | FRA / BTS | `NTAD_Rail_Mileposts` | PD | Compiled 2025-06; "updated 2025-09-01"; edit stamp 2025-11-19 (B1 EV-022) | US: 126,324 points | Linear referencing | Cal | [V] | No owner field; join by subdivision and proximity |
| SRC-US-002 | NTAD Railroad Bridges | FRA | NTAD Railroad Bridges layer | PD | Compiled 2022-10 | US: 69,510 points | Bridges, `Rail_MilePost`, `Num_Tracks`, length | Cal | [V] | No condition or load rating; FRA does not inspect bridges |
| SRC-US-003 | NTAD Rail Yards | BTS | NTAD Rail Yards layer | PD | 2026-10-19 | US: 2,679 polylines | Yard footprints (`YARDNAME`, `RROWNER1`) | Cal | [V] | Derived from NARN |
| SRC-US-004 | NTAD Railroad Grade Crossings | FRA / BTS | NTAD Railroad Grade Crossings layer | PD | 2026-10 | US: 242,073 points | Crossing points with timetable speed, through trains, track counts | Cal | [V] | Subset of SRC-US-021; Form 71 is primary |
| SRC-US-005 | NTAD Intermodal Freight Facilities – Rail TOFC/COFC | BTS | NTAD layer | PD | 2022-07 | US: 241 points | Intermodal terminals | Cal | [V] | Drift expected |
| SRC-US-006 | ERDC US Freight Transload Facilities | USACE ERDC (in the NTAD organization) | `ERDC_US_Freight_Transload_Facilities/FeatureServer/22` | PD expected; unchecked for fused third-party inputs | 2024 | US: 9,003 points | Transload facilities | Cal | [V] | Fused from USACE Master Docks, NTAD, IANA and a trade directory; no capacity or operator |
| SRC-US-007 | NTAD Amtrak Stations; NTAD Amtrak Routes | BTS | `NTAD_Amtrak_Stations`, `NTAD_Amtrak_Routes` | PD | Stations 2026-10-08 | US: 1,036 stations | Passenger stations and routes on host lines | Cal | [V] | — |
| SRC-US-008 | NTAD Commercial Strategic Seaports; Principal Ports | BTS / MARAD | `NTAD_Commercial_Strategic_Seaports` | PD | — | 18 strategic seaports | Ports | Cal | [V] | — |
| SRC-US-009 | NTAD hazard-exposure rail lines | BTS | NTAD layer (R5 §2) | PD | — | US | — | **Q (OD-06)** | [V] | Never joined to criticality or capacity outputs (`X-VULN-RANK`) |
| SRC-US-010 | NTAD FAF network links | BTS | NTAD layer | PD | — | US | FAF network | Cal | [V] | — |
| SRC-US-011 | Census TIGER/Line Rails | Census | `tl_2026_us_rails.zip` | PD | 2026 | US (33.8 MB) | Structural parity candidate (was "Reconciliation only"; ID-40) | — | [V] | Coarser than NARN |
| SRC-US-012 | USGS National Transportation Dataset | USGS | `tnmaccess.nationalmap.gov/api/v1/products` | PD | — | US | Adds little over NARN | — | [V] | — |
| SRC-US-013 | WSDOT FGTS Rail Corridors | WSDOT Rail, Freight and Ports Division | `data.wsdot.wa.gov/arcgis/rest/services/Shared/FreightSystemData/FeatureServer/1`; metadata `data.wsdot.wa.gov/geospatial/DOT_Freight/FreightRail_FGTS.htm`; item 84ac4a62bda248de9465878dd965a6b8 | Unchecked (OPEN-SRC-3); no licence named, "For planning use only" (round 2) | Published 2025-12-15 (data `PublishDate`; the metadata's Publication_Date still says 2023-12-15); "data year 2024", 2025 FGTS update; item modified 2026-04-21 | WA | Segment tonnage tiers R-1 (> 5M tons/yr) to R-5; owner, operator; fields Name, ReportingMark, Owner, Operator, ServiceCorridor, RailSegment, FGTS, LengthMiles, GlobalID | **Val (sealed)** | [V]; fields [V] (round 2) | Units and licence open. Not the T-NET-2 WA reference (sealed; SRC-US-093 is) |
| SRC-US-014 | NCDOT RailroadTrackArc ("North Carolina Rail Track", feature class `RailroadTrack`) | NCDOT Rail Division | `https://xfer.services.ncdot.gov/gisdot/DOTRailroad/NC_RailLayers.gdb.zip` (file geodatabase, 4.18 MB, Last-Modified 2026-11-07); metadata `xfer.services.ncdot.gov/gisdot/Metadata/QuarterlyPublication/RailroadTrackArc.pdf`; landing page `connect.ncdot.gov/resources/gis/Pages/GIS-Data-Layers.aspx` | No licence named; metadata "Terms and fees: None" with a liability disclaimer → record the terms and the internal-use decision before admission (OPEN-SRC-6) | Quarterly; 2026 Q3 published 2026-11-09 | NC: 10,835 features | Owner, OPERATOR (FRA railroad code), Branch, TRACK_STAT (Active / Inactive / Preserved Corridor), PASSSERVIC, BEGMP and other mileposts | Cal (T-NET-2 cross-check, was B1 T-002) | [V] (round 2; download HEAD and metadata read) | CRS NAD83 State Plane North Carolina, US survey feet (EPSG:2264); OBJECTID is regenerated sequentially, so it is not a stable feature ID; no REST service found |
| SRC-US-090 (new, r2) | Lake County, IL "Railroad Centerlines" (`LakeCounty_Transportation` layer 0) | Lake County, Illinois | `services3.arcgis.com/HESxeTbDliKKvec2/arcgis/rest/services/LakeCounty_Transportation/FeatureServer/0` | County statement: it "does not hold a copyright on this data" and "grants any person the right to the data for personal use or business use"; record the full text at admission | Traced from 2000 aerial imagery, updated from later photography; 1:1200 accuracy standard; last edited 2026-11-22 | Lake County, IL only | Rail centerlines; attributes NAME and SPUR only | Cal (T-NET-2 IL cross-check) | [V] (round 2) | The only independent Illinois rail geometry found. IDOT's "Illinois Railroads" (`services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/RailRoads/FeatureServer/0`, modified 2026-05-20) says it is "Updated from North American Rail Network Lines", and IDOT's "Illinois Rail Network Lines" item points at the NARN service itself, so neither is an independent reference: both are refused as T-NET-2 references (lineage = SRC-NA-001). No CMAP freight-rail layer was found; the Cook County planimetry rail layer returned HTTP 500. Cook County's terminal core therefore has desk NAIP review (SRC-US-020) as its only reference (§12.6 A5) |
| SRC-US-093 (new, r2) | Rail Lines of Washington State (1:24K) | WSDOT | `data.wsdot.wa.gov/arcgis/rest/services/Shared/RailData/FeatureServer/0` (1:500K is layer 1); metadata `data.wsdot.wa.gov/geospatial/DOT_TDO/Rail/24KRail.htm`; item d306b6aa65eb4a7fb6cc8334b4c8aafd | No licence named: "For Planning use only", indemnity clause, access constraints and fees "None" → record terms and the internal-use decision (OPEN-SRC-3) | Published 2017-02-01, content as of 2016-12-31; item modified 2025-10-07 | WA | ReportingMark, Name, RailOwner, Status, Abandonment, BeginMilepost, EndMilePost | Cal (T-NET-2 WA cross-check) | [V] (round 2) | Replaces SRC-US-013 as the WA point-conflation reference, because SRC-US-013 is sealed Val in RolePlan v1 and reading it for an M1 audit would consume that holdout. Old vintage: use Status and Abandonment to exclude retired track; audit precision is reported with the reference vintage |
| SRC-US-015 | Minnesota "Rail Lines" | Minnesota (gisdata.mn.gov) | `gisdata.mn.gov` | Unchecked | — | MN | Rail lines | Cal | [V-S] | — |
| SRC-US-016 | Iowa DOT Active/Abandoned Rail Lines ("Iowa Rail Lines" feature service) | Iowa DOT | `services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/Iowa_Rail_Lines/FeatureServer/2` (`Rail_Lines_Active`; layers 0–1 historic and abandoned); item `arcgis.com/home/item.html?id=5e311d63cb98412496c2003c7ccd5030` | **CC0 1.0** plus Iowa DOT GIS terms of use (as-is, indemnity) for the current service (round 2); the deprecated `Rail_Line_Active_View` was CC BY 4.0 (was "CC BY") | Item modified 2026-11-03; layer data edited 2026-11-22 (was "modified 2026-03-30") | IA | Active and abandoned lines; RailIdentificationKey, Owner, PrimaryOperator, TrackType, FRACrossing, Subdivision, Trackage | Cal | [V] (round 2) | Iowa is the B1 baseline state. Served in Web Mercator (EPSG:3857); reproject before metric buffers. Pin which service a capture used, since the two carry different licences |
| SRC-US-017 | Ohio DOT Strategic Freight System Railways | Ohio DOT | ArcGIS item | Unchecked | — | OH | Freight railways | Cal | [V-S] | — |
| SRC-US-018 | HIFLD successors: HIFLD Next; Source Cooperative mirror; DataLumos archive | Various | `hifld.publicenvirodata.org`; `source.coop/seerai/hifld` | CC BY (Source Cooperative) | HIFLD Open offline 2025-08-25/26 | US | Fallback only | — | [V] | Use native NTAD; a mirror substitutes only where cell-equal |
| SRC-US-019 | USGS 3DEP lidar and DEMs | USGS | TNM Access API | PD | Near-national lidar | US | Terrain elevation evidence for the §12.7 `RailProfile`; grade and vertical curves only through it (r7, DR OP-01; was "Grade, vertical curves") | Cal | [V]; DEM surface treatment [V] (Lidar Base Specification 2025 rev. A, read 2026-11-28) | No superelevation. Bridges are removed from the bare-earth DEM and the terrain interpolated beneath; ambiguous structures are kept as culverts (§12.7 FACT) |
| SRC-US-020 | NAIP 60 cm imagery | USDA FSA (served by USGS The National Map) | `imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer` (r5; rendered views and image catalog only, no bulk download; `gis.apfo.usda.gov` reset the connection on 2026-11-28) | PD | Mosaic of acquisition-dated images; per-image date from the Catalog capability | US | Desk-audit labels: sidings, turnout ends, visible length, yards (§13.11 protocol) | **Val (sealed audit: Val-SIDING, Val-H2H)**; Cal sample | [V] service metadata (r5); per-image date coverage [U] | Desk-based only; no field collection (E093) |
| SRC-CA-001 | National Railway Network (NRWN, GeoBase) | NRCan | NRCan server (provincial files) | OGL-CA | **Frozen**: files dated 2019-07-25 | CA | Geometry, marker posts | Cal (structure) | [V] | Catalog says "January 28, 2026 update" (B1 EV-022) |
| SRC-CA-002 | Ontario Railway Network (ORWN) | Ontario | `data.ontario.ca` | Unchecked (OPEN-SRC-6) | Provincially maintained | ON | Geometry | Cal | [V-S] | — |
| SRC-CA-003 | CanVec transport | NRCan | — | OGL-CA | — | CA | Geometry | — | [U] | — |
| SRC-CA-017 | HRDEM | NRCan | `ftp.maps.canada.ca/pub/elevation/dem_mne/highresolution_hauteresolution/` | OGL-CA | Lidar-derived 1–2 m | CA, partial (south) | Terrain elevation evidence for the `RailProfile` (r7; was "Grade") | Cal | [V] | Partial coverage; structure treatment not read (HYPOTHESIS: the DTM also removes bridges, as the USGS specification does), so structure intervals stay `Unsupported` until it is read |
| SRC-MX-001 | ATTRAPI Red Ferroviaria Nacional | ATTRAPI | `datos.gob.mx/dataset/red_ferroviaria_nacional_attrapi`; zips at `repodatos.atdt.gob.mx/api_update/attrapi/red_ferroviaria_nacional_attrapi/01_via_ferrea.zip`, `02_nodo.zip`, …; attribute tables without geometry via the catalog datastore API (`datastore_search?resource_id=538041af-450d-4b25-9b67-67c187a7d57f` vía férrea, `ccb71269-d108-4c64-841d-c105bebf51a7` nodos; lower-cased names plus added `_id`, `fid`); data dictionary ARTF (2023) "Red Ferroviaria Nacional – Diccionario de Datos" `snieg.mx/Documentos/IIN/Acuerdo_2_V_2024/04_diccionario_rfn.pdf` | CC BY 4.0 (catalog API, round 2) | Catalog created 2026-04-16, metadata modified 2026-11-05, frequency "Anual"; vía férrea `.dbf` last-update 2025-10-16 | MX | Vía férrea, nodos (incl. concession limits), origen-destino, estructuras, placa kilométrica (all 2025 SHP; listing [V] (R1), last updated 2026-11-05) | Cal (structure) | [V]; schema [V] (round 2: `.dbf` and `.prj` read from the 2025 files) | **Schema (FACT, r2).** *Vía férrea* `via_ferrea.shp`: PolyLineZ, 832 records, UTF-8 (`.cpg`); fields LINEA (C254), SERVICIO (carga / pasajeros / carga y pasajeros / Desocupada), IDVIA (N10; 157 values, one per LINEA), ENTIDAD (concessionaire or assignee, 13 values incl. "Sin concesionar/asignar"), CNDICON (Operación / Sin uso), VIA (16 values), FECHA_ACT (D; 2020-12-10 to 2025-08-14), TIPO_VIA (only "Vía principal" in all 832 records, although the description promises auxiliary and industrial track), NIVEL (1 / 0 / −1), LONG (N19.11; unit undocumented, km by a geometry check: 22,630 km measured vs 22,634.5 summed), PRECISION (Definida / Aproximada), DDP (0/1: "ruta con derecho de paso"). *Nodos* `nodo.shp`: PointZ, 988 records; IDND (unique within the release, 1–1017 with gaps), LINEA, KM (24 empty or overflowed), TIPO_ND (8 types incl. "Intersección de Líneas", "Puente", "Final de Línea", "Intersección entre vía Concesionada o Asignada", "Derecho de paso"), PRECISION, FECHA_ACT. **CRS:** both `.prj` are ESRI `Mexico_ITRF2008_LCC` (GRS 1980; LCC, central meridian −102, standard parallels 17.5 and 29.5, origin latitude 12, false easting 2,500,000 m, metres); the parameters match EPSG:6372, but the file states no EPSG code (an inference). **Feature ID:** the vía férrea layer has **no per-segment identifier**: IDVIA is line-level and the only per-record key is row order, with no stability promise; the dictionary's documented `ID` field is absent from the 2025 files; IDND is the only node key, with cross-release stability undocumented (OPEN-NET-7). So segment matching is geometric, and lineage across vintages uses geometry plus (IDVIA, FECHA_ACT) as evidence. The zip host returns 403 to plain automated clients → `ManualAcquisition`; nodes are not switches (B1 EV-021). The facility (estructuras) layer and the reported O-D pairs register as separate slices with their own support, so location queries and O-D use are admitted separately. File-level qualification is still required; identity authority waits for the MF-16 census (§12.6 A7). The methodology document (`…/03_doc_metodologico_rfn.pdf`) was not read |
| SRC-MX-002 | Atlas del Sistema Ferroviario Mexicano | ATTRAPI | ArcGIS Experience | — | — | MX | Viewer | — | [V] | Not a data source |
| SRC-MX-006 | INEGI Continuo de Elevaciones Mexicano (CEM) | INEGI | `inegi.org.mx/app/geo2/elevacionesmex/` | Unchecked (OPEN-SRC-6) | About 15 m | MX | Terrain elevation evidence for the `RailProfile`, coarse (r7; was "Grade (coarse)") | Cal | [V] | Coarse for grades; structure treatment not read, so structure intervals stay `Unsupported` |
| SRC-OSM-001 | OpenStreetMap (Geofabrik North America extracts; taginfo) | OSM contributors | `taginfo.geofabrik.de/north-america:{us,canada,mexico}/api/4/tag/combinations?key=railway&value=rail&filter=ways` (B1 W6) | **ODbL** → ShareAlike | Daily; counts as of 2026-11-26 | US, CA, MX | Switches (US 198,508 / CA 26,612 / MX 2,075); sidings; yards; spurs; signals as objects (24,995 / 1,842 / 159); crossings | Cal (ShareAlike stack only) | [V] | LIC-9 quarantine of operating tags (OD-09); OD-04 internal only |
| SRC-OSM-002 | Overture Maps transportation theme (rail) | Overture | GeoParquet on S3/Azure | ODbL | About 1.48M standard_gauge segments (2026-10) | Global | Stable IDs and connectors only | — | [V-S] | OSM-derived; adds no rail detail |
| SRC-OSM-003 | OSM wiki "OpenRailwayMap/Tagging in North America" | OSM wiki | — | Wiki licence | — | — | Tagging conventions | Reference | [V] | — |

### J.2 Track attributes, safety and PTC

| SRC ID | Source | Publisher | Dataset ID / URL as recorded | Licence | Vintage / cadence | Coverage | Objects informed | Role | Verif. | Caveats |
|---|---|---|---|---|---|---|---|---|---|---|
| SRC-US-021 | FRA Crossing Inventory (Form 71), current | FRA | `m2f8-22s6`; `https://data.transportation.gov/resource/m2f8-22s6.json`; bulk `/api/v3/views/m2f8-22s6/export.csv?accessType=DOWNLOAD` | PD | Rows updated daily; 265 columns | US: 438,967 rows (242,741 open) | Through trains, timetable speed, main, siding and yard track counts, `tracksignaled`, mileposts, subdivision | **Cal/Val** | [V] | `revisiondate` re-stamping (11,396 "Date Change Only" in 2026); block copy; speed/signal response mismatch (8,496 / 56,148 = 15.13% of non-null rows at ≥ 50 mph; a filing-response rate, not an error rate, GB-INF-2); suspect speed values flagged per field, not refused per row (Iowa probe: 0 on 210 rows, 1 on 132; 0 is valid only for "No Train Traffic", 1 mph is valid; §11.4, §13.4). Timetable speed is Item II.3.A, the highest for any movement type |
| SRC-US-022 | Form 71 history | FRA | `vhwz-raag` | PD | All versions | US | **Count vintage** (per-field last content change), kept apart from the reported count year (Item II.2) and the administrative revision | Cal | [V] | Required by PO-INF-7 |
| SRC-US-023 | Form 71 raw source values | FRA | `xp92-5xme` | PD | — | US | Audit of canonical values | Cal | [V] | — |
| SRC-US-024 | Form 71 field reference and filing instructions | FRA | `6phk-249c`; FRA *Highway-Rail Crossing Inventory Instructions and Procedures Manual* (DOT/FRA/RRS-23, July 2016) `railroads.dot.gov/sites/fra.dot.gov/files/fra_net/18855/Crossing_Inventory_Guide_01916.pdf` (403 to automated clients; read via the Wayback copy); the file at `railroads.dot.gov/sites/fra.dot.gov/files/2025-01/Crossing_Inventory_Guide_01916.pdf` is the same July 2016 guide (DOT/FRA/RRS-23, second revision 2016-07-19): `2025-01` is an upload directory, not an edition date. Its cover, Part I items 21–22, Part II items 1–6 and Appendix C are FACT from the r5 reading of the UNT Libraries web-archive copy (§11.4 step 4); only whether the live FRA endpoint, which returned 403 to our fetch on 2026-11-28, serves that exact copy is unresolved (r7, DR §9 item 5; was "the current edition cited by review r4 … §11.4 step 4 keeps its readings HYPOTHESIS"); GCIS Electronic Submission Instructions v3.2.0 (2022-06-21) `safetydata.fra.dot.gov/GCIS/Help//ReferenceDocuments/GCIS_Electronic_Submissions_Instructions_v3-2-0-152_Rel_06-21-2022.pdf` | PD | Instructions pinned by version | — | Field semantics: Item II.2 count year "collected or last verified"; II.3.A highest timetable speed; II.3.B typical range; valid ranges | Reference | [V]; instructions [V] (R1) | OPEN-SRC-2, OPEN-INF-4 (historical vintages) |
| SRC-US-025 | FRA GCIS Public API | FRA | `safetydata.fra.dot.gov` | PD | Single crossings; no history | US | — | — | [V] | Not for bulk use |
| SRC-US-026 | FRA Form 54 accident/incident | FRA | `85tf-25kj` | PD | Refreshed 2026-11-27; 157 fields | US: 774–962 main-track records a year | Track class, density, method of operation, signalization, maximum speed | **Cal/Val** (fit vs held-out states and years) | [V] | Preferential sampling; never the validation population for ordinary segments |
| SRC-US-027 | FRA Form 57 highway–rail grade crossing accident/incident reports | FRA | `7wn6-i5b9` ("Highway-Rail Grade Crossing Incident Data (Form 57)", form FRA F 6180.57; title [V] (R1)) | PD | Refreshed 2026-11-27 per R5 | US | Crossing incidents and their reported casualty fields (§18, §20) | Cal | [V] (R5) | Keep the Form 54 equipment-accident and Form 55a (F 6180.55a injury/illness) populations distinct; verify the denominator before any workforce use |
| SRC-US-028 | FRA Form 55 operational data | FRA | `8wvp-gjhh` | PD | Monthly; "6 Year View" 2021 to 2026-08 | US: 838 railroads (2025) | System × month train-miles, yard switching miles, employee hours | **Mon** | [V] | **Not spatial for Class I**: admitted at reporting system × month support (a typed support, not a count of populated county labels); raw county labels stay provenance; one HQ county each (ERR-2, CF-09); never a county or corridor baseline or spatial marginal (MF-6); R5 §5's "finest spatial measure" is superseded; archive yearly. **FRA owner-code list (r5).** Its railroad code and name, reporting parent code and name, holding company and class fields (column metadata of `8wvp-gjhh` read 2026-11-28) are the list §12.6 A4 mints parties from; that these codes equal NARN's RROWNER and TRKRGHTS marks is HYPOTHESIS until A4's join coverage is measured |
| SRC-US-029 | FRA PTC dashboard | FRA | `fra.dot.gov/app/ptc` | PD | Through Q4 2018 | PTC railroads | PTC presence, route miles | Cal | [V] | Stale; never inverted into hazmat routes |
| SRC-US-030 | Quarterly PTC Progress Reports (F 6180.165) | FRA | — | PD | Through 2020 | Per railroad | PTC presence | Cal | [V-S] | Per-railroad wayside interface unit counts [U] |
| SRC-US-031 | PTC performance reports (F 6180.152) | FRA | — | PD | Quarterly under 49 USC 20157(m); §236.1029(h) removed effective 2025-07-31 | — | — | — | [V-S] | Public posting not confirmed (OPEN-INF-5) |
| SRC-US-084 | NTSB investigations and dockets | NTSB | — | PD | — | US | Event-recorder detail for validating train dynamics (§19) | Val (§19) | [U] | — |
| SRC-US-083 | PHMSA hazmat incident data | PHMSA | — | PD | — | US | Aggregate safety statistics only | **Q (OD-06)** for any join with network outputs | [U] | Never combined with capacity or criticality |
| SRC-CA-004 | TC Grade Crossings Inventory | Transport Canada | open.canada.ca package `d0f54727…` | OGL-CA | Metadata modified 2024-12-09 (B4 P12); R5 shows "last update April 2026"; content is the 2023 update | CA | `Trains Daily`, `Train Max Speed (mph)`, `Tracks`, `Subdivision`, `Mile` | Cal | [V-S] | `Rank` column quarantined until defined (OPEN-SRC-5) |
| SRC-CA-012 | TSB rail occurrences | TSB | Five CSV tables | OGL-CA expected; to be recorded | Monthly (~15th), from 1983 | CA | Occurrences | Cal | [V-S] | — |
| SRC-MX-003 (part) | ATTRAPI accidents, blockades, theft | ATTRAPI | See SRC-MX-003 | CC BY | Monthly | MX | Siniestros, bloqueos | Cal | [V] | — |

### J.3 Traffic, service and performance

| SRC ID | Source | Publisher | Dataset ID / URL as recorded | Licence | Vintage / cadence | Coverage | Objects informed | Role | Verif. | Caveats |
|---|---|---|---|---|---|---|---|---|---|---|
| SRC-US-041 | STB EP 724 weekly filings and consolidated workbook | STB | [Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/): weekly per-carrier .xlsx; consolidated workbook | PD | R5 snapshot through the week of 2026-11-18; consolidated workbook **discontinued after 2026-12-31** (E086; STB notice [V] (R1)) | Class I, CTCO; Belt Railway of Chicago since 2026-08, listed separately | Dwell at ~70 named yards, train speed by type, cars online, trains held, cars not moved > 48 h, grain and coal plan vs actual, carloads | **Mon** | [V] | **Archive now** (GATE-SRC-EP724-ARCHIVE): legacy files, listings and definitions; current EP 724 datasets use SRC-US-042. Sub-No. 5 added a chemical and plastics category to the cars-held metric. Known gap: CSXT week ending 2026-10-30 omits 10-27 to 10-29 (outage; restatement pending) |
| SRC-US-042 | STB Open Data Portal | STB | `opendata.stb.gov` | PD expected | — | — | EP 724 successor series | Mon | [V] | Coverage and API OPEN (OPEN-SRC-1) |
| SRC-US-043 … SRC-US-049 | USDA AgTransport rail mirrors | USDA AMS | `agtransport.usda.gov`: -043 `9z94-b4fw` terminal dwell; -044 `2wy9-nmz4` train speeds; -045 `iacs-9uck` trains held short; -046 `grdc-x6yk` cars on line; -047 `nwye-ushu` grain shuttle turns; -048 `5pbv-pd4d` coal unit train loadings; -049 `tb7q-kn5i` rail carloadings | PD | All updated 2026-11-19; last week 2026-11-13 | Class I | EP 724 mirror series | Mon | [V] | CP (20 yards) and KCS (14 yards) series end 2025-05-02 (`Identity` drift); a substitute only where cell-equal at the approved cut (GATE-SRC-EP724-XWALK). Only these seven series enter EP 724 overlap denominators |
| SRC-US-054 | STB EP 787 service metrics | STB | [EP 787 final rule, FR 2026-09189](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm); STB Rail Service Data | PD | Effective 2026-06-07; initial reporting 2026-07-08; weekly ([V] (R1)) | Class I system OETA; operating-division and system industry spot-and-pull | D5 §17.8's codified OETA attainment over eligible domestic manifest shipments that moved during the week, with delivery no later than OETA + 24 h (one-sided; early is on time), and eligible scheduled car spot and pull performance (r5; was "delivered within 24 h of the original ETA", which read as symmetric) | Mon | [V] | Separate collection, outside EP 724 overlap denominators. Pin carrier methodology, denominator, notice and revision cut (OPEN-YARD-3, ID-32). Shipment-level ETA and placement event histories require independent evidence |
| SRC-US-055 | Amtrak Monthly Performance Reports | Amtrak | `amtrak.com/about-amtrak/reports-documents.html` | Unchecked (OPEN-SRC-8) | Through Sept FY2026 | Amtrak routes | Route-level delay | Mon | [V] | — |
| SRC-US-056 | Amtrak Host Railroad Report Card; monthly host report | Amtrak | Same page | Unchecked | 2023 latest on the page; monthly host report to June 2026 [V-S] | Six major hosts | Host-responsible delay minutes per 10,000 train-miles (998 vs a 900 target, June 2026) | Mon | [V] / [V-S] | Host-level, not segment-level |
| SRC-US-057 | FRA Metrics and Minimum Standards quarterly reports (49 CFR 273) | FRA | — | PD | FY26 Q2 posted 2026-07 | Amtrak routes | Host running time, disputed delays | Mon | [V-S] | — |
| SRC-US-058 | Amtrak static GTFS | Amtrak | `content.amtrak.com` | Unchecked → Quarantined until a documented internal-use basis is recorded, then Private(Internal) (B4:1144; §11.6) | — | Amtrak routes | Scheduled passenger slots on freight lines | Cal | [V-S] | No official realtime feed; Amtraker excluded |
| SRC-US-059 | Port of Los Angeles Port Optimizer "The Signal" | Port of LA | `signal.portoptimizer.com` | Unchecked → Q | 3-week lookahead | LA | Inbound containers, rail vs truck | Mon | [V] | Terms first (OPEN-SRC-8) |
| SRC-US-064 | BTS TransBorder | BTS | — | PD | Monthly through Sept 2026 | US–CA, US–MX | Rail value by port, commodity (HS), state or province ($16.4B in Sept 2026) | Cal / Mon | [V-S] | — |
| SRC-US-065 | BTS Border Crossing Entry Data | BTS / CBP | `keg4-3bc2` | PD (dataset metadata `PUBLIC_DOMAIN`, attribution DHS CBP) | Monthly. A grouped endpoint query on 2026-11-28 (metadata `rowsUpdatedAt` 2026-11-23) returned eight measures, each with last observation 2026-10: Trains 30,437 rows, Train Passengers 29,778, and Buses, Bus Passengers, Pedestrians, Personal Vehicles, Personal Vehicle Passengers and Trucks. Record coverage and last observation separately by measure and port | **US inbound only**, at CBP port-of-entry support on the US–Canada and US–Mexico borders. Dataset description (read 2026-11-28): "inbound crossings … at the port level", "entering the United States"; "CBP does not collect comparable data on outbound crossings" | Train entries and train-passenger entries. **HYPOTHESIS (BTS definitions page, cited by review r3; HTTP 403 to our fetch on 2026-11-28):** train passengers include crew who require processing, one port can cover several facilities, and BTS separately publishes historical loaded and empty rail-container totals | Mon | Endpoint measures and dataset description [V] (2026-11-28); definitions page and historical container table [U] (403) | **No rail-container measure in the current endpoint** (none in the 2026-11-28 grouped query, confirming R5 key finding 4 for the live endpoint; was "Rail-container measures dropped", stated without the query scope). The column definition still lists "containers" among its measure kinds, so census every measure on each pinned release. Count entries, not unique equipment: the same train can enter more than once. Keep reporting ports distinct from physical links, bridges and interchange points. A missing observation, a reported zero and an observed value have distinct dispositions. Use as an entry marginal for border studies, never as outbound, bidirectional, car-interchange or bridge-capacity evidence |
| SRC-US-074 | CREATE program | CREATE | `createprogram.org` | Unchecked | — | Chicago | About 500 freight trains/day (AAR fact sheet) | Reference | [V] | Project-level only |
| SRC-CA-005 | StatCan 23-10-0216 monthly carloadings | Statistics Canada | WDS 23-10-0216 | StatCan | Through 2026-09 (released 2026-11-27) | CA | Carloadings | **Mon** | [V] | — |
| SRC-CA-006 | StatCan 23-10-0274/0275/0276/0277 (TC weekly performance, legacy) | Statistics Canada / Transport Canada | WDS 23-10-0274…0277 | StatCan | **Frozen**: ends week of 2023-04-01 | CA | Weekly service | — | [V] | Last release 2023-04-14 (R5) vs 2023-05-05 (B4 P10). The successor is registered separately as SRC-CA-020 with its own definitions and vintage (was "current location unknown (OPEN-SRC-7)"; r2) |
| SRC-CA-020 (new, r2) | Weekly rail system performance indicators (TDIH successor) | Transport Canada | [Government catalog record](https://open.canada.ca/data/en/dataset/69ccf9bb-31c8-4bc8-8b82-914905d72ae7) (HTML resources `tdih-cdit.tc.canada.ca/en/rail-2023` and `/fr/ferroviaire-2023`; data-dictionary XLSX `…/resource/65290d8c-d1f5-45aa-8daa-56c3a40cdb28/download/data_dictionary_for_the_service_and_performance_measures_file-rail-policy.xlsx`); [publisher notice](https://tdih-cdit.tc.canada.ca/en/news/weekly-rail-service-and-performance-information) | OGL-CA listed in the catalog record; capture the applicable terms at admission | Reference periods from 2023-04-10; weekly; record published 2023-05-18, modified 2024-11-20; latest acquired vintage OPEN | "Select freight rail carriers operating in Canada" (carriers not named in the record) | Service and performance at published geography, metric and commodity cuts | Candidate Mon after admission | Catalog record [V] (round 2); `tdih-cdit.tc.canada.ca` returned HTTP 403 to automated clients (round 2, as in R5), so the notice and the rows are unverified → `ManualAcquisition` | No direct data file is listed; only HTML pages and the dictionary. Freeze the dictionary, carrier methodologies, suppression states, reference dates and corrections. No automatic splice to CA-006 (OPEN-SRC-7) |
| SRC-CA-021 (new, r2) | Transportation in Canada 2025, "Weekly Average Dwell of Rail Cars at Origin (in hours), 2025 vs. 2024" | Transport Canada | [Transportation in Canada annual report 2025](https://tc.canada.ca/en/corporate-services/transparency/corporate-management-reporting/transportation-canada-annual-reports/transportation-canada-annual-report-2025), rail freight section | Record the applicable terms before re-use | 2024 and 2025 reference weeks 1–52 in the annual publication | Western and Eastern Canada | Regional origin dwell in hours (e.g. week 1: Western 30.3 h in both years, Eastern 17.7 h 2024 and 19.3 h 2025) | Reference; register a modelling role before use | [V] (round 2; publisher table read) | Regional origin dwell only: never a named-terminal dwell (a terminal query must refuse it, OPEN-SRC-7). Establish its lineage before using it as an independent comparator to CA-020 |
| SRC-CA-010 | Quorum Grain Monitoring Program | Quorum Corporation | `grainmonitor.ca` | **None stated** → Quarantined until documented terms and an internal-use decision exist, then Private(Internal) (§11.6) | Weekly (Week 15 of 2026-27, 2026-11-25); monthly; annual; GMODS CSV | CA grain | Car allocation, unloads at Vancouver and Prince Rupert, cycle times | Cal | [V] | Not publishable |
| SRC-CA-016 | Port of Vancouver rail metrics and eHub | Port of Vancouver | — | Built on Railinc data → Q | Daily | Vancouver | On-dock rail footage, car supply | — | [V-S] | `X-RAILINC` if redistributable only under Railinc terms |
| SRC-MX-003 | ATTRAPI monthly open data | ATTRAPI | `gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357` | CC BY (datos.gob.mx default; to be recorded) | Monthly: operator tonnes and tonne-km Jan 2014 – Sept 2026; O-D 2024 – Sept 2026 | MX | Tonnes, tonne-km by operator, cars moved, foreign trade, main O-D pairs | **Cal + Mon** | [V] | Google Drive links may break; KILL-SRC-1 |
| SRC-MX-005 | SNIF (Sistema Nacional de Indicadores Ferroviarios) | ATTRAPI | [SNIF publisher index](https://www.gob.mx/attrapi/articulos/sistema-nacional-de-indicadores-ferroviarios-snif-412715) (page dated 2025-11-12) | To be recorded | Annual PDF: 2018, 2020–2025 (no 2019 edition) | MX | Reported running-performance indicators at their published support: *velocidad media de recorrido* (origin to destination, excluding terminal time) and *tiempo de espera en estaciones* (SNIF 2025 report; [V] (R1)) | Cal | [V] | Register definition, coverage and denominator by edition. An average running speed is not a speed limit: authorized segment speed requires its own evidence |

### J.4 Commodity flows and demand

| SRC ID | Source | Publisher | Dataset ID / URL as recorded | Licence | Vintage / cadence | Coverage | Objects informed | Role | Verif. | Caveats |
|---|---|---|---|---|---|---|---|---|---|---|
| SRC-US-061 | STB Public Use Waybill Sample | STB | — (AgTransport mirror `xve5-xb56`, SRC-US-052) | PD | 2024 latest | BEA region O-D | O-D demand by STCC, car type, tons, distance | Cal | [V] | Revenue may be masked (49 CFR 1244.3); no routing; the confidential sample is excluded |
| SRC-US-052 | AgTransport PUWS mirror | USDA AMS | `xve5-xb56` | PD | — | — | Mirror of SRC-US-061 | Cal | [V] | Cell-equality check required |
| SRC-US-062 | STB economic data: CRSR, 2-digit STCC summary, CARSSTATE, Freight Commodity Statistics, STB-54, tare weight, loss and damage | STB | `CARSSTATE-2024.xlsx` | PD | FCS by railroad through 2026 Q3; CRSR 2024; CARSSTATE from 2012 | US | Commodity mix by railroad; state-boundary flows | **Cal; FCS Mon** | [V] | — |
| SRC-US-063 | Commodity Flow Survey 2022 public-use microdata | Census / BTS | — | PD | Released 2026-01-28 | US | Shipments by mode | Cal | [V-S] | — |
| SRC-US-066 | Freight Analysis Framework: FAF5.7 (committed pin), FAF5.7.1 and FAF 6 (published candidate vintages) | BTS (ORNL) | `bts.gov/faf` (HTTP 403 to our plain-UA fetches on 2026-11-28; pages read from Internet Archive captures); ORNL `faf.ornl.gov/faf5/` and the FAF6 User Guide `faf.ornl.gov/faf6/data/FAF6%20User%20Guide.pdf` (live) | PD | FAF5.7 released 2025-06-25; FAF5.7.1 2025-08-15 (latest FAF5: base 2017, 2018–2024 annual, 2030–2050 forecasts); FAF 6 released 2026-07-31 (base 2022, 134 domestic regions on 2022 CFS geography, `value` in 2022 dollars) (r7, DR EX-01; was "FAF5.7 (June 2025); FAF6 announced 2026-07-31") | US | Multimodal demand and forecasts | Cal | [V] (r7: archive captures of the BTS notice and version page; ORNL and FHWA live pages; was [V-S]) | Release dates, base year and zones are FACT, read through Internet Archive captures of the BTS pages, and ID-4 (amended r7) records them. Each vintage is a `SourceVersionCandidate`; FAF5↔FAF6 only through a `VersionBridge` (§11.4, PO-SRC-13); the R5 `faf.ornl.gov` DNS failure is resolved; the "FAF6.0" label is HYPOTHESIS (ID-4 uses "FAF 6") |
| SRC-US-067 | EIA Coal Transportation Rates; EIA-923; EIA diesel prices (API v2) | EIA | — | PD | Rates 2008–2024 (analysis 2026-03-16); EIA-923 final 2025 (2026-09-14), monthly through Sept 2026; weekly diesel | US | Plant-level rail coal demand; fuel prices | Cal | [V] | EIA-923 field names [U] |
| SRC-US-068 | EPA FRS and TRI basic files | EPA | — | PD | — | US | Shipper candidates by NAICS | Cal | [V] | Spur-to-shipper links must be inferred |
| SRC-US-069 | EPA 2023 NEI rail methodology and county line-haul totals | EPA | `gaftp.epa.gov/Air/nei/2023/doc/supporting_data/nonpoint/Rail/2023_NEI_Rail_Feb_2_2026.pdf` (sha256 `15959160…7744a8`, 932,158 B, B4 P9) | PD | Triennial; 2022 MGT basis | US counties; Class I yards (SCC 28500201) | **Inventory-allocated fuel proxy**; yard fuel | **Cal + Mon** | [V] | C-B4-02: county GTM stays `Estimated`; TSD page did not open (B7); county/SCC availability OPEN |
| SRC-US-053 | USDA Grain Transportation Report; AgTransport rail tariff rates | USDA AMS | GTR `ams.usda.gov/services/transportation-analysis/gtr`; AgTransport (Socrata) `3az4-jkr6` corn, soybeans and wheat, `tysf-5rxd` fertilizer, `rzdk-2e87` monthly grain to the Mexico border, `xcrm-nbbx` and `awgh-czsk` domestic rates by car and by ton-mile (catalog API read 2026-11-28; r6b, R6 fresh-eyes #3; was "—") | PD | GTR page live; the five series' data updated 2026-11-05 | US | Grain, fertilizer and Mexico-border tariff rates; WP-40 reference amounts (§11.4 coverage table) | Cal | [V] | — |
| SRC-CA-007 | StatCan annual rail tables 23-10-0045–0050, 0051/0052, 0053/0054, 0055/0056, 0057, 0058/0059, 0060/0061, 0062, 0063 | Statistics Canada | WDS | StatCan | Annual through 2024 (released 2026-04-28) | CA | Finance, track length, diesel, operating statistics, equipment, employment, commodity O-D, intermodal O-D | Cal | [V] | 0062 provincial O-D only |

### J.5 Finance, costs, labor, fleet and prices

| SRC ID | Source | Publisher | Dataset ID / URL as recorded | Licence | Vintage / cadence | Coverage | Objects informed | Role | Verif. | Caveats |
|---|---|---|---|---|---|---|---|---|---|---|
| SRC-US-032 | STB Annual Report Form R-1 | STB | Excel per carrier | PD | Annual through 2025; back to 1996 | BNSF, CSX, GTC, NS, SOO/KCSR, UP | Schedules 700, 702, 710/710S, 720, 750, 755 | **Cal + Mon (annual)** | [V] | System-level only; 721/722 and the 2013 PTC supplement absent in 2025 |
| SRC-US-094 (new, r5) | BNSF Railway 2025 Annual Report Form R-1, publisher copy (PDF) | BNSF Railway | `bnsf.com/about-bnsf/financial-information/pdf/25R1.pdf` (text extracted and checked r2; Schedules 700/702 pp. 62–64, 720 instructions p. 73, 720 p. 75, 755 p. 80) | Public regulatory filing; publisher terms to be recorded | Filing year 2025 | BNSF system, by state and Canadian sub-schedule | Schedules 700, 702, 720, 755 | Known-answer fixtures: PO-NET-16 (§12.7), the D4 §14.4 720/755 cross-schedule case, T-YC-2 | [V] | Pinned independently of the SRC-US-032 STB copy; a later STB revision is a new snapshot (§12.7) |
| SRC-US-033 | STB URCS | STB | Phase III .xlsm; unit costs in XML | PD | 2024 | US Class I | Variable unit costs (§22 side view only) | Cal | [V] | — |
| SRC-US-076 | STB Wage Forms A & B | STB | CSV per carrier | PD | Through 2026 Q3 | US Class I | Hours and compensation by employee group [U on contents] | Cal | [V] | — |
| SRC-US-077 | STB monthly employment, Form C (Part 1246) | STB | CSV per carrier | PD | Monthly | US Class I | Employment groups 100–600 (T&E = 600) | Cal | [V] | — |
| SRC-US-078 | Railroad Retirement Board statistics | RRB | — | PD | Through Sept 2026 | US | Rail employment | Cal | [V-S] | — |
| SRC-US-079 | BLS PPI, line-haul railroads | BLS (via FRED) | `PCU482111482111` | PD | Monthly | US | Rail price index | Cal | [V-S] | Built from STB administrative data since 2025-02 |
| SRC-US-080 | STB quarterly rail fuel surcharges | STB | — | PD | Quarterly | US | Fuel surcharge | Cal | [V] | AgTransport `f883-g4tq` (SRC-US-051) mirrors |
| SRC-US-050, -051 | AgTransport secondary railcar auction bids; railroad fuel surcharges | USDA AMS | `cvu8-kpyk`; `f883-g4tq` | PD | Weekly / as published | US | Car supply prices; surcharges | Cal | [V] | — |
| SRC-US-095 (new, r6b) | R. J. Corman short-line accessorial and switching tariff RJC 100.2 and the per-line 2026 price tables | R. J. Corman Railroad Group | Check sheet `rjcorman.com/sites/default/files/pdfs/short-lines/2025-11/Tariff%20RJC%20100.1%20-%20Adjustment%20Summary%20%282026%29_5.pdf` (191,855 B, sha256 `1187142d…95ff3d`); price table `…/2025-10/Price%20Tables%202026%20-%20LS.pdf` (171,134 B, sha256 `f8d21436…841dbd84`); read 2026-11-28 | Publisher terms to be recorded (Quarantined until then, §11.6) | **FACT** (PDF text): the check sheet is headed "Freight Tariff RJC 100.2 - Accessorial & Switching Tariff" (the file name says 100.1), revisions effective 2026-01-01; the LS table lists per-car charges by item, e.g. demurrage $135 per car per day (Item 8.04), storage $110 (Item 8.05) | US short lines | Accessorial, demurrage, storage and switching charges (§22) | Cal (WP-40 reference amounts, BD-0203; §11.4 coverage table) | [V] | One price table per line; each example pins its line, item and effective date (R6 fresh-eyes #3) |
| SRC-US-096 (new, r6b) | Patriot Rail charge catalogs ("Charge Catalog 2000-1 Series", optional, accessorial and supplemental services), per railroad | Patriot Rail Company | Index `patriotrail.com/tariffs/` (32 catalog links, read 2026-11-28); e.g. BAP `patriotrail.com/wp-content/uploads/2019/05/BAP-Optional-Services-Catalog-2000-1-Series-4.pdf` (383,748 B, sha256 `d809396a…2a23b88`) | Publisher terms to be recorded (Quarantined until then, §11.6) | **FACT** (PDF text): BAP catalog issued 2026-05-05, effective 2026-06-01; the other catalogs' dates are read per catalog at registration | US short lines | Accessorial and supplemental charges (§22) | Cal (WP-40 reference amounts, BD-0203) | [V] (index, BAP); [U] other catalogs | Upload paths carry old years; the effective date is read from each PDF, never from its path |
| SRC-US-097 (new, r6b) | OmniTRAX short-line tariffs, per property | OmniTRAX | `omnitrax.com/customer-support/` (read 2026-11-28): "For specific tariffs related to an individual railroad, please select that railroad from our locations map or from the list of properties"; `omnitrax.com/tariffs/` returns 404 | Publisher terms to be recorded (Quarantined until then, §11.6) | Per property; no central index | US short lines | Accessorial and switching charges (§22) | Cal (WP-40 reference amounts, BD-0203) | [V-S] | The per-property tariff URLs are [U] until BD-0203 registers each example |
| SRC-US-081 | BTS tank car report; Tank Car Data 2017–2021 | BTS | `gbe2-48iq` | PD | Annual (2026 edition) | US | Tank car fleet (76% of Class 3 flammable fleet DOT-117/117R in 2025) | Cal | [V-S] / [V] | — |
| SRC-US-082 | EPA Locomotive Engine Certification | EPA | xlsx | PD | MY 2007 on; updated 2025-11 | US | Tier mix (no fleet counts) | Cal | [V-S] | — |
| SRC-CA-008 | StatCan Freight Rail Services Price Index | Statistics Canada | WDS 18-10-0212 | StatCan | Monthly through 2026-11 | CA | Price index | Cal | [V] | — |
| SRC-CA-015 | CTA grain maximum revenue entitlement | CTA; Justice Canada | Statute `laws-lois.justice.gc.ca/eng/acts/C-10.4/section-151.html` ([V], current to 2026-11-12, read 2026-11-28); Agency determinations `otc-cta.gc.ca/eng/agency-determinations-related-maximum-revenue-entitlement` and the 2024-25 release `otc-cta.gc.ca/eng/content/maximum-grain-revenue-entitlements-crop-year-2024-2025` ([U]: both CTA hosts timed out to a plain client on 2026-11-28; URLs from a web search) (r6b, R6 fresh-eyes #3; was "—") | To be recorded | 2024-25 determination 2025-12-19 | CA | Revenue cap (§22, §26). **FACT** (s.151, read 2026-11-28): MRE = [A/B + ((C − D) × $0.022)] × E × F; A, B and D are statutory per carrier (CN $348,000,000, 12,437,000 t, 1,045 mi; CP $362,900,000, 13,894,000 t, 897 mi; s.151(2)–(3)); C (crop-year average haul), E (crop-year tonnes) and F (the volume-related composite price index, determined by April 30 before the crop year) are Agency determinations, so this row supplies C, E and F | Cal (instrument) | [V-S] | — |
| SRC-CA-023 (candidate, r4) | Bank of Canada daily and monthly exchange rates | Bank of Canada | `https://www.bankofcanada.ca/rates/exchange/daily-exchange-rates/`; `https://www.bankofcanada.ca/rates/exchange/monthly-exchange-rates/`; Valet API `https://www.bankofcanada.ca/valet/docs`; terms `https://www.bankofcanada.ca/terms/#fx-rates` | To be recorded (terms page) | Daily, published once per business day by 16:30 ET; monthly averages | CAD per one unit of foreign currency, including USD and MXN | Indicative analytical conversion (§32.3) | Cal (reference rate) | [V] (2026-11-28, daily-rates page: "indicative rates only", averages of aggregated quotes, CAD per foreign unit, USD and MXN listed) | Indicative, not a transaction rate. The official observation date and API availability are separate clocks. Pin the exact series and record the cut for each leg of any derived cross-rate |
| SRC-MX-004 | Anuario Estadístico Ferroviario 2025 | ATTRAPI | `gob.mx/cms/uploads/attachment/file/1100990/Anuario_2025.pdf` | To be recorded | Annual; 2025-11-11; archive to 1980 | MX | Annual statistics | Cal | [V] | Fallback for KILL-SRC-1 |
| SRC-MX-012 (candidate, r4) | Banco de México FIX and payment exchange-rate table | Banco de México | `https://www.banxico.org.mx/tipcamb/tipCamMIAction.do?idioma=sp` | To be recorded | FIX determined each banking day from wholesale-market quotes (from 12:00); published in the DOF the next banking day; the "Para pagos" column is the DOF rate of the previous banking day | MXN per USD | USD obligations payable in Mexico, at the source's stated scope; analytical conversion (§32.3) | Cal (reference rate) | [V] (2026-11-28, publisher table and notes 2–4) | Retain the determination, DOF-publication and payment fields and their own clocks; the payment column is keyed separately. Rule Book and Paymaster verify applicability before any payment use |

### J.6 Rules, dockets, research and hazards

| SRC ID | Source | Publisher | Dataset ID / URL as recorded | Licence | Vintage / cadence | Coverage | Objects informed | Role | Verif. | Caveats |
|---|---|---|---|---|---|---|---|---|---|---|
| SRC-US-070 | eCFR (49 CFR 213, 214, 218, 228, 229, 232, 236, 237, 240/242, 273) | eCFR | eCFR API; https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/section-236.0 (B7 C-B4-03); govinfo annual CFR edition as a fallback (`govinfo.gov/content/pkg/CFR-2025-title49-vol4/`), because eCFR redirected an automated client | PD | Versioned; §213.9 and §236.0 snapshotted as of 2026-11-01 (B4 P14); §213.4, §213.9 and §236.0 text read from the 2025-10-01 annual edition ([V] (R1)) | US | HC-1…HC-3; Rule Book (§26) | Cal (rule) | [V] | Clause text quoted in §13.5 |
| SRC-US-071 | STB dockets (AB, FD; EIS) | STB | Docket search `stb.gov/proceedings-actions/search-stb-records/` (by docket number and by date; page read 2026-11-28); documents on the e-Library and the dcms-external S3 host | PD | Irregular | US | Rights instruments; AB class exemptions (49 CFR 1152.50); EIS trains/day before and after (e.g. FD 36500 [U]) | Cal (instruments) / **Val (EIS anchors)** | [V-S] (search page); [U] per document | **EIS anchors (r6b, R6 fresh-eyes #2; was "Search mechanics [U]").** Search is not on the scoring path: BD-0027's M0 holdout manifest commits the anchor roster with each anchor's docket and document identity, and BD-0324 (§11.4 coverage table) retrieves each committed document by that identity, extracts its base-year segment train count and assigns a D4 §21.4 lineage class before GATE-YC-HOLD-02 is scored. A roster document that cannot be retrieved leaves its anchor unresolved; it is never replaced by a search hit |
| SRC-US-072 | FRA waiver dockets | regulations.gov | FRA-2018-0091; FRA-2019-0099; FRA-2025-0059 (2025-12-05) | PD | Irregular | Specific territories | Track-defect rates (§18) | Cal | [V-S] | — |
| SRC-US-073 | FRA eLibrary and ROSAP | BTS NTL | `rosap.ntl.bts.gov` | PD | — | — | Research reports (§19); TEDS validation reports | Reference | [V-S] | TEDS software not publicly downloadable |
| SRC-US-075 | CRISI / RAISE benefit-cost analyses | Grant applicants | — | Varies | — | Specific segments | Trains/day, delay minutes | Reference | [U] | — |
| SRC-CA-013 | Canadian Rail Operating Rules | Transport Canada | Edition page `https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules`; publisher PDF `https://tc.canada.ca/sites/default/files/2026-11/cor-november-17-2026-version-final.pdf` (about 2 MB) | Unchecked (OPEN-SRC-6) | The edition page is titled "October 27, 2026 version" and states "In effect: November 17, 2026"; the linked PDF is named for the November 17, 2026 version. The January 28, 2025 and May 9, 2022 versions are linked as previous editions. Pin the PDF and its applicability | CA | Rule Book (§26), including OCS (Occupancy Control System, rules 301–315) and the protection of track work (rules 40–45 and 801–803) | Cal (rule) | [V] (2026-11-28, publisher page; PDF size checked, text not loaded) | Preserve the edition and the optional-rule applicability: a railway that adopts a rule marked OPTIONAL prints it without the word, and its rule book covers only the activities it performs. A modeled work window and its protection have separate evidence (r4; was "—" with a [V-S] date) |
| SRC-CA-014 | CTA interswitching determinations; Canada Transportation Act ss.127–129 | CTA; Justice Canada | Determination R-2025-197; 2025 FCA 184; `laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html` and `section-129.html` | To be recorded | Interim 2026 rates (2025-11-28); final redetermination pending; Act current to 2026-11-12 ([V] (R1)) | CA | Interswitching rights and rates (§12, §22): regulated interswitching within a 30 km radius of an interchange or a point deemed reasonably close (s.127(4)); long-haul interswitching (s.129) separately; the 160 km Prairie extension (s.127(2.1), in force 2023-09-20, sunset 2025-03-20; [V] 2026-11-28, Transport Canada page) is a dated historical branch, `Expired` from 2025-03-20, with its own Zone 5 determinations; it and the proposed successor Bill C-39 (hypothetical branch only; no royal assent) resolve only in D7 §26.4's dated branches (r4, I4 hand-off) | Cal (instrument) | [V-S]; Act [V] (R1), re-read in round 2 | Railway Interswitching Regulations SOR/88-41 s.7 (`laws-lois.justice.gc.ca/eng/regulations/SOR-88-41/section-7.html`, current to 2026-11-12, [V] round 2) supply the zones: distances along the terminal carrier's track except the radius tests; zone 4A within the 30 km radius and within 40 km by track; zone 4B the rest of the radius (§12.7). The Agency's consultation report (`otc-cta.gc.ca/eng/publication/consultations-proposed-changes-interswitching-rate-setting-and-billing-what-we-heard`) and its interswitching guidance page (`otc-cta.gc.ca/eng/interswitching`, read directly by review r4) read the 30 km radius as a straight line from the interchange: HYPOTHESIS, seen only through a search index, because both pages failed TLS verification on every direct fetch by this integrator through 2026-11-28 (r4, aligned with D7 §26.4; was FACT [V-S] in r3; §12.7). R5 review B reports a direct read of the consultation report's Background; the r5 re-fetch failed again (connect timeout; TLS), as did I1's, so the label stays HYPOTHESIS (§12.7 "Canadian measurement evidence"). CTA s.111 (current to 2026-11-12, [V] 2026-11-28) defines the interchange that the radius is measured from: a place where two railway companies' lines connect and where cars may be stored awaiting transfer |
| SRC-CA-019 | Transport Canada *Rules Respecting Track Safety* | Transport Canada | `tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety` | Unchecked (OPEN-SRC-6) | 2022 version, in effect 2023-05-31 | CA (federally regulated) | Track classes and maximum speeds (Part II §A: Classes 1–5 freight/passenger 10/15, 25/30, 40/60, 60/80, 80/95 mph; 100 mph for LRC) | Cal (rule) | [V] (R1) | Canadian rule pack for HC-1 (§13.5); Class 5 passenger differs from the US 90 mph |
| SRC-NA-004 | GCOR (9th ed., effective 2025-09-23); NORAC | Rule committees | — | **Model-only** (copyrighted) | — | US | Rule models only (§26) | — | [V-S] / [U] | Model the rules; never mirror or redistribute the text (E096) |
| SRC-NA-005 (new, r4) | Schotsman et al., rail-steel fatigue crack growth (Eng. Fract. Mech. 313:110657, 2025): the paper and, if granted, its whole identified coupon traces (R335V, specimens 1–4) | Elsevier (open access); TU Delft author copy | `https://doi.org/10.1016/j.engfracmech.2024.110657`; `https://pure.tudelft.nl/ws/portalfiles/portal/231214858/1-s2.0-S0013794424008208-main.pdf` | Paper CC BY 4.0 (D6 §19.6); trace data **OPEN** (OPEN-MAT-7; the paper states "Data will be made available on request") | Fixed publication; traces by request | Laboratory coupons (European lab study; not country-specific, hence `NA` as for SRC-NA-004) | Rail Mill Paris-law reproduction (§19.6, BD-0178): published fits and plots are reproduction evidence; only the traces are independent data | Reference (paper); Val (traces, once admitted) | [V-S] (D6 §19.6 citation; not re-read here) | Register the traces as a separate snapshot under their own licence or terms when received; until then they are absent, and no digitized plot substitutes for them. The request bead and its calendar row are I6's (BD-0178 hand-off) |
| SRC-US-085 … SRC-US-089 | Weather and hazards: NWS alerts and forecasts; NCEI Access Data Service; USGS FDSN earthquakes; FEMA NFHL; NIFC WFIGS fire perimeters | NOAA, USGS, FEMA, NIFC | -085 `api.weather.gov`; -086 to -089 — | PD | Live APIs | US | Exogenous scenario inputs for §15 | Cal (scenario) | [V] | Never real-time control |
| SRC-CA-018 | CWFIS; MSC GeoMet/Datamart | NRCan; ECCC | — | — | — | CA | Hazards | — | 404 / [U] | — |
| SRC-MX-008 | SMN / CONAGUA | CONAGUA | — | — | — | MX | Hazards | — | [U] | — |
| SRC-MX-009 | Ley Reglamentaria del Servicio Ferroviario (LRSF); Reglamento del Servicio Ferroviario | Cámara de Diputados; DOF | `diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf`; Reglamento `gob.mx/cms/uploads/attachment/file/403645/REGLAMENTO_DEL_SERVICIO_FERROVIARIO.pdf` | To be recorded (official text) | LRSF latest reform DOF 2025-11-14 (art. 5 only); arts. 2, 35, 36, 40 amended by the decree published DOF 2025-07-16, whose LRSF provisions took effect 2026-01-13 (publication of the ATTRAPI creation decree; transitorio Primero; D7 §26.4; r4, was dated to July 2025); Reglamento text of 2016-08-18 (predates the 2025 reform) | MX | Concessions and assignments; *derecho de paso* (art. 2 fr. III, art. 36) and *derecho de arrastre* (art. 2 fr. II, art. 35); crew licensing (art. 40, MF-13); Reglamento art. 106 (haulage-right holder contracts with the shipper) | Cal (rule) | [V] (R1) | Law as data in §26 (E071); the Reglamento may lag the 2025 law; an `ordenjuridico.gob.mx` copy did not load |
| SRC-MX-010 | NOM-003-ARTF-2023, *Sistema Ferroviario-Seguridad-Clasificación y Especificaciones de Vía* | ATTRAPI; DOF | `dof.gob.mx/nota_detalle.php?codigo=5728410&fecha=24/05/2024` (DOF code 5727455 is the comment-response notice of 2024-05-07, not the standard) | To be recorded | DOF 2024-05-24; in force 2024-11-20 ("Vigente" in the standards catalogue) | MX general rail network; §1.2 excludes track inside an installation that is not part of the general network and urban rapid-transit track not connected to it | Track classification and specifications | Cal (rule) | [V] (R1) | Mexican rule pack for HC-1 on its applicable support (§13.5). Round 2 read the text at `dof.gob.mx/normasOficiales/9435/sict/sict.html`: §3.1 Tabla 1 freight 15/40/65/95/125 km/h and passenger 25/45/95/125/145 km/h (Classes 1–5); *vía de excepción* 15 km/h; §3.1.2 below-Class-1 continuation up to 30 days. §5.1 Tabla 13: Class 6 at 125 km/h freight and 177 km/h passenger ([V] 2026-11-28 from the DOF text as printed in the Secretaría de Economía NOM catalogue PDF; the DOF HTML page's text stops in chapter 4; was "chapter 5 not loaded, unverified") |
| SRC-US-091 (new, r2) | 49 U.S.C. § 21103, limitations on duty hours of train employees | US Code (Cornell LII copy; official text at uscode.house.gov) | `https://www.law.cornell.edu/uscode/text/49/21103` | PD | Statute; pin the US Code release point at registration | US | §20 hours of service: 276 h monthly limit (a)(1); 30 h limbo limit after 12 consecutive hours on duty (c)(1)(B) | Cal (rule) | [V] (round 2) | Law as data in §26 (BD-0087, WP-17). The FRA interpretation (SRC-US-092) governs the default reading of (c) under ID-52 |
| SRC-US-092 (new, r2) | FRA, "Statement of Agency Policy and Interpretation on the Hours of Service Laws as Amended", 77 FR 12408–12431 (Docket FRA-2009-0057, Notice No. 2) | FRA; Federal Register | `https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm` | PD | Published 2012-02-29; effective 2012-05-29 | US | §20 limbo-time reading (§V.D.1), adopted as the default by ID-52 | Cal (rule) | [V] (round 2) | Interpretation, not statute: keep the literal statutory reading as a labelled sensitivity (ID-52) |
| SRC-CA-022 (new, r2) | Duty and Rest Period Rules for Railway Operating Employees | Transport Canada | `https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees` | Unchecked (OPEN-SRC-6) | Page dated 2020-11-25, modified 2026-04-29; Part A in effect for freight railway companies from 2023-05-25 | CA (federally regulated) | §20 Canadian duty and rest predicates (e.g. rules 7.4 and 7.11 cited by r2 review F-11) | Cal (rule) | [V] (round 2; title and dates) | Rule text by number is unverified here; pin the version and phase-in dates by railway type |
| SRC-MX-011 (new, r2) | Ley Federal del Trabajo, Título Sexto, Capítulo V "Trabajo ferrocarrilero" (arts. 246–255) | Cámara de Diputados; DOF | `https://www.diputados.gob.mx/LeyesBiblio/pdf/LFT.pdf` (index `…/ref/lft.htm`) | To be recorded (official text) | Última reforma DOF 2026-05-14 | MX | §20 Mexican labour framework. Art. 252: railway workers' shifts "se ajustarán a las necesidades del servicio" and may start at any hour; the chapter sets no numeric duty-hour limit | Cal (rule) | [V] (round 2; PDF text read) | No statutory duty cap found in the chapter, so Mexican crew limits stay scenario data (ID-10); collective agreements are not public sources |

### J.7 Coverage matrix (objects × countries × sources)

Cells cite SRC IDs without the `SRC-` prefix. Grades summarize catalog coverage for the named object: **good** = broad listed coverage at the stated support; **partial** = regional, stale, aggregate or proxy evidence; **none** = no eligible free source identified in this review for that cell (R5 §12, E092). A grade is not an admission. For an as-of decision, resolve the current Waybill admission for the exact source, estimand, support, vintage, role and lane; Fieldbook and Yard Check apply their own identifiability tests to the resulting evidence, so class III outcomes in §13 follow from those tests, not from a grade. A listed geometry source without that use's receipt renders as a source lead, and the requested claim carries its own scoped availability disposition (r4; was "good = network-wide and admissible", which read a catalog grade as an admission).

| Object | US | Canada | Mexico |
|---|---|---|---|
| Geometry and topology | **good** for listed line and node coverage: NA-001/002; regional checks US-016, US-014 | **good** for listed line coverage: NA-001; partial: CA-001 (2019), CA-002 | **good** for listed line geometry: MX-001, NA-001. Use dated node, connectivity and lineage evidence for a traversable path |
| Ownership and operator | **good** for holder candidates (a located `Operate` needs span evidence): NA-001, US-021, US-071 | partial: NA-001 | **good** for published concession-limit and holder candidates: MX-001. A located operating right needs its applicable span and instrument |
| Admission check (r4) | A geometry lead with unresolved rights stays a lead for the right | An acquired legacy series retains its observation vintage | A concession-limit node with unverified connectivity leaves the requested traversal unresolved |
| Trackage, haulage and dispatching rights | partial: NA-001 TRKRGHTS (undated), US-071; dispatching only as an undifferentiated NA-001 role candidate; haulage **none** | partial: NA-001, CA-014 (regulated and long-haul interswitching, separately) | partial: MX-001; MX-009 (LRSF: *paso* and *arrastre* kept distinct; terms in titles, agreements and Agency orders) |
| Sidings | partial: NA-001 `NET=S`, US-021 counts, US-032 totals, US-020 audit; OSM-001 (SA) | partial: NA-001; OSM-001 (SA) | **none** beyond MX-001 track; OSM-001 sparse |
| Yards and yard tracks | partial: US-003, NA-001 `NET=Y`; dwell from US-041/043 | partial: NA-001 `NET=Y` | **none** (2 `NET=Y` arcs) |
| Switches and turnouts | partial: OSM-001 (SA) only | partial: OSM-001 (SA) | **none** (MX-001 nodes are not switches) |
| Signals, blocks, control method | partial: US-021 `tracksignaled`, US-026; block layout **none** | **none** | **none** |
| Authorized speed | partial: dated speed fields in US-021 and US-026 at their sampled support. US-032 Schedule 720 column (d) reports average running speed limit by track-category row at respondent-year support; use the applicable reporting population in D4 §14.4 (r6, R6 review F item 8; was "mean speed-limit bins at system support only") | partial: CA-004 (2023) | **none verified at segment support**; MX-005 supplies a running-performance indicator, not a speed limit |
| Track class | partial: US-026, state GIS, §213.9 floor | **none** (CA-019 gives the class–speed rule, not observations) | **none** (MX-010 gives the classification rule, not observations) |
| Main-track count | **good**/partial: NA-001 `TRACKS`, US-021 | partial: NA-001, CA-004 | partial: NA-001 |
| PTC presence | partial (stale): US-029, US-030 | **none** | **none** |
| Grade crossings | **good**: US-021/022, US-004 | **good**: CA-004 | partial: OSM-001 (SA) |
| Mileposts / linear referencing | **good**: US-001, US-021, US-002 | partial: CA-001 marker posts | **good**: MX-001 placa kilométrica |
| Bridges and structures | **good** (no condition): US-002; tunnels **none** | **none** | partial: MX-001 estructuras |
| Grade | **good**: US-019 | partial: CA-017 | partial: MX-006 |
| Clearance and weight | partial (stale): NA-003 double-stack fields; 286K in state rail plans [U] | **none** | **none** |
| Segment traffic density (supports stated r5; review F item 9) | partial at segment support: US-013 WA tonnage tiers, and localized US-071 EIS anchors where the record names the segment. US-021 is crossing-point evidence and US-069 a county proxy, each usable for a segment only through a registered projection. MGT **excluded** | CA-004 `Trains Daily` (2023 content) is crossing-point evidence; segment use needs a separately admitted mapping and projection | MX-003 operator tonnes, tonne-km and selected O-D pairs constrain their own aggregates; no direct segment density observation from this source |
| O-D demand | partial at published aggregate or sampled support: US-061, US-062, US-066, US-063 | partial: CA-007 (0062/0063), CA-010 | partial: MX-003 published main O-D pairs and operator totals; MX-001 facility geometry supports separate location queries |
| Service metrics (dwell, speed, cars online) | **partial**, at carrier and metric support: US-041 legacy workbook, US-042 portal, US-043–049 equivalent mirror cells; US-054 separately scoped OETA and local service | **partial**: CA-006 legacy (frozen), CA-020 successor pending row admission, CA-021 regional historical origin dwell, and CA-010 grain only (was "none current for the CA-006 weekly panel"; r2) | partial: MX-005 annual, at published indicator support |
| Finance and cost | **good** (system level): US-032, US-033, US-062 | partial: CA-007 | partial: MX-004 |
| Labor | **good**: US-076, US-077, US-078 | partial: CA-007 (0060/0061) | **none** |
| Law and rules | **good**: US-070, US-091 (49 USC 21103), US-092 (77 FR 12408); GCOR/NORAC model-only | **good**: CA-013, CA-014 (with RIR s.7), CA-019, CA-022 (duty and rest) | partial: MX-009 (LRSF, Reglamento; E071), MX-010 (NOM-003-ARTF-2023), MX-011 (LFT railway chapter; no numeric duty cap) |
| Hazards | **good**: US-085–089 | partial: CA-018 [U] | **none** [U] |

### J.8 Exclusions (refused at registration; §11.7 gives enforcement points)

| Deny class | What | Reason (anchor) |
|---|---|---|
| `X-RADIO` | Intercepted ATCS, PTC (220 MHz), EOT/HOT telemetry or voice radio used as a data feed | 47 USC 605; ECPA and state law (R5 §13; E093) |
| `X-AEI-SELF` | Self-deployed AEI tag readers on right-of-way | FCC fined a company $195,000 in 2016 over reader licensing (R5 §13) |
| `X-SSI` | Hazmat route analyses (49 CFR 172.820); responder commodity-flow data (174.312, AskRail); SSI under Parts 15 and 1520; HIFLD Secure and other DUA-held data | Security Sensitive Information (R5 §13; E093) |
| `X-STB-CONF-WAYBILL` | Confidential STB Waybill Sample | 49 CFR 1244 (R5 §13) |
| `X-FRA-MGT` | FRA annual MGT density layer | Confidential (E084; R5 key finding 1) |
| `X-LEAK` | Leaked employee timetables, track charts, special instructions; OSM tags citing them | Proprietary (R5 §13; B1 EV-012; LIC-9) |
| `X-RAILINC` | Railinc car location messages, UMLER | Licensed only (R5 §12, §13) |
| `X-PORTAL-SCRAPE` | Scraping railroad customer portals | Proprietary (R5 §13) |
| `X-AMTRAKER` | Decrypted Amtrak "Track a Train" feed | Gray area; Amtrak blocks clients (R5 §13); typed bases `Legal` (unresolved) and `Contractual` (§11.7) |
| `X-ROW-FIELD` | Field collection on right-of-way; drones over yards | Trespass law and FAA rules; critical-infrastructure status in some states unverified (R5 §13) |
| `X-VULN-RANK` (output) | Rankings of bridges, chokepoints or segments by attack consequence or hazmat exposure | OD-06 (a broader self-limit than the legal minimum: ERR-3, ERR-5); a `ProjectPolicy` owner default decided at export (§37), separate from source refusal bases (MF-15) |

Each deny class's reason above becomes one or more typed `RefusalBasis` records (legal, contractual, proprietary or project policy) at registration (§11.3, §11.7; R008).

### J.9 Stale and at-risk sources

| Source | Risk (FACT) | Action |
|---|---|---|
| EP 724 workbook (SRC-US-041) | Consolidated workbook discontinued after 2026-12-31; current datasets move to the Open Data Portal (E086; STB notice). A real partial week exists (CSXT, week ending 2026-10-30) | Freeze the expected-file inventory and archive by 2026-12-31 with a verified second copy; series-specific parity crosswalk by 2027-01-31 (§11.5); successor series register independently |
| EP 787 series (SRC-US-054) | Started 2026-07-08; carrier methodology vintages unpinned (OPEN-YARD-3) | Archive weekly files with the rule and methodology notes; separate from EP 724 denominators |
| AgTransport CP and KCS series (SRC-US-043/044) | End 2025-05-02; CPKC continues with 11 yards (B4 P7) | `Identity` drift; explicit yard crosswalk |
| NARN live service (SRC-NA-001) | Overwritten in place; one older copy found (B1 EV-004) | Weekly polling; snapshot every release; OPEN-NET-1 |
| NARN clearance fields (SRC-NA-003) | `IM_RT_TYPE`, `DBLSTK` dropped from the public schema (EV-015) | Keep as `Stale` historical claims |
| Form 55 (SRC-US-028) | Six-year rolling view (B4 P5) | Archive yearly |
| NRWN (SRC-CA-001) | Frozen at 2019-07-25 despite a 2026 catalog date (E089; B1 EV-022) | Status `Frozen`; prefer NARN for Canadian geometry |
| TC weekly via StatCan 0274–0277 (SRC-CA-006) | Ends 2023-04-01 (E089); Transport Canada's distinct successor starts with the reference period of 2023-04-10 (SRC-CA-020) | Status `Frozen`; qualify the separately listed SRC-CA-020 successor through OPEN-SRC-7 (was "OPEN-SRC-7" alone; r2) |
| TC Grade Crossings Inventory (SRC-CA-004) | 2023 content; metadata dates disagree | Vintage = 2023; OPEN-SRC-5 |
| HIFLD Open (SRC-US-018) | Offline since 2025-08-25/26 (R5 key finding 5) | Native NTAD first |
| ATTRAPI (SRC-MX-001, -003) | Zip host 403 to automated clients; monthly files on Google Drive links (R5 §2, §5; E090). The 2025 vía férrea layer has no per-segment ID (round 2) | `ManualAcquisition`; KILL-SRC-1; geometric lineage across vintages (OPEN-NET-7) |
| WSDOT 1:24K rail lines (SRC-US-093) | Content as of 2016-12-31 | Reference vintage on every audit result; exclude retired track by Status |
| FAF (SRC-US-066) | r7 (DR EX-01): FAF 6 was released 2026-07-31 and FAF5.7.1 on 2025-08-15 (§11.4 FACT, read through Internet Archive captures; ID-4 as amended r7); `bts.gov` returns 403 to plain-UA clients; `faf.ornl.gov` resolves again (was "DNS failure; FAF6 pending", R5 §1) | Keep FAF5.7 pinned in committed studies; register FAF5.7.1 and FAF 6 as candidate vintages; admit FAF 6 per decision scope only through the version bridge (PO-SRC-13); acquire BTS-hosted bytes by `ManualAcquisition` while the 403 lasts, or from the ORNL host where it serves the same files |
| PTC public lists (SRC-US-029/030) | Dashboard ends Q4 2018; F 6180.165 through 2020 (R5 §3) | PTC presence `Stale`; OPEN-INF-5 |
| NTAD Bridges and TOFC/COFC (SRC-US-002/005) | Compiled 2022 | Vintage stated on every derived claim |
| BTS Border Crossing (SRC-US-065) | No rail-container measure in the live endpoint (R5 key finding 4, confirmed by the 2026-11-28 grouped query); historical container publication cited by review r3 is unverified (BTS page 403) (was "Rail-container measures dropped") | Census each measure in every pinned release. Keep historical and live coverage explicit, use the US-inbound port key, and keep trains and passengers as the live measures |
| R-1 721/722, PTC supplement (SRC-US-032) | Absent in the 2025 workbook (R5 §3) | Use earlier years with vintage |
| Amtrak Host Report Card (SRC-US-056) | Page lists 2023 as latest (R5 §5) | Monthly host report [V-S] |

### J.10 Suggested future free sources (all [U]; not verified, no endpoint recorded)

| Candidate | Would inform | Anchor for the suggestion | First step |
|---|---|---|---|
| State rail plans (PDF) digitized by hand | Track class, 286K capability, carload density by short line | R5 §2 [U] | Digitize 3 states; measure cost per route-mile |
| CRISI and RAISE benefit-cost analyses | Segment trains/day and delay minutes | R5 §9 [U] | Collect 10 rail BCAs; register as `Validate` candidates if independent |
| STB AB full applications | Line traffic and revenue for lines proposed for abandonment | R5 §9 [U] | Sample 10 dockets |
| Canadian provincial rail inventories; Locomotive Emissions Monitoring (LEM) reports | Canadian density proxy | OPEN-B4-10 | Search provincial portals |
| INEGI 1:50k topographic vectors | Mexican rail geometry cross-check | R5 §4 [U] | Licence check |
| CanVec transport | Canadian geometry cross-check | R5 §2 [U] | Compare with NARN in one province |
| Canadian Grain Commission statistics | Grain flows | R5 §5 [U] (connection reset) | Retry with a browser |
| NTSB dockets | Event-recorder data for train-dynamics validation (§19) | R5 §8 [U] | Pick 3 public dockets |
| Port Houston and Savannah structured data | Port rail lifts | R5 §5 [U] | Check for structured releases |
| MSC GeoMet; SMN/CONAGUA | Canadian and Mexican weather hazards | R5 §10 [U] | Endpoint check |
| Historical NARN releases (DataLumos, Source Cooperative, BTS) | Lineage history before the project | OPEN-NET-1 | Archive search (1 day) |

<!-- DRAFTER NOTES
1. Conflicts between sources (integrator D10 to resolve or record):
   a. R5 §2 says NARN "cannot support sidings and switches as discrete objects"; B1 finding 1 shows NET=S (8,692 US arcs) and NET=Y. Followed B1 (also AN-001).
   b. R5 §5 and E085 call Form 55 county-level spatial; ERR-2 / CF-09 / B4 P5 say Class I is at one HQ county. Followed ERR-2.
   c. R5 §3 "Filter on revisiondate" vs B4 EV-006 (re-stamping). Followed B4; PO-INF-7.
   d. TC Grade Crossings: R5 "last update shown April 2026" vs B4 P12 CKAN metadata modified 2024-12-09 with 2023 content. Recorded both.
   e. StatCan 23-10-0274 last release: 2023-04-14 (R5 key finding 2) vs 2023-05-05 (B4 P10).
   f. NRWN: catalog "January 28, 2026 update" vs files dated 2019-07-25 (B1 EV-022, R5).
   g. NARN trackage-rights fields: E080 says TRKRGHTS1-9; B4 P11 uses TRKRGHTS1-4; B1 EV-002 discusses TRKRGHTS1. Not resolved; §12 avoids a count.
   h. Form 71 15% denominator: B4 P13 gives 8,496 "No" of 56,795 rows including 647 nulls (14.96%, printed 15.0%); B7 calls it a rate among non-null rows (8,496/56,148 = 15.13%). Immaterial to the design; noted in §13.4.
   i. B4 lanes (pd, attr, odbl, internal, model-only, partner) vs spine lanes (Open/ShareAlike/Private). Mapped pd+attr -> Open with attribution sets; internal -> Private(Internal); model-only and quarantine are admissibility classes, not lanes (§11.6).
   j. B4 GATE-B4-HOLD-01 "beat max(B0,B1,B2)" vs B8 lowest-baseline amendment. Followed B8 (PO-INF-11, GB-INF-3). §21 owns GATE-B4-HOLD-01 and must apply the same rule.
   k. B4 HC-3 lacks the §236.0(d)(2) exception (C-B4-03). Amended in §13.5. The exact exception text was not in the inputs; OPEN-INF-3. R1: the clause text was read from the govinfo 2025 annual CFR edition and is quoted in §13.5; OPEN-INF-3 now asks for applicable approvals.
   l. B4 KILL-B4-06 timed at M2 vs spine M4 "Fieldbook joint model head-to-head". Placed GATE-INF-H2H and KILL-INF-1 at M4 with an M2 Test Track rehearsal.
   m. B1 GATE-NET-CARRIER at M1 vs spine M0 exit gate "carrier coverage". Split: GATE-NET-CARRIER (coverage, M0) and GATE-NET-BUILD (10-min build, M1).
   n. B1 H-012 identity freeze vs DR-1. Followed DR-1: IdContract::InternalOnly until GATE-NET-IDFREEZE.
   o. B1 RightKind::ReciprocalSwitching labelled "US 49 CFR 1145" vs ERR-4 (Part 1145 vacated). Kept the variant for contractual or historical instruments only. R1: Part 1144 is in force (ID-27, ID-5), so the variant also holds operative prescribed instruments (a §11102(c) order, the operative Part 1144 version); pending, vacated or hypothetical regimes create no right.
   p. B4 crate frr-flow (traffic field coupled to Fieldbook) is not in the spine crate map. §13 assumes the traffic field lives in frr-recon (§21). Integrator to confirm owner. R1: settled by ID-36; `frr-flow` is the Yard Check traffic-field crate (no asupersync, ~12k LOC cap) and `frr-recon` consumes it; §13.9 and the Part III table cite it.
   q. GATE-NET-PARTY target 95% vs the 89.5% alias baseline (C-B1-03). Target kept; flagged as not yet met. R1: ID-38 confirms; the gate row says it is expected to fail until the alias work lands.
   r. B1 PO-NET-7 rule "Between(published_k, published_k+1)" replaced per C-B1-01 by NotAfter / LagBounded / Instrument (§12.6 A3). R1: tightened to §6.3's constructors: dated witnesses at both ends and an enclosing lag limit for Between; a fitted quantile is a statistical estimate only; metadata-only gives Open.
   s. NARN hazard-exposure layer (R5 §2) vs OD-06: registered as Quarantined, never joined.
2. Items that could not be anchored (labelled HYPOTHESIS, TARGET or OPEN in the text):
   - The exact text of the §236.0(d)(2) exception (B7 calls it a continuation-approval exception) -> OPEN-INF-3. (R1: text now read; the open part is evidence of applicable approvals.)
   - Whether R-1 Schedule 700 splits miles by ownership class -> HYPOTHESIS in §12.7, checked at GATE-NET-RIGHTS.
   - Frequency of anchorless components, self-loops and parallel arcs in NARN (A-NET-8, OPEN-NET-14).
   - Existence of a measurable reporting-lag bound (A-NET-9, OPEN-NET-15).
   - Public sources for dispatching railroad and haulage rights (OPEN-NET-16).
   - NAIP 60 cm adequacy for siding and turnout audit (A-INF-5; R5 [U]).
   - Licence texts of StatCan, ORWN, CROR, INEGI, ATTRAPI monthly files, ERDC fused inputs, state GIS layers (OPEN-SRC-6, "to be recorded" cells).
   - Numerical TARGETs I set: false-join <= 0.5% (GATE-NET-IDFREEZE), epsilon_L = 0.5 nat (§13.7), stale-batch posterior >= 0.9 (PO-INF-8), learner gain >= 2% (KILL-INF-3), unexplained R-1 residual <= 5% (GATE-NET-RIGHTS), siding coverage band [0.60, 0.95] (KILL-INF-2), lag-study n >= 30.
   - Endpoints with "—" in Appendix J: no ID or URL was recorded in R5 or MOR_CASE; registration must capture them from the publisher.
3. New IDs for the integrator to register (gate register / crosswalk, Appendix B):
   - R1 additions: PO-SRC-10..12 (evidence cut, atomic admission, refusal basis); PO-NET-17..18 (rights query, linkage denominators); SRC-CA-019, SRC-MX-009, SRC-MX-010; new types Interpretation, AdmissionReceipt, RefusalBasis/RefusalRecord, LinkVersionRef, ObsWitness, LagAssurance, GroupRollup, LinkageDenominators, HandoffStatus.
   - Waybill: PO-SRC-1..9; GATE-SRC-EP724-ARCHIVE, GATE-SRC-EP724-XWALK (was GATE-B4-EP724-XWALK, split), GATE-SRC-FREEZE, GATE-SRC-HOLDOUT, GATE-SRC-MIRROR (was B1 GATE-NET-SRC), GATE-SRC-DRIFT (was GATE-B4-DRIFT-01), GATE-SRC-LIC (was GATE-B4-LIC-01); KILL-SRC-1..2; OPEN-SRC-1..8 (was OPEN-B4-07, -01, -05, -08, -15 where marked); A-SRC-1..6; GB-SRC-1..3; LIC-11 (new); deny class X-VULN-RANK (new).
   - Roadbed: PO-NET-1..16 (12-16 new; 7 amended); GATE-NET-LIC, -CARRIER (was G-NET-CARRIER), -BUILD (new, split), -REPLAY (new), -RIGHTS (new), -LIN, -PARTY, -PT, -BORDER, -LRS, -IDFREEZE (new, DR-1), -OSM, -IDENT; KILL-NET-1..5; OPEN-NET-1..3, 5..8, 10..16 (14-16 new; 4 resolved; 9 moved to §15); A-NET-1..10; GB-NET-1..4 (4 new); fixtures F-LIN-1..6.
   - Fieldbook: PO-INF-1..12; GATE-INF-RULES, -SYN, -SIDING (was B4 T-009), -H2H (DR-4); KILL-INF-1 (was KILL-B4-06), -2, -3; OPEN-INF-1..8 (was OPEN-B4-06, -16, -12 where marked); A-INF-1..8; GB-INF-1 (was B1 GB-NET-4), GB-INF-2..4; HC-1..HC-5 (HC-5 new; HC-3 amended); fixtures F-ID-1..3.
   - Refusal codes: RC-210 (was B4 FRR-REF-210), RC-106 (was B1 FRR-REF-106), RC-213 (proposed; R1: refuses a forbidden use of a flagged field, no longer whole sentinel rows), RC-1xx LaneCeiling (B1 Refused(LaneCeiling)). Numeric allocation belongs to the single registry (CF-07).
   - SRC IDs: SRC-NA-001..004, SRC-US-001..089 (gaps reserved), SRC-CA-001..018, SRC-MX-001..008, SRC-OSM-001..003; crosswalk to B4 S-* rows in §11.3.
4. Review round 2 integration (I2; log in planning/rounds/R2_integration_I2.md):
   - New SRC rows: SRC-US-090 (Lake County IL centerlines), SRC-US-091 (49 USC 21103), SRC-US-092 (77 FR 12408), SRC-US-093 (WSDOT 1:24K rail lines), SRC-CA-020 (TDIH weekly successor), SRC-CA-021 (TC 2025 annual-report origin dwell), SRC-CA-022 (TC Duty and Rest Period Rules), SRC-MX-011 (LFT railway chapter). Amended: SRC-MX-001 (schema, CRS, no segment ID), SRC-US-013/-014/-016, SRC-CA-006, SRC-CA-014, SRC-MX-010, SRC-US-021.
   - Item 2's "Whether R-1 Schedule 700 splits miles by ownership class" is now FACT (BNSF 2025 R-1, §12.7) and a known-answer fixture (PO-NET-16).
   - Item 1h (15.0% vs 15.13%): §13 now uses the non-null denominator 8,496 / 56,148 = 15.13% and treats it as a filing-response rate (GB-INF-2 rewritten; the round-1 card is kept as a labelled sensitivity).
   - New types: ReleaseSetManifest, SyntheticOrigin, OriginBinding, NetSelection, BorderKind, Side, MatchQuality, LinkedObject (Milepost, Bridge added), ExclusionReason, PrecisionAudit, LawRef, ExactSpeed, ScopedRuleReceiptRef, PtcEvidence, NonIdReason, AxisLevel; TrackClass and AuthSpeed restructured; Roadbed's own AsOf retired in favour of Gauge §6.3. EvidenceCutId, CivilInstant and TrackClassCode are pointed to §6.3, §6/§32 and §26, whose owners must register them.
   - New fixtures and rows: F-LIN-7; PO-NET-17 Canadian fixture extension; PO-INF-2 fixture extension. GATE-NET-BORDER in §12.14 is the authoritative text (§40 aligns).
   - LinkId minting moved to `frr.link.v2` birth keys (§12.6 A1); any other section quoting the v1 formula should cite §12.6.
5. Review round 3 integration (I2; log in planning/rounds/R3_integration_I2.md):
   - Round-history markers in the body are compressed to "r1/r2/r3" and one-line "was …" notes; the long history stays here and in the logs.
   - New types: SchemaContract, UnitInvariant, DriftKind, DriftVerdict, DriftCheck, DriftStat, CompletenessVerdict, Completeness, ReaderRunRef, LicenceEvidenceRef (§11.3); HandoffStatus, NetClass, `Interchange.ca_interchange` (§12.5); GrammarVersion, GrammarCard, CouplingSpec, TrafficFieldSampler, CapacityView, CapacityInputs, TrafficFieldSample, FunctionalReport, FunctionalOutcome (§13.8). `ClaimId` and `EvidenceCutId` are imported (§6.3, frr-core); `ProviderLaneId` is §28.7's.
   - Fix 9 (coordinator): PO-SRC-11 is proved at M0 at contract scope (BD-0029, WP-05 reference store, Waybill reference reader) and stays in GATE-SRC-FREEZE; BD-0073 re-proves it on the native shipped path at M1. Downstream readers enroll later (WP-08 at M0 exit, WP-29 at M1). "Current head", never "current receipt".
   - Fix 1 (coordinator): every PO-NET Verification cell names its milestone and proving bead. PO-NET-4 is split into an M0 exact-repartition part (for GATE-NET-REPLAY) and an M1 part (BD-0078). PO-NET-7, -12…-15 have M0 parts that need proving beads in BD-0042's closure (note for D10b).
   - Fix 8 (coordinator): §13.9 J now gives the siding intensity, its priors, the HC-4 likelihood, the one-observation-one-conditional rule and the loop owner (`frr-infer::joint`, traffic through the injected TrafficFieldSampler; no new Cargo edge). Topology families named (NarnInference fits, Generated evaluates). KILL-INF-3 is filed by WP-56's GATE-INF-H2H bead.
   - Notes for D10b/I6: BD-0031 needs BD-0010, BD-0026, BD-0029; BD-0068 joins the WP-08 reader enrollment receipts; BD-0073 depends on BD-0029; BD-0074 needs BD-0029; BD-0162 gains the scoped-outcome fixture; BD-0189 gains the 0.70 / 0.58 coverage cases and the underpowered ShareAlike case; BD-0219's acceptance evaluates the GATE-INF-SYN criteria; §40 rows for GATE-SRC-MIRROR, GATE-NET-PT, KILL-SRC-1 and KILL-INF-3 follow §11.14, §12.14 and §13.14.
   - Not verified (kept HYPOTHESIS): FRA Crossing Inventory Guide items cited for Form 71 report scope (PDF 403); BTS border-crossing definitions page and historical container table (403). The CTA straight-line radius reading is FACT [V-S] only (TLS failure on direct fetches).
6. Review round 4 integration (I2; log in planning/rounds/R4_integration_I2.md):
   - Review B: §11.3 sealed use and `max_uses: Option<u8>`; §11.4 promotion against head and roster, the commit-outcome matrix and the Form 71 combined-count witness (7 + 11 = 18, then 7 → 9); §12.6 A2 correspondence components with a reciprocal rekey, F-LIN-3 controls, PO-NET-3; §13.5 HC-1 jurisdiction cases (NOM-003 Tabla 13 Class 6 now [V]); §13.8–§13.9 one joint target with a finite traffic base support and the four-state known answer; rule 3's real-evidence path. Fresh-eyes #9: §13.7 step 2 combines model forms by D4 §21.4 ident step 3 (the authority).
   - Review D/F: §12.7 and SRC-CA-014 point to §26.4's dated Prairie branch; App. J intro, keys, J.7 legend and admission-check row; SRC-CA-013 publisher row; new SRC-CA-023 (Bank of Canada), SRC-MX-012 (Banxico FIX), SRC-NA-005 (Schotsman coupon traces, data rights OPEN-MAT-7).
   - Carry-over: `PartyId` newtype moves to `frr-core::key` (meaning stays here); `ExactSpeed` cited from D9 §32.2; `SmolStr`/`Uuid`/`Ratio` replaced by std types; held D10a text adopted for GATE-NET-LIN, GATE-NET-BUILD, GATE-NET-OSM (with OD-09), OD-04, OPEN-SRC-6, OPEN-NET-4, OPEN-NET-9; OPEN-SRC-1 aligned with OPEN-YARD-4 by period; OPEN-NET-16 made non-blocking for GATE-NET-RIGHTS; LRSF 2025 amendments dated to their 2026-01-13 effect.
   - I1/I3 hand-offs: §11.3 defines `VisibilityRelation`, `AvailabilityWitness` and `SeriesSegment`; §12.5 names what `NetSpanVersionRef`, `SpanSetVersionRef` and `LayerObjectVersionRef` address; the §21 support-algebra speed rule is a ratio of sums; PO-NET-6's M2 part and PO-NET-17's feed to PO-PLAN-1 are marked.
   - I4 hand-off (CO4-I4-4): §12.7 and SRC-CA-014 cite D7 §26.4's dated Prairie branches (`Expired` from 2025-03-20; Bill C-39 hypothetical only), and the operating-leg witness consumes D7 §26.10's rights-evidence row.
   - Not verified (kept HYPOTHESIS or [V-S]): FRA Crossing Inventory Guide 2025-01 readings (FRA PDF and an OMB-docket copy both 403 on 2026-11-28); the CTA straight-line radius reading, now HYPOTHESIS as in D7 §26.4 (was FACT [V-S]; the guidance page failed TLS again).
7. Review round 5 integration (I2; log in planning/rounds/R5_integration_I2.md):
   - Review B: §11.4 unit invariants on one population (BNSF 720 A–D vs 755 line 104 as a cross-schedule diagnostic) and the Form 71 movement population (Guide July 2016 read from the UNT web archive, now FACT); §11.4 step 6 and §12.6 A1 M0 exact NARN pin (`StructuralOnly` ceiling); §11.5 independent admission and per-mirror crosswalk, OPEN-SRC-1 and GATE-SRC-EP724-XWALK; §12.6 A7 identity versus proximity (BD-0077 potency, 30 accepted components); §13.8–§13.9 normalized grammar, `InfraMember` and `MeetPoint` feasible meets; §12.7 zone 4A control (CTA reading stays HYPOTHESIS); Part III index names `frr-plan-solve`.
   - Review F item 9: SRC-US-054 and the J.7 density row use §17.8's OETA semantics.
   - Fresh-eyes #2, #6, #8, #10: border crossing as its own facility keyed by `BorderCrossingId`, `Interchange` keyed by `InterchangeId`; NARN → R-1 mapping for PO-NET-16; WP-56 reference records, NAIP protocol, holdout partition, power and metrics (§13.11), new OPEN-INF-9; `Restriction` defined here (§15's kernel type is `UnitRestriction`).
   - Carry-over: GATE-NET-IDENT runner (BD-0237, filed by BD-0238; T-NET-4/5 inlined from B1); AN-002 and A-006 given "was" notes; `LicenceLane`/`Taint` placement pointer; 3DEP grade producer; type lint 104 → 0 non-opaque undefined names; CO5-I1-2 validity-membership rule in the operating-leg witness.
   - New IDs: SRC-US-094 (BNSF 2025 R-1 publisher copy), OPEN-INF-9. Not verified: CTA guidance (TLS and timeout again), NuRail meet-spacing figure (cited from the review), per-image NAIP dates, ROSA P 53568 contents, equality of FRA owner codes with NARN marks, SOO/KCSR filing split.
8. Review round 6 integration (I2, defects-only steady-state check; log in planning/rounds/R6_integration_I2.md):
   - Review B: item 5, `SnapshotId` binds every acquisition field and PO-SRC-4's two-retrieval fixture (§11.4 step 3); item 2, `ValidSpan` carries Gauge's `ValidWindow` with a basis per endpoint, the per-endpoint lint, A3 and the end-endpoint fixtures (the local CivilDate `Bound` is retired); item 4, `LocalServiceOnly { industries }`, `Restriction::EndpointRelation` and `EndpointBasis`, with the rights-query endpoint binding and the destination-substitution fixture; item 7, GATE-NET-PARTY decided by per-state crossing-to-span mark agreement, with A4 step 5 and PO-NET-15 naming the held-out mergers as potency (ID-38 wording kept); item 8, GATE-NET-OSM's on-fail is the synthetic Open fallback and KILL-NET-3 is judged separately; item 3, §13.11 paired superiority tests at the allocated level beside the 10% hurdle (size and power, aggregation, rule, PO-INF-11, GATE-INF-H2H).
   - Review F item 8 (D3 part): Schedule 720 column (d) is a per-category average at respondent-year support (App. J speed row, §13.3 speed row; checked on the BNSF 2025 R-1 text).
   - I1 hand-off CO6-I1-6: PO-SRC-10's dated control (§11.4 step 6 fixture, §11.9 step 5, PO-SRC-10 row) and the `VisibilityBasis` comment on D2 §6.3's optional actor cursor.
   - Carry-over: CO5-I6-2 (a), BD-0316 cited in §13.11's holdout partition. Own check: six PO-NET rows that still said "no bead yet" now cite BD-0041 / BD-0078 (§45). ID-40: all "reconcil*" uses are compliant. No new PO, GATE, KILL or OPEN IDs; new type names `EndpointBasis` only.
9. Round 7, external deep review (I2; log in planning/rounds/R7_integration_I2.md):
   - EX-01: publisher versions, candidates and bridges (§11.3 `PublisherVersion`, `PublisherRelease`, `SourceVersionCandidate`, `VersionBridge`, `ZoneCrosswalk`, `Allocation`, `PriceBasis`; §11.4 paragraph with the FAF FACT; coverage-table rows; §11.8; PO-SRC-13; App. J SRC-US-066 and J.9). FAF 6 released 2026-07-31 and FAF5.7.1 on 2025-08-15, read from archive captures of bts.gov (403 live) and the ORNL and FHWA hosts. ID-4 and the PLAN_SPINE FAF line went to the operator (CO7-I2-1), who amended both in r7 with that wording and "FAF 6"; §11.4, the §11.8 Tariff cell, SRC-US-066 and J.9 now cite the amended ID-4 (late hand-off; CO7-I4-2 also applied).
   - E12: semantic monitor modes (`SemanticMonitorMode`, `SemanticNull`, `AlarmScope`, `SemanticReview`); the quantile-δ₀ counterexample; the α_k restart thresholds; PO-SRC-9, GATE-SRC-DRIFT and KILL-SRC-2 amended.
   - OP-01: `RailProfile` and `StructureInterval` (§12.7) with the USGS DEM FACT; §13.3 grade row; B step 1; App. J elevation rows; PO-INF-13; OPEN-INF-10. OP-02: factored `ControlState` (§13.8) with the CROR 303(a)/(b), 505 and 507 FACT; HC-2 over dimensions; factored priors; PO-INF-14. OP-16: `FollowingAuthority` and `TrafficPattern` in `CapacityInputs`; the conditional 120-mi example and fleet-cycle known answers; HC-4 row, A-INF-1, PO-INF-15, OPEN-INF-11. OP-03 screening-index note. E01 consumer note in §13.7. EX-02 schema/adapter rule (§11.4) and the §13.10 family split. §9 item 5: SRC-US-024. CO6-I6-6 (c): NAIP coverage row.
   - Hand-offs received: CO7-I1-1…3 (region-semantics consumer in §13.7; FAF facts verified; names confirmed) and CO7-I3-2 (`StructureIntervalRef` key with the D6 `AssetId`; the §13.8 `ClearanceProfile` envelope form with `EnvelopeSide`, `EnvelopeBasis`, `CurveGeometry`, `ClearanceStatus` and `ClearanceProfileRef`, its curve-throw and cant comparison rule and fixture).
   - New IDs: PO-SRC-13, PO-INF-13…15, OPEN-INF-10…11; RC-220 (cross-vintage comparison without an admitted bridge) and RC-221 (grade requested on an unsupported rail-profile interval), handed to I5 (§31.7) and I6 (App. B.6).
-->


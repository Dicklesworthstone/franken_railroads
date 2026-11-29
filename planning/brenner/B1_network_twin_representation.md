# B1 — Q-001: The network twin representation (Brenner pass)

- Session: RS-20261127-franken-railroads · Pass B1 · Mode `fresh-question`, tier T4 · Written 2026-11-27.
- Inputs read: `planning/brenner/BRIEF.md`; `MOR_CASE.md` (E001–E102, U01–U07); `planning/research/R1, R1b, R4, R5`; `deep-research-results-chatgpt.md` (DR) lines 52–54, 138–142, 365–420; mining plan §6–8, §13, §25 (`~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`); mining `planning/brenner/B1_subsurface_representation.md`.
- Labels: **FACT** (cited: E###, file:line, URL, or a measurement made in this pass with its scratch path), **DESIGN**, **HYPOTHESIS**, **TARGET**, **OPEN**. `[U]` = prior knowledge, not re-verified today. Values in examples, type comments and cards are **illustrative** unless labelled FACT.
- Nothing was built. One file was written (this one). Scratch downloads and scripts are under `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/B1/` (`narn_meta/`, `ids/`, `ia/`, `dd/`, `scripts/`).

**Live checks made in this pass (all 2026-11-27, generic client, no project details sent):**

| # | URL | What was verified |
|---|---|---|
| W1 | `services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0` (`?f=json` and `/query` statistics) | Field list (34 fields, no date/version/status-date field); counts by COUNTRY×NET; FRAARCID blocks; arc-length percentiles; licence text |
| W2 | `https://doi.org/10.21949/1528950` (resolves to the NARN Lines data-dictionary .xlsx) and `https://doi.org/10.21949/1529070` (Nodes) | NET code meanings, RROWNER/TRKRGHTS definitions, node BNDRY codes |
| W3 | `.../NARN_Lines_012921/FeatureServer/0` (an older NARN copy in the same ArcGIS organization) | FRAARCID persistence and lineage 2021→2026; fields dropped since (DBLSTK, IM_RT_TYPE, DIRECTION) |
| W4 | `.../NTAD_North_American_Rail_Network_Nodes`, `NTAD_Rail_Mileposts`, `NTAD_Rail_Yards`, `NTAD_Railroad_Grade_Crossings`, `NTAD_Railroad_Bridges` (FeatureServer/0) | Field lists; Iowa (IA) sample pulls: 4,797 arcs with geometry, 3,843 nodes, 3,690 mileposts, 7,364 crossings |
| W5 | `www.arcgis.com/sharing/rest/content/items/e143f436d4774402aa8cca1e663b1d24?f=json` | NARN licence and credit text |
| W6 | `taginfo.geofabrik.de/north-america:{us,canada,mexico}/api/4/tag/combinations?key=railway&value=rail&filter=ways` | What fraction of OSM rail ways carry speed, class, control-method tags |
| W7 | `taginfo.geofabrik.de/north-america:us/api/4/search/by_value?query={ETT,timetable,track chart}` | Whether OSM rail tags cite employee timetables or track charts as sources |
| W8 | `https://osmfoundation.org/wiki/Licence/Community_Guidelines/Horizontal_Map_Layers_-_Guideline` | ODbL feature-type rule; comparison-based additions trigger share-alike |
| W9 | `https://wiki3.railml.org/wiki/IS:netElement` | railML 3 / RailTopoModel multi-level aggregation constraints |

---

## 0. Verdict in one screen

| Family | Hypothesis | Verdict | Role in the design |
|---|---|---|---|
| Authority & granularity | H-001 NARN centerline arc table is the twin | **Refuted as authority** | Survives as a *NARN-parity projection* (bit-exact replay of any NARN release) and as the source of the Open-lane carrier |
| | H-002 Track/turnout micro graph (OSM-built) is the twin | **Refuted as authority** | Survives as the *micro projection* in the ShareAlike lane, plus a synthetic micro projection in the Open lane |
| | H-003 Claim ledger over a junction-anchored link carrier; macro/meso/micro graphs are regenerated projections (third alternative) | **Confirmed-provisional** | Core design ("Roadbed", provisional codename) |
| | H-004 Source mirror + recipes only | **Merged into H-003** | The evidence layer L0 |
| Hidden attributes | H-005 Store as missing (null) | **Refuted** | Survives only as a render rule: show a knowledge state, not a number |
| | H-006 Store inferred values with uncertainty everywhere | **Refuted as universal; survives for class II** | Posterior summaries only where a measured contraction exists |
| | H-007 Identifiability-classed latents with constraint sets; values exist only in realizations (third alternative) | **Confirmed-provisional** | Core of attribute semantics; class III attributes become gym scenario axes, never estimates |
| Identity | H-011 Native source keys (FRAARCID, OSM id, CrossingID) are the twin's keys | **Refuted as authority key; survives as footprints** | FRAARCID measured 98.3% persistent, but 70% of degree-2 splits are meaningless and sub-arc sources have no FRAARCID |
| | H-012 Twin-minted IDs on junction-anchored links + source footprints + explicit lineage events | **Confirmed-provisional** | Identity scheme |
| | H-013 Content-addressed entity IDs (hash of geometry) | **Refuted** | Content addressing is kept for versions, receipts and projections only |
| Licence | H-008 Per-row/column licence tags in one store | **Refuted** | — |
| | H-009 Physically separate lane stores, one-way references, taint by read-set | **Confirmed-provisional** | Licence firewall with a mechanical proof obligation (PO-NET-1) |
| | H-010 Make everything ODbL (third alternative: "segregation is the wrong goal") | **Refuted** | Kills on partner data (ODbL 4.6 offer duty) and on publishable gym benchmarks |

**Five findings from today's measurements that change the plan (FACT, §5):**
1. NARN is already **mixed-resolution**, not a pure centerline network. It carries passing sidings over 4,000 ft (`NET=S`, 8,692 US arcs), individual yard tracks (`NET=Y`, 39,941 US and 39,085 Canadian arcs) and industrial leads. Main lines, however, collapse multiple tracks into one arc with `TRACKS=n`. E080's "cannot support sidings… as objects" is partly wrong.
2. **FRAARCID is a stable key.** Of 97,769 US main and industrial-lead arcs in the old copy, 96,070 (98.3%) keep their ID in the 2026 release with the same node pair (99.98%). But owners (8.0%) and trackage rights (8.3%) change in place, with no dates. Status changes keep the ID: 1,212 arcs moved to out-of-service, removed, abandoned or trail. Splits mint new IDs: 174 of the 487 vanished arcs were replaced by 2–5 new arcs.
3. **70% of degree-2 nodes in Iowa carry no information.** No attribute or boundary differs across them. An "arc" is a digitizing unit, not a physical one.
4. **Party identity churns across sources.** Iowa Form 71 crossing railroad codes match the snapped NARN arc's holders 59.6% of the time. A 9-row corporate-succession alias table raises this to 89.5% (DME→CPKC, CC→CN, …).
5. **OSM's US operating tags are partly sourced from employee timetables and track charts.** The tags in question are `maxspeed` on 37% of ways, `railway:track_class` on 26% and `railway:ctc` on 16%. `source:maxspeed=Amtrak ETT 2010-01-18` alone appears on 2,752 objects, and further ETT citations come from CSX, NS, Conrail, CPKC and SEPTA. That puts these tags inside E093's exclusion zone. They are quarantined (LIC-9).

---

## 1. Question of record (Q-001)

**Question.** What is the authoritative representation of the US/CA/MX freight network in franken_railroads? It must fix:
- the unit of identity, and how identity survives source re-issues;
- the resolution(s), and how they relate;
- the time model;
- linear and coordinate referencing;
- how attributes that no admissible source provides are represented;
- how licence-heterogeneous inputs are kept separable.

It must do so such that:
1. the first milestone (M1) can be built from public sources alone (NARN, Form 71, mileposts, bridges, ATTRAPI, NRWN);
2. every later layer (rights, service, traffic, commercial, gym) attaches to identities that stay stable across releases;
3. no published artifact is contaminated by ODbL, excluded (E093) or partner-private inputs.

**Why it is pivotal.** MOR §0 Changeability puts "identifier and schema freezes" and "data-licence segregation" among the expensive-to-reverse choices. This pass fixes both. It also fixes:
- what the simulation kernel and gym consume (U02);
- whether the M1 deliverables in E068 (corridor intelligence, industrial prospecting) can be made public without share-alike;
- the shape of every later join (Form 55, EP 724 and Waybill calibration under U01 all need spans with operators, which needs the rights layer).

**Falsifier (the question is mis-posed if…).** No M1–M3 deliverable needs any of:
- (a) joins across source releases;
- (b) attributes at sub-arc position (crossings, mileposts, speed points, siding ends);
- (c) a published output that must stay free of share-alike.

Then a throwaway GIS join suffices, and "twin representation" is premature. The question is also mis-posed if a design partner's track-chart database (U05) will replace all public geometry before M2. Then the representation should be designed around that partner schema.
- Check: E068 puts public-data corridor and prospecting products first. Both need (b), because shippers and crossings are points on lines. Publishing them needs (c). Any monitoring of NARN over time needs (a).
- HYPOTHESIS: the falsifier does not fire. Cheapest confirmation: the plan's milestone section (assembled after B1–B6) lists its M1 artifacts and their joins.

**Scope.**
- Physical layer (track, structures, nodes, facilities) and rights layer (parties, roles, rights, concessions) for US/CA/MX freight.
- The references through which the service, traffic and commercial layers attach to the network.
- Identity and versioning, time, linear referencing, coordinate reference systems, attribute epistemics, licence lanes, the conflation pipeline and scale.

**Out of scope.**
- Simulation kernel algorithms and calibration methods for traffic (U01, other passes).
- The agent authority envelope (U03).
- The choice of storage engine beyond stated requirements (the plan's substrate section; no B pass owns it).
- Train dynamics and materials (only the reference interface is given).
- Anything resting on E093 sources.

---

## 2. Hypothesis slate

Four families. ⊘ level-split is applied at the end.

### F1 — Authority and granularity

**H-001 — The NARN centerline arc table is the twin ("NARN-plus").**
- *Claim:* the authority is the NARN arc graph keyed by FRAARCID. Other sources join as columns onto arcs. Track-level detail is out of scope.
- *Mechanism:* NARN is the only continental, public-domain, routable network (E080). Columns are cheap.
- *Falsifier:* any of:
  - (i) required sub-arc positions cannot be represented without inventing a span model;
  - (ii) arcs are not physical units, so columns misattribute;
  - (iii) attribute history cannot be expressed in columns;
  - (iv) Mexico or Canada coverage forces non-NARN carriers.
- *Expected evidence if true:* arcs align with physical runs; attribute values are constant along arcs; few non-NARN features need positions.
- *Category:* representation/authority. *Origin:* obvious answer A. *Prior:* 0.25.

**H-002 — A track/turnout-level micro graph is the twin.**
- *Claim:* the authority is a microscopic graph (every track, every turnout, signals) built from OSM plus NARN, at continental scale, in a railML 3-like schema.
- *Mechanism:* operating questions (meet-pass, yard work, dispatch) live at turnout level. OSM has 198,508 US switches (E083).
- *Falsifier:* any of:
  - (i) the whole twin would inherit ODbL;
  - (ii) Canada (26,612 switches) and Mexico (2,075) are too sparse for a uniform authority;
  - (iii) turnout topology is an assertion, not knowledge (no admissible verification);
  - (iv) OSM's operating attributes are inadmissible.
- *Expected evidence if true:* OSM coverage is uniform; licence is manageable; operating tags are clean.
- *Category:* representation/authority. *Origin:* obvious answer B. *Prior:* 0.10.

**H-003 — Claim ledger over a junction-anchored carrier; every graph is a projection (third alternative).**
- *Claim:* neither the arc table nor the track graph is the authority. The authority has three parts:
  - (a) an immutable mirror of source releases;
  - (b) a twin-owned **carrier**: anchors at physical topology (junctions, turnouts, ends, borders) and **links** between them, each with a link-local measure *s*;
  - (c) an append-only bitemporal ledger of **claims** attached to typed **spans** on the carrier, each claim carrying licence lane, evidence class, colour and knowledge state.

  The macro corridor graph, the meso NARN-resolution graph and the micro turnout graph are regenerated projections, each with a receipt.
- *Mechanism:* this is the analogue of the mining Subsurface Belief Ledger (mining plan §13.2, lines 1686–1700: L0 evidence → spec → L4 projections "regenerable… cached… No [authority]"). The carrier absorbs digitizing splits. Spans absorb sub-arc data. Lanes absorb licence.
- *Falsifier:* any of:
  - (i) the carrier is not more stable than arcs (link split rate ≥ arc re-ID rate);
  - (ii) projection regeneration for North America exceeds 10 min on one 36-core host;
  - (iii) M1 delivery costs more than 2× a flat table with no compensating need (KILL-NET-1).
- *Expected evidence if true:* most arc splits sit at information-free degree-2 nodes; point sources snap to spans with small ambiguity; projections are cheap.
- *Category:* representation/authority. *Origin:* third_alternative. *Prior:* 0.45.

**H-004 — Source mirror + recipes only (event sourcing, no twin-owned carrier).**
- *Claim:* store releases; every twin object is a pure function of the latest releases.
- *Falsifier:* identity that must persist across releases, and human-attested conflation decisions, are state over the *history* of releases, not a function of the latest one.
- *Category:* storage/authority. *Origin:* analogue (mining B1 H-d). *Prior:* 0.20.

### F2 — Attributes no free source provides

**H-005 — Missing means null.**
- *Claim:* unknown attributes are stored as null until observed.
- *Falsifier:* consumers (simulator, gym, agents) must act on a value, so nulls get silently defaulted downstream. Null also conflates unknown, not-observable, not-applicable and zero.
- *Category:* attribute semantics. *Origin:* obvious A. *Prior:* 0.15.

**H-006 — Inferred values with uncertainty everywhere.**
- *Claim:* every hidden attribute (siding length, signal layout, track class, speed, density) is stored as a posterior estimate with an interval.
- *Falsifier:* for some attribute families no admissible observation constrains the value, so the "posterior" equals the prior. The contraction ratio κ = σ_post/σ_prior stays above 0.8. Presenting such a value as an inference overclaims (loss #1).
- *Category:* attribute semantics. *Origin:* obvious B. *Prior:* 0.40.

**H-007 — Identifiability-classed latents (third alternative).**
- *Claim:* each (span, attribute) holds one of the following, never a fabricated value:
  - **Observed** claims;
  - **Constrained** bounds (implied by a code, a rule or an aggregate);
  - a **Latent** reference to a prior spec plus constraints, with an identifiability class: I direct; II posterior-contracting with measured κ; III non-identifiable.

  Values for latents exist only inside *realizations*: keyed, regenerable, marked synthetic. Class III attributes are gym scenario axes (domain randomization), never "estimates of the real railroad".
- *Mechanism:* the mining "regenerate, don't store" and CRN machinery (§13.5, lines 1779–1832), plus a new identifiability split that mining did not need, because drilling makes grades identifiable.
- *Falsifier:* one of two outcomes. Either every family turns out class I/II on public holdouts (then H-006 suffices), or class II posteriors fail coverage on holdouts (80% intervals cover < 70%).
- *Category:* attribute semantics. *Origin:* third_alternative. *Prior:* 0.45.

### F3 — Identity across source releases

**H-011 — Native source keys are the twin's keys.** *Falsifier:* sub-arc and non-NARN features have no FRAARCID; OSM ids churn on way splits [U]; arc splits re-ID. *Origin:* obvious A. *Prior:* 0.35.

**H-012 — Twin-minted IDs on junction-anchored links, with source footprints and explicit lineage events (split, merge, realign, reclassify, retire, revive).** *Falsifier:* the lineage step cannot resolve at least 99.5% of prior links automatically per release, or link splits from new turnouts outnumber arc re-IDs. *Origin:* designed alternative. *Prior:* 0.50.

**H-013 — Content-addressed entity IDs (ID = hash of canonical geometry) (third alternative: "no minted IDs at all").** *Falsifier:* any vertex edit re-IDs the entity. *Origin:* third_alternative. *Prior:* 0.10.

### F4 — Licence segregation

**H-008 — Licence tags per row or column in one store.** *Falsifier:* share-alike propagates through selection and comparison, not only through copied values (OSMF guideline, W8), and a single store gives every recipe read access to everything. *Origin:* obvious. *Prior:* 0.30.

**H-009 — Separate lane stores with one-way references and taint by read-set.** *Falsifier:* the Open-lane rebuild is not byte-identical when ODbL stores are absent (PO-NET-1). *Origin:* designed alternative. *Prior:* 0.55.

**H-010 — Everything ODbL (third alternative: segregation is the wrong goal).** *Falsifier:* partner-private data must never be offered under ODbL. Public gym benchmarks must not carry share-alike. *Origin:* third_alternative. *Prior:* 0.05.

### ⊘ Level-split

- **H-001 and H-002 answer "at what resolution is geometry held"; H-003 answers "what is authoritative".** They are not rivals once split. H-001 becomes the meso and NARN-parity projection; H-002 becomes the micro projection. The rivalry that remains is *H-001 or H-002 as authority versus H-003*. That is what §9 adjudicates.
- **H-005, H-006 and H-007 operate at different levels.** H-005 is right as a *render* rule (show the state, not a number) and wrong as storage. H-006 is right for class II families and wrong for class III. H-007 is the storage semantics that contains both.
- **H-011 and H-012 split as "source key" versus "authority key".** FRAARCID survives as the footprint key (FACT, EV-004).
- **H-008 and H-009 split as "label" versus "boundary".** Labels are kept, as obligation sets on claims. The boundary is what makes them true.

---

## 3. Opportunity matrix

Score = (Mind × Falsify × Option)/(Cost × Ambig × Infra), each 1–5. Advance if ≥ 2.0. Tests are defined in §5.

| Item | Mind | Falsify | Option | Cost | Ambig | Infra | Score | Advance? |
|---|---|---|---|---|---|---|---|---|
| H-001 arc table as authority | 3 | 5 | 2 | 1 | 1 | 1 | 30.0 | ✔ (tested in-pass: EV-004/006/008) |
| H-002 micro graph as authority | 3 | 4 | 3 | 2 | 2 | 2 | 4.5 | ✔ (refuted on licence and coverage) |
| H-003 ledger + carrier + projections | 5 | 3 | 5 | 3 | 2 | 2 | 6.3 | ✔ |
| H-004 mirror only | 2 | 3 | 2 | 1 | 2 | 1 | 6.0 | ✔ (merged) |
| H-005 null | 2 | 4 | 1 | 1 | 1 | 1 | 8.0 | ✔ (refuted by argument and EV-020) |
| H-006 inferred everywhere | 4 | 4 | 3 | 2 | 3 | 2 | 4.0 | ✔ |
| H-007 identifiability classes | 5 | 4 | 5 | 3 | 2 | 2 | 8.3 | ✔ |
| H-011 native keys | 3 | 5 | 3 | 1 | 1 | 1 | 45.0 | ✔ (tested in-pass) |
| H-012 minted + lineage | 4 | 4 | 4 | 2 | 2 | 2 | 8.0 | ✔ |
| H-013 content-addressed IDs | 1 | 4 | 1 | 1 | 1 | 1 | 4.0 | ✔ (refuted by argument) |
| H-008 tags in one store | 3 | 4 | 2 | 1 | 2 | 1 | 12.0 | ✔ (refuted by W8) |
| H-009 separate lanes | 5 | 5 | 5 | 2 | 1 | 2 | 31.3 | ✔ |
| H-010 all ODbL | 1 | 3 | 1 | 1 | 2 | 1 | 1.5 | ✘ (refuted by argument; no test) |
| T-001 release-lineage harvest | 4 | 5 | 4 | 2 | 1 | 1 | 40.0 | ✔ |
| T-002 multi-state point conflation | 3 | 4 | 3 | 2 | 2 | 1 | 9.0 | ✔ |
| T-003 licence firewall metamorphic + mutation | 4 | 5 | 5 | 2 | 1 | 2 | 25.0 | ✔ |
| T-004 siding identifiability on PD holdouts | 4 | 4 | 4 | 3 | 2 | 2 | 5.3 | ✔ |
| T-005 signal-layout non-identifiability census | 3 | 3 | 3 | 1 | 2 | 1 | 13.5 | ✔ |
| T-006 resolution adequacy (macro/meso/micro capacity) | 5 | 3 | 4 | 4 | 3 | 4 | 1.25 | ✘ defer until the sim kernel exists |
| T-007 LRS calibration | 3 | 4 | 3 | 2 | 2 | 1 | 9.0 | ✔ |
| T-008 party/succession table | 3 | 5 | 4 | 2 | 1 | 1 | 30.0 | ✔ |
| T-009 continental scale build | 2 | 4 | 2 | 2 | 1 | 2 | 4.0 | ✔ |
| T-010 OSM operating-tag provenance census | 4 | 4 | 3 | 1 | 2 | 1 | 24.0 | ✔ |
| T-011 ATTRAPI ↔ NARN Mexico conflation | 3 | 3 | 4 | 3 | 3 | 2 | 2.0 | ✔ (borderline) |

---

## 4. Evidence pack (refuter-first)

Each item gives its anchor and an excerpt or measurement, then `supports` and `refutes`. Measurements are FACT for the stated sample only. Generalization beyond the sample is HYPOTHESIS.

**EV-001 · NARN NET codes (W2, data dictionary .xlsx).**
- Verbatim: "S | Passing sidings over 4000 feet long"; "Y | Yard Tracks"; "O | Other track (minor industrial leads)"; "I | Major Industrial Lead"; "X | Out of service line"; "A | Abandoned rail line"; "R | Abandoned line that has been physically removed"; "T | Trail on former rail right-of-way"; "TRACKS | Number of main line tracks | 0 | 13".
- Live counts (W1, FACT):

  | Country | S arcs | S mi | Y arcs | Y mi |
  |---|---|---|---|---|
  | US | 8,692 | 7,238 | 39,941 | 10,524 |
  | CA | 1,499 | 1,207 | 39,085 | 7,285 |
  | MX | 2 | 0.5 | 2 | 2.4 |

- Median arc length: M 0.68 mi, Y 0.10 mi, O 0.17 mi.
- `supports:` H-003 (NARN is mixed-resolution, so neither "centerline" nor "track graph" describes it). `refutes:` H-001 (its premise is a uniform centerline graph); E080's "cannot support sidings… as objects" (partially refuted: sidings over 4,000 ft are objects).

**EV-002 · RROWNER roles are conflated (W1 layer description; W2).**
- Verbatim: "The RROWNER1–3 fields identify the parties responsible for operation, maintenance, and/or ownership… The same entity may fulfill one or more of these roles on the same line."
- TRKRGHTS*n*: "Reporting marks of any additional railroads having trackage rights." No right type, date or instrument is given.
- `supports:` H-003 (rights must be first-class relations with role uncertainty). `refutes:` H-001 (columns cannot say which role a mark holds).

**EV-003 · FRAARCID blocks and density (W1).**
- Per-country ID blocks:

  | Country | FRAARCID range | Arcs | Range filled |
  |---|---|---|---|
  | US | 300000–537398 | 235,703 | 99.3% |
  | CA | 700000–764574 | 64,539 | 99.9% |
  | MX | 900000–902553 | 2,532 | 99.1% |

- Total 302,774; no duplicate IDs.
- `supports:` H-011 as source key (blocked, near-dense, not reused; see EV-004). Neutral for H-012.

**EV-004 · FRAARCID persistence across releases (W3; `ids/compare_ids.py`).**
- Comparison: the old copy (service name `NARN_Lines_012921`, data-edit stamp 2023-02-23, so vintage is uncertain) against the 2026-10-20 service, US NET ∈ {M, I}: 97,769 vs 97,322 arcs.
- 96,070 IDs are common (98.3% of old). Of those:
  - 99.98% have the same node pair;
  - 100% have length within 1% (p99 difference 0);
  - in-place attribute change rates: RROWNER1 8.00%, TRKRGHTS1 8.29%, SUBDIV 15.0%, NET 0.02%, TRACKS 3 arcs.
- Node IDs: 92,139 of 93,623 old nodes persist (98.4%).
- `supports:` H-011 (as footprint), H-012, H-003 (valid time must be reconstructed by diffing, since changes carry no date). `refutes:` the seed premise that NARN IDs churn like OSM. They mostly do not.

**EV-005 · Lineage of arcs leaving the main/industrial subset (`ids/lineage.py`).**
- 1,699 old IDs are absent from the 2026 M/I subset. Of these, 1,212 still exist in 2026 under another NET with identical endpoints (< 5 m): X 1,003, R 96, A 73, T 32, Y 5, O 3.
- 487 are truly gone (1,397 mi):
  - 174 are ≥ 90% covered (within 20 m) by new arcs. Successor counts: 1 → 7 arcs; 2 → 85; 3 → 52; 4 → 22; ≥5 → 8.
  - 14 are 30–90% covered.
  - 299 are < 30% covered: deleted, or replaced by arcs outside the fetched subset (ambiguous).
- Of 1,252 new IDs, 546 lie above the old maximum.
- `supports:` H-012 (splits mint children; lifecycle is in-place status). `refutes:` H-013 (geometry identity is not the problem; splits are). H-011 as authority key is weakened (splits re-ID).

**EV-006 · Why NARN splits arcs (Iowa, all NET; `ia/split_analysis.py`).**
- 4,797 arcs; node degree histogram {1: 821, 2: 767, 3: 2,014, 4: 182, 5–8: 84}.
- At degree-2 nodes, 537 of 767 (70.0%) show no difference in any of: NET, owners, rights, SUBDIV, BRANCH, DIVISION, YARDNAME, TRACKS, PASSNGR, STRACNET, or the node BNDRY code.
- Split reasons among the rest (multi-count): county boundary 175, TRACKS 28, SUBDIV 25, NET 24, branch 17, division 17, owner 16, yard 9, rights 7, STRACNET 2, state boundary 1.
- Nationally, BNDRY codes: county 5,729, state 663, international 32 of 250,204 nodes (W4).
- `supports:` H-003 and H-012 (junction anchors absorb information-free splits). `refutes:` H-001 (the arc is not a physical unit).

**EV-007 · Siding objects in NARN (Iowa).**
- 145 `NET=S` arcs (119.4 mi) form 94 connected chains.
- Chain length in ft: p10 2,544; p50 6,418; p90 10,555; max 33,584.
- 21 of 94 chains are < 4,000 ft, despite the dictionary definition.
- `supports:` H-007 class II for siding presence and length (observed geometry, but ambiguous at the ends). `refutes:` "siding lengths are entirely missing" (E092 is too strong), and naive reading of NET=S as "≥ 4,000 ft, complete".

**EV-008 · Form 71 crossings onto NARN (Iowa; `ia/snap_xings.py`).**
- 7,364 crossings (6,542 at grade); 7,300 snapped.
- Distance to nearest arc: p50 1.5 m, p75 3.2 m, p90 6.2 m, p95 15.1 m, p99 241 m. Within 30 m: 97.4%.
- Second candidate with a disjoint holder within 2d + 10 m: 0.4%.
- Main-track count agreement (Form 71 `NumberOfMainTracks` vs NARN `TRACKS`, M arcs, d < 30 m): 5,635/6,187 = 91.1%.
- `MaximumTimetableSpeed` populated on 99.7%. Sentinel values 0 (210 rows) and 1 (132 rows) occur.
- `LatLongSource` = "Actual" for 6,945 rows.
- `supports:` H-003 (points snap to spans with low ambiguity); measurable gates. `refutes:` H-005 (speed is observed at points; not "missing").

**EV-009 · Party identity churn (Iowa).**
- Raw consistency of the crossing `RailroadCode` with the snapped arc's holders (RROWNER1–3, TRKRGHTS1–3): 59.6%.
- Top mismatches: (DME, CPKC) 1,282; (CC, CN) 901; (IANR, CN) 378; (CEDR, CN) 171.
- A 9-row alias table (DME, ICE, SOO, CP → CPKC; CC, IC, WC → CN; CNW → UP; BN → BNSF) raises consistency to 89.5%.
- `supports:` H-012 extended to parties (marks are time-valid claims, not identities). `refutes:` H-011 for parties (reporting marks as keys).

**EV-010 · Mileposts as a linear reference (Iowa).**
- NTAD Rail Mileposts has fields `SUBDIV, MILEPOST, STCYFIPS, STATEAB, LAT, LON`: no railroad, no prefix, integer MILEPOST.
- Exact SUBDIV-name match to NARN subdivisions: 2,909/3,690 = 78.8%. "YORK" (538 posts) is unmatched.
- NARN subdivision names collide across railroads ("CEDAR RAPIDS (CN)", "CEDAR RAPIDS (IANR)").
- Of arcs with ≥ 3 snapped crossings, 729 have crossing mileposts monotone along the arc and 96 do not (88.4% monotone).
- `supports:` H-003 (the LRS is a calibrated claim, not a key); D-LRS design. `refutes:` "milepost + subdivision is a ready key".

**EV-011 · OSM operating tags exist at scale (W6; FACT for 2026-11-26 extracts).** Fraction of `railway=rail` ways carrying each tag:

| Tag | US | Canada | Mexico |
|---|---|---|---|
| `maxspeed` | 37.1% (150,262 ways) | 28.7% | 2.6% |
| `maxspeed:freight` | 13.7% | — | — |
| `railway:track_class` | 26.0% | — | — |
| `railway:ptc` | 32.9% | — | — |
| `railway:ctc` | 16.2% | — | — |
| `railway:atc` | 14.8% | — | — |
| `railway:track_ref` | 18.9% | — | — |
| `operator` | 56.2% | 63.7% | 63.3% |

- `supports:` H-002 (OSM is richer than E092 implies). `refutes:` E092's "no free source" for speed and class, in part. But see EV-012.

**EV-012 · OSM tags cite employee timetables and track charts (W7).**
- Verbatim tag values with counts:
  - `source:maxspeed = Amtrak ETT 2010-01-18` (2,752);
  - `source:maxspeed = SEPTA ETT 2000-01-17` (239);
  - `source:maxspeed = CSX ETT 2005-01-01` (165);
  - `source:maxspeed = Conrail ETT 2013-10-17` (122);
  - `source:maxspeed = NS ETT 2008-08-04` (68);
  - `source:railway:track_class = CPKC Newport Sub ETT` (16);
  - `source = CRML Track Chart` (2);
  - `source = Local Knowladge/Bing;Employee Timetable` (1).
- Only 12.6% of US rail ways carry any `source` tag (W6), so the provenance of most speed and class tags is unknown.
- `refutes:` H-002 (operating attributes cannot be admitted wholesale); H-006 where it would fit OSM speeds. `supports:` H-007 with LIC-9 quarantine. Anchors E093 ("leaked timetables and track charts").

**EV-013 · ODbL feature-type and comparison rules (W8, OSMF guideline "Endorsed by the OSMF board 2014-06-06").**
- Verbatim: "if all data for that Feature Type is from non-OpenStreetMap sources, then the ODbl share-alike conditions do not apply". Also: "If you use OpenStreetMap data along with non-OpenStreetMap data for a given Feature Type… the share-alike condition would apply regardless of whether some data for that Feature Type is in a different layer".
- The examples that require sharing include: "You add restaurants in one area from non-OpenStreetMap data based on comparison with OpenStreetMap data", and a layer "defined as 'all cemeteries not found in the OpenStreetMap data layers'".
- `supports:` H-009 (taint by read-set, so comparison counts). `refutes:` H-008 (value-lineage tags miss comparison influence).

**EV-014 · NARN licence and its territorial wording (W5).**
- Verbatim: "a work of the United States government as defined in 17 U.S.C. § 101 and as such are not protected by any U.S. copyrights. This work is available for unrestricted public use." Credits: "Acknowledgment of the Federal Railroad Administration (FRA) and the Bureau of Transportation Statistics (BTS) [distributor]."
- The record does not say where the Canadian and Mexican parts came from (AN-006).
- `supports:` H-009 (the Open lane is real). Neutral otherwise.

**EV-015 · Public clearance data existed and was dropped (W3).**
- The old copy carries `IM_RT_TYPE` ("DS" on 32,663 arcs / 59,741 mi; "INT" on 5,310 arcs).
- It also carries `DBLSTK` with carrier route classes ("UP-DS" 19,626 mi; "BN-DS" 17,766 mi; "CSXT-3" 9,053 mi; "NS-DS" 8,650 mi; …), plus `DIRECTION` and `CARDDIRECT`.
- None of these fields are in the 2026 schema.
- `supports:` H-003/H-004 (schema churn across releases requires a release mirror and claims that outlive fields). It gives a public-domain, dated clearance claim, which E092 lists as a gap.

**EV-016 · TRACKS appears static (W3).** Among 96,070 persisting arcs, (2021, 2026) TRACKS pairs are identical except three (0 → 1). `supports:` treating NARN TRACKS as `PublishedAdministrative` with staleness (AN-004). `refutes:` using TRACKS as current truth without a vintage.

**EV-017 · Geometry resolution (Iowa).**
- 60,372 vertices on 8,313 km: 7.26 vertices/km. Median vertex spacing 69.9 m; p90 371 m.
- NARN `MILES` vs geodesic length: relative difference p50 0.12%, p90 0.26%, p99 0.27%.
- `supports:` the CRS design (lengths are recomputed geodesically, never taken from `MILES`). Confirms E091 (curvature is not derivable from NARN).

**EV-018 · railML 3 multi-level topology (W9).**
- Verbatim: "each <netElement> of a lower level of aggregation shall only directly belong to a single" [parent] (IS:008); "Aggregation must not happen within the same <level> of aggregation" (IS:011); "Each <netElement> must belong to exactly one <level>" (IS:025).
- Intrinsic coordinates 0 and 1 map to the element's length (IS:010, proposed).
- `supports:` H-003 (multi-level projections with single-parent aggregation have a standards precedent). `refutes:` none.

**EV-019 · Mining Strata prior pass (file:line).**
- "L4 Projections… Immutable, content-addressed, **regenerable**, cached with eviction | **No.**" (mining plan line ~1694; B1 file line 174).
- "Support is a type (INV-014)" (line 1748).
- "Soft contacts keep common random numbers… If the Philox key embeds a hard `domain_id`… paired realizations decorrelate exactly where the decision lives" (line 1792).
- "Depletion is a mask, not a model edit" (mining B1 line 231).
- "Taint is monotone (INV-007)… fitted models… never in this repository" (lines 6904–6910).
- `supports:` H-003, H-007, H-009 (all transfer). See §9.2 for what breaks.

**EV-020 · NARN's own null/zero collision.** "TRACKS outside main line: 0 on about 189k arcs, i.e. not populated" (R5 §2). Iowa: non-M arcs have TRACKS = 0 on 2,517 and 1 on 446. `refutes:` H-005 (a zero that means "not recorded" is exactly what null-as-storage produces at scale).

**EV-021 · Mexican nodes are not switches.** DR line 375: ATTRAPI "nodes can represent intersections, line starts/ends and limits of concession, assignment and trackage rights, as well as special structures… That is precisely why it must **not** be treated as a physical-switch layer". NARN MX has only 2 Y and 2 S arcs (EV-001). `supports:` H-003 (anchor kinds include `ConcessionLimit`; Mexico's meso detail comes from ATTRAPI). `refutes:` H-001 for Mexico.

**EV-022 · Catalog date ≠ content vintage.**
- DR line 365: NRWN "showed a January 28, 2026 update"; R5 §1: NRWN files "dated July 25, 2019".
- Rail Mileposts: description "updated on September 01, 2025", data-edit stamp 2025-11-19 (W4).
- Old NARN copy: name "012921", data-edit stamp 2023-02-23 (W3).
- `supports:` the separate `observed`/`published`/`recorded` time fields in D-TIME.

**EV-023 · Aggregate constraints exist (E087).** R-1 schedule 700 gives miles of passing tracks, crossovers and turnouts; schedule 720 gives track-miles by density class A–E, average running speed limit and slow-order miles. Both are system-level per Class I. `supports:` H-007 (hard aggregate constraints on latents). `refutes:` H-005 (a total exists even when locations do not).

**EV-024 · Refutation attempt on H-003 from the measurements themselves.**
- FRAARCID persistence of 98.3% (EV-004) argues that a much simpler H-001 + H-011 (arc table + release diffs) would serve.
- Counter-evidence: EV-006 (arcs not physical), EV-008/EV-010 (points need spans), EV-021 (Mexico), EV-013 (licence needs boundaries, not columns).
- Residual: KILL-NET-1 keeps this alive as a fallback if M1 shows no need.
- `supports:` H-003 (net). `refutes:` none decisively. The fallback is recorded.

**EV-025 · Refutation attempt on H-009.** Could the OSMF "Substantial" guideline [U] exempt small comparisons, making read-set taint over-strict? It might. But the design does not rely on an exemption: LIC-8 allows only terminal metrics, and KILL-NET-5 removes even that. `refutes:` none. Recorded as over-conservatism risk (§11).

Every hypothesis has at least one refutation attempt: H-001 (EV-001/006/008), H-002 (EV-011/012/013), H-003 (EV-024), H-004 (EV-004/005: identity is history-dependent), H-005 (EV-020/023), H-006 (EV-012; §6 A-007), H-007 (T-004 coverage clause), H-011 (EV-005/009), H-012 (EV-005 299 ambiguous), H-013 (EV-005), H-008 (EV-013), H-009 (EV-025), H-010 (argument in §8).

---

## 5. Tests (first months; the project runs them)

**T-001 — Release-lineage harvest.**
- *Method:* collect every historical NARN copy reachable (OPEN-NET-1) and every new release by weekly polling of `editingInfo.dataLastEditDate`. For each pair, compute:
  - ID Jaccard;
  - persistence;
  - status reclassification;
  - split/merge classes (geometric coverage at 20 m);
  - in-place attribute change rates;
  - **new-junction rate** (degree-3+ nodes created per year).
- *Discriminates:* H-011 vs H-012; H-001 vs H-003.
- *Expected signal:* under H-011-as-authority, re-ID and split rates are negligible and junction creation is rare. Under H-012, splits are a small, nonzero, lineage-resolvable stream, and new junctions split links at a measured rate.
- *Potency:* already shown. The 2021→2026 comparison detected 1,212 reclassifications and 174 split replacements (EV-005). Also inject a synthetic 5% renumbering into a copy: the harness must report Jaccard ≈ 0.95 and geometric lineage must recover ≥ 99% of the renumbered arcs.
- *Cost:* 3–5 agent-days.

**T-002 — Point conflation in three contrasting states.**
- *Method:* the Iowa method from EV-008 run on North Carolina (NCDOT RailroadTrackArc as an Open-lane cross-check), Washington (WSDOT FGTS) and Illinois (Chicago terminal complexity).
- *Discriminates:* H-003 gate feasibility vs an "only works in flat Iowa" artifact.
- *Expected signal:* snap ≥ 97% within 30 m, ambiguity ≤ 1% outside terminals and ≤ 5% in Chicago (HYPOTHESIS).
- *Potency:* displace 2% of crossings by 100–500 m. The gate must flag ≥ 95% of them.
- *Cost:* 2–3 agent-days.

**T-003 — Licence firewall metamorphic and mutation test.**
- *Method:*
  1. Build the Open lane three ways: full, with ODbL and Private stores absent, and with ODbL inputs randomly perturbed. The Merkle roots must be equal.
  2. Mutation fixture: a recipe that reads one OSM tag for an Open artifact must fail CI.
  3. Human-session fixture: an attestation made in a viewer with an ODbL layer visible must be lane-tagged ShareAlike.
- *Discriminates:* H-009 vs H-008.
- *Expected signal:* under H-008 the perturbation changes Open outputs (comparison leakage). Under H-009 it cannot.
- *Potency:* the mutation fixture is the potency check: a test that cannot fail it is broken.
- *Cost:* 2 agent-days, recurring in CI.

**T-004 — Siding identifiability on public-domain holdouts.**
- *Method:* infer siding presence, ends and usable length in the Open lane from:
  - NARN `NET=S` chains;
  - NARN degree-3 junctions;
  - Form 71 `NumberOfSidingTracks` at crossings;
  - R-1 schedule 700 passing-track miles as a carrier-level constraint.

  Validate against public holdouts never used in fitting: state DOT rail GIS where its licence admits it (NCDOT, MN, IA), STB construction and merger EIS siding tables (E095), and CRISI/RAISE benefit–cost analyses. Measure recall and precision of presence, length error, and the 80% interval coverage of length.
- *Discriminates:* H-006 vs H-007 (class II vs III) for sidings.
- *Expected signal:* in the US Class I main network, κ ≤ 0.5 and coverage 0.72–0.88 (class II). In Mexico and on short lines, κ > 0.8 (class III).
- *Potency:* hide 20% of NET=S chains from the inference. Recall of the hidden ones measures whether the method can detect sidings it was not given.
- *Cost:* 5–8 agent-days.

**T-005 — Census of signal-layout non-identifiability.**
- *Method:* for block-signal positions, enumerate every admissible Open-lane observation:
  - Form 71 signalization fields at crossings;
  - Form 54 method-of-operation points;
  - FRA PTC route-miles by railroad (2018).

  Compute the prior-predictive vs posterior spread of block boundaries on 10 sample subdivisions.
- *Discriminates:* H-006 vs H-007 for signals.
- *Expected signal:* κ ≈ 1 for block positions; κ < 1 only for "signalled or not" near crossings.
- *Potency:* the same pipeline on crossing-level control method must show κ < 0.8. Otherwise the pipeline cannot detect contraction at all.
- *Cost:* 1–2 agent-days.

**T-006 — Resolution adequacy (deferred; score 1.25).**
- *Method:* compute a corridor capacity metric (meets per day sustainable at a given delay) on macro, meso and micro projections of the same corridor. Compare with an EIS trains-per-day figure (E095) and with synthetic truth from `frr-gen`.
- *Discriminates:* H-001 as a sufficient resolution for line capacity vs H-003 multi-resolution.
- *Expected signal:* meso is within 10% of micro on single-track with sidings, and macro is off by > 25% (HYPOTHESIS).
- *Potency:* synthetic corridor with known sidings and signals.
- *Cost:* needs the sim kernel, so it runs after the first deliverable of B2 (simulation kernel).

**T-007 — LRS calibration.**
- *Method:* per (party, subdivision), fit a monotone piecewise-linear MP ↔ (link, s) map from NTAD posts, Form 71 MPs and bridge MPs, with equation (discontinuity) detection. Hold out 20% of crossings.
- *Expected signal:* monotone ≥ 95% after equations; held-out residual p90 ≤ 0.05 mi (TARGET). The Iowa raw rate is 88.4% (EV-010).
- *Potency:* inject synthetic equations (MP jumps of 0.3–2 mi). Detection recall must be ≥ 90%.
- *Cost:* 3 agent-days.

**T-008 — Party and succession table.**
- *Method:* build `Party` with time-valid marks and parent/successor edges from STB FD control decisions and the FRA owner-code list (E093 excludes the Railinc mark registry as a source). Re-run the EV-009 consistency in IA, NC, WA and IL.
- *Expected signal:* ≥ 95% consistency.
- *Potency:* a held-out set of 20 known mergers; they must resolve.
- *Cost:* 2–3 agent-days.

**T-009 — Continental build.**
- *Method:* the Open-lane carrier, claims and meso projection for North America on one 36-core host.
- *Expected signal:* ≤ 10 min, ≤ 10 GB working set (TARGET, §9.10).
- *Potency:* the same build on the Iowa subset must scale linearly within 2×.
- *Cost:* 2 agent-days.

**T-010 — Provenance census of OSM operating tags.**
- *Method:* an Overpass or planet-extract count, over US/CA/MX rail ways, of every `source*` value. Classify each as imagery, ground, public document, proprietary document (ETT, track chart, special instructions) or none.
- *Discriminates:* the LIC-9 quarantine scope (owner decision OPEN-NET-2).
- *Expected signal:* proprietary-document citations are a minority of tagged sources, but most operating tags have no source at all, so their provenance is unresolvable.
- *Potency:* W7 already found ETT citations, so the census can find them.
- *Cost:* 1 agent-day.

**T-011 — Mexico: ATTRAPI ↔ NARN.**
- *Method:* manual download of ATTRAPI RFN 2025 (403 to automated clients, E090). Match vía férrea to NARN MX arcs. Measure coverage and border-node continuity (32 international boundary nodes).
- *Expected signal:* ATTRAPI ⊃ NARN MX in auxiliary and industrial track.
- *Potency:* NARN MX main lines (9,917 mi) must be ≥ 95% covered. Otherwise the matcher is broken.
- *Cost:* 3 agent-days.

---

## 6. Assumptions

**A-001 (scale_physics) — meso link count.**
```
calculation:
  links ≈ arcs − n_deg2   (each interior degree-2 node merges two arcs into one link)
  Iowa (FACT, EV-006): arcs = 4,797 ; deg-2 nodes = 767 → links = 4,030 (ratio 0.840)
  North America: 302,774 arcs × 0.840 ≈ 2.54 × 10^5 links      [assumes the IA ratio transfers ±25%]
```

**A-002 (scale_physics) — macro corridor link count.**
```
calculation:
  US NET∈{M,I} (FACT, EV-004 subset): 97,322 arcs ; degree-2 nodes within subset 78,486
  → 18,836 macro links (US)
  scale by main-line miles: total M 170,343 mi / US M 132,596 mi = 1.285
  → North America ≈ 18,836 × 1.285 ≈ 2.4 × 10^4 macro links      [assumes similar junction density per mile in CA/MX]
```

**A-003 (scale_physics) — geometry storage.**
```
calculation:
  total NARN length 264,651 mi = 425,915 km (FACT, W1)
  vertices ≈ 425,915 km × 7.26 vertex/km (FACT, IA) ≈ 3.09 × 10^6
  canonical point = 2 × i32 (1e-7 deg) = 8 B ; + per-vertex measure i64 mm = 8 B
  → 3.09e6 × 16 B ≈ 49 MB per Open-lane geometry version
```

**A-004 (scale_physics) — claims ledger after 36 months.**
```
calculation (Open lane, first load):
  NARN   302,774 arcs × 14 attribute families           = 4.24e6
  Form71 242,073 crossings × 15 fields                    = 3.63e6
  Bridges 69,510 × 8 ; Mileposts 126,324 × 2              = 0.81e6
  ATTRAPI ~3e4 features × 10   [U: feature count]         = 0.30e6
  subtotal ≈ 8.98e6 claims × 160 B/claim                  ≈ 1.44 GB
ShareAlike lane (first load):
  OSM NA: ways 472,545 + switches 227,195 + signals 26,996 + level crossings 313,103 + milestones 15,734
        = 1,055,573 features × 5 admitted claims ≈ 5.3e6 × 160 B ≈ 0.84 GB
churn over 36 months:
  NARN: in-place change ≈ 5 %/yr of arcs × 2 fields ≈ 3e4 claims/yr      → ≈ 0.02 GB
  Form71: assume 2 %/month of field values                      → 2.6e6     → ≈ 0.42 GB
  OSM: assume 2 %/month of admitted claims                      → 3.8e6     → ≈ 0.61 GB
total ≈ 3.3 GB ; with indexes ×3 ≈ 10 GB  → TARGET ≤ 10 GB ledger at M36
```
The 160 B/claim figure is a DESIGN target: 16 B id + 24 B subject/span + 32 B value + 40 B time + 32 B provenance/lane refs + 16 B colour, state and flags.

**A-005 (scale_physics) — source mirror.**
```
calculation:
  NARN JSON ≈ 542 B/arc (FACT: IA 2.6 MB / 4,797) × 302,774 ≈ 164 MB/release ; ~4 releases/36 mo ≈ 0.7 GB
  Form71 current CSV ≈ 0.5 GB [U] × 36 monthly snapshots × 0.15 compression ≈ 2.7 GB
  OSM NA rail-filtered extract ≈ 0.3 GB [U] ; monthly diffs ≈ 2 GB / 36 mo
  → mirror ≈ 5.4 GB (+ ATTRAPI, NRWN, EP 724, small) → TARGET ≤ 15 GB
```

**A-006 (scale_physics) — latent realization size and regeneration time.** Values per realization are illustrative counts.
```
calculation:
  block boundaries: 170,343 main mi / 2 mi per block [U illustrative]      ≈ 8.5e4
  speed-zone breaks: 170,343 / 3 mi                                         ≈ 5.7e4
  track class per span ≈ 5.7e4 ; control method per span ≈ 5.7e4
  crossovers on multi-track: (16,675 + 768 + 318) mi / 10 mi                ≈ 1.8e3
  sidings latent (CA, MX, short US) [U]                                     ≈ 2.0e4
  yard internals: 2,679 yards × 30 tracks × 3 values                        ≈ 2.4e5
  industry spurs: ~1e5 × 3 values [U]                                       ≈ 3.0e5
  total N_lat ≈ 8.3e5 values × 16 B ≈ 13 MB per realization ; R = 100 → 1.3 GB
  regen: 8.3e5 × 100 × 2 µs / 36 cores ≈ 4.6 s   (TARGET; c = 2 µs per constrained draw, unbenchmarked)
```

**A-007 (statistical) — Form 71 reports are correlated.** Reports from the same railroad and vintage share error, so the effective sample size per link is n_eff = n/(1 + (n − 1)ρ). ρ is unmeasured (OPEN; T-004 measures it).

**A-008 (scale_physics) — OSM map-matching cost.**
```
calculation:
  472,545 ways × ~3 candidate links within 30 m × 0.1 ms per discrete-Fréchet check (~20×20 vertices)
  = 142 s single core ≈ 4 s on 36 cores   (TARGET; ×100 margin still < 7 min)
```

**A-009 (geodesy) — datum tolerance.**
```
calculation:
  NAD83(2011) vs WGS84(G2139) horizontal offset in CONUS, 2026 ≈ 1–2 m [U]
  NARN accuracy 1:24,000 NMAS: 1/50 in at scale = 40 ft = 12.2 m at 90 % (W1 says "1:24,000 or better")
  → datum offset ≈ 0.08–0.16 of source error: tag the datum, don't transform for NARN-scale work;
    refuse unregistered mixing only where required accuracy < 2 m (lidar, imagery digitizing)
```

**A-010 (scale_physics) — identity churn rates.**
```
calculation (US M/I; vintage gap Δ ∈ [3.65, 5.72] yr because the old copy is dated 2021-01-29 by name, 2023-02-23 by edit stamp):
  re-ID (truly gone) 487 / 97,769 = 0.50 %  → 0.087–0.136 %/yr
  status reclassification 1,212 / 97,769 = 1.24 % → 0.22–0.34 %/yr
  RROWNER1 in-place change 8.0 % → 1.4–2.2 %/yr ; TRKRGHTS1 8.3 % → 1.5–2.3 %/yr
```

**A-011 (legal) — reading of the guideline.** The OSMF Horizontal Layers guideline (W8) is community guidance endorsed by the OSMF board, not a court ruling. It is treated as the binding reading for design. Legal review is OPEN-NET-12.

---

## 7. Anomalies

- **AN-001 — Sidings in NARN, and short "long sidings".** E080 and R5 say NARN cannot represent sidings. In fact NARN `NET=S` defines "Passing sidings over 4000 feet long" (EV-001), yet 21 of 94 Iowa S-chains are under 4,000 ft (EV-007).
  - Hypotheses: chains broken by turnout arcs coded M or O; or definition drift.
  - Cheapest step: inspect 10 short chains against NAIP imagery.
- **AN-002 — Crossings sit closer to NARN than NARN's stated accuracy allows.** Snap distance p50 is 1.5 m, while 1:24k accuracy is 12.2 m at 90% (EV-008, A-009).
  - Either crossings and NARN are co-registered (one derived from the other, so agreement is not independent validation), or both are far more accurate than 1:24k.
  - Cheapest step: 20 crossings against NAIP or 3DEP intensity.
  - Design consequence: until resolved, Form 71 ↔ NARN agreement may not promote either source's colour.
- **AN-003 — OSM operating tags rest on proprietary documents** (EV-012). This fits neither "free source" (E092) nor "excluded" (E093) cleanly. They are free by licence and possibly tainted by origin.
- **AN-004 — TRACKS is static over 3.7–5.7 years** (EV-016), across a period with known capacity projects [U]. NARN TRACKS may not be maintained.
  - Cheapest step: check five documented 2021–2026 double-track completions.
- **AN-005 — The public schema regressed.** Double-stack and intermodal route fields existed in a public NARN copy and were dropped (EV-015). Public clearance data is therefore a *historical* claim with a vintage, not an absent one.
- **AN-006 — Licence provenance of NARN's Canadian and Mexican parts.** NARN declares US-government public-domain status for a dataset that includes 64,539 Canadian and 2,532 Mexican arcs (EV-003, EV-014). Their upstream sources (NRCan/NRWN under OGL-Canada? INEGI?) are not stated. "Not protected by any U.S. copyrights" is territorial wording.
- **AN-007 — Catalog dates are not content vintages** (EV-022). Three independent instances were found today.
- **AN-008 — Sentinel speeds.** Form 71 `MaximumTimetableSpeed` has 0 (210) and 1 (132) in Iowa (EV-008). These are sentinels or errors, not speeds. They are refused at ingest as `Refused(Sentinel)`.

---

## 8. Adjudication

| H | State | refuted_by / supported_by |
|---|---|---|
| H-001 | **refuted** (as authority) | refuted_by EV-001 (mixed resolution), EV-002 (roles), EV-006 (non-physical arcs), EV-008/EV-010 (sub-arc data), EV-021 (Mexico). Survives as the NARN-parity projection. |
| H-002 | **refuted** (as authority) | refuted_by EV-012 (inadmissible operating tags), EV-013 (whole-twin ODbL), E083 (CA/MX sparse). Survives as the ShareAlike micro projection. |
| H-003 | **confirmed-provisional** | supported_by EV-001, EV-004, EV-006, EV-008, EV-010, EV-018, EV-019. Open falsifiers: T-001 (link split rate), T-009 (time), KILL-NET-1 (effort). |
| H-004 | **superseded** (merged into H-003 as L0) | refuted_by EV-005 (identity depends on release history plus attestations). |
| H-005 | **refuted** (as storage) | refuted_by EV-020, EV-023. Survives as a render rule (G-NET-STATE). |
| H-006 | **refuted** as universal; **active** for class II | refuted_by EV-012 and T-005's expectation (to be confirmed); supported_by EV-007, EV-008 for sidings and speeds. |
| H-007 | **confirmed-provisional** | supported_by EV-007, EV-008, EV-019, EV-023. Falsifier T-004 (coverage) is open. |
| H-011 | **refuted** as authority key; **confirmed** as footprint key | supported_by EV-003, EV-004; refuted_by EV-005 (splits re-ID), EV-009 (marks), EV-006. |
| H-012 | **confirmed-provisional** | supported_by EV-004, EV-005, EV-006. Falsifier T-001 (≥ 99.5% auto-resolution; new-junction rate). |
| H-013 | **refuted** | refuted_by EV-005 and argument: OSM and imagery geometry edits would re-ID entities continuously. |
| H-008 | **refuted** | refuted_by EV-013. |
| H-009 | **confirmed-provisional** | supported_by EV-013, EV-019 (INV-007 precedent). PO-NET-1 must hold from M0. |
| H-010 | **refuted** | Argument: ODbL 4.6 requires offering the derivative database (or the method of alteration) to recipients of a publicly used Produced Work [U, licence text]. Partner-private data inside such a database would have to be offered. Public gym benchmarks would carry share-alike, and the Open M1 products in E068 would lose their public-domain status for no gain. |

---

## 9. Verdict for the plan

### 9.1 The design in one picture (DESIGN)

```text
                 LICENCE LANES (separate stores; references only point leftward)
           Open (PD ∪ CC BY ∪ OGL-CA)   ◄──   ShareAlike (ODbL: OSM, Overture rail)   ◄──   Private(partner)
L0 Mirror  NARN, nodes, MP, yards,          OSM rail extract (admitted tags only)          partner track charts,
           bridges, Form71/54/55, R-1,                                                       car events (if ever)
           EP724, ATTRAPI, NRWN, dockets
L1 Carrier anchors + links + lineage         micro tracks/switches positioned on            partner micro
           (meso, from NARN/ATTRAPI)          Open spans                                    positioned on Open spans
L2 Claims  span/point/aggregate claims       ODbL claims on Open spans                     private claims
L3 Latent  NetworkBeliefSpec: priors +       (may refit priors → output is ShareAlike)     (refit → Private)
           constraints + seed root (Open)
L4 Projections  macro · meso · micro · NARN-parity · realizations r   — each with a receipt and a computed lane
```

- **Five-layer mapping.** L0–L3 hold the **physical** and **rights** layers. The **service**, **traffic** and **commercial** layers live in other passes' stores and reference the network only through `SpanRef`, `RouteRef`, `AnchorId`, `FacilityId` and `PartyId`. They never reference arcs or OSM ids. This proposes a vocabulary refinement: physical is *multi-level* (macro/meso/micro), and rights is a relation over the same spans, not attributes of them.
- **Codename (provisional):** "Roadbed", for the network claim ledger and carrier. Crates `frr-net-*` (§9.11).

### 9.2 What transfers from Strata, and what breaks

| Strata element | Network twin | Why |
|---|---|---|
| Evidence (L0) + spec + projections; projections are not authority | **Transfers** | Same loss function: one authority per number (EV-019) |
| "Regenerate, don't store" realizations | **Transfers, for a different reason** | Storage is cheap here (1.3 GB for 100 realizations, A-006, against 4 TB in mining). The reason is provenance: a stored sample gets mistaken for a fact (loss #1). GB-NET-2. |
| CRN with keyed Philox streams | **Transfers, with the soft-contact lesson re-applied** | Keys must not embed `LinkId`, which changes on split. Key on `(lineage_root, measure bucket)` so a split leaves draws outside the split span unchanged (PO-NET-11). This is the analogue of "keys must not embed a hard domain_id" (line 1792). |
| Support is a type; additivity declared | **Transfers** | Supports: Point (crossing), Span, Link, Subdivision, County×Party×Month (Form 55), Carrier×Year (R-1), BEA region (Waybill). Train-miles are extensive; speed is intensive (time-weighted harmonic across spans); track class is ordinal (min over span for capacity); control method is categorical. |
| GC is an observation, not a peer model | **Transfers** as "a source is an observation, not a peer twin" | NARN, OSM and Form 71 are observation sets with error models; none is the twin |
| AttestedInterpretation; software never edits L1 | **Transfers** as `AttestedMatch` / `AttestedLineage` | Humans resolve conflation conflicts; the attestation records the viewing session's lane (LIC-3) |
| Depletion is a mask, not an edit | **Transfers** as "abandonment is a lifecycle state, not a deletion" | NARN itself does this (1,212 IDs moved to X/R/A/T, EV-005) |
| Taint lattice (MNPI), fitted-model taint | **Transfers and widens** | Licence taint is also a join, but it propagates through *comparison and selection* (EV-013). So taint is computed from read-sets, not value lineage. |
| Quad-temporal stamps | **Transfers, with censoring** | valid / observed / published / recorded. New: valid time is usually **interval-censored** between releases (EV-004). |
| Continuous random fields, kriging, change of support in 3-D | **Breaks** | Attributes are piecewise-constant along 1-D spans with change points. Priors are renewal and change-point processes along links (siding spacing, speed zones, blocks), coupled at junctions. A GMRF on a line graph is banded and cheap. |
| Identifiability by drilling | **Breaks** | No admissible observation reaches block layout (E092, E093). Class III exists and must never be rendered as an estimate (H-007). |
| Fixed frames (block grids) | **Breaks** | Topology evolves and sources re-issue with splits. Lineage events are first-class (§9.4). |
| Reconciliation as a truth signal (F-factors) | **Breaks (mostly)** | Only aggregates exist (R-1, Form 55, EP 724). Calibration is by observation operators onto aggregates. Local truth needs a design partner (U05). |
| Tenure as a simple layer | **Breaks** | Rights are relational (party × span set × kind × time × instrument), with role uncertainty (EV-002) and Mexican concessions (EV-021) |

### 9.3 Type sketches (DESIGN; stable Rust, `#![forbid(unsafe_code)]`; no frankensim type in any authority type, rule R-1)

```rust
// ---------- identity ----------
pub struct AnchorId(u128);  pub struct LinkId(u128);  pub struct PartyId(u128);
pub struct RightId(u128);   pub struct FacilityId(u128); pub struct ClaimId([u8; 32]); // blake3(canonical body)
pub enum SourceId { NarnLines, NarnNodes, NtadMileposts, NtadYards, NtadBridges, NtadCrossings,
                    Form71, Form54, Form55, StbR1, StbEp724, StbDocket, Attrapi, Nrwn, Orwn, StateDot(StateCode),
                    Osm, OvertureRail, Partner(PartnerId) }
pub struct ReleaseId { source: SourceId, published: Option<Date>, data_edit: Option<Utc>, sha256: [u8; 32] }
pub enum NativeKey { FraArc(u32), FraNode(u32), DotCrossing([u8; 7]), OsmWay{ id: u64, ver: u32 },
                     OsmNode{ id: u64, ver: u32 }, AttrapiFeature(String), NrwnNid(Uuid), Row(u64) }
pub struct SourceKey { release: ReleaseId, key: NativeKey }

// ---------- time (§9.5) ----------
pub enum Bound { Exact(Date), NotBefore(Date), NotAfter(Date), Between(Date, Date), Open }
pub struct ValidSpan { from: Bound, to: Bound }
pub struct NetTime {
    valid: ValidSpan,               // when true in the world (physical or legal)
    observed: Option<Bound>,        // survey or report vintage (e.g. Form 71 revisiondate); ≠ catalog date (AN-007)
    published: Option<Date>,        // when a planner could first have known (release date)
    recorded: RecordSeq,            // ledger (cell, seq) under an anchor
}

// ---------- geometry & CRS (§9.6) ----------
pub struct GeoPoint { lon_e7: i32, lat_e7: i32 }            // canonical; 1e-7 deg ≈ 1.1 cm
pub enum HDatum { Nad83_2011, Nad83Csrs, MxItrf2008, Wgs84Unspecified }   // family tolerance declared (A-009)
pub enum VDatum { Navd88, Cgvd2013, MxNational /* OPEN-NET-7 */, Ellipsoidal }
pub struct Polyline { datum: HDatum, pts: Vec<GeoPoint> }
pub struct LengthMm(i64);                                    // geodesic on GRS80 (Karney); never NARN MILES

// ---------- carrier ----------
pub enum Level { Macro, Meso, Micro }
pub enum AnchorKind { Junction { degree: u8 }, Turnout, Diamond, EndOfTrack, Border(BorderKind),
                      ConcessionLimit /* MX, EV-021 */, LaneEdge /* where a lane's coverage stops */ }
pub struct Anchor { id: AnchorId, kind: AnchorKind, at: GeoPoint, lane: LaneId, footprints: Vec<SourceKey> }
pub struct Link {
    id: LinkId, level: Level, lane: LaneId,
    from: AnchorId, to: AnchorId, geom: Polyline, length: LengthMm,
    footprints: Vec<Footprint>,     // which source features cover which [s0, s1)
    lineage_root: LinkId,           // CRN key root; stable across splits
    parent: Option<LinkId>,         // single parent at the next coarser level (railML IS:008, EV-018)
}
pub struct Footprint { key: SourceKey, s0: LengthMm, s1: LengthMm, reversed: bool, match_q: MatchQuality }
pub enum TrackSlot { Corridor, Main(u8), Siding(SidingKey), Yard(TrackKey), Industry(TrackKey) }
pub struct SpanRef  { link: LinkId, s0: LengthMm, s1: LengthMm, track: TrackSlot }
pub struct PointRef { link: LinkId, s: LengthMm, track: TrackSlot, side: Option<Side> }

// ---------- micro (ShareAlike from OSM, Open when synthetic, Private from a partner) ----------
pub struct MicroTrack { id: MicroId, lane: LaneId, host: Vec<SpanRef>, geom: Polyline, kind: TrackKind }
pub struct Turnout {
    id: MicroId, lane: LaneId, at: PointRef, through: MicroId, diverging: MicroId,
    hand: AttrState<Hand>, frog_number: AttrState<u8>, control: AttrState<SwitchControl>,  // usually Latent
}

// ---------- parties, rights, facilities ----------
pub struct Party { id: PartyId, names: Vec<Timed<String>>, marks: Vec<Timed<ReportingMark>>,
                   parent: Vec<Timed<PartyId>>, successor_of: Vec<Timed<PartyId>>, country: Country }
pub enum Role { Own, Maintain, Dispatch, Operate }
pub enum RoleSet { Known(BTreeSet<Role>), AnyOf(BTreeSet<Role>) }     // NARN RROWNER → AnyOf{Own,Maintain,Dispatch}
pub enum RightKind { Fee, Easement, Lease, TrackageRights { scope: TrScope /* Overhead|Local|Unspecified */ },
                     Haulage, Concession, Assignment /* MX */, Interswitching /* CA */, ReciprocalSwitching /* US 49 CFR 1145 */,
                     Role(RoleSet) }
pub struct Right { id: RightId, holder: PartyId, grantor: Option<PartyId>, kind: RightKind,
                   scope: Vec<SpanRef>, time: NetTime, instrument: Option<InstrumentRef>,   // STB docket, ATTRAPI title
                   restrictions: Vec<RightRestriction> }
pub enum FacilityKind { Yard, IntermodalTerminal, Transload, Industry, Port, Station, Bridge, Tunnel,
                        GradeCrossing, Interchange, Shop, Fueling, MilepostMarker }
pub enum Footprint2 { Point(GeoPoint), Polygon(Polyline), Spans(Vec<SpanRef>) }
pub struct Facility { id: FacilityId, kind: FacilityKind, footprint: Footprint2, names: Vec<Timed<String>>,
                      roles: Vec<(PartyId, RoleSet, NetTime)>, access: Vec<FacilityAccess>, lane: LaneId }
pub struct FacilityAccess { at: PointRef, kind: AccessKind /* Served | Adjacent | Inferred */, claim: ClaimId }

// ---------- the attribute claim ----------
pub enum Subject { Span(SpanRef), Point(PointRef), Anchor(AnchorId), Facility(FacilityId), Party(PartyId),
                   Right(RightId), Lrs(LrsId), Aggregate(AggSupport) }
pub enum AggSupport { CountyPartyMonth { fips: [u8; 5], party: PartyId, month: YearMonth },
                      CarrierYear { party: PartyId, year: u16 }, BeaRegionPair(u16, u16), Subdivision(LrsId) }
pub enum EvidenceClass {                    // partial order, weakest-link (mining NL-2 analogue)
    LegalInstrument,                        // STB decision, ATTRAPI title (rights, lifecycle dates)
    Measured,                               // instrumented (e.g. 3DEP lidar grade)
    PublishedAdministrative,                // NARN, Form 71/54/55, R-1: reported, not measured; may be stale
    Derived,                                // deterministic function of inputs
    ModelledCalibrated, ModelledUncalibrated,
    Volunteered,                            // OSM (admitted tags only)
    Elicited, Assumed,
    Synthetic,                              // a value drawn in a realization; never above Assumed
    Assertion,                              // agent or LLM extraction, unreviewed
}
pub enum KnowledgeState { Known, Estimated, Unknown, Conflicted, Stale, NotObservable, NonIdentifiable,
                          Redacted, NotApplicable }
pub struct NetClaim {
    id: ClaimId, subject: Subject, attr: AttrKey /* registered family + version */,
    value: ClaimValue,             // Count | Speed(MphQty) | Ordinal(TrackClass) | Category | Bool | Length | Interval | Dist | Refused(Refusal)
    support: Support, additivity: Additivity,
    evidence: EvidenceClass,
    color: Color,                  // fs-evidence Verified/Validated/Estimated; COMPUTED, never caller-set
    state: KnowledgeState,         // COMPUTED from validity, staleness, conflicts
    lane: Lane,                    // COMPUTED = join over the producing principal's read-set (LIC-3)
    admissibility: Admissibility,  // Admitted | Quarantined(reason)  (Excluded never reaches the ledger)
    time: NetTime,
    provenance: Provenance,        // Source(SourceKey, field) | Recipe { code, params, inputs: Vec<ClaimId> } | Attested { who, session_lane }
    supersedes: Option<ClaimId>,
}
pub struct Lane { attribution: BTreeSet<SourceId>, share_alike: bool, private: BTreeSet<PartnerId> }
//   join = set union / OR. publishable_open(l) = !share_alike && private.is_empty()
//   publishable_odbl(l) = private.is_empty();  share_alike && !private.is_empty() ⇒ InternalOnly

// ---------- hidden attributes (§9.7) ----------
pub enum Identifiability { Direct, Contracting { kappa: Ratio, holdout: HoldoutId }, NonIdentifiable { kappa: Ratio } }
pub enum AttrState<T> {
    Observed { claims: NonEmpty<ClaimId>, fused: Option<Fused<T>> },  // fused only within one lane
    Conflicted { claims: Vec<ClaimId>, tolerance: Tol },
    Constrained { constraints: Vec<ConstraintId> },                   // e.g. NET=S ⇒ length ∈ [~1,200 m, ∞) (illustrative)
    Latent { spec: LatentSpecId, class: Identifiability, constraints: Vec<ConstraintId> },
    NotObservable { reason: NotObsReason }, NotApplicable,
}
pub struct Constraint { id: ConstraintId, kind: ConstraintKind, support: Support, source: ClaimId }
pub enum ConstraintKind {
    Bound { lo: Option<f64>, hi: Option<f64> },                 // e.g. speed ≤ 49 CFR 213.9 cap for the class
    Implication { if_attr: AttrKey, then: Box<ConstraintKind> },
    AggregateSum { attr: AttrKey, total: Interval, over: AggSupport }, // R-1 sched 700/720; Form 55 train-miles
    PointSample { attr: AttrKey, at: PointRef, value: f64, err: ErrModelRef },   // Form 71 trains/day, speed
}
pub struct Realized<T> { value: T, key: RealizationKey, spec: SpecHash }   // no From<Realized<T>> for NetClaim
pub struct RealizationKey { seed_root: u64, family: AttrKey, lineage_root: LinkId, bucket: u32, r: u32 }

// ---------- linear referencing (§9.6) ----------
pub enum MpUnit { StatuteMile, Kilometre }
pub struct Milepost { prefix: Option<SmolStr>, value_milli: i64, suffix: Option<SmolStr>, unit: MpUnit }
pub struct Lrs { id: LrsId, party: PartyId, name: SmolStr, unit: MpUnit, time: NetTime }
pub struct LrsRoute { lrs: LrsId, legs: Vec<(LinkId, Dir, LengthMm, LengthMm)> }
pub struct LrsCalibration { lrs: LrsId, control: Vec<(Milepost, PointRef, ClaimId)>,
    pieces: Vec<(Milepost, Milepost, PointRef, PointRef)>, equations: Vec<MpEquation>,
    monotone_frac: Ratio, residual_p90_m: f32, color: Color }

// ---------- lineage ----------
pub enum LineageKind { Persist, Reclassify { from_net: u8, to_net: u8 }, Split { children: Vec<(LinkId, LengthMm, LengthMm)> },
                       Merge { parents: Vec<LinkId> }, Realign { hausdorff_mm: i64 }, Retire, Revive }
pub struct LineageEvent { link: LinkId, kind: LineageKind, release: ReleaseId, time: NetTime,
                          evidence: LineageEvidence /* Auto{coverage, hausdorff} | Attested{who, session_lane} */ }

// ---------- projections ----------
pub enum ViewMode { Record, NarnParity(ReleaseId), Realization { spec: SpecHash, r: u32 } }
pub enum AsOf { Known(Anchor), Valid { t: Date, known: Anchor }, Release(ReleaseId) }
pub struct ProjectionRequest { level: Level, mode: ViewMode, as_of: AsOf, region: RegionSel,
                               attrs: Vec<AttrKey>, lane_ceiling: Lane, det: DetClass }
pub struct ProjectionReceipt { request: RequestHash, mirror: Vec<ReleaseId>, recipes: Vec<CodeVersion>,
    attestations: AttestSetHash, merkle_root: [u8; 32], lane: Lane, color_floor: Color,
    staleness: Staleness, counts: ProjectionCounts, conservation: ConservationWitness, det: DetClass }
```

Rules attached to the types (DESIGN):
- `lane_ceiling` makes a request **refuse** rather than silently widen. A request with an Open ceiling that needs an ODbL input returns `Refused(LaneCeiling{needed})`.
- `Realized<T>` has no conversion into `NetClaim`. The only constructor `NetClaim::synthetic(...)` fixes `evidence = Synthetic`, colour Estimated, and state `Estimated` with a `synthetic` flag that `ViewMode::Record` filters out (PO-NET-5).
- Open-lane schemas contain **no field typed to hold** a ShareAlike or Private id. The reference direction is enforced by types (LIC-2).

### 9.4 Identity and versioning scheme (DESIGN)

1. **Source keys are footprints.** FRAARCID, FRA node ids, DOT crossing ids, OSM `(id, version)`, ATTRAPI ids and NRWN NIDs are stored only in `Footprint` and `SourceKey`. They are never authority keys (H-011 refuted as authority, confirmed as footprint: EV-004).
2. **Anchors** are minted at Open-lane meso topology: nodes of degree ≠ 2 in the full NARN graph (all NET classes), country borders, ATTRAPI concession limits, and lane edges. Degree-2 nodes are *not* anchors. Their information (county line, owner change, subdivision change) becomes span-claim boundaries (EV-006).
3. **Links** are maximal anchor-to-anchor chains. `LinkId = blake3("frr.link.v1" ‖ lane ‖ min SourceKey of the footprint ‖ mint ReleaseId)[..16]`. It is minted once and is **never recomputed** from later geometry, so it is reproducible by ledger replay and independent of later edits.
4. **Lineage per release** is a deterministic pipeline (stage S2, §9.9):
   - footprint-ID persistence → `Persist` / `Reclassify`;
   - otherwise geometric matching (coverage at 20 m, Hausdorff) → `Split` / `Merge` / `Realign`;
   - else `Retire`;
   - unresolved cases go to a human queue → `AttestedLineage`.

   Claims on a split parent are transferred to the children by span remapping. Extensive quantities are conserved (PO-NET-4).
5. **New junctions** (a new spur turnout) split a link. That is a *physical* lineage event and is reported separately from source re-IDs (T-001 measures its rate).
6. **Parties** are twin-minted. Reporting marks, names and parent and successor relations are time-valid claims (EV-009). Marks are never keys.
7. **Versions.** A `TwinVersion` is the Merkle root over (mirror release set, recipe versions, attestation set, BeliefSpec hash). Every projection names the version it was computed at. Content addressing applies to versions, claims and receipts, never to entities (H-013 refuted).
8. **NARN parity.** `ViewMode::NarnParity(r)` must reproduce release *r*'s arcs and attributes exactly from the mirror and footprints. This is the "familiar ground" projection, the analogue of mining's `DeclaredOk`.

### 9.5 Temporal model and query modes (DESIGN)

- **Four times per claim** (`NetTime`): `valid`, `observed`, `published`, `recorded`.
  - A change detected by diffing releases *k* and *k+1* gets `valid.from = Between(published_k, published_{k+1})`.
  - It may be narrowed only by an instrument: an STB decision effective date, an abandonment consummation notice, or an ATTRAPI title date (PO-NET-7).
- **Lifecycle** of a span is a claim family: Proposed (construction docket) → Authorized → UnderConstruction → InService → OutOfService (NET X) → AbandonmentAuthorized (AB docket) → Abandoned (A) → Railbanked → Removed (R) → Trail (T). NARN supplies undated states and dockets supply dates. The two are combined, never overwritten.
- **Query modes:**
  - `AsOf::Known(anchor)`: what the twin knew, for hindcasts, gym backtests, agent audit and "as known at T" (mining INV-016 analogue, filtering on `published` and `recorded`);
  - `AsOf::Valid{t, known}`: best belief about the state at *t*;
  - `AsOf::Release(r)`: exact source replay.
- **Polling.** The live NARN service is overwritten in place (FACT: one current service; only one older copy found, EV-004). The project must snapshot each release itself. It polls `editingInfo.dataLastEditDate` weekly and mirrors on change. Any history before the project starts must be harvested from archives (OPEN-NET-1).

### 9.6 Linear referencing and CRS (DESIGN)

- **Canonical horizontal storage:** `GeoPoint` (i32 at 1e-7°) plus an `HDatum` tag. NAD83(2011), NAD83(CSRS) and Mexican ITRF2008-based coordinates are treated as one family within a declared 2 m tolerance (A-009). Mixing with an unregistered datum is refused (`FRR-REF-106`, after mining's FMINE-REF-106).
- **Lengths:** Karney geodesic on GRS80, in i64 mm. NARN `MILES` is retained as a source claim and checked: the receipt fails if the geodesic length differs by > 0.5% on more than 1% of arcs (FACT baseline: p99 0.27%, EV-017).
- **Local geometry** (snapping, offsets, curvature): an ENU tangent plane per link, with deterministic trig (`det::` functions) for D0/D1 replay. No PROJ (E044). `fmine-crs` UTM/Helmert is lifted only if a projected output format needs it.
- **Vertical:** `VDatum` is tagged. Grade is computed only within one vertical datum. Cross-border grade needs a registered transform.
- **Linear referencing:**
  - an `Lrs` is per (party, subdivision, epoch);
  - an `LrsRoute` is a sequence of link legs;
  - an `LrsCalibration` is a *claim* fitted from NTAD posts, Form 71 MPs, bridge `Rail_MilePost`, Form 54 MPs, NRWN marker posts (Canada) and ATTRAPI placa kilométrica (Mexico, km);
  - equations (MP discontinuities) are explicit;
  - the twin's own internal coordinate is always (link, s). MP is a derived view.
- **Units:** statute miles (US, CA railway mileage) and kilometres (MX) are distinct types. The US survey foot appears only on import of legacy state-plane data [U: retired by NGS at end of 2022].

### 9.7 Hidden attributes: identifiability catalogue (DESIGN; classes are HYPOTHESES until T-004 and T-005)

| Attribute family | Admissible sources (lane) | Support / additivity | Class (US main · CA · MX) | Representation |
|---|---|---|---|---|
| Route geometry and topology | NARN, ATTRAPI (Open); OSM (SA) | Link / — | I · I · I | Observed |
| Lifecycle status and dates | NARN NET (undated), STB AB/FD dockets (dated) | Span / categorical | I (state), II (date) | Observed with censored valid time |
| Rights and roles | NARN RROWNER/TRKRGHTS (role-unspecified), STB dockets, ATTRAPI concessions | SpanSet / relation | I (holder), II (role, kind) | `Right` with `RoleSet::AnyOf` until refined |
| Main-track count | NARN TRACKS (stale? AN-004), Form 71 points (Open); OSM parallel mains (SA) | Span / ordinal-min | I/II · II · II | Observed; 9% Iowa disagreements → `Conflicted` |
| Passing sidings (presence, ends, usable length) | NARN S + junctions, Form 71 siding counts, R-1 700 totals (Open); OSM `service=siding` (SA) | Span pair / length extensive | II · II/III · III | Observed geometry + Constrained length + Latent usable length |
| Crossovers on multi-track | R-1 700 totals (Open); OSM switches (SA) | Point / count extensive | III (Open) · III · III | Latent with an aggregate constraint |
| Yard tracks | NARN Y (track-level, partial), NTAD Yards, EP 724 dwell (Open); OSM yard (SA) | Facility / — | II · II · III | Observed layout + Latent capacity (bowl tracks, hump rate) |
| Timetable (max authorized) speed | Form 71 points (99.7% populated in IA), Form 54, R-1 720 average, 49 CFR 213.9 caps (Open); OSM `maxspeed` **quarantined** (EV-012) | Span / intensive (time-weighted harmonic) | II near crossings, III between · II · III | PointSample constraints → change-point latent |
| Track class | Form 54 points, state DOT GIS, Implication(speed ≤ class cap) (Open); OSM class **quarantined** | Span / ordinal-min | II/III · III · III | Latent with constraints |
| Control method (CTC / ABS / dark / PTC) | Form 71 signalization, Form 54 method of operation, PTC-mandated lines (Open); OSM `railway:ctc` **quarantined** | Span / categorical | II near crossings, III elsewhere | Latent |
| Signal and block layout | none (Open); OSM `railway=signal` nodes as physical objects (SA, sparse: 24,995 US) | Point / — | **III** · III · III | NonIdentifiable → gym scenario axis only |
| Train counts / density | Form 71 day/night trains, Form 55 county train-miles, EP 724, R-1 720 classes, WSDOT FGTS, EPA NEI proxy, EIS dockets (Open) | Span / extensive (train-miles) | II (counts), II/III (tonnage) | Latent; observation operators onto aggregates (U01 belongs to B4, data calibration and truth signal) |
| Grade | 3DEP lidar (Open, Measured) | Span / intensive | I (US) · II (HRDEM partial) · II/III (INEGI 15 m) | Derived from Measured |
| Curvature | NARN is too coarse (70 m vertex spacing, EV-017); NAIP digitizing (Open); OSM (SA) | Span / intensive | III (Open from NARN) · III · III | Latent unless digitized |
| Double-stack clearance | 2021-copy `IM_RT_TYPE`/`DBLSTK` (Open, vintage ≤ 2023, EV-015) | Span / categorical | II (stale) · III · III | Observed historical claim + Stale |
| 286K capability | State rail plans (Open/state) | Span / bool | II (some states) | Observed where digitized |
| Rail section, ties, ballast (materials) | none at span level; R-1 721/722 historical aggregates | Span / categorical | III | Latent referencing `MaterialRef` (frankensim matdb manifest id, lift-only; E024 gaps) |

Render rule **G-NET-STATE** (H-005's surviving form):
- a `Record` view shows the knowledge state (`NonIdentifiable`, `Unknown`, `Conflicted`, `Stale`) *instead of* a number;
- a class II latent shows an interval with its κ and holdout id;
- a class III latent shows "scenario parameter: not estimable from admissible data".

Agents receive the same structure through MCP (agent-legibility, E002).

### 9.8 Licence segregation rule (DESIGN; normative)

- **LIC-1 Lanes.**
  - `Open`: US public domain ∪ attribution-only licences (CC BY 4.0 ATTRAPI, OGL-Canada NRWN/ORWN, Iowa DOT CC BY). Attribution obligations are a set on each claim.
  - `ShareAlike`: ODbL (OSM, and Overture rail, which derives from OSM per R5).
  - `Private(partner)`.
  - Two ingest-time classes never reach any lane: `Excluded` (E093), refused at ingest, and `Quarantined`, held at admission pending a decision.
- **LIC-2 One-way references.** ShareAlike and Private stores may reference Open ids. Open schemas cannot hold ShareAlike or Private ids (type-level). Stores are separate files (e.g., `open.fsqlite`, `odbl.fsqlite`, `private/<partner>.fsqlite`; engine choice is OPEN-NET-11).
- **LIC-3 Taint by read-set.** An artifact's lane is the join of the lanes the *producing principal could read*: a recipe's declared input manifest, an agent session's capability set, or a human attestation session's visible layers. It is not just the lineage of the values used. This covers EV-013's comparison and selection channel.
- **LIC-4 Feature-type purity for publication.** Every feature type in a published Open layer is entirely Open-sourced. A published ShareAlike layer ships under ODbL with its derivative database or its method. Recipes are content-addressed, so the method can always be offered (ODbL 4.6 reading: OPEN-NET-12).
- **LIC-5 No comparison-based curation in the Open lane.** Inclusion, exclusion, QA rejection and conflict resolution of Open records may not consult ShareAlike data. Open-lane attesters work in an Open-only viewer.
- **LIC-6 No Private ∧ ShareAlike in public.** Such artifacts are `InternalOnly`. Export, MCP and report paths refuse them.
- **LIC-7 Fitted parameters inherit their training lane** (mining INV-007's code-taint rule). A prior refit on OSM produces ShareAlike realizations.
- **LIC-8 Metrics-only exception.** A scalar quality metric comparing Open outputs with ShareAlike data is a terminal ShareAlike artifact. It can be reported with ODbL attribution, but no Open recipe may read it. KILL-NET-5 can revoke this exception.
- **LIC-9 Admissibility of OSM tags: "admit what imagery or the ground can see".**
  - Admitted: geometry, `railway=*`, `service`, `usage`, switches, signals as physical objects, crossings, bridges, tunnels, `name`, `operator`.
  - Quarantined: `maxspeed*`, `railway:track_class`, `railway:ctc|atc|ptc|etms`, `railway:traffic_mode`, `railway:preferred_direction` and any tag whose `source*` cites an ETT, track chart, special instructions or bulletin (EV-012, E093). This holds pending owner decision OPEN-NET-2.
- **LIC-10 Gym scenario families.**
  - `open` scenarios are publishable benchmarks: Open carrier plus synthetic micro from the Open BeliefSpec.
  - `sharealike` scenarios are publishable under ODbL.
  - `private` scenarios are internal only.

  The family is computed from the receipt lane and never declared by hand.

### 9.9 Conflation pipeline and quality gates (DESIGN; thresholds are TARGETs with today's Iowa baseline)

| Stage | Lane | Inputs → outputs | Gate (pass criterion) | Iowa baseline (FACT) |
|---|---|---|---|---|
| S0 Mirror | all | Releases → immutable blobs with manifest {url, retrieved_at, sha256, licence, published, data_edit, rows} | G-NET-SRC: 100% manifests; unexplained row delta ≤ 5% vs previous release; `Excluded` sources unreachable | — |
| S1 Carrier | Open | NARN all-NET arcs and nodes (+ ATTRAPI for MX) → anchors, links, footprints | G-NET-CARRIER: geodesic vs `MILES` ≤ 0.5% on ≥ 99% of arcs; footprints cover 100% of NARN length; no zero-length links; parity projection reproduces release bit-exactly | `MILES` p99 0.27% |
| S2 Lineage | Open | Previous carrier + new release → `LineageEvent`s | G-NET-LIN: ≥ 99.5% auto-resolved; rest attested within 2 weeks; 0 orphan claims (PO-NET-3) | 2021→2026: 98.3% persist, 1.2% reclassify, 0.18% split-replaced, 0.31% unresolved |
| S3 Party | Open | FRA owner codes, STB FD decisions → `Party` with timed marks | G-NET-PARTY: crossing ↔ span holder consistency ≥ 95% | 59.6% raw → 89.5% with 9 aliases |
| S4 Points | Open | Form 71, bridges, NTAD mileposts, Form 54 → PointRefs and claims | G-NET-PT: ≥ 97% snapped ≤ 30 m with party consistency; ambiguity ≤ 1% (≤ 5% in terminal areas); disagreements recorded as `Conflicted`, never overwritten; sentinels refused | 97.4% ≤ 30 m; 0.4% ambiguous; track-count agreement 91.1% |
| S5 LRS | Open | S4 MPs → `LrsCalibration` | G-NET-LRS: monotone ≥ 95% after equations; held-out residual p90 ≤ 0.05 mi | raw monotone 88.4% |
| S6 Cross-border + MX/CA | Open | ATTRAPI vía férrea, nodes, km posts; NRWN marker posts | G-NET-BORDER: all 32 international boundary nodes matched across; NARN MX main ≥ 95% covered by ATTRAPI | not measured (T-011) |
| S7 Micro (OSM) | ShareAlike | OSM admitted tags → MicroTrack, Turnout on Open spans | G-NET-OSM: ≥ 95% of `usage=main` length within 20 m of an Open M link; switch-to-span precision ≥ 95% on a hand-labelled sample (n = 200); every micro turnout of degree 3 | not measured |
| S8 Latent | Open (and SA if refit) | Constraints + priors → `NetworkBeliefSpec` | G-NET-IDENT: every family classed with κ on a holdout; class II 80% coverage in 0.72–0.88; κ > 0.8 → NonIdentifiable | not measured (T-004, T-005) |
| S9 Projections | per lane | Requests → graphs + receipts | G-NET-LIC (PO-NET-1) on every CI run; PO-NET-2 replay | — |

Map matching is deterministic. Candidate order is `(distance_mm, LinkId)`, and ties never depend on hash-map iteration.

### 9.10 Scale numbers (calculations in §6)

| Quantity | Value | Basis |
|---|---|---|
| NARN arcs / nodes | 302,774 / 250,204 | FACT (E080, W1) |
| Meso links (Open carrier) | ≈ 2.5 × 10⁵ | A-001 |
| Macro corridor links | ≈ 2.4 × 10⁴ (US 18,836) | A-002 |
| Micro elements (OSM, SA lane) | ≈ 0.9 × 10⁶ edges, ≈ 0.5 × 10⁶ nodes | E083 counts: ways + 2 × switches (consistent with E100) |
| Geometry | ≈ 3.1 × 10⁶ vertices ≈ 49 MB | A-003 |
| Point features (Open) | ≈ 4.5 × 10⁵ | E081 sums |
| Claims ledger at M36 | ≈ 3.3 GB data, ≤ 10 GB with indexes | A-004 |
| Source mirror at M36 | ≤ 15 GB | A-005 |
| Latent realization | ≈ 13 MB each; 100 ≈ 1.3 GB; regeneration ≈ 5 s | A-006 |
| OSM conflation | ≈ 4 s on 36 cores (TARGET) | A-008 |
| In-memory meso graph | 2.5 × 10⁵ × 256 B ≈ 64 MB | DESIGN |

Consequence: the network twin is *small*. Unlike Strata, scale does not drive design here; licence, identity and epistemics do.

### 9.11 Crates (DESIGN, provisional `frr-` prefix)

| Crate | Responsibility |
|---|---|
| `frr-net-types` | Ids, `NetTime`, `GeoPoint`, `Lane`, `EvidenceClass`, `KnowledgeState`, `NetClaim`, `AttrState`; std-only |
| `frr-geo` | Karney geodesics, ENU, fixed-point canonicalization, datum tags; deterministic trig |
| `frr-net-mirror` | Source adapters (ArcGIS REST paging at 2,000, Socrata SODA, OSM PBF filter, manual-drop ATTRAPI), manifests, weekly poller |
| `frr-net-carrier` | Anchors, links, footprints, NARN parity, lineage |
| `frr-party` | Parties, timed marks, succession |
| `frr-rights` | Rights relation, role sets, instruments (dockets, titles) |
| `frr-lrs` | LRS routes, calibration, equation detection |
| `frr-net-conflate` | Point snapping, map matching, gates |
| `frr-net-latent` | `NetworkBeliefSpec`, constraints, change-point priors, keyed sampling (lift fs-rand Philox), realizations |
| `frr-net-project` | Macro/meso/micro/parity projections, receipts, lane ceilings |
| `frr-lic` | Lane lattice, read-set capability manifests, firewall CI harness (T-003) |
| `frr-gen` | Synthetic railroads with sealed truth (after `fmine-gen`, E015): full micro truth sampled from the Open BeliefSpec for gym scenarios |

### 9.12 Proof obligations, gates and kills

**Proof obligations**

| ID | Statement | Verification |
|---|---|---|
| PO-NET-1 Licence firewall | For every Open artifact, its Merkle root is identical when ODbL and Private stores are absent and when their contents are randomly perturbed | CI metamorphic test + mutation fixture (T-003); runs from M0 |
| PO-NET-2 Replay determinism | Same mirror manifests + recipe versions + attestations + seed ⇒ identical carrier, claims and projection roots (D0 for carrier and claims; D1 for float projections) | Golden hashes on two machines |
| PO-NET-3 No orphans | After each release, every claim on a prior link resolves to a current span or an explicit `Retire` | Ledger check in S2 |
| PO-NET-4 Span-transfer conservation | Length and track-miles are conserved within 1 mm per link across split and merge | Property test |
| PO-NET-5 No synthetic leakage | No `Realized<T>` reaches a `Record` view or an export as a non-Synthetic claim | Type-level + golden test |
| PO-NET-6 State rendering | Queries on NonIdentifiable, Unknown or Conflicted attributes return the state, never a number (G-NET-STATE) | MCP and TUI contract tests |
| PO-NET-7 Censored valid time | A release-diff-derived claim has an `Exact` valid bound only if it cites an instrument | Ledger lint |
| PO-NET-8 No colour laundering | Composite colour ≤ weakest input; Form 71 ↔ NARN agreement cannot promote colour until AN-002 is resolved | Property test (fs-evidence `compose` lifted) |
| PO-NET-9 Admissibility | No Excluded or Quarantined input appears in any artifact's read-set | Manifest check |
| PO-NET-10 Constraints honoured | Every realization satisfies hard aggregate constraints (e.g., R-1 schedule 700 totals) within declared tolerance | Sampler property test |
| PO-NET-11 CRN under lineage | After a split, paired draws on spans outside the split keep correlation ≥ 0.99 | Paired-realization test |

**Gates**

| Gate | When | Pass criterion | On fail |
|---|---|---|---|
| GATE-NET-LIC | Every CI run from M0 | PO-NET-1 holds; the mutation fixture fails as designed | Block merge |
| GATE-NET-SRC | M0 + 1 month | Mirror and poller live for all Open sources; ATTRAPI manual drop recorded | Fix before S1 |
| GATE-NET-CARRIER | M1 | S1 gate; North-American carrier build ≤ 10 min on one 36-core host (T-009) | Profile; restrict to US for M1 |
| GATE-NET-PT | M1 | S4 gate in IA, NC, WA, IL (T-002) | Per-state `Conflicted` labelling; no published speed or trains layer for failing states |
| GATE-NET-LRS | M2 | S5 gate (T-007) | MP views marked `Estimated`; agents get (link, s) only |
| GATE-NET-LIN | Each NARN release | S2 gate | Hold the release ingest; human queue |
| GATE-NET-IDENT | M3 | T-004 and T-005 done; every family classed | Classes default to III (conservative) |
| GATE-NET-OSM | M3 | S7 gate per country | KILL-NET-3 for that country |

**Kills**

- **KILL-NET-1 (H-003 complexity).** At the end of M1, the ledger and projection path cost more than 2× a flat FRAARCID table for the same M1 deliverable (delivery log), *and* no M1–M3 deliverable needs cross-release identity or sub-arc spans. Action: collapse to flat FRAARCID-keyed tables plus a release-diff log (H-001 + H-011). Licence lanes are kept regardless.
- **KILL-NET-2 (footprint-by-ID).** Any NARN release has FRAARCID Jaccard < 0.90 against its predecessor (renumbering). Action: geometric lineage becomes primary for that release.
- **KILL-NET-3 (OSM micro).** In any country, micro precision < 90% or `usage=main` coverage < 80%. Action: the micro projection there is synthetic (`frr-gen`, Open lane), not OSM.
- **KILL-NET-4 (estimates).** An attribute family has κ > 0.8 on its holdout. Action: it is never rendered as an estimate. It is a scenario axis only.
- **KILL-NET-5 (metrics exception).** The owner or counsel holds that OSM-comparison metrics are themselves a share-alike problem. Action: LIC-8 is removed.

### 9.13 Galaxy-brain cards

**GB-NET-1 · Which key survives a release?**
- **Equation.** Expected silently orphaned claims after *k* yearly releases with raw-key joins: O = N · (1 − (1 − p)^k). With lineage: O' = N · p_topo · (1 − ρ_res).
- **Substituted.**
  - p is the measured re-ID rate: 0.087–0.136 %/yr (A-010). N = 4.24 × 10⁶ NARN claims; k = 3.
  - O ≈ 4.24e6 × (0.0026 to 0.0041) ≈ **11,000–17,000 claims** joined to nothing.
  - With ρ_res = 0.995: **≈ 55–85**, all in a human queue.
  - Separately, 8% of owner values change in place with no date (EV-004). A raw-key table records the new value as if it had always held.
- **Intuition.** FRAARCID is an excellent footprint, so the measured persistence is good news. What sinks raw-key designs is undated change and meaningless splits, not ID churn.
- **Assumptions.** Future churn resembles 2021→2026 US M/I. The Canadian and Mexican blocks behave alike.
- **What would flip it.** A renumbering release (KILL-NET-2) makes geometric lineage carry everything. A measured new-junction rate above the re-ID rate means links, not arcs, become the churn driver (T-001).

**GB-NET-2 · Store or regenerate latent realizations?**
- **Equation.** S = N_lat · R · b; T = N_lat · R · c / P.
- **Substituted (illustrative, A-006).** N_lat = 8.3 × 10⁵, R = 100, b = 16 B → **1.3 GB**. With c = 2 µs and P = 36 → **4.6 s**.
- **Intuition.** Both are cheap, so mining's storage argument (4 TB) does not transfer. Regenerating still wins, because a stored realization looks like data. Every stored copy is a chance for synthetic signal blocks to leak into a "record" answer (loss #1).
- **Assumptions.** Sampling is direct and constrained, not MCMC. Constraints are mostly bounds and sums.
- **What would flip it.** Constrained sampling needs MCMC (c ≈ 1 ms → T ≈ 40 min). Then each *published* gym scenario pack stores its realizations, sealed and lane-labelled, and still never enters a record view.

**GB-NET-3 · Share-alike is reachability, not proportion.**
- **Equation.** taint(v) = ⋁_{u ∈ reads(v)} taint(u). The tainted fraction is |Desc(s)| / |V| for the first ODbL read *s*.
- **Substituted (illustrative).** A 9-stage pipeline with ~40 artifacts, where one recipe at S4 reads OSM "just to reject bad crossing snaps". Every artifact from S4 onward is tainted, ≈ 30/40 = **75% of the twin**, including the Open speed and trains layers meant for public M1 products. This is exactly the guideline's "based on comparison" example (EV-013).
- **Intuition.** One convenience read early in the pipeline converts the public product into an ODbL product. The firewall must sit at the *read capability* of each recipe, and it must be tested by deletion (PO-NET-1).
- **Assumptions.** The OSMF guideline reading (A-011). Read-set taint, not value lineage.
- **What would flip it.** Legal advice that small QA comparisons are insubstantial. Even then, the design keeps them terminal (LIC-8).

**GB-NET-4 · Identifiability decides whether a number may be shown.**
- **Equation.** κ = σ_post / σ_prior; n_eff = n / (1 + (n − 1)ρ); σ_post ≈ σ_rep / √n_eff when the prior is much wider.
- **Substituted (illustrative).**
  - Trains per day on a link with n = 6 Form 71 crossings, report CV σ_rep = 0.4, ρ = 0.5 (same reporter, same vintage): n_eff = 6/3.5 = 1.71, σ_post ≈ 0.31. Against a prior CV of 1.0, **κ ≈ 0.31** (class II: show an interval).
  - Block-signal positions with no admissible observation: **κ = 1.0** (class III: show "scenario parameter").
- **Intuition.** The same twin is honest about trains and silent about signals. The gym then trains policies across the signal prior, not on a fake estimate of it.
- **Assumptions.** ρ and σ_rep are unmeasured (A-007). The prior is not tuned on the holdout.
- **What would flip it.** A design partner (U05) or an admissible public signal source raises regional κ for signals. The class is per region, so it updates per region.

### 9.14 OPEN items (cheapest resolving step)

- **OPEN-NET-1 — Historical NARN releases 2016–2025.** Search the DataLumos and Source Cooperative HIFLD mirrors and BTS NTAD past releases for NARN copies. Run T-001 on each.
- **OPEN-NET-2 — Owner decision on OSM operating tags (LIC-9 scope).** Run T-010 (1 day), then the owner rules: quarantine all, admit those with benign `source*`, or exclude.
- **OPEN-NET-3 — Upstream licence of NARN's Canadian and Mexican portions** (AN-006). Read the full FGDC lineage metadata of the NARN item; if silent, ask FRA's GIS office.
- **OPEN-NET-4 — CC BY 4.0 inside an ODbL derivative database.** Avoid the question: ATTRAPI stays Open. Mexico's ShareAlike micro uses OSM only, positioned on Open spans by reference.
- **OPEN-NET-5 — NET=S completeness and sub-4,000-ft chains** (AN-001). A NAIP check of 10 short and 10 random chains in Iowa.
- **OPEN-NET-6 — Is TRACKS maintained?** (AN-004) Check five documented 2021–2026 double-track completions.
- **OPEN-NET-7 — ATTRAPI ID stability and Mexico's vertical datum.** Manually download the 2024 and 2025 RFN vintages; diff the IDs.
- **OPEN-NET-8 — Party succession sources without Railinc.** Compile from STB FD decisions plus the FRA owner-code list (T-008).
- **OPEN-NET-9 — Which resolution do the first gym use cases need?** (E067 #1 ETA and missed connections sits mostly at terminal and connection level.) B2 (simulation kernel) states fidelity per use case. T-006 follows.
- **OPEN-NET-10 — Canadian LRS.** NRWN marker posts are 2019 vintage (E089). Test calibration on one CN subdivision against Form-71-equivalent Transport Canada crossing mileages.
- **OPEN-NET-11 — Storage engine.** fsqlite (R-tree, MVCC) is the default. frankengraphdb stays kill-gated as in mining (R4). The plan's substrate section decides it. Requirements from this pass: bitemporal filters, R-tree on link bounding boxes, separate files per lane.
- **OPEN-NET-12 — Legal review of LIC-3/4/8 and of the ODbL 4.6 "method" reading.** One counsel memo before the first public ShareAlike release. No public ShareAlike release happens before it.
- **OPEN-NET-13 — AN-002 co-registration.** Check 20 crossings against NAIP.

---

## 10. Residual risk and self-critique

**Where I am least sure.**
1. **Representativeness of the Iowa sample.** One flat, Class-I-dominated state supplied every conflation baseline (97.4% / 0.4% / 91.1% / 88.4%). Terminals (Chicago), mountain territory, the Northeast Corridor, Canada and Mexico may differ sharply. T-002 and T-011 exist for this.
2. **The old NARN copy** is a US main/industrial subset of uncertain vintage (2021 by name, 2023 by edit stamp). Lineage classes used a 20 m coverage heuristic. 299 of 487 vanished arcs stayed ambiguous because successors outside the subset were not fetched. The churn rates in A-010 are bounds, not measurements of the full network.
3. **Link stability is asserted, not measured.** Junction-anchored links absorb digitizing splits (EV-006), but every new spur turnout splits a link. I measured arc churn, not junction creation. If North American industrial development adds junctions faster than NARN re-IDs arcs, H-012's advantage over H-011 shrinks to span handling alone.
4. **The identifiability classes are reasoned, not measured.** The κ values in GB-NET-4 are illustrative. Form 71 report error and correlation (A-007) are unknown. If Form 71 trains-per-day is stale and correlated enough, even train counts drop to class III, and U01 gets worse.
5. **The licence design is conservative by construction.** Read-set taint may over-taint (EV-025). Quarantining OSM operating tags discards real value. I chose the error that costs delay (loss #6) over the error that costs contamination (loss #4). The owner may weigh them differently.

**What a hostile reviewer from another model family would attack first.**
- *"You built a bitemporal claim ledger for a dataset that changes 1–2% a year."*
  - Partly fair. The answer is that the M1 needs are spans (points on lines) and licence lanes, not churn. KILL-NET-1 makes the fallback explicit and measurable.
- *"Meso is a fudge: real capacity needs signals, and you have declared signals unknowable."*
  - Correct, and it is the point. The twin will not pretend. Capacity questions run on realizations across the signal prior, and conclusions must be robust across it, or they are reported as prior-sensitive. T-006 tests whether meso even ranks corridors correctly.
- *"The firewall test proves recipes are clean, not that people are."*
  - Agreed. Human curation is the softer channel. LIC-3 and LIC-5 tie attestation lanes to the viewer's visible layers. That is enforceable only in our own tools, and people can still look at openrailwaymap.org in a browser. Residual risk: process, not code. It is mitigated by keeping Open-lane curation rules mechanical (thresholds, not judgment) wherever possible.
- *"Form 71 and NARN agree because one was built from the other."*
  - Possibly (AN-002). The design refuses to promote colour on that agreement until checked against imagery.
- *"Mileposts are the industry's real coordinate. Making (link, s) primary alienates railroaders."*
  - The MP view is always available as a derived, calibrated projection. The internal coordinate must survive milepost equations and re-mileposting, which MP-as-key cannot.
- *"Excluding ETT-sourced OSM tags is inconsistent with using Form 71 timetable speeds."*
  - No. Form 71 is a railroad's own filing to a regulator, published by the government. An ETT copied into OSM is a proprietary document redistributed without the owner's consent (E093).

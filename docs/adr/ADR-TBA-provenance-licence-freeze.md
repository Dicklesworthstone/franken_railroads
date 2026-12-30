# ADR-TBA — Waybill provenance and licence schema v1

**DESIGN · BD-0028 · 2026-12-26.** This decision fixes the contract for registry
authors, readers and Gauge. BD-0031 owns the separate GATE-SRC-FREEZE decision.
The v1 declarations below come from revision
`c853324e684a955f64d711fab2e53ed66cf801ad`. The declaration sources are
unchanged at filing.

## Decision and ownership

Keep three questions independent. Registration computes **admissibility** for a
version of a source. **Custody** follows the lane of the bytes and all readable
inputs to a derived artifact. **Publication** requires review of that particular
output, audience and closure. A reader with access still needs an eligible cut.
An eligible observation can still be ineligible for publication.

- `frr-core::lane` owns the wire identities, `LicenceLane` and `Taint`.
  `frr-core::refusal` owns `RefusalBasis`. The §31 registry owns the refusal
  fields. RC-210 is the single source-refusal code for exclusion at registration.
  Gauge can read these vocabularies without a dependency from `frr-claim` to
  `frr-src`. The locked dependency closure must preserve that separation.
- Waybill owns registration, immutable acquisition, interpretation, reader
  admission and release. `Fetcher` acquires the bytes. `Parser` derives canonical
  rows under a versioned contract. A real acquisition and a synthetic origin
  remain distinct even if their report bytes agree.
- Freeze all eight drift dimensions. A schema comparison alone cannot establish
  identity, granularity, semantics, units, vintage, location or restamping.
  A release binds members to their admission results, readers and joint cut.
  The role plan fixes each use and its holdouts before the method sees outcomes.
- `Taint::join` unions attribution IDs and Private scopes and takes the logical
  OR of ShareAlike. A nonempty set of Private scopes puts the artifact in Private.
  Otherwise the ShareAlike bit selects ShareAlike, with Open as the remaining
  case. Only an empty scope set and a clear bit allow `publishable_open`.
  Attribution obligations survive every join.

## MF-2 evidence cut

Pin the record anchor, exact `SourceEntry` and `Interpretation` versions, the
`RolePlan` and the requesting principal's delivery cursor or dated visibility
relation. Every consumed dependency must be admitted at the anchor **and**
visible to that principal by the requested cut. Enforce this before a cache read
as well as before a cold read. A superseded grant confers no access.

A cursor binds the principal, generation and committed delivery revision.
At the same timestamp, revision 5 remains out of scope at cursor 4. For a
dated cut, resolve that principal's dated visibility by the cutoff. Missing
or incompatible visibility evidence requires RC-250. See the
[per-principal decision](ADR-TBA-per-principal-availability.md) and
[visibility contract](../contracts/mf2_visibility.md).

Gauge assigns a claim's first-known stamp at its own durable admission.
`retrieved_at` records acquisition. Substituting it for admission would backdate
the claim. A capability that went unused still affects taint without delaying
first knowledge.

## Licence rules

The [enforcement map](../../registries/lic_enforcement.toml) gives the exact
source files. Pending work remains a requirement. A declaration here confers
no evidence that a pending check has run.

| Rule | Normative requirement | Enforcement |
| --- | --- | --- |
| LIC-1 | Keep Open, ShareAlike and Private custody separate. Carry attribution as a set in every lane. Refuse excluded sources at registration. Hold quarantined sources outside the lanes, including those missing licence evidence. | `licence_floor`, `compute` |
| LIC-2 | Keep stores in separate files. ShareAlike and Private may reference Open IDs. Open schemas cannot hold restricted IDs. | `scan_lic2`, `lane_root` |
| LIC-3 | Join the full readable set of the recipe manifest, agent capabilities or attester's visible layers, including comparison and selection. Pin stores and scopes. A mixed Private join needs an authorized producer and recipients allowed by every scope. | `taint_of`, `ReadSet`, `check_mixed_scopes`, `Taint`. Pending PO-SRC-2 property and producer checks. |
| LIC-4 | Source each published Open feature type wholly from Open inputs. A published ShareAlike layer carries ODbL terms and its derivative database or reproducible method, subject to OPEN-NET-12. | Pending WP-42 export path. |
| LIC-5 | Restrict Open attesters to Open layers. Inclusion, rejection, QA and conflict resolution in Open cannot consult ShareAlike. | `Principal`. Pending WP-31 Cab viewer modes. |
| LIC-6 | Treat a Private and ShareAlike join as internal only. Refuse it at export, MCP and report boundaries with RC-330. | `internal_only`. Pending WP-42 boundaries. |
| LIC-7 | Fitted parameters inherit their training lane. A prior refit on OSM makes its realizations ShareAlike. | `InputManifest` |
| LIC-8 | Allow a scalar comparison with ShareAlike only as a terminal ShareAlike metric. Deny it to Open recipes. KILL-NET-5 may revoke this exception. | `for_principal` |
| LIC-9 | Allow observable OSM physical features in ShareAlike. Quarantine operating tags such as track class, speed and train control, and tags sourced from timetables, track charts, instructions or bulletins. Only the scoped T-NET-10 census may read quarantined fields and its count report is terminal. | `RegistrationContext`. Pending BD-0325.1 parser split and PO-NET-9. |
| LIC-10 | Derive the gym family from the projection receipt lane. An Open carrier with synthetic micro detail may form a publishable benchmark. Keep Private internal and block ShareAlike publication under OD-04 until that decision changes. | Pending §12 projection receipt. Ownership remains HYPOTHESIS. |
| LIC-11 | Review the actual export and its complete readable dependency closure. List each source's licence and attribution text. Refuse release if any member cannot be published in the target lane. | Pending WP-42 export and PO-SRC-8 dry run. |

## Additive-field rule

An addition must preserve every old record and decode it to the same meaning.
Append a field only with an explicit recorded default. For an appended named
`Option<T>` field with `#[serde(default)]`, the v1 default is `None` (no
observation). Every other default needs review and a recorded decoding rule.
Add an enum variant only if no existing record can denote it. Check aliases,
discriminants, catch-all variants and the actual wire format before adoption.

Never remove, rename, reorder or retype a field, change a default, remove or
rename a variant, or change an existing name's meaning in place. Incompatible
changes require a new major type version, a new ADR and a migration that
keeps old records readable. A `SchemaVersion` minor bump for a source may
only add columns. Changing a `SchemaContract` mints a new `SourceEntry`
version. Never edit a `Snapshot` or its acquisition bytes. Re-canonicalizing
the same acquisition creates a new `Interpretation`. Split parsers by schema
version when consumers need different canonical tables.

The r7 design for BD-0361 at M2 illustrates an additive extension with
`PublisherVersion`, `PublisherRelease`, `SourceVersionCandidate`,
`VersionBridge`, `ZoneCrosswalk`, `Allocation` and `PriceBasis`. Revisit
the schema before GATE-SRC-FREEZE if Yard Check or Fieldbook needs a role
or slice that the current plan cannot express. A change to thresholds,
support or denominators after seeing results needs its own ADR and new gate
version under §40.1.

BD-0072.1 extends the table before GATE-SRC-FREEZE with the sixteen
`frr-src::drift` declarations: the detector inputs and outputs, the frozen
`Thresholds` that `DetectorSetVersion` digests, and the `DetectorReport` that
carries the relocation action and BD-0030's row delta beside the unchanged
`DriftVerdict`. No existing row changes. The extension awaits review with
BD-0072.1, and the pinned table digest moves with it.

## Open decisions

- **CC0 decision — rejected for v1.** The frozen `Licence` has no `Cc0`
  variant. For SRC-US-016, preserve the CC0 1.0 evidence for separate review.
  Do not relabel it as a US public-domain source or grant publication through
  an unrelated licence. A future variant requires a reviewed mapping.
- **OPEN-SRC-4** and **OPEN-NET-12** remain unresolved. Keep LIC-7's conservative
  inheritance and LIC-4's export review while the derivative status of fitted
  artifacts and the offered method are under review.
- **OPEN-SRC-6** remains open. Sources with unchecked texts stay quarantined.

## Reading the freeze

`cargo xtask adr-freeze-check` reads the live module tree, including the optional
fetcher. Each row names the declaring crate and module. Numbers are tuple field
positions. A dash denotes a declaration without named fields or variants.
Methods on `Taint` and the `taint_of` implementation are part of this contract.

Each SHA-256 covers the Rust declaration printed from parsed `syn` tokens with
`quote`, including field types, order, visibility, wire attributes and variant
payloads. The checker normalizes trailing commas on named structs and enums.
For a generated identifier it binds the generator body and that identifier's
argument. It checks a proposed addition against the original v1 declaration
after projecting away only permitted trailing additions. New public types
require an explicit inventory review. Documentation changes trigger human
review for changes of meaning. Structural compatibility alone cannot prove
semantic equivalence or the behavior of a custom decoder.

## Frozen declarations

| Owner and declaration | Fields, variants or members | SHA-256 |
| --- | --- | --- |
| `frr-core::key::LegalCiteRef` | `0` | `6ae16e952094acee576cb29610e98eea468e1fe7810eec4c1aed5aa3b3ebc556` |
| `frr-core::key::PolicyRevision` | `policy, revision` | `0f29d0e5bb2fb9b537bd76332024678c72f0e73129b7f66b9bced09e5434f44d` |
| `frr-core::key::Sha256` | `0` | `b482f3e724823b76588d539b1fa80bf28f3cbe7eff54f8998b3d803c6e8cca7e` |
| `frr-core::key::SnapshotId` | `0` | `12672abc461a03c81630f094f19b6b286a331dd537f78ca9b8a63f17bcb3c2ad` |
| `frr-core::lane::AttributionId` | `0` | `5ca4b492201f17cc99d4749eaa9e4f673c96cf3da4ef3d7cc1bfecfea41a4d49` |
| `frr-core::lane::LicenceLane` | `Open, ShareAlike, Private` | `9d862ea9906ebef89b97f85e851bf69afad5df432ceeb99446f2ede09f2793dc` |
| `frr-core::lane::PartnerId` | `0` | `ba484369dccbb5800558446b7645e112c01ba090973d7a1694cdc15a3a05b2bc` |
| `frr-core::lane::PrivateScope` | `Partner, Internal` | `15f870276924cca8463a19a3c8c3e7eec5734005fc96e76b3a11ecf43fec093d` |
| `frr-core::lane::RendererVersion` | `0` | `cdeea5e6003212a5f1b0de34887a7dc1e235381c2bcb040fd102bad3d26e8524` |
| `frr-core::lane::SchemaVersion` | `source, major, minor` | `05e3545f63914d5415772bb5098060c6af5d4b18f748ffcd762e2c67ef815eb1` |
| `frr-core::lane::SealedRunNamespace` | `0` | `10d89fa2e5c63a2f29e31c4faabe69f0fd286bd0dd5ccb3ce1b8b5cb6695c41e` |
| `frr-core::lane::SrcId` | `0` | `00538e7ff89880b62784ab66a3aa4964b8427b7f5443e28456b6abacc63ca757` |
| `frr-core::lane::SrcIdError` | `value` | `76226099799060202ca30286ae87c06e1f8c5d311355e50700b42cb10a12bcd3` |
| `frr-core::lane::SyntheticOrigin` | `world, renderer, run_namespace` | `a841266b98e90271cbb9a2d7c921980e766ff54bce6bfcee3ace77c0869e5eb5` |
| `frr-core::lane::SyntheticReport` | `origin, schema, reads, payload` | `308120d430bc73bfdad023b35471dab7905138ba2ba82929d8ece171f321100c` |
| `frr-core::lane::Taint` | `attribution, share_alike, private` | `1517b9e416e682d2dd24a0aa13210b1b9480a9dc9e17ad81db87f65cd3c53e40` |
| `frr-core::lane::Taint::lattice` | `new, attribution, share_alike, private, join, lane, publishable_open, internal_only` | `d0cac712fff57e14972c8750d831eef77c032188077f4e48a91d17e393e3d265` |
| `frr-core::refusal::ActorAnchor` | `anchor, delivered_at` | `5d05e1c68abc87bf66cb3c2363ba8f55d1bc7bc99b80e2bbc390e33b12f0fcf2` |
| `frr-core::refusal::Anchor` | `belief_rev, snapshot` | `7d1886eec42e0c4a85b6053c396b3bd1d6f3f9067cb0e069f3d705d7628adc91` |
| `frr-core::refusal::DisclosureChannel` | `Actor, Caller, ScenarioAuthor, Evaluator, Trainer, BugReport` | `7fa817a34bf1131d55705240484e19ebac97808037db6b067a457db9a552c2f0` |
| `frr-core::refusal::ExitCode` | `0` | `2456c78ae5513e65cd595ff67ad583c7b8f46b988b32916b28e8a155c7324a68` |
| `frr-core::refusal::ExitCodeSpecRow` | `code, meaning, codes_summary, override_codes` | `e1c5156b449ac3b2996de4d43bad4834190644b3dd6e2c83676708d8ad375538` |
| `frr-core::refusal::FamilySpecRow` | `family, hundreds, default_exit, description` | `e82fa5663f3a02b0bb620c16502c4156824f70e01eb5c641b3532909aa5a0bdc` |
| `frr-core::refusal::GeneratedArtifacts` | `catalogue_rs, exit_table_md, family_table_md, doc_md, surfaces_toml` | `3254790d1a804bcb9773939a3ed3a587e8bf40309c66ea8240b48aac7ca33cf1` |
| `frr-core::refusal::IntoNativeRefusal` | `map_refusal` | `8a57acb9139ae252a5dccadf2d1e127c25e45e4f531f0803cd82950ed1e3d8b4` |
| `frr-core::refusal::NativeErrorContext` | `fault, raw_upstream` | `cf80a78d22beda5b1c848e9c5da960c1c7bd29409c2a249487101f498d3f0a87` |
| `frr-core::refusal::NativeRefusalError` | `PendingRegistryReview, UnregisteredCode, PrivateOutcomeHasNoActorRefusal` | `efc0dbd50ca1835a90566ee383a6ed05788f5cd606a49f26507d3467d6bf3d2e` |
| `frr-core::refusal::NativeRefusalMapping` | `Registered, PendingRegistryReview` | `d0889af79964903f2b72e6deafdb223d2a1d492eb5fe41925f551294899e19ec` |
| `frr-core::refusal::ProposalPatch` | `schema, replace` | `671cffafb36c91325c1a4fecb71ef663bacecff1f5ee231adf1a95f08024131c` |
| `frr-core::refusal::PublicRefusal` | `code, binding_rule, visible_as_of, repairs` | `955ce363bbcbc8b43ab2ff55030452e7efd1748124946dfd46050ea2103ab8f5` |
| `frr-core::refusal::RankedRepair` | `reference, rank, proposal, why` | `d826bfaf8b87a11571fa3508a39c01dbe5326cc5c61dfd2dde5b188853d69215` |
| `frr-core::refusal::RcCode` | `-` | `13cdb9977f923ad38074610ce4bf8420c50e8fbd2e4694cc015de27a4d74f0cf` |
| `frr-core::refusal::RcFamily` | `Domain, Evidence, Authority, SafetySemantic, Integrity, GymProtocol, PrivateActuation, Qualification` | `21e1cc52139c226d1bc85e1008592a407ad74284d55f9e970505b3f83ef0c85e` |
| `frr-core::refusal::RcRow` | `code, family, meaning, exit, retry, contexts, disclosure, repair_schema, owner, sources` | `a18e8b4f09c58520201057f9a44297c76799042fa142ff3b11683737cc07cec5` |
| `frr-core::refusal::Refusal` | `code, exit, family, retry, message, binding_rule, as_of, basis, repairs, refs` | `5ba64aed92f2cc1f811e01bf7847b49ceea72d2d6684137865000e1a8aac7ac8` |
| `frr-core::refusal::RefusalBasis` | `Legal, Contractual, Proprietary, ProjectPolicy` | `e8a618dd59c5470c4de4e77ac4d92c3238cffb9795bbc321738ec27d1657206b` |
| `frr-core::refusal::RefusalCode` | `0` | `3c18cedcad0074bfe8e87275a943344bda54fec6206802427244d2150fdfdbf3` |
| `frr-core::refusal::RefusalError` | `InvalidCodeFormat, UnregisteredCode, ForbiddenExitCode, PrivateCodeDisclosedToActor, NonActorCodeDisclosedToActor, EmptyRuleRef` | `413ae0e109293385e6c2ede377070e2d6d6f414ef8a12b67574808a6107cc07b` |
| `frr-core::refusal::RefusalRegistry` | `schema_version, repair_schemas, families, exit_codes, tombstones, renumberings, reserved_blocks, rows` | `710400d2789d927d78d70507c7e417c5fd7fc08b9723c23e288271c087912a3c` |
| `frr-core::refusal::RefusalSpecRow` | `code, family, meaning, exit, retry, contexts, disclosure, repair_schema, owner, sources` | `0117f1a678f656ade1240f29caeef6b2aa94d80c607b0fdb28bda85c62337db5` |
| `frr-core::refusal::RegistryViolation` | `rule, detail` | `95c570d1e6588472c215e3ab6c4d6851dd4e82d5eebc13d881f257c77ad5f8d9` |
| `frr-core::refusal::RenumberingRow` | `from_label, to_codes, note` | `7e8c581fabbcbac64f515faddb03229be03ecb856ee73cffe1ff9e672df0bcb1` |
| `frr-core::refusal::Repair` | `reference, rank, proposer, dp, proposal, anchor, patch, why, est_effect` | `9d3fa68ba19f9841cd5554318ff658ce83b368f4ce344d2aad65712017bde9b7` |
| `frr-core::refusal::RepairRef` | `0` | `2acde947e2ca1adeabed16d22fa7cba654af3f98ab7ec6c58551f51492e6bd04` |
| `frr-core::refusal::RepairSchemaRow` | `id, kind, description` | `fd2f4d569862205cbce6d8dc70508bbd756e0839094ea1d20e743c035121ecc4` |
| `frr-core::refusal::ReservedBlockRow` | `start, end, family, owner, note` | `e1f27e035dd99f77f6a29c366b32b9f96aa5da51e2212adb27782c9abc8411fc` |
| `frr-core::refusal::RetryClass` | `Exact, AfterRefresh, After, Never` | `1df97c50adc82a2662fee926a60c88ab3c8dada9fdad31017e8a22f74d380a81` |
| `frr-core::refusal::RuleRef` | `0` | `cd94260a56579a91c166d6a80be2f8ab45f78fa209cd5847d3cbcf33d1fd17cc` |
| `frr-core::refusal::TombstoneRow` | `code, successor, reason, owner` | `9701426414f1397045c95757f173a4de8a0cd5a3d1597c3b22043589babc7088` |
| `frr-core::time::witness::RecordStamp` | `first_known_at, committed_at` | `512fc85bc7883d49980d2a0e243b514a355aa64f30f603887cc39a59b4e004ad` |
| `frr-src::admission::AdmissionError` | `DriftKindsMissing` | `ccdea015f5d80939458177c0945ed12702c3c42e9a10130a3978ac6226d36cca` |
| `frr-src::admission::AdmissionId` | `0` | `2a6a792d6b6520cbe641324c59fb1e171564c6d92627fbfd203435bffe6d5fb2` |
| `frr-src::admission::AdmissionParts` | `interpretation, drift, completeness, frozen_readers, roster, read_policy, anchor, origin, prev, uses` | `88092bd2e1aeda63049c7f41636ccc959ecef0274d52f7aadfaf9f20aade2d08` |
| `frr-src::admission::AdmissionReceipt` | `interpretation, drift, completeness, frozen_readers, roster, read_policy, anchor, origin, prev, uses` | `d64750372685862842f12ffb3a45a7c79e8422ffe38b041856cda6e3248f1923` |
| `frr-src::admission::CoherenceReceiptRef` | `0` | `4bd061aa9341b9bed1421a4bbac1a4b52ccb821e454ea3d34c1194732aee9ee3` |
| `frr-src::admission::EligibilityError` | `SyntheticOfferedAsReal, WrongNamespace` | `4c6f002b074ee7ce281eee8dbbe0f5cb86b28b424a3462afea23688c452972fc` |
| `frr-src::admission::ImportError` | `WrongScope, WrongSnapshot, Parse, WrongInterpretation, Admission` | `428fe391e5a1a89c6ae7e166bdbf962bfc3963de58fc6f621dea234e0bf5960b` |
| `frr-src::admission::MemberRole` | `NarnLines, NarnNodes, Form55TrainMiles` | `cc4d85ebaa4831f664f320ed8e67db24df87168aa0c315650b17923e1486d16b` |
| `frr-src::admission::OriginBinding` | `Real, Synthetic` | `1d0fc9d2e8066dd21ec6c72a76f222f73af1ec32ffdfb7701f6e1e24780d8e2e` |
| `frr-src::admission::ReadGate` | `admissions` | `0df8c90f6b008af6926d654147a599d5cef91f808b54b4175e33d8f293643600` |
| `frr-src::admission::ReadPolicyRef` | `0` | `95604e615ea320cde0b670ae5a5757b1a0b042446c4d7e3ef764fff47c88a769` |
| `frr-src::admission::ReadRefusal` | `Staging, NoAdmission` | `422ca52c3101cb678b8ab6469dcb52f7a16e038e29a2f9d1200145a51aa63446` |
| `frr-src::admission::ReadTarget` | `RealDefaultHead, RealCut, RealMonitor, Synthetic` | `6f4582e65042d26378e15c9a533cc76203b5bda655b989a1ddf2bea533bcb42f` |
| `frr-src::admission::ReaderRosterVersion` | `0` | `922ce7a6a4d9709a9cef8750dfc2bee72940b41e462950fc07725da8449af4c3` |
| `frr-src::admission::ReleaseSetContractRef` | `0` | `4aa22685db7245d30e04e1e8c4032d13ffb317910ffbe52507fee2d81b3bb72d` |
| `frr-src::admission::ReleaseSetId` | `0` | `47c47219fa186451fd0c0036f3c440ff2202e060d52360cc30ce907a1c3cbcc5` |
| `frr-src::admission::ReleaseSetManifest` | `contract, members, coherence, expected_predecessor, expected_roster` | `e2f3cbf2ca34f9945c847d0ae978f8ad63108225337949c48c34ef8a4e8180c9` |
| `frr-src::admission::SyntheticImport` | `expected, schema` | `7fd932765c3e010d14167c31ad8e768a4553db72a409099381441f9c9f3c8372` |
| `frr-src::check::AlarmScope` | `PerReference, SourceLifetime, SourceFamily` | `e9aa5a45aef980ccbf9fb1090ff3793cc6ce7645ff3f0634612989bc6dd5705b` |
| `frr-src::check::CandidateRef` | `Interpretation, ReleaseSet` | `485f474527c4ca858fd3000c72cd9d5c2c84e0c3d145ece877b2c62539b30f8c` |
| `frr-src::check::CodeVersion` | `0` | `d9f288eb14068d0fe1c84f21a5017a59ec36bec103f5f8d373e36b89f122527d` |
| `frr-src::check::Completeness` | `Complete, Partial, Unverifiable` | `dd05095a2749508ef51e8d3e04a92d8c672360a1e171af6d752e2f048cbf48e1` |
| `frr-src::check::CompletenessVerdict` | `expected, observed, disposition` | `974e552c4a83396ad31568c1d80cc78a063e6d077345363c108cd04574483ce2` |
| `frr-src::check::DetectorSetVersion` | `0` | `5343f85bdbfce34f3b0455cfa147f58a9cd1226d2f4f079242ece0242a701e80` |
| `frr-src::check::DriftCheck` | `Clear, Notice, Quarantine, Frozen, Relocate, StaleUnchanged, NotApplicable` | `ab67a37fcf4da56ae0adf48318471b5f137e3b53a8be9bebe7a67a6c5aed0fa4` |
| `frr-src::check::DriftKind` | `Schema, Identity, Granularity, Semantic, Unit, Vintage, Location, Restamp` | `58825b38ad689ad120fbd658455381877da12a26a560a48bd179597732318275` |
| `frr-src::check::DriftStat` | `value, threshold, reference` | `f5c114c7366d2086bafce57ca77b879fead2ac6be4d3c05fdc43dc79924bc5e6` |
| `frr-src::check::DriftValue` | `Count, Ratio, EValue` | `9b2c017a30464083f53ea4cab153d612d1e28131c63a43fbd3df4aaa05c1f8d8` |
| `frr-src::check::DriftVerdict` | `checks, detectors, semantic_mode` | `b3f5c532a27bb9b71745416f99440a01aae087a496fc667e8ffa81345ddc6c6f` |
| `frr-src::check::ExpectedExtentRule` | `MetadataRowCount, IdList, Pages, Periods` | `00c122860cc9958f6b269c177da4699525ba8f886e787447b36556b2fcc4ddc2` |
| `frr-src::check::ExtentDigest` | `0` | `c2eaea21cb9db1cd066a9ac153752f9d72014b84656107712f002af35333484e` |
| `frr-src::check::ExtentGap` | `Rows, Ids, Pages, Periods` | `6562a9a11bc015d98d0da02be131daa80b9f3914ddf22f147ebad9a703df04bc` |
| `frr-src::check::GranularityContract` | `field, support` | `c513cd7540f5ba361fc1108e638f548fc088b240128a4cd3b713dbc7401eda6b` |
| `frr-src::check::InvariantExpr` | `lhs, rhs, population` | `659b9e76e51e4a4988fc9f8e2d6f87846c83c4a0c6b3150e125351dfdd560ebb` |
| `frr-src::check::ReaderOutcome` | `Pass, Fail, NotApplicable` | `3e649b00217598fa7c2d7c6de212b3c8ab6a0cfabf66c348c0eac9e7915945fc` |
| `frr-src::check::ReaderRunRef` | `reader, version, applicability, fixture, candidate, outcome, receipt` | `a21579355bd170fa8c004673e950070b97acfbc6623b61ccb2acdb04adf8a7f9` |
| `frr-src::check::ReaderScope` | `sources, release_sets` | `1eb05a48122ccaa7f9cafbe10bfc2b15c43c460d5e4cea9ecc35684ed9203b1b` |
| `frr-src::check::RelTolerance` | `Ppm, PublishedRounding` | `46d88db0ecf5b506459c46138af66581d44014202fafd55061cd63c74879d7d1` |
| `frr-src::check::RowKindSpec` | `kind, discriminator` | `ef79df315a4547488cdbec59d098d2a471f45c7852991957822405430f04eeae` |
| `frr-src::check::SemanticMonitorMode` | `Heuristic, Calibrated` | `b3548befe3b2a8f13a85623d5f5ecae62d82d6f37221b26ddfec229466e4cf3e` |
| `frr-src::check::SemanticNull` | `strata, reference, delta0, allowance_micro, epoch, scope` | `8e6461dd22db65dbedb536c782892a275c155feeb91154c143e59cd2800c14db` |
| `frr-src::check::SemanticReview` | `FalseAlarm, PermissibleChange, ConsequentialChange` | `b2f0062ada22ef503cad26564a64d7d42770026afef7ed9afa46ae5fb2f0ad0a` |
| `frr-src::check::UnitInvariant` | `id, identity, support, tolerance` | `ada8bcf0e88f7ca714558f6d620ae7b01e5bc8a7c4019e94e1d3dc66f03b885a` |
| `frr-src::custody::AcquisitionDisposition` | `Complete, CompleteUnpinned, Partial, Failed` | `f81b15e242c566851b629c40f16da5545cf923937a62f5767630ce96ab7c10fe` |
| `frr-src::custody::AcquisitionManifest` | `source, entry_version, schema, retrieved_at, retrieval, raw, upstream, published, data_period, licence_evidence, lane, acquisition` | `46701a0cf9e33bced385f1c2c8ed84378df93c6bb15d61474d77eeb897e50fcc` |
| `frr-src::custody::CanonicalRow` | `key, row_hash` | `ee6e7d8350ea81a16e0a8918b96f18eb31b42db8ecc097a819d447cd8e40a0bf` |
| `frr-src::custody::CanonicalTable` | `rows, digest` | `7408a9febc262a7f1bc4e178ebc0c57a08c4e5c96f4a7124191588279161ec9a` |
| `frr-src::custody::DataPeriod` | `from, to` | `791807c21e66f1394ca01a4dbea1e88329c80024e0868ee36b880b6c11fc74ba` |
| `frr-src::custody::Interpretation` | `snapshot, parser, schema, canonical` | `ae5655008ec046e538852a18db7c0365af35b4182619b005e8fe658df3d2855e` |
| `frr-src::custody::InterpretationId` | `0` | `9a95cb5cbaf1b881885cf5823b2cb3a6aca190104ce220920e0ec780a3a89e13` |
| `frr-src::custody::LicenceEvidenceRef` | `Captured, IsEvidence` | `e6b6402d2394fc19b87929d231e3185d692b6f09f51e4221bb5c135d4e7d0dcd` |
| `frr-src::custody::ParserVersion` | `0` | `9858700cfcdbf1758f39d90558034d7a274f561e001725ab0ea4bf3cb9a9fd9f` |
| `frr-src::custody::Retrieval` | `Automated, Manual, Archive` | `87261491ae091ca84bc9007aa18950adfd18576a2772964ea94d57a21db9d094` |
| `frr-src::custody::Snapshot` | `id, manifest` | `eb61bff47141baf4504e6d61be8002dcd703383503abf7ffb501d5a9e97dce84` |
| `frr-src::custody::SnapshotIndex` | `blobs` | `5a5c79a984263021a1ef98b65559b3910abe98ddfb24e58a1a89424bbb221262` |
| `frr-src::custody::SourceRef` | `url, retrieved, digest` | `fa98af30bc4e1215716333569fa074e9aa38013332ecdbb16c1fe85f5c5969b2` |
| `frr-src::custody::TableDigest` | `0` | `a5fb25afabaf453de252629c17acd69e437117fb2c93ab31a49f9baaa17d2000` |
| `frr-src::custody::UpstreamMeta` | `ArcGisEditDate, SocrataRowsUpdatedAt, WdsReleaseTime, LastModified, Absent` | `dae87ba70ffc4834f5544334544b7b6717c8c5e4b9ff9f2efddaccf03d3c6a5a` |
| `frr-src::cut::Audience` | `Public, Scoped` | `db6ea928b4a3db368b75bc3beacc3af72140eab7b479a2ccea0f891ad95f409c` |
| `frr-src::cut::AvailabilityEvidence` | `OwnRetrieval, ArchiveCapture, PublisherRelease` | `df5d8a754ed51c4833a13cb176b2ebe4bc015891cc3bcbd71ca5a9074749cad8` |
| `frr-src::cut::AvailabilityWitness` | `snapshot, audience, available_by, evidence` | `9fa9b1bb57725b4f81d517be40875a784a953a2ac369d5acf75333054c8b0d82` |
| `frr-src::cut::CutBasisError` | `DatedInSimulation` | `120ccbf4a824917ce8a40723b1ed0419b192d91906e7a35110f2d2644159fe74` |
| `frr-src::cut::RelationError` | `RewriteRefused, StaleSupersedes` | `bdad180d5f263cfd635f9c106b1448e5923c47fc312d4e0445afc18aa75bcdf2` |
| `frr-src::cut::RelationLog` | `all, head` | `f9dbf01fcbd4888cd916df4ef3988e51a8d20b8f66eca72691af2e91221d99a9` |
| `frr-src::cut::ReportingPopulationRecipe` | `0` | `eded1118f0efeabc97176e1def8fc377a783cb59f05cba6b73211e2171016d7d` |
| `frr-src::cut::SeriesSegment` | `source, series, recipe, valid, predecessor, continuity` | `087bb45ef16eea7fa385347df61e2499b2e4f23b74840b7ce4fa2e42fcfcb057` |
| `frr-src::cut::VisibilityBasis` | `Cursor, Dated` | `a3815a3de996797499499e2bad1cff0d5495706e41527f2afaaffa80ebc3d82d` |
| `frr-src::cut::VisibilityRelation` | `principal, basis, grants, supersedes` | `b229d50a94dad3bb4979e1d3ef497a56e85ff60d33600a33ba44da436e890eee` |
| `frr-src::drift::Admitted` | `admission, view` | `dcb5d081cb70fa51ba76fb156a5a3ea40376bca6995dd03300bb5dc88c2da5df` |
| `frr-src::drift::DetectorReport` | `verdict, relocation, row_delta` | `94740cdb28c25749059baf52c741fa591d7a88b36b946b3702b4b208fe398da3` |
| `frr-src::drift::DetectorSet` | `thresholds` | `f29ef14c470443e110c12ed84fd410d9caa2cf1c716a4775bc7adbb6a4b51537` |
| `frr-src::drift::Exact` | `num, scale` | `a758d44554704922c7f96520d82908fad6a600ffacc28088e0053a841d5cc1ce` |
| `frr-src::drift::Factor` | `numerator, denominator` | `9518e4b5de6b733d0526e1c7083bf0f72ef49bbd0323449164d06020c72dd41a` |
| `frr-src::drift::Relocation` | `Migrate, Manual` | `b0df5ecc2ce1ba8142418df8fdd01d1f57a3576cbeada8749a872e0d11e94ab3` |
| `frr-src::drift::Row` | `-` | `053b74248ed71e2d893cd337abd5f700ad7a18101c8318d1fd10121a59ed0640` |
| `frr-src::drift::RowDelta` | `unexplained, threshold, flagged` | `142170f45656f1b4b9d1185bfcdd4682dad25619965f0df4e0a2dbe09faa64af` |
| `frr-src::drift::SevenChecks` | `schema, identity, granularity, unit, vintage, location, restamp` | `058abddd717af2d03f8481cfa8207ad3ab915bc41800ba644e4de1292800128d` |
| `frr-src::drift::Thresholds` | `identity_max_ppm, factor_band_pct, factor_min_share_pct, factors, row_delta_pct` | `b7228331f1bb8fb88b602a1abf5041e56f628cd2c6e0450d3e7a100e5621c339` |
| `frr-src::drift::location::LocationProbe` | `url, status, location, migration_notice` | `03c8c681f8b38a362e4c3964f74cf6dcd0b32d31e6f1aa5e4905cb759c5b14fc` |
| `frr-src::drift::restamp::RestampView` | `revised, content` | `c4f3b614a6db7c80c9884c267af2e43a410e53f06963f848613bba1014871f8b` |
| `frr-src::drift::unit::FactorScan` | `matched, changed, factor, moved, fires` | `34702b473e585f4a0e0762a2d3e6d72b6ef5fc0de4cb0d435d5acc4248cbdc1a` |
| `frr-src::drift::unit::IdentityObservation` | `invariant, lhs, rhs, population, lhs_population, rhs_population, common_support, tolerance, rounding_bound` | `090daee54c16e44d93ad1d30f6947b3665b9823428eb7c0cb9754e2020cd1a09` |
| `frr-src::drift::unit::IdentityOutcome` | `Holds, Fails, Discrepancy` | `1941f0faa37b6837216a2131808805ddd4d8c1886976a9baaeb72a820b71e77c` |
| `frr-src::drift::vintage::VintageView` | `updated, period_end` | `033bb4a42eecac88123705c30785b509139c808f5cfca45d5f8bea7122bd1e5f` |
| `frr-src::fetch::FetchBudget` | `requests, bytes, deadline` | `84a0cc929fb789bbe794b0403dc8e02dc0bc7a8706ba1ec8dcc6203419a149ce` |
| `frr-src::fetch::FetchOutcome` | `Fetched, Refused` | `01e38a4f095f73590c6d89104bdf5aa85c70f4b26ef398f369ce0cf0551f47d6` |
| `frr-src::fetch::FetchRefusal` | `BudgetExhausted, EndpointNotRegistered, AccessRefused, Excluded` | `87bf2dc21f3509d45b623e26300cf260aaf64baabc7e0f6cb4d60d32b823ab12` |
| `frr-src::fetch::Fetcher` | `Context, fetch` | `4f63f8faf7ce49bd7a82cb39f8e07e5fcb80878875263efd5a15171019d305db` |
| `frr-src::holdout::AlphaSchedule` | `num, den` | `c4b42c8aaf1c2083b78d288ac93a99304e377a64a66c03d94182fec093243e36` |
| `frr-src::holdout::BufferRule` | `None, Segments, Metres` | `6e5fb83dec66053bd7c8feb998098a94acac276bf8a1040ba0070737a2d8f3c3` |
| `frr-src::holdout::CommitRef` | `git, log_seq` | `9d944037b6e2a0d784f4924cdf9d995010b1a3ea34859d46b2b123348531c454` |
| `frr-src::holdout::ExposureLedger` | `uses, charged` | `e46a0474cb2a10d6bf02f2a20e7a6a7a7da6d1f459e7181efcf25d4da9f92813` |
| `frr-src::holdout::GroupId` | `0` | `f60db19b1f2dd25aa20e621a62ed1dca949e68959973568a5e9592571295fa28` |
| `frr-src::holdout::GroupKey` | `County, Corridor, Subdivision, State` | `08869eb035073ef74b5e499f82b1efad7f8bd40cbbd5c88e26d5ba544e40b58a` |
| `frr-src::holdout::HoldoutError` | `IdMismatch, MaxUses, NoSlices, SealedWithoutGroups, Alpha, OverlappingSlices` | `064ca495a281b27c09e7b24f617b831cbcfc612478d5b793592c88641e3316da` |
| `frr-src::holdout::HoldoutId` | `0` | `94a9a1ec4d89c7b5b0b1bc39636576b4df3551d3cc7b5a853dc2fe28f4197310` |
| `frr-src::holdout::HoldoutManifest` | `id, purpose, slices, group_key, buffer, shared_upstream, negative_controls, max_uses, alpha, committed` | `1c273cf0b6fe36d31c9437aa6c5effc9353d244b01a14a604f3e569b5b294a8e` |
| `frr-src::holdout::HoldoutPurpose` | `SealedValidate, ProspectiveMonitor, NegativeControl` | `6606710b7e14162116b1ceaf511d09267319834d0a386ea330935e4a2752530d` |
| `frr-src::holdout::NegControl` | `PlantedStaleBatch, ShuffledCounties, OneWeekLate` | `f2dd2d8632f78d82d716ec1b533c23153bb8c188a2c357f28781e7421002b163` |
| `frr-src::holdout::SealedUseError` | `NotSealed, Unsealed, RequestReused, Exhausted` | `3881d7eab35bd7a483c058488e9306584c3b68d4e2a06a0de3ef0a5d72ecdb69` |
| `frr-src::holdout::SliceSelector` | `states, years, groups` | `d5720e8a212ff129fd949dd2f3d15277274915f9c2472c0e4bc196daecaf057a` |
| `frr-src::holdout::SliceSnapshots` | `Pinned, Future` | `b85e22613a6c03700f967830274d2a1c95c6fdf4c26408b440aa316cb903e945` |
| `frr-src::holdout::SourceSlice` | `source, snapshots, selector` | `0d87f0343fe41e855a79064a6b07de2e589038c3aabcd977b23803e92378f658` |
| `frr-src::parse::ParseRefusal` | `code, row, detail` | `c38f74140f5bbf45423b0bd50d8e59ad94fc5cd524e3c742da5280dd5c8a5bc9` |
| `frr-src::parse::Parser` | `Row, version, parse` | `e4edb1cf35fb249b729296b1033df93f11f21a837e2aae4e7e7f684593d5373c` |
| `frr-src::registry::DenyList` | `rules` | `8bb95a0fda47464d6f686f0f45fa81790cd49816e6fa1304fd8c0bea20fc5914` |
| `frr-src::registry::DenyRule` | `class, endpoint_prefixes, was, bases, unresolved_legal, owner_default, legal_review` | `954226385583378642be6daaf1b4200c509b3c212bfb8fcc7e0d474b82834dd0` |
| `frr-src::registry::EntryDraft` | `id, version, was, title, publisher, jurisdiction, layers, objects, endpoints, access, cadence, poll, licence, licence_evidence, internal_use, attribution, refusals, schema, contract, vintage, staleness_slo, mirror, status, quirks, verification` | `6328c5cfb678b5b84bca7e5616eb905ad965d92c5eff5635600bf088d8fda1ef` |
| `frr-src::registry::RegisterError` | `Refused, Invalid` | `0baefad7f1aa1273cf91e68c75b7ce25c11b3ba67f207332611b36e935cecdc2` |
| `frr-src::registry::RegistrationContext` | `deny, lic9_operating_tag, od06_exposure, decision` | `27404164887bf239e5e95d849b2a3a106c2461ff56e0d4cd0f8067448b7664ff` |
| `frr-src::registry::ValidationError` | `IdMismatch, NotAppendOnly, IdTombstoned, AdmissibilityNotComputed, RefusalsMissing, EmptyBases, RefusalsOnAdmitted, ExcludedWithoutRc210, PolicyBasisUnlabelled, LegalSilentlyResolved, SchemaSourceMismatch, SchemaNotAdditive, SchemaVersionMisuse, EndpointNotVerbatim, Draft, DenyRuleWithoutBasis` | `b1d11430a986b802cd4ba321b51bb7845ac7a417fc6a6d2ee6bec250f06b4947` |
| `frr-src::release::DefaultScope` | `0` | `2d116013eb404eb9b7ba9d5f6a2b94b0f73bf0fade6b00e9b1608f244f1be532` |
| `frr-src::release::EligibleRelease` | `id, predecessor, roster` | `83f5c84f60e943097975ca9812e40453db11f9fa6edf73acc5d939a23f5ac744` |
| `frr-src::release::HeadCommit` | `head, predecessor, roster, seq` | `f91fa18121d36effe2f3994828cfb6fcb05aa85421572f6c230fd16e6b772461` |
| `frr-src::release::HeadState` | `head, roster, seq` | `a6ff34d43d5008f310fbd7e988bfa97b3c2c5c99f2f731bf455b4040d5429757` |
| `frr-src::release::HeadStore` | `-` | `c777bf68c155fecc8c71737cc0c141ae10d8f956c127cee4121a6d34659f4b85` |
| `frr-src::release::HeadView` | `cell_commit, state` | `d60dc72a4913b921662e28d9d0e25815f789935b3d78495938d023925c4a1657` |
| `frr-src::release::Promotion` | `scope, candidate, expected_head, expected_roster, request` | `d989c8162c1be6fa6fda11397d0c8e5a7f552ca002cb59e77f4a3654c9f5cf33` |
| `frr-src::release::ReleaseFault` | `AdmissionSetMismatch, ManifestCoordinates, Ineligible, Cell, Object, ReceiptUnbound, ReaderUnavailable, ReaderNotPassed, CorruptState` | `0dd3dc50f8c831a9612af413e402ed57701790fbf7a5892819d5d708390fe87d` |
| `frr-src::release::Roster` | `readers` | `659efeb899f3336f615148084274b7be31e0e0a965d9f3a04b6859460909b4ea` |
| `frr-src::release::RosterCommit` | `roster, head, seq` | `ded9eb15872766d367950da05e934c4cedacbe6a05d554559d825070aa4cf7cb` |
| `frr-src::release::Unbound` | `Candidate, NotEnrolled, Version` | `8a33403d9c0ad31fc8765e677a808a705939b4712d8690b3fc414a5875c2e058` |
| `frr-src::roles::AccessLog` | `records` | `b3e548be13cbc42071344fc7761f6e14a4c4d0be94fee751e8d9bdb9f12c8060` |
| `frr-src::roles::AccessRecord` | `seq, plan, method, source, role` | `0f5ea6370ba5d2673170d5876e633ee25988ad858e155868bc1164432dc7cc69` |
| `frr-src::roles::RoleAssignment` | `source, slice, regime, role` | `c6d2939e22f809c883cdb29c7708d0e26267b475f6b49d16851882f17d59c078` |
| `frr-src::roles::RoleError` | `DualRole, OverlappingSlices, SharedUpstream, RewriteAfterValidate, SequenceNotIncreasing` | `ccb83cf88629e6eab21b4e43b829b9d3ad6dca79075880dae87c036065a6a17b` |
| `frr-src::roles::RolePlan` | `method, assignments, holdouts, baseline_rule` | `662648859ead67aef7fd60832fb0f554edc33bcda1f8cf9ebf0a9a89d7b9b86f` |
| `frr-src::roles::RolePlanId` | `0` | `92905cbbb7cc36572e6b6c79700ec5d7733fca037f24cbeb05291d8b0dd5a207` |
| `frr-src::roles::RoleRegistry` | `plans` | `3b045faba64137056a26fffa7d26458076f60ff02bf8d701e33e8c22ad75d0d5` |
| `frr-src::roles::SourceBaselineRule` | `LowestErrorOnCommonCases` | `87e7076f9913a98239f5ca4b04978b6a8464c6b5dbc76d21dda0b4470ca2249e` |
| `frr-src::taint::AgentSession` | `capabilities, used` | `a4a567828d89f5bf689c15f376d46abf7bf5b6ba5ed484069a8d0668dd7dc4ef` |
| `frr-src::taint::ArtifactRead` | `artifact, taint, lic8_metric` | `af4a4eab7a632f1c4fadcd831b6042013f8492fba52ade1ed05c7874ab2aff06` |
| `frr-src::taint::Capability` | `name, opens` | `b177e032e628b1cfaa40b78bab851b46082c7631d4b935c1ab73304d0c082329` |
| `frr-src::taint::InputManifest` | `inputs` | `bb6c4caeac369800b2f0c1c5cebfa865f2acaccf0c2cf8ab08b1c8999c83eccf` |
| `frr-src::taint::MixedScopeReceipt` | `producer, recipients` | `6d158fbf0d73fca7fafb3f0985c5792feacd20a1188888708ba258479a1f6041` |
| `frr-src::taint::Principal` | `Recipe, AgentSession, HumanAttestation` | `3dea5b496d837eca1decfde1b169e58d2c7ee531bc53ed66e0839ea3953f1d6e` |
| `frr-src::taint::ReadSet` | `readable` | `f0dec395b644e8497e9d72300303c59fba8b9c2c7a3331e490723679b3b00210` |
| `frr-src::taint::Readable` | `Source, Store, Artifact` | `fb73bd6f13d0a0d4e3ee563632edad1c53fa286c58644d8d708c9fdb2b19e23f` |
| `frr-src::taint::ScopeTerms` | `scope, producers, recipients` | `a06e86a40dbee4ff0972a7ca90b2e1bbe0ad6e453b9d1cf4a0a7c6d5824c1dd6` |
| `frr-src::taint::Store` | `Open, ShareAlike, Private` | `a39e22abe1fb827143b5e459cc18140166602fb28503f9abc1b4a8c4c400a080` |
| `frr-src::taint::TaintRefusal` | `Lic8MetricRead, MixedScopes` | `54294fafda67e030bc4d7ea9bfb0aaabb8aa3e12b4282cea8435849cab9225d0` |
| `frr-src::taint::taint_of` | `-` | `0dd54b1354271da5dcd2236e85a767f5aac9a16a5556b0aa4f24c1db65c67b6a` |
| `frr-src::types::AccessMode` | `ArcGisRest, Soda, StatCanWds, Ckan, HttpFile, Ftp, Portal, ManualAcquisition` | `ce14548d7e0642772a9a5b3039591c2800db93f55dc0acca3540f27593e2807b` |
| `frr-src::types::Admissibility` | `Admitted, Quarantined, ModelOnly, Excluded` | `08b00c79cd3c60f754e10cbbda62ed242b7e24e4de9da2eccf07ea70fed385a8` |
| `frr-src::types::AttributionText` | `0` | `563035203fef050a4ee9bc3e8745463ee9ebcd4eaa08f9da2c3f483fa298d4df` |
| `frr-src::types::Cadence` | `Daily, Weekly, Monthly, Quarterly, Annual, Triennial, Irregular, Frozen` | `ab85202b0b7fba36ac44ef15f389c8b6bf38a018ff54d7160c84cbabb82c85d0` |
| `frr-src::types::ChangeProbe` | `ArcGisEditDate, SocrataRowsUpdatedAt, WdsReleaseTime, HttpValidators` | `f20bb68c0972bdfccaaf8eb648202b271084c2e542322c66eb03c17caf2903a7` |
| `frr-src::types::ColumnSpec` | `name, ty, unit, nullable, null_tokens` | `fb9fbf6845da90ae67141c676eeffc94ebe646c7e2ac8127cb15551b23c63492` |
| `frr-src::types::DecisionRef` | `by, on` | `4f5a70c2fd40b44ef9e77b223f5b4f32157185ea37c020dfefdb4094eddcfaab` |
| `frr-src::types::DenyClass` | `Radio, AeiSelf, Ssi, StbConfWaybill, FraMgt, Leak, Railinc, PortalScrape, Amtraker, RowField, VulnRank` | `32168da9a9b9c8d40ff3cd5834cc42c472decc10e01a1194178498238a23aab9` |
| `frr-src::types::DuaId` | `partner, agreement` | `a78ae9430177d182d885cb297a238eb421d402c704412210ade252047ae073a9` |
| `frr-src::types::Endpoint` | `0` | `b15b63fc004f61ecbed30264ee79ea984167e10b0bd1c5d4585edf5cd14c8bfd` |
| `frr-src::types::EntryVersion` | `id, version` | `f60977a4e6cf3d701a4ddac774eaba61bdb54788994a4184e21ce913de7c1e10` |
| `frr-src::types::KeySpec` | `fields, unique_within` | `82a7e7921fa4b9abf7bf2b1f567605e8e4c796eafc7d504d295865961b1bf62e` |
| `frr-src::types::Layer` | `Physical, Rights, Service, Traffic, Commercial` | `7ca9f5abd13c3cceeb84698c407a3c9eee4d237d1ace512720131c9fbc7a845c` |
| `frr-src::types::Licence` | `UsPublicDomain, OglCanada, StatCanOpen, CcBy4, Odbl1, NoExplicitLicence, ModelOnly, PartnerDua, Unknown` | `9acfdb940ec1203cc51b62bb2c7a5ac31ada09a191ecaa537994b4791b4a358a` |
| `frr-src::types::MethodVersion` | `0` | `c851f9aed6b9f9dc980e594906db3de83e148383a05f0cfb78b3a9e9086050f8` |
| `frr-src::types::MirrorPolicy` | `Primary, CheckOf, SubstituteOnCellEquality` | `9d59fed34fbc4cc6530e29752850aae762dad3323812826a18fe65dbe2a03182` |
| `frr-src::types::PollPolicy` | `every, change_probe, archive_before` | `f8b7ffdcb5a359cec01ff28eb39045f5feeca024a786fa5775c03bc9018b7d29` |
| `frr-src::types::QuarantineReason` | `LicenceUnknown, TermsUnchecked, Lic9OperatingTag, Od06Exposure, Drift` | `6872f3820c45f507bf80a30ce9e2a5290d575619c31cc2cf4647d5084d4ff167` |
| `frr-src::types::Quirk` | `probe, observed, note` | `bc7aec0f9ce0fbcf58be585880bfd44403aa625a049e3e4da65cc587951eb046` |
| `frr-src::types::RailObject` | `Tracks, Switches, Sidings, Yards, Facilities, Crossings, Mileposts, Bridges, Elevation, Traffic, Commodities, Finance, Rules` | `c76cf118456fa68cc715530d8cf9563dadc2c6fc955e31d5bc76188a590b6fb3` |
| `frr-src::types::RefusalRecord` | `code, bases, decision, repair, unresolved_legal, owner_default, legal_review` | `d7b9e45c0412a1658f44dcfe55305a9bf34ed93e9f346339fc7758f84cd48f1d` |
| `frr-src::types::RegimeId` | `0` | `2d68d900c7a3b3023038e3f7dbadf608666f021edb628c8849ee48acb6f380ff` |
| `frr-src::types::Registry` | `entries, roles, appendix_j` | `0e1fb0c333f7bbca20abde958efb75ecfe98d2d81a42c2de75373f75516bbafe` |
| `frr-src::types::RevisionPolicy` | `OverwriteInPlace, Versioned, RestatedWithNotice` | `e34a280635770ab5aff985e7ba1e41535495460cd35ef6af220ede10f9163642` |
| `frr-src::types::Role` | `Calibrate, Validate, Monitor` | `2df458435c685d6abd4a231d6dc79ce4edaafbedac8418488fa7ab0c0a132ce9` |
| `frr-src::types::SchemaContract` | `columns, keys, granularity, unit_invariants, row_kinds, extent` | `2779e2c7305c6bd9edac3a675f66a4937f5414580be0782fb81dbcb420d926b7` |
| `frr-src::types::SourceEntry` | `id, version, was, title, publisher, jurisdiction, layers, objects, endpoints, access, cadence, poll, licence, licence_evidence, internal_use, attribution, admissibility, refusals, schema, contract, vintage, staleness_slo, mirror, status, quirks, verification` | `9942625b4a600040b001df10eb93f096aa84003814ed89e829a4295d3c1b29ce` |
| `frr-src::types::SourceJurisdiction` | `Us, Ca, Mx, NorthAmerica, Osm` | `4a10ca21ddadef6c006c08744e8d3356474ba9af2a20cf0896e20b878f3cb339` |
| `frr-src::types::SourceStatus` | `Active, Frozen, Migrating, Retired` | `d926bcf238c40183a230df032e954c84bf9b1098abda92c96f5169672b141d09` |
| `frr-src::types::Verification` | `mark, probes` | `f65c9e0e7f8fce0c17224252e7d9dfdc7400eb73ac6d68bfa1a8aab2f458f519` |
| `frr-src::types::VerificationMark` | `V, VS, U` | `0102f39aadddad148f590a85bb004e9f8c055ef5c4eb88deb6e35d2a9f776d3c` |
| `frr-src::types::VintageSemantics` | `reference_period, as_of, revisions, freshness` | `06814d01be8a3f319eca06db36252a08a596c25c0a564474880e446f697ccb06` |

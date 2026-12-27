//! The one-row synthetic Waybill archive used by Cab and PO-SRC-10 (M0).
//! The registry, clock, grant roster and correction are local to this scenario.
//! No submitted entry, live delivery, qualification or real source authority.
use super::*;
use crate::{
    SchemaVersion, SnapshotId,
    fixture::FreightParser,
    schema::{freight_contract, freight_schema},
};
use frr_core::{
    ids::{BeliefRev, CellId, IdemKey, PrincipalId, PrincipalKind},
    lane::{LicenceLane, SyntheticReport, Taint},
    time::{
        AvailabilityWitnessRef, CivilDate, CivilInstant, DeliveryCursor, LocalResolution,
        LocalTime, LocalTimeEvidence, OperatingCalendar, PinnedZoneRules, Tick, ZoneRules,
        ZoneRulesId,
    },
};
use frr_src::{
    AccessMode, Admissibility, AttributionText, Cadence, ChangeProbe, Endpoint, Layer, Licence,
    MirrorPolicy, PollPolicy, QuarantineReason, RailObject, RevisionPolicy, SourceEntry,
    SourceJurisdiction, SourceStatus, Verification, VerificationMark, VintageSemantics,
    admission::{
        AdmissionParts, OriginBinding, ReadPolicyRef, ReaderRosterVersion, RendererVersion,
        SealedRunNamespace, SyntheticImport, SyntheticOrigin,
    },
    check::{
        Completeness, CompletenessVerdict, DetectorSetVersion, DriftCheck, DriftKind, DriftVerdict,
        ExtentDigest, SemanticMonitorMode,
    },
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
    cut::{
        Audience, AvailabilityEvidence, AvailabilityWitness, VisibilityBasis, VisibilityRelation,
    },
    licence_floor,
    taint::{AgentSession, Capability, Readable, Store},
};
use frr_store::{CanonicalBatch, CellRead, CellWrite, InlineObject, Lease, memory::MemoryStore};
use std::time::Duration;

const SCOPE: &str = "synthetic.freight.desk";
const ORIGIN: &str = "fixture:freight-archive";
const FIRST: &[u8] = b"id,statute_miles,short_tons,seconds,usd\n1,1,10,128,1.00\n";
const CORRECTION: &[u8] = b"id,statute_miles,short_tons,seconds,usd\n1,1,20,128,1.00\n";
const TERMS: &[u8] = b"Fictional freight fixture, CC BY 4.0";
const BASE: i64 = 1_767_225_600_000; // 2026-01-01T00:00:00Z
pub const T1: UtcMillis = time(12);
pub const T2: UtcMillis = time(26);
pub const T3: UtcMillis = time(36);
pub const BACKFILL: UtcMillis = time(6);
pub const fn time(second: u8) -> UtcMillis {
    UtcMillis::new(BASE + second as i64 * 1000)
}
fn hash(bytes: &[u8]) -> ContentHash {
    ContentHash::hash(bytes)
}
fn origin() -> SyntheticOrigin {
    SyntheticOrigin {
        world: hash(b"synthetic.freight"),
        renderer: RendererVersion(hash(b"freight.csv/1")),
        run_namespace: SealedRunNamespace(hash(SCOPE.as_bytes())),
    }
}
fn snapshot(at: UtcMillis, bytes: &[u8], licence_evidence: LicenceEvidenceRef) -> Snapshot {
    let day = CivilDate::new(2026, 1, 1).expect("valid fixture date");
    Snapshot::seal(AcquisitionManifest {
        source: FreightParser.source(),
        entry_version: 1,
        schema: freight_schema(),
        retrieved_at: at,
        retrieval: Retrieval::Archive {
            origin: ORIGIN.into(),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream: UpstreamMeta::Absent,
        published: None,
        data_period: DataPeriod { from: day, to: day },
        licence_evidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    })
}
fn terms() -> SnapshotId {
    snapshot(time(0), TERMS, LicenceEvidenceRef::IsEvidence).id()
}

fn registry() -> Registry {
    let mut entry = SourceEntry {
        id: FreightParser.source(),
        version: 1,
        was: vec![],
        title: "Synthetic freight correction".into(),
        publisher: "Fixture".into(),
        jurisdiction: SourceJurisdiction::Us,
        layers: BTreeSet::from([Layer::Traffic]),
        objects: BTreeSet::from([RailObject::Traffic]),
        endpoints: vec![Endpoint(ORIGIN.into())],
        access: AccessMode::ManualAcquisition {
            instructions: "Bundled fixture only".into(),
        },
        cadence: Cadence::Irregular,
        poll: PollPolicy {
            every: Duration::from_secs(86400),
            change_probe: ChangeProbe::HttpValidators,
            archive_before: None,
        },
        licence: Licence::CcBy4,
        licence_evidence: Some(terms()),
        internal_use: None,
        attribution: Some(AttributionText("Fictional freight fixture".into())),
        admissibility: Admissibility::Quarantined(QuarantineReason::LicenceUnknown),
        refusals: vec![],
        schema: freight_schema(),
        contract: freight_contract(),
        vintage: VintageSemantics {
            reference_period: None,
            as_of: None,
            revisions: RevisionPolicy::Versioned,
            freshness: ChangeProbe::HttpValidators,
        },
        staleness_slo: Duration::from_secs(86400),
        mirror: MirrorPolicy::Primary,
        status: SourceStatus::Active,
        quirks: vec![],
        verification: Verification {
            mark: VerificationMark::U,
            probes: vec![],
        },
    };
    entry.admissibility = licence_floor(&entry);
    Registry {
        entries: BTreeMap::from([(entry.id.clone(), vec![entry])]),
        ..Registry::default()
    }
}

struct Report<'a> {
    payload: &'a [u8],
    schema: SchemaVersion,
    reads: Taint,
}
impl SyntheticReport for Report<'_> {
    fn origin(&self) -> SyntheticOrigin {
        origin()
    }
    fn schema(&self) -> &SchemaVersion {
        &self.schema
    }
    fn reads(&self) -> &Taint {
        &self.reads
    }
    fn payload(&self) -> Vec<u8> {
        self.payload.to_vec()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Version {
    pub admission: AdmissionId,
    pub anchor: AnchorRef,
    pub snapshot: SnapshotId,
    pub table: ContentHash,
}

fn admit(
    archive: &mut Archive<FreightParser>,
    store: &mut MemoryStore,
    bytes: &[u8],
    at: UtcMillis,
) -> Result<Version, ClaimRefusal> {
    let cell = CellId::from_digest(hash(SCOPE.as_bytes()));
    let (mut writer, _) = store.acquire(cell).map_err(|_| integrity())?;
    let snapshot = snapshot(at, bytes, LicenceEvidenceRef::Captured(terms()));
    let root = hash(bytes);
    let proposal = CanonicalBatch::new(vec![root])
        .with_inline(InlineObject::new(bytes.to_vec()))
        .with_inline(InlineObject::new(TERMS.to_vec()));
    let commit = writer
        .commit(CellWrite {
            expected: store.head(cell),
            key: IdemKey::from_digest(digest(&(root, at))?),
            proposal,
        })
        .map_err(|_| integrity())?;
    let anchor = AnchorRef::from_digest(commit.digest());
    let pin = store.pin(cell, anchor).ok_or_else(integrity)?;
    let table = FreightParser
        .parse(&snapshot, &Pinned(&pin))
        .map_err(|_| integrity())?;
    let reading = Interpretation {
        snapshot: snapshot.id(),
        parser: FreightParser.version(),
        schema: freight_schema(),
        canonical: table.digest,
    };
    let expected = ExtentDigest(digest(&[1u32])?);
    let observed = ExtentDigest(digest(
        &table.rows.iter().map(|r| r.id).collect::<Vec<_>>(),
    )?);
    if expected != observed || !table.verify() {
        return Err(integrity());
    }
    // This declared correction tests visibility, not the drift detector suite.
    let drift = DriftVerdict {
        checks: DriftKind::ALL
            .into_iter()
            .map(|kind| {
                (
                    kind,
                    DriftCheck::NotApplicable {
                        reason: "Declared synthetic correction in a sealed replay".into(),
                    },
                )
            })
            .collect(),
        detectors: DetectorSetVersion(hash(b"synthetic.replay/1")),
        semantic_mode: SemanticMonitorMode::Heuristic {
            sensitivity_label: "fixture".into(),
        },
    };
    let parts = AdmissionParts {
        interpretation: reading.id(),
        drift,
        completeness: CompletenessVerdict {
            expected,
            observed,
            disposition: Completeness::Complete,
        },
        frozen_readers: vec![],
        roster: ReaderRosterVersion(hash(b"synthetic.desks")),
        read_policy: ReadPolicyRef(hash(SCOPE.as_bytes())),
        anchor: RecordStamp::new_checked(at, anchor),
        origin: OriginBinding::Synthetic(origin()),
        prev: archive.head(),
        uses: BTreeSet::from([SCOPE.to_owned()]),
    };
    let report = Report {
        payload: bytes,
        schema: freight_schema(),
        reads: Taint::default(),
    };
    let (receipt, _) = SyntheticImport::new(origin(), freight_schema())
        .admit(&report, &snapshot, &FreightParser, parts)
        .map_err(|_| integrity())?;
    let admission = archive.append(receipt, snapshot, pin, at)?;
    Ok(Version {
        admission,
        anchor,
        snapshot: reading.snapshot,
        table: table.digest.0,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desk {
    A,
    B,
}
impl Desk {
    pub fn actor(self) -> PrincipalRef {
        PrincipalRef {
            id: PrincipalId::new(match self {
                Self::A => 1,
                Self::B => 2,
            }),
            kind: PrincipalKind::Human,
            registry_head: hash(b"synthetic.desks"),
        }
    }
    pub fn cursor(self, revision: u64) -> DeliveryCursor {
        DeliveryCursor {
            principal: self.actor(),
            generation: None,
            revision: BeliefRev(revision),
        }
    }
    pub fn grant(self) -> ContentHash {
        hash(&[SCOPE.as_bytes(), &self.actor().to_bytes()].concat())
    }
    pub fn session(self, capabilities: &Principal) -> Session<'_> {
        Session {
            actor: self.actor(),
            capabilities,
            grant: self.grant(),
        }
    }
    pub fn relation(
        self,
        basis: VisibilityBasis,
        prev: Option<VisibilityRelationRef>,
    ) -> VisibilityRelation {
        VisibilityRelation {
            principal: self.actor(),
            basis,
            grants: vec![self.grant()],
            supersedes: prev.map(|v| v.digest()),
        }
    }
    pub fn at(
        self,
        version: Version,
        cutoff: UtcMillis,
        visibility: VisibilityRelationRef,
        revision: Option<u64>,
    ) -> AsOf {
        AsOf::new(
            version.anchor,
            cutoff,
            InformationCut::Actor {
                principal: self.actor(),
                visibility,
                delivery: revision.map(|r| self.cursor(r)),
            },
            None,
        )
    }
}

pub fn capabilities(share_alike: bool) -> Principal {
    let source = Readable::Source(FreightParser.source());
    let mut caps = vec![Capability {
        name: "freight".into(),
        opens: vec![source.clone()],
    }];
    if share_alike {
        caps.push(Capability {
            name: "unused".into(),
            opens: vec![Readable::Store(Store::ShareAlike)],
        });
    }
    Principal::AgentSession(AgentSession {
        capabilities: caps,
        used: vec![source],
    })
}

pub struct Fixture {
    store: MemoryStore,
    pub archive: Archive<FreightParser>,
    pub first: Version,
    pub rules: PinnedZoneRules,
    pub calendar: OperatingCalendar,
}

impl Fixture {
    pub fn load() -> Result<Self, ClaimRefusal> {
        let mut archive = Archive::new(
            registry(),
            FreightParser,
            SCOPE.into(),
            ReadTarget::Synthetic(origin().run_namespace),
        );
        let mut store = MemoryStore::new();
        let first = admit(&mut archive, &mut store, FIRST, time(10))?;
        let zone = ZoneRulesId::new("UTC").map_err(|_| integrity())?;
        // Local resolution checks every possible UTC offset on both sides
        // of each label, even in a fixed-offset zone. Pad the full range of
        // instant(second), including its last label, by one day at each end.
        const DAY_MS: i64 = 86_400_000;
        let utc = ZoneRules::new(
            zone.clone(),
            UtcMillis::new(time(0).get() - DAY_MS),
            UtcMillis::new(time(u8::MAX).get() + DAY_MS),
            0,
            vec![],
        )
        .map_err(|_| integrity())?;
        let rules =
            PinnedZoneRules::new(hash(b"fixture.UTC"), vec![utc]).map_err(|_| integrity())?;
        let calendar = OperatingCalendar::new(
            zone,
            rules.revision(),
            LocalTime::new(0, 0, 0, 0).map_err(|_| integrity())?,
            LocalResolution::RequireOffset,
        );
        Ok(Self {
            store,
            archive,
            first,
            rules,
            calendar,
        })
    }
    pub fn correct(&mut self) -> Result<Version, ClaimRefusal> {
        admit(&mut self.archive, &mut self.store, CORRECTION, time(20))
    }
    pub fn instant(&self, second: u8) -> Result<CivilInstant, ClaimRefusal> {
        let local = self
            .rules
            .local_at(time(second), &self.calendar)
            .map_err(|_| integrity())?;
        Ok(CivilInstant::new(
            local,
            self.calendar.zone_rules().clone(),
            self.rules.revision(),
            LocalTimeEvidence::StatedOffset { minutes_east: 0 },
        ))
    }
    /// Desk A gets two revisions in one tick. Desk B receives the correction later.
    pub fn deliver(
        &mut self,
        desk: Desk,
        change: Option<Version>,
        prev: Option<VisibilityRelationRef>,
        withdraw: bool,
    ) -> Result<VisibilityRelationRef, ClaimRefusal> {
        let mut deliveries = vec![(
            self.first.admission,
            Tick::ZERO,
            desk.cursor(1),
            Tick::new(1),
        )];
        let (cursor, tick) = if let Some(version) = change {
            let tick = Tick::new(if desk == Desk::A { 1 } else { 3 });
            deliveries.push((version.admission, Tick::new(1), desk.cursor(2), tick));
            (desk.cursor(2), tick)
        } else {
            (desk.cursor(1), Tick::new(1))
        };
        let mut relation = desk.relation(VisibilityBasis::Cursor(cursor), prev);
        if withdraw {
            relation.grants.clear();
        }
        self.archive.record_cursor(relation, None, tick, deliveries)
    }
    pub fn dated(
        &mut self,
        desk: Desk,
        change: Version,
    ) -> Result<VisibilityRelationRef, ClaimRefusal> {
        let when = if desk == Desk::A { 22 } else { 31 };
        let dates = vec![
            (self.first.admission.0, self.instant(11)?),
            (change.admission.0, self.instant(when)?),
        ];
        let relation = desk.relation(VisibilityBasis::Dated(dates), None);
        self.archive
            .record_dated(relation, &self.rules, &self.calendar)
    }
    pub fn witness(&self) -> Result<AvailabilityWitness, ClaimRefusal> {
        Ok(AvailabilityWitness {
            snapshot: self.first.snapshot,
            audience: Audience::Public,
            available_by: self.instant(4)?,
            evidence: AvailabilityEvidence::ArchiveCapture {
                origin: ORIGIN.into(),
                captured_at: time(3),
            },
        })
    }
    pub fn hindcast(&self, availability: AvailabilityWitnessRef) -> AsOf {
        AsOf::new(
            self.first.anchor,
            BACKFILL,
            InformationCut::PublicHindcast {
                archive: self.first.anchor,
                availability,
            },
            None,
        )
    }
    /// Only these explicit synthetic selectors are served without a daemon.
    pub fn request(&mut self, name: &str) -> Result<(Desk, AsOf), ClaimRefusal> {
        let change = self.correct()?;
        let (who, position) = name.split_once(':').ok_or_else(unavailable)?;
        let desk = match who {
            "desk-a" => Desk::A,
            "desk-b" => Desk::B,
            _ => return Err(unavailable()),
        };
        let at = match position {
            "t1" | "t2" | "t3" | "no-basis" | "withdrawn" => {
                let previous = self.deliver(desk, None, None, false)?;
                let current = self.deliver(desk, Some(change), Some(previous), false)?;
                match position {
                    "t1" => desk.at(self.first, T1, previous, Some(1)),
                    "t2" if desk == Desk::B => desk.at(change, T2, previous, Some(1)),
                    "t2" => desk.at(change, T2, current, Some(2)),
                    "no-basis" => desk.at(change, T2, current, None),
                    "withdrawn" => {
                        self.deliver(desk, Some(change), Some(current), true)?;
                        desk.at(change, T3, current, Some(2))
                    }
                    _ => desk.at(change, T3, current, Some(2)),
                }
            }
            "dated" => desk.at(change, T2, self.dated(desk, change)?, None),
            "hindcast" | "unwitnessed" => {
                let proof = if position == "hindcast" {
                    let witness = self.witness()?;
                    self.archive.record_availability(
                        self.first.admission,
                        &witness,
                        &self.rules,
                        &self.calendar,
                    )?
                } else {
                    AvailabilityWitnessRef::from_digest(hash(b"unwitnessed fixture"))
                };
                self.hindcast(proof)
            }
            _ => return Err(unavailable()),
        };
        Ok((desk, at))
    }
}

/// An unrated, synthetic record about the parsed mass of the single row.
/// Its exact integer kilograms come from the registered conversion rule.
pub fn mass_request(
    answer: &Answer<'_, crate::schema::FreightRow>,
    provenance: frr_claim::Provenance,
) -> Result<frr_claim::SourceLeafRequest<frr_core::quantity::Kg>, ClaimRefusal> {
    use frr_claim::{
        AccessScopeRef, Additivity, AttestationRef, Availability, CalibrationStatus, ClaimValue,
        ClockStamp, EstimandRef, EvidenceClass, EvidenceColour, GuardReceiptSet, KnowledgeState,
        MeasureRef, PeriodRef, Plane, PopulationRef, RoleBinding, ScenarioObjectRef,
        ScenarioSpecRef, ScopeKey, SourceLeafRequest, SpatialSupport, SubjectRef, Support,
        Validity, ValidityDomainRef, VintageRef,
    };
    use frr_core::ids::UnitRef;
    let [row] = answer.table.rows.as_slice() else {
        return Err(integrity());
    };
    let subject = ScenarioObjectRef::from_digest(digest(&(origin().world, row.id))?);
    let support = Support::new(
        SpatialSupport::Point(SubjectRef::Scenario(subject)),
        PeriodRef::from_digest(hash(b"2026-01-01 UTC")),
        PopulationRef::from_digest(answer.table.digest.0),
    );
    Ok(SourceLeafRequest {
        scope: ScopeKey::new(
            EstimandRef::from_digest(hash(b"synthetic.freight.mass")),
            support,
            VintageRef::from_digest(answer.admission.0),
            RoleBinding::NotEvidenceForFitOrScore,
        ),
        plane: Plane::Record,
        clocks: ClockStamp::new(Validity::Unknown, answer.record, None, None),
        unit: UnitRef::from_digest(hash(b"kg")),
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(hash(b"mass")),
        },
        class: EvidenceClass::Synthetic,
        colour: EvidenceColour::Unrated,
        knowledge: KnowledgeState::ScenarioAxis(ScenarioSpecRef::from_digest(origin().world)),
        availability: Availability::Current,
        value: ClaimValue::Exact(row.mass),
        provenance,
        declared_taint: answer.access.taint().clone(),
        access: AccessScopeRef::from_digest(answer.access.read_set().digest()),
        authority: AttestationRef::from_digest(answer.access.adapter_attestation()),
        decision_facing: false,
        uncertainty: vec![],
        calibration: CalibrationStatus::Unearned,
        checks: vec![],
        validity_domain: ValidityDomainRef::from_digest(origin().run_namespace.0),
        guards: GuardReceiptSet::default(),
        refusal_codes: vec![],
        supersedes: None,
    })
}

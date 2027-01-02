//! Rebuild one private archive from committed bytes. The only reader selects
//! a witnessed cut and a single released use. No default release head moves.
use super::*;
use crate::{
    CommittedSnapshots, Interpretation, ParserRegistry, SnapshotId, TableDigest,
    query::{Answer, Archive, AsOf, InformationCut, Session},
};
use frr_claim::ClaimRefusal;
use frr_core::{
    ids::{AnchorRef, CellId, IdemKey},
    time::{
        AvailabilityWitnessRef, CivilInstant, LocalResolution, LocalTime, LocalTimeEvidence,
        OperatingCalendar, PinnedZoneRules, UtcMillis, ZoneRules, ZoneRulesId,
        witness::RecordStamp,
    },
};
use frr_src::{
    AccessLog, RegistrationContext, Registry, Role, RolePlan, RolePlanId,
    admission::{
        AdmissionId, AdmissionParts, AdmissionReceipt, OriginBinding, ReadPolicyRef,
        ReaderRosterVersion,
    },
    check::{
        CandidateRef, CodeVersion, Completeness, CompletenessVerdict, DriftCheck, ExtentDigest,
        ReaderOutcome, ReaderRunRef, ReaderScope, SemanticMonitorMode,
    },
    cut::{Audience, AvailabilityEvidence, AvailabilityWitness},
    drift::{self, DetectorSet, SevenChecks},
};
use frr_store::{
    CanonicalBatch, CellRead, CellWrite, Lease, ObjectStaging, ReaderPin, memory::MemoryStore,
};
use std::collections::BTreeSet;

/// Supplied by the trusted host, never by a query or by the CSV.
pub struct Intake<'a> {
    pub policy: &'a RegistrationContext,
    pub plan: &'a RolePlan,
    pub committed: UtcMillis,
}

/// The evidence cut, admission and access proof stay attached to the points.
/// The count period remains unknown even on a successful public hindcast.
pub struct Observation<'a> {
    pub answer: Answer<'a, Point>,
    pub interpretation: &'a Interpretation,
    pub role: RolePlanId,
    pub attribution: &'static str,
}

pub struct Crossings {
    archive: Archive<InventoryParser>,
    anchor: AnchorRef,
    admission: AdmissionId,
    plan: RolePlan,
    log: AccessLog,
    reading: Interpretation,
    witness: AvailabilityWitness,
    availability: AvailabilityWitnessRef,
    counts: Accounting,
    source_rows: BTreeMap<String, usize>,
}

impl Crossings {
    pub fn witness(&self) -> &AvailabilityWitness {
        &self.witness
    }
    pub fn interpretation(&self) -> &Interpretation {
        &self.reading
    }
    pub fn accounting(&self) -> Accounting {
        self.counts
    }
    pub fn admission(&self) -> AdmissionId {
        self.admission
    }
    pub fn access_log(&self) -> &AccessLog {
        &self.log
    }

    pub fn as_of(
        &mut self,
        session: Session<'_>,
        cutoff: UtcMillis,
    ) -> Result<Observation<'_>, ClaimRefusal> {
        let at = AsOf::new(
            self.anchor,
            cutoff,
            InformationCut::PublicHindcast {
                archive: self.anchor,
                availability: self.availability,
            },
            None,
        );
        let answer = self.archive.query(session, &at)?;
        let bad = || {
            ClaimRefusal::registered_by_name(
                frr_claim::ROW_INFORMATION_CUT_INELIGIBLE,
                "crossing calibration scope or lineage",
                "frr-ingest::tc_crossings",
            )
        };
        if answer.admission != self.admission
            || answer.table.digest != self.reading.canonical
            || answer.cut.roles().is_none()
            || self.source_rows.len() != answer.table.rows.len()
        {
            return Err(bad());
        }
        self.log
            .record(
                self.log.records().len() as u64 + 1,
                &self.plan,
                &source::id(),
                Role::Calibrate,
            )
            .map_err(|_| bad())?;
        Ok(Observation {
            answer,
            interpretation: &self.reading,
            role: self.plan.id(),
            attribution: TERMS,
        })
    }
}

fn hash<T: Serialize>(value: &T) -> ContentHash {
    ContentHash::hash(&serde_json::to_vec(value).expect("TC canonical evidence"))
}

fn pin(
    capture: &Capture,
    at: UtcMillis,
    plan: RolePlanId,
) -> Result<(MemoryStore, ReaderPin), ParseRefusal> {
    let failed = || refusal(None, "crossing store commit");
    let mut store = MemoryStore::new();
    let cell = CellId::from_digest(ContentHash::hash(RELEASE.as_bytes()));
    let identity = hash(&(capture.snapshot.id(), plan, at));
    let mut batch = CanonicalBatch::new(vec![identity]);
    let reservation = store
        .reserve(cell, capture.snapshot.manifest().raw.clone())
        .map_err(|_| failed())?;
    for bytes in &capture.inputs {
        let staged = store.install(&reservation, bytes).map_err(|_| failed())?;
        store.persist(&staged).map_err(|_| failed())?;
        batch = batch.with_staged(staged);
    }
    let (mut writer, _) = store.acquire(cell).map_err(|_| failed())?;
    let commit = writer
        .commit(CellWrite {
            expected: store.head(cell),
            key: IdemKey::from_digest(identity),
            proposal: batch,
        })
        .map_err(|_| failed())?;
    let anchor = AnchorRef::from_digest(commit.digest());
    let pin = store.pin(cell, anchor).ok_or_else(failed)?;
    Ok((store, pin))
}

fn record_witness(
    archive: &mut Archive<InventoryParser>,
    admission: AdmissionId,
    snapshot: &Snapshot,
) -> Result<(AvailabilityWitness, AvailabilityWitnessRef), ParseRefusal> {
    let failed = || refusal(None, "crossing availability");
    let retrieved_at = snapshot.manifest().retrieved_at;
    let zone = ZoneRulesId::new("UTC").map_err(|_| failed())?;
    let bound = |delta: i64| {
        retrieved_at
            .get()
            .checked_add(delta)
            .map(UtcMillis::new)
            .ok_or_else(failed)
    };
    let fixed = ZoneRules::new(
        zone.clone(),
        bound(-86_400_000)?,
        bound(86_400_001)?,
        0,
        vec![],
    )
    .map_err(|_| failed())?;
    let rules =
        PinnedZoneRules::new(hash(&("TC UTC", retrieved_at)), vec![fixed]).map_err(|_| failed())?;
    let calendar = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).map_err(|_| failed())?,
        LocalResolution::RequireOffset,
    );
    let local = rules
        .local_at(retrieved_at, &calendar)
        .map_err(|_| failed())?;
    let witness = AvailabilityWitness {
        snapshot: snapshot.id(),
        audience: Audience::Public,
        available_by: CivilInstant::new(
            local,
            calendar.zone_rules().clone(),
            rules.revision(),
            LocalTimeEvidence::StatedOffset { minutes_east: 0 },
        ),
        evidence: AvailabilityEvidence::OwnRetrieval { retrieved_at },
    };
    let reference = archive
        .record_availability(admission, &witness, &rules, &calendar)
        .map_err(|_| failed())?;
    Ok((witness, reference))
}

fn receipt(
    capture: &Capture,
    registry: &Registry,
    decoded: &Decoded,
    reading: &Interpretation,
    anchor: RecordStamp,
    role: RolePlanId,
) -> Result<AdmissionReceipt, ParseRefusal> {
    let entry = registry
        .latest(&source::id())
        .ok_or_else(|| refusal(None, "crossing source"))?;
    let ids: Vec<_> = decoded
        .table
        .rows
        .iter()
        .map(|p| p.tc_number.as_str())
        .collect();
    let observed = hash(&ids);
    if observed != capture.expected_ids
        || decoded.source_rows.len() != ids.len()
        || !ids.iter().all(|k| decoded.source_rows.contains_key(*k))
        || decoded.counts.logical_records != ids.len()
        || decoded.counts.accepted + decoded.counts.ambiguous != ids.len()
    {
        return Err(refusal(None, "crossing ID extent"));
    }
    if decoded.table.digest.0 != capture.expected_table
        || reading.canonical != decoded.table.digest
        || reading.snapshot != capture.snapshot.id()
        || !decoded.table.verify()
    {
        return Err(refusal(None, "crossing point projection"));
    }
    let observed_columns = [1, 5, 6, 7, 8, 19, 21, 24]
        .map(|i| HEADER[i].to_owned())
        .into();
    let schema = drift::schema::check(&entry.contract, &observed_columns, None);
    if !matches!(schema, DriftCheck::Clear { .. }) {
        return Err(refusal(None, "crossing contract drift"));
    }
    let codes = ids.into_iter().map(str::to_owned).collect();
    let initial = |reason: &str| DriftCheck::NotApplicable {
        reason: reason.into(),
    };
    // No previous edition has been admitted. Test the full identity extent
    // and typed projection against independent pins above. Do not manufacture
    // a previous vintage, time series, measurement identity or network span.
    let checks = SevenChecks {
        schema,
        identity: drift::identity::check(&codes, None),
        granularity: initial("Native crossing points only. No network span baseline."),
        unit: initial("No redundant unit identity in the TC dictionary."),
        vintage: initial("First intake. Individual estimate periods unspecified."),
        location: initial("One offline intake. HTTP chain verified separately under custody."),
        restamp: initial("No earlier capture or per-point timestamp to compare."),
    };
    let report = DetectorSet::frozen().assemble(
        checks,
        initial("No earlier reference distribution."),
        SemanticMonitorMode::Heuristic {
            sensitivity_label: "single frozen TC release".into(),
        },
        None,
        None,
    );
    let reader = ContentHash::hash(b"tc-gci/frozen-projection");
    let version = CodeVersion(ContentHash::hash(b"tc-gci/ids-and-point-digest/1"));
    let check = ReaderRunRef {
        reader,
        version,
        applicability: ReaderScope {
            sources: vec![SOURCE.into()],
            release_sets: vec![],
        },
        fixture: hash(&(capture.expected_ids, capture.expected_table)),
        candidate: CandidateRef::Interpretation(reading.id().0),
        outcome: ReaderOutcome::Pass,
        receipt: hash(&(
            reader,
            version,
            reading.id().0,
            observed,
            decoded.table.digest.0,
        )),
    };
    AdmissionReceipt::admit(AdmissionParts {
        interpretation: reading.id(),
        drift: report.verdict,
        completeness: CompletenessVerdict {
            expected: ExtentDigest(capture.expected_ids),
            observed: ExtentDigest(observed),
            disposition: Completeness::Complete,
        },
        frozen_readers: vec![check],
        roster: ReaderRosterVersion(hash(&[(reader, version)])),
        read_policy: ReadPolicyRef(hash(&(source::SCOPE, role))),
        anchor,
        origin: OriginBinding::Real {
            custody: capture.snapshot.id(),
        },
        prev: None,
        uses: BTreeSet::from([source::SCOPE.into()]),
    })
    .map_err(|_| refusal(None, "crossing admission"))
}

/// Build a private candidate, replay through the parser registry and the
/// Waybill read gate, then publish the registry change in one assignment.
pub fn admit(
    capture: Capture,
    registry: &mut Registry,
    intake: Intake<'_>,
) -> Result<Crossings, ParseRefusal> {
    if intake.committed < capture.snapshot.manifest().retrieved_at {
        return Err(refusal(None, "crossing admission before retrieval"));
    }
    let mut candidate = registry.clone();
    capture.register(&mut candidate, intake.policy, intake.plan)?;
    let role = intake.plan.id();
    let (store, pin) = pin(&capture, intake.committed, role)?;
    let anchor = pin.anchor();
    let mut committed = CommittedSnapshots::default();
    let evidence = committed.commit(capture.terms.clone(), &store)?;
    if capture.snapshot.manifest().licence_evidence
        != frr_src::custody::LicenceEvidenceRef::Captured(evidence)
    {
        return Err(refusal(None, "crossing terms binding"));
    }
    let snapshot: SnapshotId = committed.commit(capture.snapshot.clone(), &store)?;
    // Refuse an unusable entry before exposing even its registration.
    // This checks the recipe's exact readable set, independently of the
    // authenticated caller checked on every subsequent query.
    let recipe = frr_src::taint::Principal::Recipe {
        lane: capture.snapshot.manifest().lane,
        manifest: frr_src::taint::InputManifest {
            inputs: vec![frr_src::taint::Readable::Source(source::id())],
        },
    };
    let (_, members) =
        frr_src::access::attest(&recipe, &candidate, [(&capture.snapshot, &pin)], None)
            .map_err(|_| refusal(None, "crossing calibration access"))?;
    if members
        != capture
            .snapshot
            .manifest()
            .raw
            .iter()
            .map(|r| r.digest())
            .collect()
    {
        return Err(refusal(None, "crossing read set"));
    }
    let parser = capture.parser();
    let registration = parser.registration();
    let mut parsers = ParserRegistry::default();
    parsers.register(registration.clone(), parser.clone())?;
    let reading = parsers.interpret_checked(
        &committed,
        snapshot,
        &registration,
        Some((snapshot, TableDigest(capture.expected_table))),
    )?;
    let decoded = committed.read(snapshot, |s, b| parser.read(s, b))?;
    let receipt = receipt(
        &capture,
        &candidate,
        &decoded,
        &reading,
        RecordStamp::new_checked(intake.committed, anchor),
        role,
    )?;
    let mut archive = Archive::for_role(
        candidate.clone(),
        parser,
        source::SCOPE.into(),
        Role::Calibrate,
        role,
    )
    .map_err(|_| refusal(None, "crossing role binding"))?;
    let admission = archive
        .append(receipt, capture.snapshot.clone(), pin, intake.committed)
        .map_err(|_| refusal(None, "crossing archive binding"))?;
    let (witness, availability) = record_witness(&mut archive, admission, &capture.snapshot)?;
    *registry = candidate;
    Ok(Crossings {
        archive,
        anchor,
        admission,
        plan: intake.plan.clone(),
        log: AccessLog::default(),
        reading,
        witness,
        availability,
        counts: decoded.counts,
        source_rows: decoded.source_rows,
    })
}

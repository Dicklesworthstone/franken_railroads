//! BD-0022.1. Exercise the real Claim, evidence-cut and clock machinery
//! against the synchronous slot port. No external authority is enrolled.
mod common;
use common::{MemoryEvidenceReader, base_leaf_request, h};
use frr_claim::{
    AsOf, Claim, ClaimRefusal, ClaimValue, CutDependency, CutInputManifest, DependencyKind,
    FixtureEvidence, InformationCut, forecast::*, resolve, scope::*,
};
use frr_core::{
    Digest,
    ids::{AnchorRef, CellCommitRef, CellId},
    lane::LicenceLane,
    time::{ConversionPolicy, Tick, TimeScale, UtcMillis, witness::*},
};
use std::collections::BTreeSet;

const START: i64 = 1_767_225_601_000;
const KNOWN: i64 = 1_700_000_000_000;
const MODEL: &[u8] = b"frozen fitted artifact";
const LAW: &[u8] = b"frozen distribution";
type Ledger = ForecastLedger<MemorySlots, Script>;

fn at(t: i64) -> UtcMillis {
    UtcMillis::new(t)
}
fn profile(id: &str) -> ClockWitness {
    ClockWitnessRegistry::embedded()
        .unwrap()
        .get(&id.parse().unwrap())
        .unwrap()
        .clone()
}
fn authority() -> TimestampAuthorityRef {
    TimestampAuthorityRef::from_digest(h(77))
}
fn external() -> ClockWitness {
    ClockWitness::new(
        "fixture-tsa".parse().unwrap(),
        ClockSource::ExternalTimestamp {
            authority: authority(),
        },
        TimeScale::Utc,
        ConversionPolicy::RefuseLeapLabels,
        0,
        0,
    )
    .unwrap()
}

#[derive(Clone, Copy)]
enum Sample {
    Sim(i64),
    Host(SyncEvidence),
    External {
        committed: bool,
        wrong: bool,
        time: i64,
    },
    Invalid(ScaleFault),
}

struct Script {
    sample: Sample,
    borrowed: Option<CommitAnchor>,
    calls: Vec<(CommitAnchor, UtcMillis)>,
}

impl ClockWitnessPort for Script {
    fn read_after_durable(
        &mut self,
        anchor: CommitAnchor,
        ack: UtcMillis,
    ) -> Result<(CommitAnchor, ClockEvidence), ScaleFault> {
        self.calls.push((anchor, ack));
        let evidence = match self.sample {
            Sample::Sim(t) => ClockEvidence::SimulatedEpoch { tick: Tick::new(t) },
            Sample::Host(sync_evidence) => ClockEvidence::HostRealtime(HostRealtimeSample {
                before: at(START - 200),
                after: Some(ack),
                sync_evidence,
            }),
            Sample::External {
                committed,
                wrong,
                time,
            } => ClockEvidence::ExternalTimestamp(ExternalTimestampToken {
                authority: authority(),
                covered_root: if wrong {
                    CellCommitRef::from_digest(h(70))
                } else {
                    anchor.head()
                },
                root_committed: committed,
                token_time: at(time),
                token_evidence: TokenEvidence::WithinBound {
                    measured_bound_ms: 0,
                    token_digest: h(87),
                },
            }),
            Sample::Invalid(fault) => return Err(fault),
        };
        Ok((self.borrowed.unwrap_or(anchor), evidence))
    }
}

struct Case {
    ev: FixtureEvidence,
    claim: Claim<i64>,
    req: ForecastRequest,
    item: RosterItem,
    baseline: RosterItem,
    manifest: CutInputManifest,
}

impl Case {
    fn new() -> Self {
        let (reader, _, used, prod, src) = MemoryEvidenceReader::standard();
        let mut ev = FixtureEvidence::new();
        let anchor = AnchorRef::from_digest(h(50));
        let role = RolePlanRef::from_digest(h(49));
        let eligible = BTreeSet::from([src.digest()]);
        ev.insert_anchor(anchor, at(KNOWN));
        ev.insert_read_set(used, eligible.clone());
        ev.insert_producer_proof(reader.producer_proofs[&prod].clone());
        let manifest = CutInputManifest {
            materialized_anchor: anchor,
            eligible: used,
            dependencies: vec![CutDependency {
                digest: src.digest(),
                kind: DependencyKind::SourceBytes,
                committed_at: at(KNOWN),
                committed_anchor: anchor,
                release_bounds: None,
            }],
        };
        ev.insert_cut_manifest(
            anchor,
            at(KNOWN),
            LicenceLane::Open,
            Some(role),
            manifest.clone(),
        );
        let (resolved, cut) = resolve(
            &AsOf::new(anchor, at(KNOWN), InformationCut::TwinRecord, None),
            LicenceLane::Open,
            Some(role),
            &ev,
        )
        .unwrap();
        ev.insert_resolved_cut(cut, resolved, eligible, at(KNOWN));
        let mut leaf = base_leaf_request(cut, used, prod, src);
        ev.insert_estimand(leaf.scope.estimand(), About::Record);
        leaf.value = ClaimValue::Distribution(DistributionRef::from_digest(Digest::hash(LAW)));
        let claim = Claim::source_leaf(leaf, &ev).unwrap();
        ev.insert_canonical_claim(claim.canonical());
        let terms = ForecastTerms {
            target: ForecastTarget {
                estimand: claim.scope().estimand(),
                support: *claim.scope().support(),
                series_segment: SeriesSegmentRef::from_digest(h(6)),
            },
            horizon: HorizonRef::from_digest(h(7)),
            author: ArtifactOrPrincipalRef::from_digest(h(8)),
            family: ForecastFamilyRef::from_digest(h(9)),
            baseline: None,
            resolution: ResolutionContractRef::from_digest(h(10)),
            score: ScorePlanRef::from_digest(h(11)),
            monitoring: MonitorPlanRef::from_digest(h(12)),
        };
        let baseline = RosterItem {
            campaign: h(13),
            arm: h(14),
            track: h(15),
            origin: at(KNOWN),
            period_start: at(START),
            terms,
            role_plan: role,
        };
        let item = RosterItem {
            arm: h(16),
            terms: ForecastTerms {
                baseline: Some(baseline.slot()),
                ..terms
            },
            ..baseline
        };
        let req = ForecastRequest {
            slot: item.slot(),
            terms: item.terms,
            claim: claim.id(),
            artifact: Digest::hash(MODEL),
            dependencies: used,
            role_plan: role,
            input_cutoff: cut,
        };
        Self {
            ev,
            claim,
            req,
            item,
            baseline,
            manifest,
        }
    }

    fn inputs(&self) -> ForecastInputs<'_, i64> {
        ForecastInputs {
            claim: &self.claim,
            artifact: MODEL,
            law: Some(LAW),
            evidence: &self.ev,
        }
    }

    fn ledger(&self, sample: Sample, cell: u8, fault: Option<Injection>) -> Ledger {
        let witness = match sample {
            Sample::Sim(_) => profile("sim-sealed-v1"),
            Sample::External { .. } => external(),
            _ => profile("local-host-profile-v1"),
        };
        let mut slots = MemorySlots::new(CellId::from_digest(h(cell)), at(START - 100));
        slots.inject = fault;
        ForecastLedger::new(
            [self.item, self.baseline],
            slots,
            witness,
            Script {
                sample,
                borrowed: None,
                calls: vec![],
            },
        )
    }

    fn sim(&self) -> Ledger {
        self.ledger(Sample::Sim(999), 90, None)
    }
}

fn rc(fault: ClaimRefusal, expected: u16) {
    eprintln!("expected RC-{expected}, got {fault:?}");
    assert_eq!(fault.code().unwrap().raw(), expected);
    assert!(fault.refusal().is_some());
}

#[test]
fn admit_eligible() {
    let f = Case::new();
    let mut l = f.sim();
    let r = l.admit(f.req, &f.inputs()).unwrap();
    let entry = l.registration(r.slot).unwrap();
    let reading = entry.witness.as_ref().unwrap().reading().unwrap();
    eprintln!("slot {r:?} start {START} latest {:?}", reading.latest());
    assert_eq!(reading.commit(), r.anchor);
    let evidence = entry.witness.as_ref().unwrap().evidence().unwrap();
    assert_eq!(reading.evidence(), evidence.digest());
    assert_eq!(reading.latest(), at(START - 1));
    assert_eq!(
        entry.committed_at.committed_at().digest(),
        Digest::hash(&r.anchor.to_bytes())
    );
    assert_eq!(
        entry.record.digest(),
        Digest::hash(&f.req.canonical_bytes())
    );
    assert!(entry.record.prediction().ends_with(LAW));
    assert_eq!(l.eligibility(r), Eligibility::Eligible);
    l.require_prospective(r).unwrap();
    let base = ForecastRequest {
        slot: f.baseline.slot(),
        terms: f.baseline.terms,
        ..f.req
    };
    let b = l.admit(base, &f.inputs()).unwrap();
    assert_ne!(r.anchor, b.anchor);
    assert_eq!(l.eligibility(b), Eligibility::Eligible);
    assert_ne!(
        RosterItem {
            track: h(91),
            ..f.item
        }
        .slot(),
        r.slot
    );
}

#[test]
fn eligibility_bounds() {
    let f = Case::new();
    for (sample, expected) in [
        (Sample::Sim(1000), Eligibility::Late),
        (
            Sample::External {
                committed: true,
                wrong: false,
                time: START,
            },
            Eligibility::Unresolved,
        ),
        (
            Sample::Host(SyncEvidence::BoundExceeded {
                measured_bound_ms: 120,
                record: h(54),
            }),
            Eligibility::NoWitness,
        ),
        (Sample::Host(SyncEvidence::Missing), Eligibility::NoWitness),
    ] {
        let mut l = f.ledger(sample, 90, None);
        let r = l.admit(f.req, &f.inputs()).unwrap();
        eprintln!(
            "reading {:?} must give {expected:?}",
            l.registration(r.slot).unwrap().witness
        );
        assert_eq!(l.eligibility(r), expected);
        rc(l.require_prospective(r).unwrap_err(), 861);
    }
}

#[test]
fn caller_stamp_refused() {
    let f = Case::new();
    let mut body = serde_json::to_value(f.req).unwrap();
    let decode = |v: &serde_json::Value| {
        let wire = serde_json::to_vec(v).unwrap();
        ForecastRequest::decode(&mut serde_json::Deserializer::from_slice(&wire))
    };
    assert_eq!(decode(&body).unwrap(), f.req);
    for name in ["stamp", "record_stamp", "committed_at"] {
        let mut injected = body.clone();
        injected[name] = serde_json::to_value(common::make_record_stamp(KNOWN, 50)).unwrap();
        rc(decode(&injected).unwrap_err(), 542);
    }
    body["stamp"] = serde_json::Value::Null;
    rc(decode(&body).unwrap_err(), 542);
}

#[test]
fn retry_recovers_anchor() {
    let f = Case::new();
    let mut l = f.ledger(Sample::Sim(999), 90, Some(Injection::LoseReplyAfterWitness));
    assert!(l.admit(f.req, &f.inputs()).is_err());
    let first = l.registration(f.req.slot).unwrap().clone();
    assert!(first.witness.is_some());
    let (slots, mut clock) = l.into_parts();
    clock.sample = Sample::Sim(2000);
    let mut recovered =
        ForecastLedger::new([f.item, f.baseline], slots, profile("sim-sealed-v1"), clock);
    let retry = recovered
        .admit(
            f.req,
            &ForecastInputs {
                law: None,
                ..f.inputs()
            },
        )
        .unwrap();
    eprintln!("lost reply after attachment, retry after deadline at {retry:?}");
    assert_eq!(retry, first.forecast);
    assert_eq!(recovered.registration(retry.slot), Some(&first));
    assert_eq!(recovered.eligibility(retry), Eligibility::Eligible);
    assert_eq!(recovered.into_parts().1.calls.len(), 1);
}

#[test]
fn slot_conflict() {
    let f = Case::new();
    let mut l = f.sim();
    let r = l.admit(f.req, &f.inputs()).unwrap();
    let before = l.registration(r.slot).unwrap().clone();
    let changed = ForecastRequest {
        artifact: Digest::hash(b"replacement"),
        ..f.req
    };
    rc(
        l.admit(
            changed,
            &ForecastInputs {
                artifact: b"replacement",
                ..f.inputs()
            },
        )
        .unwrap_err(),
        630,
    );
    assert_eq!(l.registration(r.slot), Some(&before));
    let (mut slots, clock) = l.into_parts();
    assert_eq!(clock.calls.len(), 1);
    assert_eq!(
        slots.compare_and_append(None, before.record.clone()),
        Err(SlotFault::StaleExpected { current: r.anchor })
    );
    assert_eq!(
        slots.compare_and_append(Some(r.anchor), before.record),
        Ok(r)
    );
}

#[test]
fn baseline_not_linked() {
    let f = Case::new();
    let mut l = f.sim();
    for baseline in [None, Some(f.item.slot())] {
        let mut req = f.req;
        req.terms.baseline = baseline;
        let fault = l.admit(req, &f.inputs()).unwrap_err();
        eprintln!("unlinked baseline {baseline:?} -> {fault:?}");
        assert!(fault.cv6_note().is_some());
        assert!(l.registration(req.slot).is_none());
    }
}

#[test]
fn crash_before_witness() {
    let f = Case::new();
    let mut l = f.ledger(Sample::Sim(999), 90, Some(Injection::CrashBeforeWitness));
    assert!(l.admit(f.req, &f.inputs()).is_err());
    let before = l.registration(f.req.slot).unwrap().clone();
    assert!(before.witness.is_none());
    assert_eq!(l.eligibility(before.forecast), Eligibility::NoWitness);
    let (slots, mut clock) = l.into_parts();
    assert!(clock.calls.is_empty());
    clock.sample = Sample::Sim(1001);
    let mut recovered = ForecastLedger::new([f.item], slots, profile("sim-sealed-v1"), clock);
    let r = recovered.admit(f.req, &f.inputs()).unwrap();
    eprintln!("post-crash witness sampled after boundary for {r:?}");
    assert_eq!(r, before.forecast);
    assert_eq!(recovered.eligibility(r), Eligibility::Late);
    assert_eq!(
        recovered.registration(r.slot).unwrap().record,
        before.record
    );
}

#[test]
fn no_borrowed_reading() {
    let f = Case::new();
    let mut a = f.sim();
    let prior = a.admit(f.req, &f.inputs()).unwrap();
    let (slots, mut clock) = f.ledger(Sample::Sim(999), 91, None).into_parts();
    clock.borrowed = Some(prior.anchor);
    let mut b = ForecastLedger::new([f.item], slots, profile("sim-sealed-v1"), clock);
    rc(b.admit(f.req, &f.inputs()).unwrap_err(), 525);
    let next = b.registration(f.req.slot).unwrap();
    assert_ne!(prior.anchor, next.forecast.anchor);
    assert_eq!(a.registration(f.req.slot).unwrap().record, next.record);
    assert_eq!(b.eligibility(prior), Eligibility::NoWitness);
    assert_eq!(b.eligibility(next.forecast), Eligibility::NoWitness);
    assert_eq!(a.eligibility(prior), Eligibility::Eligible);
}

#[test]
fn ack_after_start() {
    let f = Case::new();
    let sample = Sample::Host(SyncEvidence::WithinBound {
        measured_bound_ms: 35,
        record: h(65),
    });
    let mut l = f.ledger(sample, 90, Some(Injection::DelayAckUntil(at(START + 100))));
    let r = l.admit(f.req, &f.inputs()).unwrap();
    let read = l
        .registration(r.slot)
        .unwrap()
        .witness
        .as_ref()
        .unwrap()
        .reading()
        .unwrap();
    eprintln!(
        "delayed durable acknowledgement, widened bounds {:?} .. {:?}",
        read.earliest(),
        read.latest()
    );
    assert_eq!(read.earliest(), Some(at(START - 260)));
    assert_eq!(read.latest(), at(START + 160));
    assert_eq!(l.eligibility(r), Eligibility::Unresolved);
    assert_eq!(l.into_parts().1.calls, [(r.anchor, at(START + 100))]);
}

#[test]
fn external_timestamp_upper_only() {
    let f = Case::new();
    for (committed, wrong) in [(true, false), (true, true), (false, false)] {
        let mut l = f.ledger(
            Sample::External {
                committed,
                wrong,
                time: START - 1,
            },
            90,
            None,
        );
        let result = l.admit(f.req, &f.inputs());
        if committed && !wrong {
            let r = result.unwrap();
            let read = l
                .registration(r.slot)
                .unwrap()
                .witness
                .as_ref()
                .unwrap()
                .reading()
                .unwrap();
            eprintln!("fixture external token, upper bound only {read:?}");
            assert_eq!(read.earliest(), None);
            assert_eq!(read.latest(), at(START - 1));
            assert_eq!(l.eligibility(r), Eligibility::Eligible);
        } else {
            rc(result.unwrap_err(), 525);
            let entry = l.registration(f.req.slot).unwrap();
            assert!(entry.witness.is_none());
            assert_eq!(l.eligibility(entry.forecast), Eligibility::NoWitness);
        }
    }
}

#[test]
fn cut_ineligible() {
    let mut f = Case::new();
    let mut l = f.sim();
    let other = ForecastRequest {
        role_plan: RolePlanRef::from_digest(h(90)),
        ..f.req
    };
    rc(l.admit(other, &f.inputs()).unwrap_err(), 250);
    let absent = ForecastRequest {
        dependencies: ReadSetRef::from_digest(h(82)),
        ..f.req
    };
    rc(l.admit(absent, &f.inputs()).unwrap_err(), 250);
    f.manifest.dependencies[0].committed_at = at(KNOWN + 1);
    f.ev.insert_cut_manifest(
        f.manifest.materialized_anchor,
        at(KNOWN),
        LicenceLane::Open,
        Some(f.req.role_plan),
        f.manifest.clone(),
    );
    rc(l.admit(f.req, &f.inputs()).unwrap_err(), 250);
    assert!(l.registration(f.req.slot).is_none());
}

#[test]
fn digest_mismatch() {
    let f = Case::new();
    let mut l = f.sim();
    rc(
        l.admit(
            f.req,
            &ForecastInputs {
                artifact: b"changed",
                ..f.inputs()
            },
        )
        .unwrap_err(),
        525,
    );
    let wrong = ForecastRequest {
        claim: frr_core::ids::ClaimId::from_digest(h(4)),
        ..f.req
    };
    rc(l.admit(wrong, &f.inputs()).unwrap_err(), 525);
    assert!(l.registration(f.req.slot).is_none());
}

#[test]
fn deferred_prediction_bytes() {
    let f = Case::new();
    let mut l = f.sim();
    for law in [None, Some(b"other".as_slice())] {
        rc(
            l.admit(f.req, &ForecastInputs { law, ..f.inputs() })
                .unwrap_err(),
            525,
        );
        assert!(l.registration(f.req.slot).is_none());
    }
    let r = l.admit(f.req, &f.inputs()).unwrap();
    assert_eq!(r.anchor.sequence(), 1);
    assert_eq!(l.into_parts().1.calls.len(), 1);
}

#[test]
fn undeclared_scale() {
    let f = Case::new();
    for (fault, code) in [(ScaleFault::Undeclared, 530), (ScaleFault::LeapLabel, 531)] {
        let mut l = f.ledger(Sample::Invalid(fault), 90, None);
        let r = l.admit(f.req, &f.inputs()).unwrap();
        assert_eq!(l.eligibility(r), Eligibility::Unresolved);
        rc(
            l.registration(r.slot)
                .unwrap()
                .witness
                .as_ref()
                .unwrap()
                .scale_refusal()
                .unwrap(),
            code,
        );
    }
}

#[test]
fn determinism() {
    let run = || {
        let f = Case::new();
        let mut l = f.sim();
        let mut bytes = Vec::new();
        for req in [
            ForecastRequest {
                slot: f.baseline.slot(),
                terms: f.baseline.terms,
                ..f.req
            },
            f.req,
            f.req,
        ] {
            let wire = serde_json::to_vec(&req).unwrap();
            let request =
                ForecastRequest::decode(&mut serde_json::Deserializer::from_slice(&wire)).unwrap();
            let r = l.admit(request, &f.inputs()).unwrap();
            let entry = l.registration(r.slot).unwrap();
            let witness = entry.witness.as_ref().unwrap();
            let reading = witness.reading().unwrap();
            let replay = profile("sim-sealed-v1")
                .replay_from_evidence(
                    r.anchor,
                    reading.evidence(),
                    &witness.evidence().unwrap().to_bytes(),
                    &DisabledHostClock,
                )
                .unwrap();
            assert_eq!(&replay, reading);
            assert_eq!(request, req);
            assert_eq!(reading.commit(), r.anchor);
            assert_eq!(l.eligibility(r), Eligibility::Eligible);
            bytes.extend(r.anchor.to_bytes());
            bytes.extend(entry.committed_at.to_bytes());
            bytes.extend(entry.record.root().to_bytes());
            bytes.extend(reading.to_bytes());
        }
        let (slots, clock) = l.into_parts();
        assert_eq!(clock.calls.len(), 2);
        assert_eq!(
            slots
                .read_slot(f.req.slot)
                .unwrap()
                .forecast
                .anchor
                .sequence(),
            3
        );
        bytes
    };
    let a = run();
    eprintln!(
        "baseline first, candidate, duplicate: {} canonical bytes, digest {}",
        a.len(),
        Digest::hash(&a)
    );
    assert_eq!(a, run());
}

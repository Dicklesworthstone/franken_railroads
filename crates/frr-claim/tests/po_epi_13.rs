//! BD-0023.3, PO-EPI-13. Reference outcomes for the native BD-0159 replay.
//! All inputs are synthetic. The public ledger performs admission and close.
mod common;
#[path = "po_epi_13/fixture.rs"]
mod fixture;

use common::h;
use fixture::*;
use frr_claim::{
    ClaimRefusal, ClaimValue, DependencyKind, EvidenceRead, forecast::*, resolve, score::Skill,
};
use frr_core::{
    digest::ContentHash,
    lane::LicenceLane,
    quantity::Rational,
    refusal::{self, ExitCode, RefusalCode},
    time::{
        Tick,
        witness::{
            ClockEvidence, CommitAnchor, DisabledHostClock, ReadingStatus, SyncEvidence,
            WitnessError,
        },
    },
};
use std::collections::BTreeSet;

const LATE: &str = "Late or unwitnessed commitment:";
const CUT: &str = "Information cut ineligible:";
const DIGEST: &str = "Certificate, content digest or cryptographic signature verification failed.";

// Bind the expectation to a unique reviewed meaning, including the exit
// class. The compiled registry owns the numeric assignments.
fn code(meaning: &str, exit: ExitCode) -> RefusalCode {
    let mut rows = refusal::all_rows()
        .iter()
        .filter(|r| r.meaning.starts_with(meaning));
    let row = rows.next().expect("missing forecast refusal");
    assert!(rows.next().is_none(), "ambiguous refusal {meaning}");
    assert_eq!(row.exit, Some(exit));
    row.code
}

fn refused(err: ClaimRefusal, meaning: &str, exit: ExitCode) {
    let expected = code(meaning, exit);
    eprintln!("{meaning} expected {expected:?}, received {err}");
    assert_eq!(err.code(), Some(expected));
    assert_eq!(err.refusal().unwrap().exit, exit);
}

fn admit(s: &Scenario, l: &mut Ledger, r: ForecastRequest) -> ForecastRef {
    l.admit(r, &s.inputs(r)).unwrap()
}

fn row(l: &Ledger, f: ForecastRef) -> &CloseRecord {
    let record = l.disposition(CloseKey::primary(f.slot)).unwrap();
    assert_eq!(record.forecast, f);
    record
}

fn units(r: &CloseRecord) -> (u8, u8, u8) {
    (
        r.issued_units(),
        r.primary_units(),
        r.paired_primary_units(),
    )
}

fn ineligible(l: &mut Ledger, f: ForecastRef, why: Eligibility) {
    assert_eq!(l.eligibility(f), why);
    refused(
        l.require_prospective(f).unwrap_err(),
        LATE,
        ExitCode::REFUSAL,
    );
    let result = l.close(f, anchor(51)).unwrap();
    assert_eq!(
        result,
        Resolution::Ineligible {
            reason: code(LATE, ExitCode::REFUSAL)
        }
    );
    let r = row(l, f);
    assert_eq!(r.eligibility, why);
    assert!(r.score().is_none());
    assert_eq!(units(r), (0, 0, 0));
    eprintln!("{why:?} at {:?} closed as {result:?}, zero units", f.anchor);
}

fn scored(s: &Scenario, l: &mut Ledger, f: ForecastRef, loss: i128) {
    let result = l.close(f, s.service.primary.anchor).unwrap();
    assert!(
        matches!(result, Resolution::Scored { outcome, .. } if outcome == s.outcome),
        "{result:?}"
    );
    let r = row(l, f);
    assert_eq!(r.resolution(), Some(result));
    assert_eq!(r.score().unwrap().loss, Rational::from_integer(loss));
    assert_eq!(r.eligibility, Eligibility::Eligible);
    assert_eq!(r.committed_at, l.registration(f.slot).unwrap().committed_at);
    assert_eq!(
        r.witness.as_ref().unwrap().reading().unwrap().commit(),
        f.anchor
    );
    eprintln!(
        "{:?} loss {loss}, units {:?}, pair {:?}",
        f.anchor,
        units(r),
        r.pair
    );
}

fn report(l: &Ledger, forecasts: [ForecastRef; 2]) -> Vec<u8> {
    let mut bytes = vec![];
    for f in forecasts {
        let record = &l.registration(f.slot).unwrap().record;
        bytes.extend(record.request().canonical_bytes());
        bytes.extend(record.root().to_bytes());
        bytes.extend(row(l, f).canonical_bytes());
    }
    bytes
}

fn replay(s: &Scenario) -> (Ledger, [ForecastRef; 2]) {
    let mut l = s.ledger([s.week.start - 2, s.week.start - 1]);
    let a = admit(s, &mut l, s.candidate);
    let b = admit(s, &mut l, s.comparator);
    scored(s, &mut l, a, 2);
    scored(s, &mut l, b, 4);
    (l, [a, b])
}

#[test]
fn case_16_as_of_replay() {
    let mut s = Scenario::new();
    let (initial, forecasts) = replay(&s);
    let original = report(&initial, forecasts);
    let (corrected, copy, next) = s.append_later();
    let old = &s.service.claims[&s.candidate.claim];
    let restamped = &s.service.claims[&copy];
    assert_eq!(restamped.value(), old.value());
    assert_eq!(restamped.provenance(), old.provenance());
    assert_ne!(restamped.clocks().record(), old.clocks().record());
    assert_ne!(copy, old.id());
    assert_ne!(
        next.terms.target.support.space(),
        s.candidate.terms.target.support.space()
    );
    let ev = &s.service.ev;
    let inputs = |r: ForecastRequest| ev.read_set_members(r.dependencies).unwrap();
    assert!(inputs(s.candidate).contains(&h(41)) && !inputs(s.candidate).contains(&h(44)));
    assert!(inputs(next).contains(&h(44)) && !inputs(next).contains(&h(41)));

    let (mut slots, mut clock) = initial.into_parts();
    assert!(slots.advance_time(at(s.week.next_origin)));
    clock.sample = Sample::Sim([s.week.next_origin + 1].into());
    let mut expanded = s.reopen(slots.with_resolution(s.service.clone()), clock);
    let later = admit(&s, &mut expanded, next);
    assert_eq!(
        expanded.registration(later.slot).unwrap().acknowledged_at,
        at(s.week.next_origin)
    );
    assert_eq!(
        expanded
            .registration(later.slot)
            .unwrap()
            .committed_at
            .first_known_at(),
        at(s.week.next_origin)
    );
    assert_eq!(expanded.eligibility(later), Eligibility::Eligible);
    let revised = expanded
        .revise(forecasts[0], anchor(52), vintage(2))
        .unwrap();
    assert_eq!(revised.revised.outcome, corrected);
    assert!(revised.rescore.is_some());
    assert_eq!(s.service.claims[&corrected].supersedes(), Some(s.outcome));
    for (f, loss) in forecasts.into_iter().zip([3, 5]) {
        let r = expanded
            .disposition(CloseKey {
                slot: f.slot,
                revision: Some(vintage(2)),
            })
            .unwrap();
        assert_eq!(r.score().unwrap().loss, Rational::from_integer(loss));
        assert_eq!(units(r), (0, 0, 0));
    }
    assert_eq!(report(&expanded, forecasts), original);

    // Reconstruct on an empty store with the larger evidence history. No
    // cached registration or close can satisfy this byte comparison.
    let (fresh, again) = replay(&s);
    let recomputed = report(&fresh, again);
    eprintln!(
        "D0 {} bytes, original {}, replay {}",
        original.len(),
        ContentHash::hash(&original),
        ContentHash::hash(&recomputed)
    );
    assert_eq!(again, forecasts);
    assert_eq!(recomputed, original);

    // Audit the archived observation itself. Neither a current clock nor
    // another timely arm's evidence may stand in for the original sample.
    let profile = Script::sim([]).profile();
    for (f, ms) in forecasts
        .into_iter()
        .zip([s.week.start - 2, s.week.start - 1])
    {
        let sealed = expanded.registration(f.slot).unwrap();
        assert_eq!(fresh.registration(f.slot), Some(sealed));
        let witness = sealed.witness.as_ref().unwrap();
        assert_eq!(row(&fresh, f).witness.as_ref(), Some(witness));
        let reading = witness.reading().unwrap();
        let evidence = ClockEvidence::SimulatedEpoch {
            tick: Tick::new(ms - EPOCH),
        };
        assert_eq!(witness.evidence(), Some(evidence));
        assert_eq!(
            (reading.earliest(), reading.latest()),
            (Some(at(ms)), at(ms))
        );
        let playback = |sample: ClockEvidence| {
            profile.replay_from_evidence(
                f.anchor,
                reading.evidence(),
                &sample.to_bytes(),
                &DisabledHostClock,
            )
        };
        assert_eq!(playback(evidence).unwrap().to_bytes(), reading.to_bytes());
        let other = forecasts.into_iter().find(|arm| *arm != f).unwrap();
        let swapped = row(&fresh, other)
            .witness
            .as_ref()
            .unwrap()
            .evidence()
            .unwrap();
        assert!(matches!(
            playback(swapped),
            Err(WitnessError::EvidenceDigestMismatch { .. })
        ));
    }
}

#[test]
fn case_17_ineligible_information() {
    let mut s = Scenario::new();
    let w = s.week;
    let mut late = s.open(80, w.week_late, Script::sim([w.week_late]), None);
    let f = admit(&s, &mut late, s.candidate);
    ineligible(&mut late, f, Eligibility::Late);

    let wrong = Scenario::build(true);
    let mut l = wrong.ledger([w.start - 1]);
    let f = admit(&wrong, &mut l, wrong.candidate);
    let err = l.close(f, anchor(51)).unwrap_err();
    eprintln!("wrong target at close, {err}");
    assert!(
        matches!(err, ClaimRefusal::PendingRegistryReview { detail, .. } if detail.contains("outcome definition"))
    );
    assert!(l.disposition(CloseKey::primary(f.slot)).is_none());

    s.append_later();
    let revised = s.service.revised.as_ref().unwrap().cut;
    let future = s
        .service
        .predict(s.roster[0], revised, h(102), ClaimValue::Exact(w.corrected));
    let mut leaked = s
        .service
        .ev
        .read_set_members(s.candidate.dependencies)
        .unwrap();
    let actual = &s.service.claims[&s.outcome];
    leaked.extend(
        s.service
            .ev
            .read_set_members(actual.provenance().used_inputs())
            .unwrap(),
    );
    let early = ForecastRequest {
        dependencies: members(&mut s.service.ev, leaked),
        ..s.candidate
    };
    let mut l = s.ledger([w.start - 1]);
    for request in [future, early] {
        refused(
            l.admit(request, &s.inputs(request)).unwrap_err(),
            CUT,
            ExitCode::REFUSAL,
        );
        assert!(l.registration(request.slot).is_none());
    }
    let timely = admit(&s, &mut l, s.candidate);
    scored(&s, &mut l, timely, 2);
}

#[test]
fn case_18_dependency_closure() {
    let s = Scenario::new();
    let r = s.candidate;
    let cut = s.service.ev.resolved_cut(r.input_cutoff).unwrap();
    let query = cut.as_of();
    let lane = LicenceLane::Open;
    for kind in [
        DependencyKind::Crosswalk,
        DependencyKind::LearnedFeature,
        DependencyKind::FittedParameter,
    ] {
        let mut ev = s.service.ev.clone();
        let mut manifest = ev.resolve_cut_inputs(query, lane, cut.roles()).unwrap();
        let source = manifest
            .dependencies
            .iter_mut()
            .find(|d| d.kind == DependencyKind::SourceBytes)
            .unwrap();
        source.committed_at = at(s.week.origin - 1);
        source.committed_anchor = anchor(89);
        ev.insert_anchor(source.committed_anchor, source.committed_at);
        let original = manifest.clone();
        let late = at(s.week.origin + 1);
        ev.insert_anchor(anchor(90), late);
        let dep = manifest
            .dependencies
            .iter_mut()
            .find(|d| d.kind == kind)
            .unwrap();
        assert!(
            ev.read_set_members(r.dependencies)
                .unwrap()
                .contains(&dep.digest)
        );
        dep.committed_at = late;
        dep.committed_anchor = anchor(90);
        ev.insert_cut_manifest(query.anchor(), query.cutoff(), lane, cut.roles(), manifest);
        let mut l = s.ledger([s.week.start - 1]);
        eprintln!("source unchanged, {kind:?} committed 1 ms after origin");
        refused(
            resolve(query, lane, cut.roles(), &ev).unwrap_err(),
            CUT,
            ExitCode::REFUSAL,
        );
        let invalid = ForecastInputs {
            evidence: &ev,
            ..s.inputs(r)
        };
        refused(l.admit(r, &invalid).unwrap_err(), CUT, ExitCode::REFUSAL);
        assert!(l.registration(r.slot).is_none());
        ev.insert_cut_manifest(query.anchor(), query.cutoff(), lane, cut.roles(), original);
        let eligible = ForecastInputs {
            evidence: &ev,
            ..s.inputs(r)
        };
        let f = l.admit(r, &eligible).unwrap();
        scored(&s, &mut l, f, 2);
    }
}

fn sync() -> SyncEvidence {
    SyncEvidence::WithinBound {
        measured_bound_ms: 35,
        record: h(65),
    }
}

#[test]
fn case_19_commit_stamps() {
    let s = Scenario::new();
    let start = s.week.start;
    let body = serde_json::to_value(s.candidate).unwrap();
    let decode = |v: &serde_json::Value| {
        let wire = serde_json::to_vec(v).unwrap();
        ForecastRequest::decode(&mut serde_json::Deserializer::from_slice(&wire))
    };
    assert_eq!(decode(&body).unwrap(), s.candidate);
    for (name, value) in [
        ("committed_at", serde_json::json!(s.week.origin - 1)),
        (
            "record_stamp",
            serde_json::json!(common::make_record_stamp(start - 1, 50)),
        ),
        ("stamp", serde_json::Value::Null),
    ] {
        let mut injected = body.clone();
        injected[name] = value;
        refused(
            decode(&injected).unwrap_err(),
            "Caller-supplied stamp:",
            ExitCode::INTEGRITY,
        );
    }

    for (evidence, status, why) in [
        (sync(), ReadingStatus::Within, Eligibility::Unresolved),
        (
            SyncEvidence::Missing,
            ReadingStatus::EvidenceMissing,
            Eligibility::NoWitness,
        ),
        (
            SyncEvidence::BoundExceeded {
                measured_bound_ms: 90,
                record: h(66),
            },
            ReadingStatus::BoundExceeded,
            Eligibility::NoWitness,
        ),
    ] {
        let script = Script::new(Sample::Host {
            before: start - 100,
            sync: evidence,
        });
        let mut l = s.open(80, start - 1, script, None);
        let f = admit(&s, &mut l, s.candidate);
        let reading = l
            .registration(f.slot)
            .unwrap()
            .witness
            .as_ref()
            .unwrap()
            .reading()
            .unwrap();
        assert_eq!(reading.status(), status);
        assert!(reading.earliest().unwrap() < at(start) && reading.latest() > at(start));
        ineligible(&mut l, f, why);
    }
    // Synthetic token on the committed root. Without a lower bound a token
    // exactly at the boundary cannot establish either precedence or lateness.
    for (time, committed) in [(start - 1, true), (start, true), (start - 1, false)] {
        let script = Script::new(Sample::External { time, committed });
        let mut l = s.open(80, start - 2, script, None);
        let result = l.admit(s.candidate, &s.inputs(s.candidate));
        if !committed {
            refused(result.unwrap_err(), DIGEST, ExitCode::INTEGRITY);
            let f = l.registration(s.candidate.slot).unwrap().forecast;
            ineligible(&mut l, f, Eligibility::NoWitness);
            continue;
        }
        let f = result.unwrap();
        let reading = l
            .registration(f.slot)
            .unwrap()
            .witness
            .as_ref()
            .unwrap()
            .reading()
            .unwrap();
        assert_eq!((reading.earliest(), reading.latest()), (None, at(time)));
        if time < start {
            scored(&s, &mut l, f, 2);
        } else {
            ineligible(&mut l, f, Eligibility::Unresolved);
        }
    }
}

#[test]
fn case_20_durable_before_witness() {
    let s = Scenario::new();
    let r = s.candidate;
    let start = s.week.start;
    let ack = at(start + 100);
    let script = Script::new(Sample::Host {
        before: start - 200,
        sync: sync(),
    });
    let mut l = s.open(80, start - 100, script, Some(Injection::DelayAckUntil(ack)));
    let f = admit(&s, &mut l, r);
    let entry = l.registration(f.slot).unwrap();
    assert!(entry.committed_at.first_known_at() < at(start));
    assert_eq!(entry.acknowledged_at, ack);
    let reading = entry.witness.as_ref().unwrap().reading().unwrap();
    assert_eq!(
        (reading.earliest(), reading.latest()),
        (Some(at(start - 260)), at(start + 160))
    );
    ineligible(&mut l, f, Eligibility::Unresolved);
    assert_eq!(l.into_parts().1.calls, [(f.anchor, ack)]);

    let mut l = s.open(
        80,
        start - 100,
        Script::sim([]),
        Some(Injection::CrashBeforeWitness),
    );
    assert!(l.admit(r, &s.inputs(r)).is_err());
    let durable = l.registration(r.slot).unwrap().clone();
    assert!(durable.witness.is_none());
    assert_eq!(l.eligibility(durable.forecast), Eligibility::NoWitness);
    let (slots, clock) = l.into_parts();
    assert!(clock.calls.is_empty());
    let mut recovered = s.reopen(slots, Script::sim([start + 1]));
    let f = admit(&s, &mut recovered, r);
    assert_eq!(f, durable.forecast);
    assert_eq!(
        recovered.registration(r.slot).unwrap().record,
        durable.record
    );
    ineligible(&mut recovered, f, Eligibility::Late);

    let mut a = s.ledger([start - 1]);
    let first = admit(&s, &mut a, r);
    let original = a.registration(r.slot).unwrap().clone();
    let mut borrowed = Script::sim([start - 1]);
    borrowed.borrowed = Some(first.anchor);
    let mut b = s.open(81, start - 100, borrowed, None);
    refused(
        b.admit(r, &s.inputs(r)).unwrap_err(),
        DIGEST,
        ExitCode::INTEGRITY,
    );
    let other = b.registration(r.slot).unwrap().clone();
    assert_eq!(other.record, original.record);
    assert_ne!(other.forecast.anchor, first.anchor);
    assert!(other.witness.is_none());
    ineligible(&mut b, other.forecast, Eligibility::NoWitness);
    assert_eq!(admit(&s, &mut a, r), first);
    assert_eq!(a.registration(r.slot), Some(&original));
    scored(&s, &mut a, first, 2);
    assert_eq!(a.into_parts().1.calls.len(), 1);
}

// Run the winning admit after the other caller has seen an empty slot
// and built its own prediction. Both appends hit the same MemorySlots.
// No test code supplies the stale anchor or selects the conflict outcome.
struct RacingSlots<'a> {
    scenario: &'a Scenario,
    slots: Option<MemorySlots<Service>>,
    winner: ForecastRequest,
    committed: Option<ForecastRegistration>,
}

impl SlotAppend for RacingSlots<'_> {
    fn read_slot(&self, slot: ForecastSlotRef) -> Option<&ForecastRegistration> {
        self.slots.as_ref().unwrap().read_slot(slot)
    }

    fn compare_and_append(
        &mut self,
        expected: Option<CommitAnchor>,
        record: SlotRecord,
    ) -> Result<ForecastRef, SlotFault> {
        let slots = self.slots.take().unwrap();
        let s = self.scenario;
        assert!(expected.is_none() && slots.read_slot(self.winner.slot).is_none());
        assert_eq!(record.request().slot, self.winner.slot);
        let crash = slots.inject == Some(Injection::CrashBeforeWitness);
        let mut first = s.reopen(slots, Script::sim([s.week.start - 1]));
        let lost = first
            .admit(self.winner, &s.inputs(self.winner))
            .unwrap_err();
        assert!(
            matches!(lost, ClaimRefusal::PendingRegistryReview { detail, .. } if detail.contains("Durability"))
        );
        let (mut slots, clock) = first.into_parts();
        let entry = slots.read_slot(self.winner.slot).unwrap();
        assert_eq!(entry.record.request(), &self.winner);
        assert_eq!(entry.witness.is_none(), crash);
        assert_eq!(clock.calls.len(), usize::from(!crash));
        self.committed = Some(entry.clone());
        assert!(slots.advance_time(at(s.week.start + 1)));
        let result = slots.compare_and_append(expected, record);
        self.slots = Some(slots);
        result
    }

    fn attach(&mut self, witness: ForecastCommitWitness) -> Result<(), SlotFault> {
        self.slots.as_mut().unwrap().attach(witness)
    }
}

fn race_admissions(s: &Scenario, winner: ForecastRequest, next: ForecastRequest, fault: Injection) {
    let start = s.week.start;
    let (slots, clock) = s
        .open(80, start - 100, Script::sim([start + 1]), Some(fault))
        .into_parts();
    let race = RacingSlots {
        scenario: s,
        slots: Some(slots),
        winner,
        committed: None,
    };
    let mut pending = ForecastLedger::new(s.roster.clone(), race, clock.profile(), clock);
    let result = pending.admit(next, &s.inputs(next));
    let (race, clock) = pending.into_parts();
    let original = race.committed.unwrap();
    let f = original.forecast;
    let same = winner == next;
    let crash = fault == Injection::CrashBeforeWitness;
    if same {
        assert_eq!(result.unwrap(), f);
    } else {
        refused(
            result.unwrap_err(),
            "Rewrite under committed identity:",
            ExitCode::CONFLICT,
        );
    }
    // Only an identical request may supply a missing witness. It cannot
    // backdate that reading, even if its own preparation started on time.
    assert_eq!(clock.calls.len(), usize::from(crash && same));
    let mut retry = s.reopen(race.slots.unwrap(), clock);
    if !same {
        assert_eq!(retry.registration(f.slot), Some(&original));
    }
    assert_eq!(admit(s, &mut retry, winner), f);
    let final_entry = retry.registration(f.slot).unwrap();
    assert_eq!(final_entry.record, original.record);
    assert_eq!(final_entry.committed_at, original.committed_at);
    assert_eq!(final_entry.acknowledged_at, original.acknowledged_at);
    if crash {
        ineligible(&mut retry, f, Eligibility::Late);
    } else {
        assert_eq!(final_entry, &original);
        let estimate = if winner == s.candidate {
            s.week.candidate
        } else {
            s.week.competing
        };
        scored(
            s,
            &mut retry,
            f,
            i128::from(estimate.abs_diff(s.week.observed)),
        );
        assert_eq!(units(row(&retry, f)), (1, 1, 0));
    }
    let (slots, clock) = retry.into_parts();
    assert_eq!(slots.dispositions().len(), 1);
    if crash {
        assert_eq!(clock.calls, [(f.anchor, original.acknowledged_at)]);
    } else {
        assert!(clock.calls.is_empty());
    }
    eprintln!(
        "slot {:?}, {fault:?}, identical {same}, one committed disposition",
        f.anchor
    );
}

#[test]
fn case_21_slot_race() {
    let s = Scenario::new();
    let start = s.week.start;
    let r = s.candidate;
    assert_eq!(r.slot, s.competing.slot);
    // Each worker prepared against an empty slot. Exercise the actual port
    // with both stale writes after the winner loses its acknowledgement.
    let prepare = |req| {
        let mut branch = s.ledger([start - 1]);
        let f = admit(&s, &mut branch, req);
        branch.registration(f.slot).unwrap().clone()
    };
    let identical = prepare(r);
    let different = prepare(s.competing);
    let mut l = s.open(
        80,
        start - 100,
        Script::sim([start - 1]),
        Some(Injection::LoseReplyAfterWitness),
    );
    assert!(l.admit(r, &s.inputs(r)).is_err());
    let winner = l.registration(r.slot).unwrap().clone();
    assert_eq!(winner, identical);
    assert_ne!(different.record.prediction(), winner.record.prediction());
    let (mut slots, mut clock) = l.into_parts();
    assert_eq!(
        slots.compare_and_append(None, identical.record),
        Err(SlotFault::StaleExpected {
            current: winner.forecast.anchor
        })
    );
    assert_eq!(
        slots.compare_and_append(None, different.record),
        Err(SlotFault::KeyConflict)
    );
    clock.sample = Sample::Sim([start + 1].into());
    let mut retry = s.reopen(slots, clock);
    let f = admit(&s, &mut retry, r);
    assert_eq!(retry.registration(r.slot), Some(&winner));
    refused(
        retry
            .admit(s.competing, &s.inputs(s.competing))
            .unwrap_err(),
        "Rewrite under committed identity:",
        ExitCode::CONFLICT,
    );
    refused(
        retry.close(different.forecast, anchor(51)).unwrap_err(),
        DIGEST,
        ExitCode::INTEGRITY,
    );
    assert!(retry.disposition(CloseKey::primary(r.slot)).is_none());
    scored(&s, &mut retry, f, 2);
    assert_eq!(units(row(&retry, f)), (1, 1, 0));
    let (slots, clock) = retry.into_parts();
    assert_eq!(clock.calls, [(f.anchor, at(start - 100))]);
    assert_eq!(slots.dispositions().len(), 1);
    assert_eq!(slots.read_slot(r.slot), Some(&winner));

    for fault in [
        Injection::LoseReplyAfterWitness,
        Injection::CrashBeforeWitness,
    ] {
        for first in [r, s.competing] {
            for second in [r, s.competing] {
                race_admissions(&s, first, second, fault);
            }
        }
    }
}

fn pair(r: &CloseRecord) -> &PairDisposition {
    &r.pair.as_ref().unwrap().disposition
}

#[test]
fn case_22_pairing() {
    let s = Scenario::new();
    let t = s.week.start;
    let expected = PairDisposition::Paired {
        candidate: Rational::from_integer(2),
        comparator: Rational::from_integer(4),
        skill: Skill::Ratio(Rational::new(1, 2).unwrap()),
    };
    for order in [[s.candidate, s.comparator], [s.comparator, s.candidate]] {
        for baseline_first in [false, true] {
            let mut l = s.ledger([t - 2, t - 1]);
            let [first, second] = order.map(|r| admit(&s, &mut l, r));
            let (a, b) = if first.slot == s.candidate.slot {
                (first, second)
            } else {
                (second, first)
            };
            assert_ne!(a.anchor, b.anchor);
            if baseline_first {
                scored(&s, &mut l, b, 4);
            }
            scored(&s, &mut l, a, 2);
            scored(&s, &mut l, b, 4);
            assert_eq!(row(&l, a).pair.as_ref().unwrap().comparator, b.slot);
            assert_eq!(pair(row(&l, a)), &expected);
            assert_eq!(units(row(&l, a)), (1, 1, 1));
            assert_eq!(units(row(&l, b)), (1, 1, 0));
            assert_eq!(l.into_parts().0.dispositions().len(), 2);
        }
    }

    for backup in [false, true] {
        let mut l = s.ledger([t - 2, t - 1]);
        if backup {
            let spare = admit(&s, &mut l, s.fallback);
            scored(&s, &mut l, spare, 1);
            let r = row(&l, spare);
            assert_eq!(r.kind, TrackKind::Fallback);
            assert_eq!(r.track, h(38));
            assert_eq!(units(r), (1, 0, 0));
        }
        let a = admit(&s, &mut l, s.candidate);
        scored(&s, &mut l, a, 2);
        assert_eq!(pair(row(&l, a)), &PairDisposition::ComparatorAbsent);
        assert_eq!(units(row(&l, a)), (1, 1, 0));
        assert!(l.registration(s.comparator.slot).is_none());
    }

    let mut l = s.ledger([t - 1, t + 1, t + 2]);
    let a = admit(&s, &mut l, s.candidate);
    let late = admit(&s, &mut l, s.comparator);
    let diagnostic = admit(&s, &mut l, s.diagnostic);
    scored(&s, &mut l, a, 2);
    assert_eq!(units(row(&l, a)), (1, 1, 0));
    assert_eq!(
        pair(row(&l, a)),
        &PairDisposition::ComparatorIneligible(Eligibility::Late)
    );
    ineligible(&mut l, late, Eligibility::Late);
    scored(&s, &mut l, diagnostic, 4);
    assert_eq!(row(&l, diagnostic).track, h(39));
    assert_eq!(units(row(&l, diagnostic)), (1, 0, 0));

    // A distribution reference alone cannot reserve a pre-period anchor.
    let r = s.distribution;
    let mut pending = Scenario::new();
    assert!(pending.service.laws.remove(&r.slot).is_some());
    let mut l = pending.ledger([]);
    refused(
        l.admit(r, &pending.inputs(r)).unwrap_err(),
        DIGEST,
        ExitCode::INTEGRITY,
    );
    assert!(l.registration(r.slot).is_none());
    let (slots, clock) = l.into_parts();
    assert!(clock.calls.is_empty());
    let mut slots = slots.with_resolution(s.service.clone());
    slots.inject = Some(Injection::DelayAckUntil(at(t + 1)));
    let mut after = s.reopen(slots, Script::sim([t + 1]));
    let f = admit(&s, &mut after, r);
    ineligible(&mut after, f, Eligibility::Late);
    let mut before = s.ledger([t - 1]);
    let valid = admit(&s, &mut before, r);
    assert_eq!(before.eligibility(valid), Eligibility::Eligible);
    assert!(
        before
            .registration(r.slot)
            .unwrap()
            .record
            .prediction()
            .ends_with(&s.inputs(r).law.unwrap().law_bytes().unwrap())
    );
}

#[test]
fn case_23_reporting_week() {
    let s = Scenario::new();
    let w = s.week;
    // Jan 1, 2026 is Thursday. In January, Eastern midnight is 05:00 UTC.
    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    let eastern_midnight = EPOCH + 5 * HOUR;
    assert_eq!(w.start, eastern_midnight + 2 * DAY + MINUTE);
    assert_eq!(w.end, eastern_midnight + 9 * DAY - MINUTE);
    assert_eq!(w.week_late, w.start + 7 * DAY);
    assert_eq!(w.filing, eastern_midnight + 13 * DAY + 17 * HOUR);
    assert!(w.end < w.before_filing && w.before_filing < w.filing);
    for time in [w.start - 1, w.start, w.start + 1, w.before_filing] {
        let mut l = s.open(80, time, Script::sim([time]), None);
        let f = admit(&s, &mut l, s.candidate);
        eprintln!(
            "EP 724 commit {time}, start {}, filing {}",
            w.start, w.filing
        );
        if time < w.start {
            scored(&s, &mut l, f, 2);
            assert_eq!(units(row(&l, f)), (1, 1, 0));
        } else {
            ineligible(&mut l, f, Eligibility::Late);
        }
    }
}

// Interleave two real close calls at the compare-and-append boundary. The
// inner call wins and loses its reply. The outer has already prepared its
// batch against the empty close book and now encounters the durable pair.
struct Interleaved<'a> {
    scenario: &'a Scenario,
    slots: Option<MemorySlots<Service>>,
    committed: Vec<CloseRecord>,
}

impl SlotAppend for Interleaved<'_> {
    fn read_slot(&self, slot: ForecastSlotRef) -> Option<&ForecastRegistration> {
        self.slots.as_ref().unwrap().read_slot(slot)
    }
    fn compare_and_append(
        &mut self,
        expected: Option<CommitAnchor>,
        record: SlotRecord,
    ) -> Result<ForecastRef, SlotFault> {
        self.slots
            .as_mut()
            .unwrap()
            .compare_and_append(expected, record)
    }
    fn attach(&mut self, witness: ForecastCommitWitness) -> Result<(), SlotFault> {
        self.slots.as_mut().unwrap().attach(witness)
    }
}

impl CloseAppend for Interleaved<'_> {
    type Reader = Service;
    fn reader(&self) -> &Service {
        self.slots.as_ref().unwrap().reader()
    }
    fn closed(&self, key: CloseKey) -> Option<&CloseRecord> {
        self.slots.as_ref().unwrap().closed(key)
    }
    fn review(&mut self, changes: BTreeSet<Discrepancy>) -> Result<(), SlotFault> {
        self.slots.as_mut().unwrap().review(changes)
    }
    fn append_close(&mut self, batch: CloseBatch) -> Result<(), SlotFault> {
        let mut slots = self.slots.take().unwrap();
        assert_eq!(slots.dispositions().len(), 0);
        assert_eq!(batch.records().count(), 2);
        let candidate = batch.records().next().unwrap().forecast;
        slots.inject = Some(Injection::LoseReplyAfterClose);
        let mut other = self.scenario.reopen(slots, Script::sim([]));
        let lost = other.close(candidate, anchor(51)).unwrap_err();
        assert!(
            matches!(lost, ClaimRefusal::PendingRegistryReview { detail, .. } if detail.contains("Durability"))
        );
        let (mut slots, _) = other.into_parts();
        self.committed = slots.dispositions().cloned().collect();
        assert_eq!(self.committed.len(), 2);
        let result = slots.append_close(batch);
        self.slots = Some(slots);
        result
    }
}

#[test]
fn case_24_duplicate_resolution() {
    let mut s = Scenario::new();
    let mut l = s.ledger([s.week.start - 2, s.week.start - 1]);
    let a = admit(&s, &mut l, s.candidate);
    let b = admit(&s, &mut l, s.comparator);
    let (slots, clock) = l.into_parts();
    let race = Interleaved {
        scenario: &s,
        slots: Some(slots),
        committed: vec![],
    };
    let mut l = ForecastLedger::new(s.roster.clone(), race, clock.profile(), clock);
    let result = l.close(a, anchor(51)).unwrap();
    let (
        Interleaved {
            slots, committed, ..
        },
        clock,
    ) = l.into_parts();
    let winner = committed.iter().find(|r| r.forecast == a).unwrap();
    assert_eq!(winner.resolution(), Some(result));
    assert!(matches!(result, Resolution::Scored { outcome, .. } if outcome == s.outcome));
    let mirror = s.service.primary.releases[1];
    assert!(matches!(mirror.delivery, Delivery::Mirror(_)));
    assert!(mirror.received < s.service.primary.releases[0].received);
    s.service.primary.releases.push(mirror);
    s.service.primary.releases.reverse();
    // A fresh close must make the same selection, even when the first
    // caller supplies the fastest delivery twice.
    let (fresh, arms) = replay(&s);
    assert_eq!(arms, [a, b]);
    assert_eq!(row(&fresh, a).canonical_bytes(), winner.canonical_bytes());
    let slots = slots.unwrap().with_resolution(s.service.clone());
    let mut l = s.reopen(slots, clock);
    assert_eq!(l.close(a, anchor(51)).unwrap(), result);
    assert_eq!(l.close(a, anchor(51)).unwrap(), result);
    scored(&s, &mut l, b, 4);
    let r = row(&l, a);
    assert_eq!(r.canonical_bytes(), winner.canonical_bytes());
    assert_eq!(r.releases.len(), 2);
    let duplicate = r.releases.iter().find(|f| f.release == mirror).unwrap();
    assert_eq!(duplicate.disposition, ReleaseDisposition::Duplicate);
    assert!(duplicate.mirror.is_some());
    assert_eq!(units(r), (1, 1, 1));
    assert_eq!(units(row(&l, b)), (1, 1, 0));
    let (slots, clock) = l.into_parts();
    assert!(slots.discrepancies().is_empty());
    assert_eq!(clock.calls.len(), 2);
    assert!(slots.dispositions().eq(committed.iter()));
    eprintln!(
        "lost reply, concurrent retry and duplicate mirror preserved two arm scores and one paired unit"
    );
}

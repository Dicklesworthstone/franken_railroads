//! BD-0089. The fixtures are synthetic examples, never a release authorization.
#[path = "support/cut.rs"]
mod cut;
#[path = "support/audit.rs"]
mod support;
use Disposition::*;
use Jurisdiction::*;
use frr_core::Digest;
use frr_regime::{audit::*, *};
use std::collections::BTreeSet;
use support::{Fixture, LAW};

fn id(n: u32) -> LawVersionId {
    LawVersionId::new_checked(n)
}

fn evaluate(f: &Fixture) -> Result<AuditReceipt, AuditError> {
    f.input.clone().evaluate(&f.bytes)
}

fn audit(f: &Fixture) -> AuditReceipt {
    let receipt = evaluate(f).expect("well-formed audit");
    eprintln!(
        "synthetic revision {:?} counts {:?} blocked {:?} digest {}",
        receipt.register_revision,
        receipt.by_jurisdiction,
        receipt.blocked,
        receipt.digest()
    );
    assert!(receipt.synthetic);
    receipt
}

fn row(r: &AuditReceipt, n: u32) -> &RowDisposition {
    r.rows.iter().find(|r| r.row == id(n)).unwrap()
}

fn scope(jurisdiction: Jurisdiction, n: u32) -> JurisdictionScope {
    JurisdictionScope {
        jurisdiction,
        rows: vec![id(n)],
    }
}

#[test]
fn planted_1145_flagged() {
    let mut f = Fixture::planted();
    let r = audit(&f);
    let plant = row(&r, 1145);
    assert_eq!(plant.disposition, Stale);
    assert_eq!(plant.snapshot, Digest::hash(LAW));
    assert!(plant.review.is_some());
    assert_eq!(plant.verified_at, plant.previous_at);
    assert_eq!(r.blocked, [scope(Us, 1145)]);
    assert_eq!(r.by_jurisdiction[0].stale, 1);
    let check = &mut f.input.dockets.observations[1];
    assert!(matches!(
        check.review.as_ref().unwrap().status,
        LawStatus::Vacated { .. }
    ));
    check.planted_error = false;
    assert_eq!(
        row(&audit(&f), 1145).disposition,
        Stale,
        "a reviewed mismatch, independent of the plant flag"
    );
    f.input.dockets.observations[1].review = None;
    assert_eq!(
        row(&audit(&f), 1145).disposition,
        Verified,
        "no code infers a status from a provision id"
    );
}

#[test]
fn planted_label_kept() {
    let f = Fixture::planted();
    let seed = serde_json::to_vec(&f.input).unwrap();
    let r = audit(&f);
    assert!(row(&r, 1145).planted_error);
    assert!(f.input.dockets.observations[1].planted_error);
    assert_eq!(f.input.register.laws[1].status, LawStatus::InForce);
    assert_eq!(serde_json::to_vec(&f.input).unwrap(), seed);
    let mut changed = r.clone();
    changed.rows[1].planted_error = false;
    assert_ne!(changed.digest(), r.digest());
}

#[test]
fn stay_with_unchanged_text() {
    let clean = audit(&Fixture::clean());
    let stay = audit(&Fixture::stay());
    let (before, after) = (row(&clean, 1144), row(&stay, 1144));
    assert_eq!(before.attempts, after.attempts);
    assert_eq!(before.snapshot, after.snapshot);
    assert_ne!(before.docket, after.docket);
    assert_eq!(before.disposition, Verified);
    assert_eq!(
        after.disposition, PendingReview,
        "the separate order suspends current use"
    );
    assert_eq!(after.pending_actions, [DocketActionId::new(789)]);
    assert_eq!(after.verified_at, after.previous_at);
    assert!(after.verified_at < after.checked_at);
    assert_eq!(stay.blocked, [scope(Us, 1144)]);
    assert_eq!(stay.releasable, [scope(Us, 1145)]);
}

const NEW: &[u8] = b"Synthetic revision. Part 1145 takes effect for this example.";
fn change(f: &mut Fixture, i: usize) {
    let attempt = f.capture(NEW);
    f.input.dockets.observations[i].attempts[0] = attempt;
    f.rebind();
}

#[test]
fn changed_digest_no_parser_edit() {
    let mut f = Fixture::clean();
    change(&mut f, 1);
    let r = audit(&f);
    let disputed = row(&r, 1145);
    assert_eq!(disputed.disposition, PendingReview);
    assert_eq!(disputed.successor, None);
    assert_eq!(disputed.verified_at, disputed.previous_at);
    assert!(
        matches!(disputed.attempts[0], Attempt::Captured {digest,..} if digest == Digest::hash(NEW))
    );
    assert_eq!(r.blocked, [scope(Us, 1145)]);
    assert_eq!(r.by_jurisdiction[0].pending_review, 1);
    assert!(matches!(
        f.input.register.laws[1].status,
        LawStatus::Vacated { .. }
    ));
}

#[test]
fn unreachable_then_unverified() {
    for age in [89, 90, 91] {
        let mut f = Fixture::clean();
        let today = f.input.register.laws[1]
            .verified_on
            .checked_add_days(age)
            .unwrap();
        f.input.today = today;
        f.input.register.as_of = today;
        for obs in &mut f.input.dockets.observations {
            obs.checked_at = today.start_of_day().unwrap();
            obs.attempts = vec![Attempt::Unreachable];
        }
        f.rebind();
        let r = audit(&f);
        let law = row(&r, 1145);
        assert_eq!(law.verified_at, law.previous_at);
        assert_eq!(
            law.disposition,
            if age <= 90 { Verified } else { Unreachable },
            "day {age}"
        );
        assert_eq!(
            r.blocked.iter().any(|s| s.rows.contains(&id(1145))),
            age > 90
        );
        assert_eq!(r.by_jurisdiction[0].enrolled, 2);
    }
}

#[test]
fn clean_register_passes() {
    let f = Fixture::clean();
    let r = audit(&f);
    assert_eq!(r.rows.len(), f.input.register.laws.len());
    assert!(r.blocked.is_empty());
    assert_eq!(r.releasable[0].rows, [id(1144), id(1145)]);
    for law in &r.rows {
        assert_eq!(law.disposition, Verified);
        assert_eq!(law.verified_at, law.checked_at);
        assert_eq!(law.docket, f.input.dockets.docket);
        assert!(law.pending_actions.is_empty());
    }
}

#[test]
fn denominator_complete() {
    let f = Fixture::stay();
    let r = audit(&f);
    let enrolled: BTreeSet<_> = f.input.register.laws.iter().map(|l| l.id).collect();
    assert_eq!(r.rows.len(), enrolled.len());
    assert_eq!(
        r.rows.iter().map(|l| l.row).collect::<BTreeSet<_>>(),
        enrolled
    );
    assert_eq!(
        r.by_jurisdiction,
        [JurisdictionCounts {
            jurisdiction: Us,
            enrolled: 2,
            stale: 0,
            pending_review: 1
        }]
    );
    for duplicate in [false, true] {
        let mut bad = Fixture::clean();
        let obs = &mut bad.input.dockets.observations;
        if duplicate {
            obs[1] = obs[0].clone();
        } else {
            obs.truncate(1);
        }
        assert_eq!(
            evaluate(&bad),
            Err(AuditError::Enrollment),
            "missing or duplicate row"
        );
    }
}

fn international() -> Fixture {
    let mut f = Fixture::planted();
    for (n, country) in [(21, Ca), (22, Ca), (31, Mx), (32, Mx)] {
        let mut law = f.input.register.laws[0].clone();
        law.jurisdiction = country;
        law.id = id(n);
        law.citation = format!("synthetic {country:?} {n}");
        law.provision = ProvisionRef::new(law.citation.clone()).unwrap();
        f.input.register.laws.push(law);
        let mut obs = f.input.dockets.observations[0].clone();
        obs.row = id(n);
        f.input.dockets.observations.push(obs);
    }
    f.rebind();
    f
}

#[test]
fn stale_rate_by_jurisdiction() {
    let mut f = international();
    let mut other = f.input.register.laws[2].clone();
    other.id = id(23);
    f.input.register.laws.push(other);
    let mut obs = f.input.dockets.observations[2].clone();
    obs.row = id(23);
    f.input.dockets.observations.push(obs);
    f.rebind();
    let r = audit(&f);
    let counts: Vec<_> = r
        .by_jurisdiction
        .iter()
        .map(|c| (c.jurisdiction, c.enrolled, c.stale))
        .collect();
    assert_eq!(counts, [(Us, 2, 1), (Ca, 3, 0), (Mx, 2, 0)]);
    assert_eq!(
        counts.iter().map(|c| c.1).sum::<u32>() as usize,
        r.rows.len()
    );
    assert_eq!(
        counts.iter().map(|c| c.2).sum::<u32>() as usize,
        r.rows.iter().filter(|r| r.disposition == Stale).count()
    );
}

#[test]
fn audit_deterministic() {
    let mut f = international();
    let a = audit(&f);
    f.input.dockets.observations.reverse();
    f.input.register.laws.reverse();
    f.input.register.snapshots.reverse();
    let b = audit(&f);
    assert_eq!(a, b);
    assert_eq!(a.canonical_bytes(), b.canonical_bytes());
    assert_eq!(a.digest(), b.digest());
    let mut different = a.clone();
    different.blocked.clear();
    assert_ne!(a.digest(), different.digest());
    let review = f
        .input
        .dockets
        .observations
        .iter_mut()
        .find_map(|o| o.review.as_mut())
        .unwrap();
    review.reviewer = Digest::hash(b"a second reader");
    assert_ne!(a.digest(), audit(&f).digest());
}

#[test]
fn blocked_scopes_per_jurisdiction() {
    let mut f = international();
    change(&mut f, 2);
    f.record_stay(id(31));
    let r = audit(&f);
    assert_eq!(
        r.register_revision,
        f.input.register.clone().open().unwrap().audit_revision()
    );
    assert_eq!(r.blocked, [scope(Us, 1145), scope(Ca, 21), scope(Mx, 31)]);
    assert_eq!(
        r.releasable,
        [scope(Us, 1144), scope(Ca, 22), scope(Mx, 32)]
    );
    let mut seen = BTreeSet::new();
    for s in r.blocked.iter().chain(&r.releasable) {
        for &key in &s.rows {
            assert!(seen.insert(key), "overlapping scopes");
            assert!(
                r.rows
                    .iter()
                    .any(|l| l.row == key && l.jurisdiction == s.jurisdiction)
            );
        }
    }
    assert_eq!(seen.len(), r.rows.len());
    assert_eq!(row(&r, 1145).disposition, Stale);
    assert_eq!(row(&r, 21).disposition, PendingReview);
    assert_eq!(row(&r, 31).pending_actions, [DocketActionId::new(789)]);
}

#[test]
fn correction_requires_reviewed_sourced_successor() {
    let mut f = Fixture::clean();
    change(&mut f, 1);
    let mut new = f.input.register.laws[1].clone();
    new.id = id(1146);
    new.status = LawStatus::InForce;
    new.sources[0].digest = Digest::hash(NEW);
    new.sources[0].retrieved = f.input.today;
    new.verified_on = f.input.today;
    let mut check = f.input.dockets.observations[1].clone();
    check.row = new.id;
    check.previous_at = check.checked_at;
    f.input.dockets.observations[1].review = Some(Review {
        reviewer: Digest::hash(b"synthetic reviewer"),
        source: Digest::hash(NEW),
        quote: "Part 1145 takes effect for this example.".into(),
        status: new.status.clone(),
        valid: new.valid,
        successor: Some(new.id),
    });
    assert_eq!(evaluate(&f), Err(AuditError::Review), "no successor");
    f.input.register.laws.push(new);
    f.input.dockets.observations.push(check);
    f.rebind();
    let r = audit(&f);
    assert_eq!(row(&r, 1145).disposition, Corrected);
    assert_eq!(row(&r, 1145).successor, Some(id(1146)));
    assert_eq!(row(&r, 1146).disposition, Verified);
    assert!(matches!(
        f.input.register.laws[1].status,
        LawStatus::Vacated { .. }
    ));
    f.input.dockets.observations[2].attempts[0] = Attempt::Unreachable;
    assert_eq!(
        evaluate(&f),
        Err(AuditError::Review),
        "successor cannot rely on an old verification"
    );
    f.input.register.laws[2].provision = ProvisionRef::new("another rule").unwrap();
    f.rebind();
    assert_eq!(evaluate(&f), Err(AuditError::Review), "unrelated rule");
}

#[test]
fn reject_wrong_source_cursor_bytes_quote_and_clock() {
    let mut f = Fixture::clean();
    let prior = f.input.register.snapshots[0].id;
    f.input.dockets.observations[0].attempts[0] = Attempt::Captured {
        snapshot: prior,
        digest: Digest::hash(LAW),
    };
    assert_eq!(
        evaluate(&f),
        Err(AuditError::Snapshot),
        "same bytes at the wrong retrieval"
    );
    let mut f = Fixture::clean();
    f.input.dockets.docket = Fixture::stay().input.dockets.docket;
    assert_eq!(evaluate(&f), Err(AuditError::Revision));
    let mut f = Fixture::clean();
    f.bytes.get_mut(&Digest::hash(LAW)).unwrap().push(0);
    assert_eq!(evaluate(&f), Err(AuditError::Snapshot));
    let mut f = Fixture::planted();
    f.input.dockets.observations[1]
        .review
        .as_mut()
        .unwrap()
        .quote = "unsupported".into();
    assert_eq!(evaluate(&f), Err(AuditError::Review));
    let mut f = Fixture::clean();
    f.input.dockets.observations[0].checked_at = f.input.dockets.observations[0].previous_at;
    assert_eq!(evaluate(&f), Err(AuditError::VerificationTime));
}

#[test]
fn installed_edition_requires_authorized_read_set() {
    let mut f = Fixture::clean();
    change(&mut f, 1);
    for allowed in [false, true] {
        let mut archive = f.input.register.clone();
        let extra = if allowed {
            vec![Digest::hash(NEW)]
        } else {
            vec![]
        };
        let (ev, _) = cut::pin(&mut archive, b"audit cut", &extra);
        let book = RuleBook::new(archive.open().unwrap(), ActionRules::new(), &ev).unwrap();
        let mut receipts = f.input.dockets.clone();
        assert_eq!(
            book.audit(&receipts, f.input.today, &f.bytes),
            Err(AuditError::Revision)
        );
        receipts.register_revision = book.revision();
        let result = book.audit(&receipts, f.input.today, &f.bytes);
        if allowed {
            let r = result.unwrap();
            assert_eq!(r.register_revision, book.revision());
            assert_eq!(row(&r, 1145).disposition, PendingReview);
        } else {
            assert_eq!(
                result,
                Err(AuditError::Snapshot),
                "bytes outside the installed cut"
            );
        }
    }
}

//! BD-0022.2. All observations and registrations are synthetic. The cut,
//! role, clock, issuance, scoring and persistence transitions are real.
mod fixtures;
use super::*;
use crate::{
    ClaimValue, Probability, SourceLeafRequest,
    forecast::*,
    scope::*,
    score::{IssuedForm, RpsNormalization, ScoreRule, Skill},
};
use fixtures::*;
use frr_core::{ids::UnitRef, quantity::Rational};
use std::collections::BTreeSet;

#[test]
fn pair_order_invariant() {
    let run = |candidate_first| {
        let mut service = Service::new();
        service.add(1, 10);
        let [a, b] = service.enroll(plan());
        let mut ledger = service.ledger([a, b]);
        let (candidate, comparator) = if candidate_first {
            (submit(&mut ledger, a, 8), submit(&mut ledger, b, 6))
        } else {
            let baseline = submit(&mut ledger, b, 6);
            (submit(&mut ledger, a, 8), baseline)
        };
        if !candidate_first {
            resolve_now(&mut ledger, comparator);
        }
        resolve_now(&mut ledger, candidate);
        resolve_now(&mut ledger, comparator);
        assert_eq!(ledger.slots.dispositions().len(), 2, "each arm scored once");
        for f in [candidate, comparator] {
            let closed = row(&ledger, f);
            let r = ledger.registration(f.slot).unwrap();
            assert_eq!(closed.committed_at, r.committed_at);
            assert_eq!(
                closed.witness.as_ref().unwrap().reading().unwrap().commit(),
                f.anchor
            );
            assert_eq!(closed.forecast, f);
            assert_eq!(closed.issued_units(), 1);
        }
        assert_ne!(candidate.anchor, comparator.anchor);
        let candidate_row = row(&ledger, candidate);
        assert_eq!(candidate_row.paired_primary_units(), 1);
        assert_eq!(
            paired(candidate_row),
            &PairDisposition::Paired {
                candidate: Rational::from_integer(2),
                comparator: Rational::from_integer(4),
                skill: Skill::Ratio(Rational::new(1, 2).unwrap()),
            }
        );
        candidate_row.pair.clone()
    };
    assert_eq!(
        run(true),
        run(false),
        "arrival order must not change paired skill"
    );
}

#[test]
fn pair_absent_comparator() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let mut ledger = service.ledger([a, b]);
    let f = submit(&mut ledger, a, 8);
    let result = resolve_now(&mut ledger, f);
    let r = row(&ledger, f);
    assert_eq!(score(r).loss, Rational::from_integer(2));
    assert_eq!(paired(r), &PairDisposition::ComparatorAbsent);
    assert_eq!(
        (
            r.issued_units(),
            r.primary_units(),
            r.paired_primary_units()
        ),
        (1, 1, 0)
    );
    let bytes = r.canonical_bytes();
    ledger.clock.0 = Ok(1001);
    submit(&mut ledger, b, 6);
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert_eq!(
        row(&ledger, f).canonical_bytes(),
        bytes,
        "late material changed a committed pair"
    );
}

#[test]
fn pair_late_comparator() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let [_, diagnostic] = service.enroll(ResolutionContract {
        track: TrackKind::Diagnostic {
            cutoff: at(START + 5),
        },
        vintage: VintageRule::ArrivalOrder,
        ..plan()
    });
    let diagnostic = RosterItem {
        track: h(81),
        ..diagnostic
    };
    let mut ledger = service.ledger([a, b, diagnostic]);
    let f = submit(&mut ledger, a, 8);
    ledger.clock.0 = Ok(1001);
    let late = submit(&mut ledger, b, 6);
    let separate = submit(&mut ledger, diagnostic, 6);
    assert_eq!(ledger.eligibility(late), Eligibility::Late);
    resolve_now(&mut ledger, f);
    let r = row(&ledger, f);
    assert_eq!(
        paired(r),
        &PairDisposition::ComparatorIneligible(Eligibility::Late)
    );
    assert_eq!(r.paired_primary_units(), 0);
    assert_eq!(score(r).loss, Rational::from_integer(2));
    assert!(
        matches!(resolve_now(&mut ledger,late), Resolution::Ineligible {reason} if reason.raw()==861)
    );
    resolve_now(&mut ledger, separate);
    let r = row(&ledger, separate);
    assert_eq!(score(r).loss, Rational::from_integer(4));
    assert_eq!(
        (
            r.issued_units(),
            r.primary_units(),
            r.paired_primary_units()
        ),
        (1, 0, 0)
    );
}

#[test]
fn pre_enrolled_fallback_track() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let [_, fallback] = service.enroll(ResolutionContract {
        track: TrackKind::Fallback,
        ..plan()
    });
    let fallback = RosterItem {
        track: h(82),
        ..fallback
    };
    let mut ledger = service.ledger([a, b, fallback]);
    let alternate = submit(&mut ledger, fallback, 9);
    let f = submit(&mut ledger, a, 8);
    resolve_now(&mut ledger, alternate);
    resolve_now(&mut ledger, f);
    assert_eq!(paired(row(&ledger, f)), &PairDisposition::ComparatorAbsent);
    let other = row(&ledger, alternate);
    assert_eq!(other.track, fallback.track);
    assert_eq!(score(other).loss, Rational::ONE);
    assert_eq!((other.issued_units(), other.primary_units()), (1, 0));
    assert_eq!(
        ledger
            .slots
            .dispositions()
            .map(CloseRecord::primary_units)
            .sum::<u8>(),
        1
    );
}

fn mirrored() -> Service {
    let mut service = Service::new();
    service.add(1, 10);
    let source = service.primary.releases[0];
    service.primary.releases.push(Release {
        delivery: Delivery::Mirror(h(141)),
        received: at(END + 200),
        ..source
    });
    let lineage = ReadSetRef::from_digest(h(140));
    service
        .ev
        .insert_read_set(lineage, BTreeSet::from([h(141), h(101)]));
    service.primary.mirrors.insert(
        h(141),
        MirrorProof {
            release: source.digest,
            equivalence: h(142),
            lineage,
        },
    );
    service
}

#[test]
fn close_idempotent() {
    let run = |reverse| {
        let mut service = mirrored();
        service.primary.releases.push(service.primary.releases[1]);
        if reverse {
            service.primary.releases.reverse();
        }
        let [a, b] = service.enroll(plan());
        let mut ledger = service.ledger([a, b]);
        let f = submit(&mut ledger, a, 8);
        submit(&mut ledger, b, 6);
        ledger.slots.inject = Some(Injection::LoseReplyAfterClose);
        assert!(ledger.close(f, anchor(51)).is_err());
        let bytes = row(&ledger, f).canonical_bytes();
        assert_eq!(
            ledger.slots.dispositions().len(),
            2,
            "losing the reply cannot lose an arm"
        );
        let (mut slots, clock) = ledger.into_parts();
        slots.reader.primary.releases.reverse();
        slots.reader.claims.clear(); // recovery cannot need the original fitted model again
        let mut reopened = ForecastLedger::new([a, b], slots, profile(), clock);
        let first = resolve_now(&mut reopened, f);
        assert_eq!(first, resolve_now(&mut reopened, f));
        assert_eq!(row(&reopened, f).canonical_bytes(), bytes);
        assert_eq!(reopened.slots.dispositions().len(), 2);
        assert!(reopened.slots.discrepancies().is_empty());
        assert_eq!(
            row(&reopened, f).releases.len(),
            2,
            "duplicate delivery was not coalesced"
        );
        assert_eq!(row(&reopened, f).paired_primary_units(), 1);
        bytes
    };
    assert_eq!(run(false), run(true));
}

fn out_of_order() -> Service {
    let mut service = Service::new();
    service.add(1, 10);
    service.add(2, 50);
    service.primary.releases[0].received = at(END + 900);
    service.primary.releases.reverse();
    service
}

#[test]
fn first_eligible_release() {
    let service = out_of_order();
    // Vary list order and receipt time independently. Either error alone
    // must be visible even if the other ordering happens to be correct.
    for caller_first in [true, false] {
        let mut cases = service.clone();
        if caller_first {
            cases.primary.releases.reverse();
        } else {
            cases.primary.releases[1].received = at(END + 101);
        }
        let (mut ledger, f) = single(cases, plan());
        resolve_now(&mut ledger, f);
        assert_eq!(
            row(&ledger, f).observation().unwrap().vintage,
            vintage(1),
            "only publisher order decides the primary release (caller first = {caller_first})"
        );
    }
    let (mut ledger, f) = single(service.clone(), plan());
    assert_eq!(ledger.close(f, anchor(50)).unwrap(), Resolution::Pending);
    assert!(
        ledger.close(f, anchor(52)).is_err(),
        "a different known acquisition cannot choose the vintage"
    );
    assert_eq!(ledger.slots.dispositions().len(), 0);
    resolve_now(&mut ledger, f);
    let r = row(&ledger, f);
    assert_eq!(
        r.observation().unwrap().vintage,
        vintage(1),
        "publisher first beats caller and arrival order"
    );
    assert_eq!(r.observation().unwrap().release, h(121));
    assert_eq!(score(r).loss, Rational::from_integer(2));
    let (mut ledger, f) = single(
        service.clone(),
        ResolutionContract {
            vintage: VintageRule::Mature(vintage(2)),
            ..plan()
        },
    );
    resolve_now(&mut ledger, f);
    assert_eq!(score(row(&ledger, f)).loss, Rational::from_integer(42));
    let mut unproved = service;
    unproved.primary.publisher_order.clear();
    let (mut ledger, f) = single(unproved, plan());
    assert!(matches!(
        resolve_now(&mut ledger, f),
        Resolution::Missing { .. }
    ));
    assert_eq!(
        row(&ledger, f).decision,
        Decision::Missing(MissingReason::UnprovedFirst)
    );
}

#[test]
fn arrival_order_is_diagnostic_only() {
    let mut service = out_of_order();
    let arrival = ResolutionContract {
        vintage: VintageRule::ArrivalOrder,
        ..plan()
    };
    let [_, invalid] = service.enroll(arrival.clone());
    let [_, diagnostic] = service.enroll(ResolutionContract {
        track: TrackKind::Diagnostic { cutoff: at(START) },
        ..arrival
    });
    let mut ledger = service.ledger([invalid, diagnostic]);
    let primary = submit(&mut ledger, invalid, 8);
    let separate = submit(&mut ledger, diagnostic, 8);
    let err = ledger.close(primary, anchor(51)).unwrap_err();
    eprintln!("arrival order rejected on primary: {err}");
    assert!(
        ledger
            .disposition(CloseKey::primary(primary.slot))
            .is_none()
    );
    resolve_now(&mut ledger, separate);
    let r = row(&ledger, separate);
    assert_eq!(r.observation().unwrap().vintage, vintage(2));
    assert_eq!(r.primary_units(), 0);
    assert_eq!(ledger.slots.dispositions().len(), 1);
}

#[test]
fn mirror_needs_equivalence() {
    for variant in 0..4 {
        let mut service = mirrored();
        service
            .primary
            .releases
            .retain(|r| matches!(r.delivery, Delivery::Mirror(_)));
        match variant {
            0 => service.primary.mirrors.clear(),
            1 => {
                service.primary.mirrors.get_mut(&h(141)).unwrap().lineage =
                    ReadSetRef::from_digest(h(101))
            }
            2 => service.primary.mirrors.get_mut(&h(141)).unwrap().release = h(123),
            _ => {}
        }
        let (mut ledger, f) = single(service, plan());
        let result = resolve_now(&mut ledger, f);
        if variant == 3 {
            assert_eq!(score(row(&ledger, f)).loss, Rational::from_integer(2));
            assert!(row(&ledger, f).releases[0].mirror.is_some());
        } else {
            assert!(matches!(result, Resolution::Missing { .. }));
            assert_eq!(
                row(&ledger, f).releases[0].disposition,
                ReleaseDisposition::NoMirrorProof
            );
        }
    }
}

#[test]
fn partial_week_coverage() {
    for (minimum, expected) in [(4, 1), (7, 2)] {
        let mut service = out_of_order();
        service.primary.releases[1].covered = 4;
        let (mut ledger, f) = single(service, ResolutionContract { minimum, ..plan() });
        resolve_now(&mut ledger, f);
        assert_eq!(
            row(&ledger, f).observation().unwrap().vintage,
            vintage(expected)
        );
        if minimum == 7 {
            assert!(
                row(&ledger, f)
                    .releases
                    .iter()
                    .any(|r| r.disposition == ReleaseDisposition::InsufficientCoverage)
            );
        }
    }
}

#[test]
fn target_mismatch() {
    for defect in [
        "definition",
        "support",
        "segment",
        "vintage",
        "role",
        "slice",
        "plan",
        "basis",
        "unit",
        "publisher",
        "synthetic",
    ] {
        let mut service = Service::new();
        service.release(1, 10, None, |req: &mut SourceLeafRequest<i64>| {
            let mut definition = req.scope.estimand();
            let mut support = *req.scope.support();
            let mut v = req.scope.vintage();
            let mut role = *req.scope.role();
            match defect {
                "definition" => definition = EstimandRef::from_digest(h(191)),
                "support" => {
                    support = Support::new(
                        *support.space(),
                        PeriodRef::from_digest(h(192)),
                        support.population(),
                    )
                }
                "vintage" => v = vintage(3),
                "role" => role = RoleBinding::NotEvidenceForFitOrScore,
                "slice" => {
                    role = RoleBinding::Assigned {
                        role: EvidenceRole::Monitor,
                        plan: plan().monitor_plan,
                        slice: SourceSliceRef::from_digest(h(193)),
                    }
                }
                "plan" => {
                    role = RoleBinding::Assigned {
                        role: EvidenceRole::Monitor,
                        plan: RolePlanRef::from_digest(h(194)),
                        slice: plan().monitor_slice,
                    }
                }
                "basis" => req.additivity = Additivity::NonAdditive,
                "unit" => req.unit = UnitRef::from_digest(h(195)),
                "synthetic" => req.class = EvidenceClass::Synthetic,
                _ => {}
            }
            req.scope = ScopeKey::new(definition, support, v, role);
        });
        match defect {
            "segment" => {
                service.primary.releases[0].segment = SeriesSegmentRef::from_digest(h(196))
            }
            "publisher" => service.primary.releases[0].publisher = h(197),
            _ => {}
        }
        let (mut ledger, f) = single(service, plan());
        let refusal = ledger.close(f, anchor(51)).expect_err(defect);
        eprintln!("refused {defect}: {refusal:?}");
        if defect == "synthetic" {
            assert_eq!(refusal.code().unwrap().raw(), 254);
        }
        assert_eq!(ledger.slots.dispositions().len(), 0);
    }
}

#[test]
fn revision_zero_units() {
    for enrolled in [false, true] {
        let mut service = Service::new();
        let old = service.add(1, 10);
        let new = service.release(2, 9, Some(old), |_| {});
        let rescore = enrolled.then_some(RescorePlan {
            vintage: vintage(2),
            track: h(96),
            deadline: at(REVISED),
        });
        let [a, b] = service.enroll(ResolutionContract { rescore, ..plan() });
        let mut ledger = service.ledger([a, b]);
        let f = submit(&mut ledger, a, 8);
        submit(&mut ledger, b, 6);
        let primary = resolve_now(&mut ledger, f);
        let before = row(&ledger, f).canonical_bytes();
        let revised = ledger.revise(f, anchor(52), vintage(2)).unwrap();
        assert_eq!(revised.revised.outcome, new);
        assert_eq!(revised.rescore.is_some(), enrolled);
        assert_eq!(revised, ledger.revise(f, anchor(52), vintage(2)).unwrap());
        assert_eq!(resolve_now(&mut ledger, f), primary);
        assert_eq!(row(&ledger, f).canonical_bytes(), before);
        let r = ledger
            .disposition(CloseKey {
                slot: f.slot,
                revision: Some(vintage(2)),
            })
            .unwrap();
        assert_eq!(
            (
                r.issued_units(),
                r.primary_units(),
                r.paired_primary_units()
            ),
            (0, 0, 0)
        );
        if enrolled {
            assert_eq!(r.track, h(96));
            assert_eq!(score(r).loss, Rational::ONE);
            assert!(matches!(paired(r), PairDisposition::Paired { .. }));
        } else {
            assert!(matches!(r.decision, Decision::RevisionOnly(_)));
        }
        assert_eq!(
            ledger
                .slots
                .dispositions()
                .map(CloseRecord::paired_primary_units)
                .sum::<u8>(),
            1
        );
    }
}

#[test]
fn definition_change_segment() {
    let mut service = Service::new();
    service.add(1, 10);
    let contract = ResolutionContract {
        crosswalk: Some(h(165)),
        ..plan()
    };
    let (mut ledger, f) = single(service, contract.clone());
    resolve_now(&mut ledger, f);
    let old = row(&ledger, f).canonical_bytes();
    let previous = SegmentArtifact {
        artifact: h(161),
        definition: h(162),
        basis: h(163),
        rows: BTreeMap::from([(h(1), h(2))]),
    };
    let mut next = SegmentArtifact {
        artifact: h(164),
        definition: h(166),
        rows: previous.rows.clone(),
        ..previous
    };
    let applied = AppliedCrosswalk {
        recipe: h(165),
        before: previous.artifact,
        after: next.artifact,
    };
    let successor = contract.successor_target(target(), &previous, &next, None);
    assert_ne!(target().series_segment, successor.series_segment);
    assert_eq!(
        contract.successor_target(target(), &previous, &next, Some(applied)),
        target()
    );
    assert_eq!(
        contract.successor_target(
            target(),
            &previous,
            &next,
            Some(AppliedCrosswalk {
                after: h(251),
                ..applied
            })
        ),
        successor,
        "a passing crosswalk on a different release cannot splice this series"
    );
    next.rows.insert(h(1), h(3));
    assert_eq!(
        contract.successor_target(target(), &previous, &next, Some(applied)),
        successor
    );
    let item = ledger.roster[&f.slot];
    let mut changed = item;
    changed.terms.target = successor;
    changed.terms.baseline = None;
    assert_ne!(changed.slot(), f.slot);
    let (mut slots, clock) = ledger.into_parts();
    slots.reader.primary.releases[0].segment = successor.series_segment;
    let mut continued = ForecastLedger::new([item, changed], slots, profile(), clock);
    let next_forecast = submit(&mut continued, changed, 7);
    resolve_now(&mut continued, next_forecast);
    assert_eq!(
        score(row(&continued, next_forecast)).loss,
        Rational::from_integer(3)
    );
    assert_eq!(row(&continued, f).canonical_bytes(), old);
}

#[test]
fn conflicting_payloads() {
    let mut service = Service::new();
    service.add(1, 10);
    let (mut ledger, f) = single(service, plan());
    let result = resolve_now(&mut ledger, f);
    let committed = row(&ledger, f).canonical_bytes();
    ledger.slots.reader.primary.releases[0].digest = h(203);
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert_eq!(ledger.slots.discrepancies().len(), 1);
    assert_eq!(row(&ledger, f).canonical_bytes(), committed);
    assert_eq!(ledger.slots.dispositions().len(), 1);
}

#[test]
fn only_witnessed_payloads_on_the_pinned_cut_enter_review() {
    let mut service = mirrored();
    service.primary.releases[1].digest = h(224);
    let first = service.primary.releases[0];
    service.primary.releases.push(Release {
        digest: h(225),
        received: at(DUE + 1),
        ..first
    });
    let (mut ledger, f) = single(service, plan());
    let result = resolve_now(&mut ledger, f);
    assert_eq!(score(row(&ledger, f)).loss, Rational::from_integer(2));
    assert!(ledger.slots.discrepancies().is_empty());
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert!(ledger.slots.discrepancies().is_empty());
    let service = &mut ledger.slots.reader;
    service.primary.releases[0].digest = h(226);
    let stored = service.primary.ledger;
    service.primary.ledger = service.revised.ledger;
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert!(ledger.slots.discrepancies().is_empty());
    ledger.slots.reader.primary.ledger = stored;
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert_eq!(ledger.slots.discrepancies().len(), 1);
}

#[test]
fn disputed_earlier_publication_still_constrains_the_prefix() {
    for order in [vec![vintage(2)], vec![vintage(2), vintage(1)]] {
        let mut service = out_of_order();
        // The two first workbooks disagree on the value but both date
        // from before the second. Neither omission nor reversal can make
        // the second workbook the first publisher release.
        service.add(1, 11);
        service.primary.publisher_order = order;
        let (mut ledger, f) = single(service, plan());
        let result = resolve_now(&mut ledger, f);
        let r = row(&ledger, f);
        eprintln!(
            "disputed earlier vintage, prefix {:?}: {result:?}",
            r.publisher_order
        );
        assert_eq!(r.decision, Decision::Missing(MissingReason::Discrepancy));
        assert_eq!(r.primary_units(), 0);
        assert!(r.releases.iter().any(|finding| {
            finding.release.vintage == vintage(2)
                && finding.disposition == ReleaseDisposition::UnprovedOrder
        }));
        assert_eq!(ledger.slots.discrepancies().len(), 1);
    }
}

#[test]
fn unrelated_discrepancy_does_not_erase_a_proven_release() {
    for (rule, conflict, expected) in [
        (VintageRule::FirstEligible, 0, 1),
        (VintageRule::Mature(vintage(2)), 1, 2),
    ] {
        let mut service = out_of_order();
        let disputed = service.primary.releases[conflict];
        service.primary.releases.push(Release {
            digest: h(227),
            ..disputed
        });
        let (mut ledger, f) = single(
            service,
            ResolutionContract {
                vintage: rule,
                ..plan()
            },
        );
        resolve_now(&mut ledger, f);
        assert_eq!(
            row(&ledger, f).observation().unwrap().vintage,
            vintage(expected)
        );
        let review = ledger.slots.discrepancies();
        assert_eq!(review.len(), 1);
        assert_eq!(review.first().unwrap().vintage, disputed.vintage);
    }
}

#[test]
fn incompatible_outcomes_cannot_share_a_pair() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let mut ledger = service.ledger([a, b]);
    let f = submit(&mut ledger, a, 8);
    let other = submit(&mut ledger, b, 6);
    let primary = resolve_now(&mut ledger, other);
    let original = row(&ledger, other).canonical_bytes();
    let service = &mut ledger.slots.reader;
    service.primary.publisher_order.clear();
    service.primary.releases.clear();
    service.add(1, 11);
    resolve_now(&mut ledger, f);
    assert_eq!(paired(row(&ledger, f)), &PairDisposition::NoMatchedOutcome);
    assert_eq!(row(&ledger, f).paired_primary_units(), 0);
    assert_eq!(resolve_now(&mut ledger, other), primary);
    assert_eq!(row(&ledger, other).canonical_bytes(), original);
    assert_eq!(ledger.slots.discrepancies().len(), 1);
}

#[test]
fn late_registration_ineligible() {
    for (reading, why) in [
        (Ok(1000), Eligibility::Late),
        (Err(ScaleFault::Undeclared), Eligibility::Unresolved),
    ] {
        let mut service = Service::new();
        service.add(1, 10);
        let [a, b] = service.enroll(plan());
        let mut ledger = service.ledger([a, b]);
        ledger.clock.0 = reading;
        let f = submit(&mut ledger, a, 8);
        assert_eq!(ledger.eligibility(f), why);
        let result = resolve_now(&mut ledger, f);
        assert!(matches!(result,Resolution::Ineligible{reason} if reason.raw()==861));
        assert_eq!(result, resolve_now(&mut ledger, f));
        assert_eq!(row(&ledger, f).issued_units(), 0);
        assert_eq!(ledger.slots.dispositions().len(), 1);
    }
}

#[test]
fn missing_outcome() {
    let mut service = Service::new();
    service.add(1, 10);
    service.primary.releases[0].content = ReleaseContent::SchemaFailure(h(162));
    service.primary.retired = true;
    let (mut ledger, f) = single(service, plan());
    let result = resolve_now(&mut ledger, f);
    assert!(matches!(result, Resolution::Missing { .. }));
    assert_eq!(result, resolve_now(&mut ledger, f));
    let r = row(&ledger, f);
    assert_eq!(r.decision, Decision::Missing(MissingReason::Retired));
    assert_eq!(r.releases[0].latency_ms, Some(100));
    assert_eq!(r.releases[0].disposition, ReleaseDisposition::SchemaFailure);
    assert!(r.retired);
    assert_eq!(r.acquisition, anchor(51));
    assert_eq!(r.issued_units(), 1);
    assert_eq!(r.primary_units(), 0);
    let (mut ledger, f) = single(Service::new(), plan());
    assert!(matches!(
        resolve_now(&mut ledger, f),
        Resolution::Missing { .. }
    ));
    assert_eq!(
        row(&ledger, f).decision,
        Decision::Missing(MissingReason::NoRelease)
    );
}

#[test]
fn non_registered_caller() {
    let mut service = Service::new();
    service.add(1, 10);
    service.caller = ArtifactOrPrincipalRef::from_digest(h(201));
    let (mut ledger, f) = single(service, plan());
    let err = ledger.close(f, anchor(51)).unwrap_err();
    eprintln!("unregistered caller: {err:?}");
    assert!(err.to_string().contains("registered resolution service"));
    assert_eq!(ledger.slots.dispositions().len(), 0);
}

#[test]
fn determinism() {
    let run = || {
        let mut service = out_of_order();
        let [a, b] = service.enroll(plan());
        let mut ledger = service.ledger([a, b]);
        let f = submit(&mut ledger, a, 8);
        submit(&mut ledger, b, 6);
        resolve_now(&mut ledger, f);
        ledger
            .slots
            .dispositions()
            .map(CloseRecord::canonical_bytes)
            .collect::<Vec<_>>()
    };
    let first = run();
    assert_eq!(first.len(), 2);
    assert_eq!(first, run());
    for (index, bytes) in first.iter().enumerate() {
        eprintln!(
            "forecast close {} {} arm {index} bytes={} digest={}",
            std::env::consts::ARCH,
            std::env::consts::OS,
            bytes.len(),
            frr_core::ContentHash::hash(bytes)
        );
    }
}

#[test]
fn categorical_score_and_plan_are_bound_at_issue() {
    let mut service = Service::new();
    let absent = CategoryRef::from_digest(h(210));
    let present = CategoryRef::from_digest(h(211));
    service.rule = ScoreRule::Brier;
    service.law = Some(IssuedForm::Event(Probability::from_ppm(750_000).unwrap()));
    service.release(1, 0, None, |r| {
        r.value = ClaimValue::Category(present);
        r.additivity = Additivity::Categorical;
    });
    let (mut ledger, f) = single(
        service,
        ResolutionContract {
            observation: OutcomeSpace::Event { absent, present },
            basis: Additivity::Categorical,
            ..plan()
        },
    );
    ledger.slots.reader.rule = ScoreRule::Crps;
    assert!(ledger.close(f, anchor(51)).is_err());
    assert_eq!(ledger.slots.dispositions().len(), 0);
    ledger.slots.reader.rule = ScoreRule::Brier;
    resolve_now(&mut ledger, f);
    assert_eq!(score(row(&ledger, f)).loss, Rational::new(1, 16).unwrap());
}

#[test]
fn ranked_score_requires_one_mass_per_registered_class() {
    let categories = [210, 211, 212, 213].map(|n| CategoryRef::from_digest(h(n)));
    for count in [2, 3, 4] {
        let mut service = Service::new();
        service.rule = ScoreRule::Rps(RpsNormalization::Sum);
        let quarter = Probability::from_ppm(250_000).unwrap();
        service.law = Some(IssuedForm::Classes(vec![
            quarter,
            quarter,
            Probability::from_ppm(500_000).unwrap(),
        ]));
        service.release(1, 0, None, |r| {
            r.value = ClaimValue::Category(categories[0]);
            r.additivity = Additivity::Categorical;
        });
        let (mut ledger, f) = single(
            service,
            ResolutionContract {
                observation: OutcomeSpace::Classes(categories[..count].to_vec()),
                basis: Additivity::Categorical,
                ..plan()
            },
        );
        if count == 3 {
            resolve_now(&mut ledger, f);
            // First class observed: (1 - 1/4)^2 + (1 - 1/2)^2.
            assert_eq!(score(row(&ledger, f)).loss, Rational::new(13, 16).unwrap());
        } else {
            let err = ledger.close(f, anchor(51)).unwrap_err();
            eprintln!("three masses, {count} categories: {err}");
            assert!(err.to_string().contains("class count"));
            assert_eq!(ledger.slots.dispositions().len(), 0);
        }
    }
}

#[test]
fn revision_only_must_still_match_the_observation_space() {
    let mut service = Service::new();
    let absent = CategoryRef::from_digest(h(210));
    let present = CategoryRef::from_digest(h(211));
    service.rule = ScoreRule::Brier;
    service.law = Some(IssuedForm::Event(Probability::from_ppm(750_000).unwrap()));
    let old = service.release(1, 0, None, |r| {
        r.value = ClaimValue::Category(present);
        r.additivity = Additivity::Categorical;
    });
    service.release(2, 0, Some(old), |r| {
        r.value = ClaimValue::Category(CategoryRef::from_digest(h(212)));
        r.additivity = Additivity::Categorical;
    });
    let (mut ledger, f) = single(
        service,
        ResolutionContract {
            observation: OutcomeSpace::Event { absent, present },
            basis: Additivity::Categorical,
            ..plan()
        },
    );
    let primary = resolve_now(&mut ledger, f);
    let err = ledger.revise(f, anchor(52), vintage(2)).unwrap_err();
    eprintln!("out-of-domain correction refused: {err}");
    assert!(err.to_string().contains("observation space"));
    assert_eq!(ledger.slots.dispositions().len(), 1);
    assert_eq!(resolve_now(&mut ledger, f), primary);
}

#[test]
fn qualified_without_a_receipt_cannot_score() {
    let mut service = Service::new();
    service.release(1, 10, None, |r| {
        r.calibration = CalibrationStatus::Qualified {
            receipt: QualificationRef::from_digest(h(83)),
        }
    });
    let (mut ledger, f) = single(service, plan());
    assert!(
        matches!(resolve_now(&mut ledger,f),Resolution::Ineligible{reason} if reason.raw()==845)
    );
    assert_eq!(row(&ledger, f).primary_units(), 0);
}

fn staged(ledger: &Ledger, f: ForecastRef) -> CloseBatch {
    let (_, contract) = ledger.authorized(f).unwrap();
    let reader = ledger.slots.reader();
    let snapshot = &reader.primary;
    let selection = snapshot
        .select(
            contract,
            contract.vintage,
            contract.deadline,
            reader.evidence(),
        )
        .unwrap();
    ledger
        .prepare(
            f,
            &Context {
                reader,
                contract,
                snapshot,
                selection,
                deadline: contract.deadline,
                revision: None,
            },
        )
        .unwrap()
}

#[test]
fn stale_close_cannot_publish_half_a_pair() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let mut ledger = service.ledger([a, b]);
    let f = submit(&mut ledger, a, 8);
    let absent = staged(&ledger, f);
    let other = submit(&mut ledger, b, 6);
    assert_eq!(
        ledger.slots.append_close(absent),
        Err(SlotFault::KeyConflict)
    );
    assert_eq!(ledger.slots.dispositions().len(), 0);
    let first = staged(&ledger, f);
    let concurrent = staged(&ledger, f);
    resolve_now(&mut ledger, other);
    ledger.slots.append_close(first).unwrap();
    ledger.slots.append_close(concurrent).unwrap();
    let bytes = row(&ledger, f).canonical_bytes();
    resolve_now(&mut ledger, f);
    assert_eq!(row(&ledger, f).canonical_bytes(), bytes);
    assert_eq!(ledger.slots.dispositions().len(), 2);
    assert_eq!(
        ledger
            .slots
            .dispositions()
            .map(CloseRecord::paired_primary_units)
            .sum::<u8>(),
        1
    );
}

#[test]
fn unwitnessed_close_stays_ineligible_after_recovery() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let mut ledger = service.ledger([a, b]);
    ledger.slots.inject = Some(Injection::CrashBeforeWitness);
    assert!(try_submit(&mut ledger, a, 8).is_err());
    let f = ledger.registration(a.slot()).unwrap().forecast;
    let stale = staged(&ledger, f);
    let result = resolve_now(&mut ledger, f);
    assert!(matches!(result,Resolution::Ineligible {reason} if reason.raw()==861));
    assert_eq!(submit(&mut ledger, a, 8), f);
    assert_eq!(
        ledger.slots.append_close(stale),
        Err(SlotFault::KeyConflict)
    );
    assert_eq!(resolve_now(&mut ledger, f), result);
    assert_eq!(row(&ledger, f).eligibility, Eligibility::NoWitness);
    assert_eq!(ledger.slots.dispositions().len(), 1);
}

#[test]
fn comparator_closed_before_witness_recovery_stays_ineligible() {
    let mut service = Service::new();
    service.add(1, 10);
    let [a, b] = service.enroll(plan());
    let mut ledger = service.ledger([a, b]);
    let f = submit(&mut ledger, a, 8);
    ledger.slots.inject = Some(Injection::CrashBeforeWitness);
    assert!(try_submit(&mut ledger, b, 6).is_err());
    let other = ledger.registration(b.slot()).unwrap().forecast;
    let sealed = resolve_now(&mut ledger, other);
    assert!(matches!(sealed, Resolution::Ineligible { reason } if reason.raw() == 861));
    assert_eq!(submit(&mut ledger, b, 6), other);
    assert_eq!(ledger.eligibility(other), Eligibility::Eligible);
    resolve_now(&mut ledger, f);
    assert_eq!(
        paired(row(&ledger, f)),
        &PairDisposition::ComparatorIneligible(Eligibility::NoWitness)
    );
    assert_eq!(row(&ledger, f).paired_primary_units(), 0);
    assert_eq!(score(row(&ledger, f)).loss, Rational::from_integer(2));
    assert_eq!(resolve_now(&mut ledger, other), sealed);
}

#[test]
fn automatic_baseline_close_cannot_alias_its_own_rescore_track() {
    let mut service = Service::new();
    service.add(1, 10);
    let [mut a, b] = service.enroll(ResolutionContract {
        rescore: Some(RescorePlan {
            vintage: vintage(2),
            track: h(96),
            deadline: at(REVISED),
        }),
        ..plan()
    });
    let b = RosterItem { track: h(96), ..b };
    a.terms.baseline = Some(b.slot());
    let mut ledger = service.ledger([a, b]);
    let f = submit(&mut ledger, a, 8);
    let other = submit(&mut ledger, b, 6);
    for forecast in [other, f] {
        let err = ledger.close(forecast, anchor(51)).unwrap_err();
        eprintln!("rescore aliases baseline track: {err}");
        assert!(err.to_string().contains("track"));
        assert_eq!(ledger.slots.dispositions().len(), 0);
    }
}

#[test]
fn incomplete_publisher_prefix_does_not_promote_a_later_workbook() {
    use frr_core::time::{Bound, Bounds};
    for gap in [true, false] {
        let mut service = out_of_order();
        if gap {
            service.primary.releases.pop();
        } else {
            service.primary.releases[1].published =
                Bounds::new(Bound::Closed(at(END)), Bound::Closed(at(DUE + 1))).unwrap();
        }
        let (mut ledger, f) = single(service, plan());
        resolve_now(&mut ledger, f);
        assert_eq!(
            row(&ledger, f).decision,
            Decision::Missing(MissingReason::UnprovedFirst)
        );
    }
}

#[test]
fn reversed_publication_proof_is_not_a_proven_first_vintage() {
    for order in [vec![vintage(2), vintage(1)], vec![vintage(2)]] {
        let mut service = out_of_order();
        service.primary.publisher_order = order;
        let (mut ledger, f) = single(service, plan());
        resolve_now(&mut ledger, f);
        assert_eq!(
            row(&ledger, f).decision,
            Decision::Missing(MissingReason::UnprovedFirst)
        );
        assert!(
            row(&ledger, f)
                .releases
                .iter()
                .all(|r| r.disposition == ReleaseDisposition::UnprovedOrder)
        );
    }
}

#[test]
fn publication_intervals_may_touch_only_at_closed_endpoints() {
    use frr_core::time::{Bound, Bounds};
    let mut service = Service::new();
    let first = service.add(1, 10);
    service.add(2, 50);
    // The first workbook is stamped at exactly t. A second release at
    // that instant is possible only if the second interval includes t.
    let t = at(END + 100);
    for hi in [Bound::Closed(t), Bound::Open(t)] {
        let release = &mut service.primary.releases[1];
        release.published = Bounds::new(Bound::Closed(at(END)), hi).unwrap();
        let selected = service
            .primary
            .select(&plan(), VintageRule::FirstEligible, at(DUE), &service.ev)
            .unwrap();
        eprintln!(
            "second release upper bound {hi:?} gives {:?}",
            selected.winner
        );
        assert_eq!(
            selected.winner.map(|r| r.content),
            if hi == Bound::Closed(t) {
                Ok(ReleaseContent::Observation(first))
            } else {
                Err(MissingReason::UnprovedFirst)
            }
        );
    }
}

#[test]
fn close_requires_the_registered_cut_and_contract_even_on_retry() {
    let mut service = Service::new();
    service.add(1, 10);
    let (mut ledger, f) = single(service, plan());
    let id = ledger.roster[&f.slot].terms.resolution;
    ledger.slots.reader.contracts.get_mut(&id).unwrap().minimum = 1;
    assert_eq!(
        ledger
            .close(f, anchor(51))
            .unwrap_err()
            .code()
            .unwrap()
            .raw(),
        525
    );
    ledger.slots.reader.contracts.insert(id, plan());
    let cut = ledger.slots.reader.primary.cut;
    ledger.slots.reader.primary.cut = ledger.slots.reader.revised.cut;
    assert_eq!(
        ledger
            .close(f, anchor(51))
            .unwrap_err()
            .code()
            .unwrap()
            .raw(),
        250
    );
    ledger.slots.reader.primary.cut = cut;
    assert_eq!(ledger.slots.dispositions().len(), 0);
    resolve_now(&mut ledger, f);
    ledger.slots.reader.caller = ArtifactOrPrincipalRef::from_digest(h(252));
    assert!(ledger.close(f, anchor(51)).is_err());
    assert_eq!(ledger.slots.dispositions().len(), 1);
}

#[test]
fn contradictory_deliveries_on_one_cut_do_not_select_a_winner() {
    let mut service = Service::new();
    service.add(1, 10);
    let first = service.primary.releases[0];
    service.primary.releases.push(Release {
        digest: h(222),
        ..first
    });
    let (mut ledger, f) = single(service, plan());
    resolve_now(&mut ledger, f);
    assert_eq!(
        row(&ledger, f).decision,
        Decision::Missing(MissingReason::Discrepancy)
    );
    assert_eq!(ledger.slots.discrepancies().len(), 1);
    assert!(
        row(&ledger, f)
            .releases
            .iter()
            .all(|r| r.disposition == ReleaseDisposition::Conflicting)
    );
}

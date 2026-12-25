//! BD-0065.2. Deterministic known answers. The actual per-thread CPU run
//! and parser-to-head controls live at the xtask composition boundary.
include!("disclosure/fixture.rs");

use frr_core::lane::{AttributionId, PrivateScope};
use std::cell::Cell;

#[derive(Default)]
struct Counter(Cell<u64>);
impl CoreMeter for Counter {
    fn core_ns(&self) -> u64 {
        let tick = self.0.get() + 1;
        self.0.set(tick);
        tick
    }
}

#[test]
fn render_from_future_event_fails() {
    let mirror = register(vec![recipe(1, 10)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let meter = Counter::default();
    let mut e = mirror
        .begin(&owner, &sealed, episode_spec(1), &meter)
        .unwrap();
    let start = e.prefix();
    for instant in [10, 11] {
        let future = FactDelta {
            observed_ms: instant,
            ..row(2, b"future")
        };
        assert_eq!(
            e.commit(start, 10, &[row(1, b"now"), future]),
            Err(RenderError::OutOfScope)
        );
        assert_eq!(e.prefix(), start);
        assert_eq!(
            e.render(operator(1), window(10), start),
            Err(RenderError::OutOfScope)
        );
    }
    let at_cut = e.commit(start, 10, &[row(1, b"now")]).unwrap();
    assert_eq!(
        e.render(operator(1), window(10), at_cut).unwrap().payload(),
        b"now"
    );
    eprintln!(
        "Future event at and beyond exclusive cut refused atomically. Retried prefix contained only the committed row."
    );
}

#[test]
fn prefix_binds_each_event_and_batch_binds_row_boundaries() {
    let mirror = register(vec![recipe(1, 10)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let freeze = |frame: &[FactDelta], cut| {
        let mut e = mirror
            .begin(&owner, &sealed, episode_spec(1), &clock)
            .unwrap();
        e.commit(e.prefix(), cut, frame).unwrap()
    };
    let first = row(1, b"ab");
    let last = row(2, b"c");
    let base = [first.clone(), last.clone()];
    let prefix = freeze(&base, 10);
    assert_eq!(prefix, freeze(&base, 10));
    assert_ne!(prefix.digest(), freeze(&base, 9).digest());
    assert_ne!(prefix, freeze(&[last.clone(), first.clone()], 10));
    for other in [
        row(2, b"c\0"),
        row(3, b"c"),
        FactDelta {
            observed_ms: 4,
            ..last.clone()
        },
        FactDelta {
            scope: d(71),
            ..last.clone()
        },
        FactDelta {
            schema: SchemaId::new("terminal.dwell", 2).unwrap(),
            ..last.clone()
        },
        FactDelta {
            reads: Taint::new(BTreeSet::new(), true, BTreeSet::new()),
            ..last.clone()
        },
    ] {
        assert_ne!(prefix, freeze(&[first.clone(), other], 10));
    }

    // Deliberately supply two encoders with the same rule to isolate
    // framing from changes in the rule, committed prefix and payload.
    struct Split(DisclosureRule, usize);
    impl ObservationOperator for Split {
        fn contract(&self) -> &DisclosureRule {
            &self.0
        }
        fn render(
            &self,
            input: AuthorizedTruthProjection<'_>,
            _: &ReportWindow,
            _: &WorldStreams,
        ) -> Result<RenderedBatch, RenderError> {
            let bytes = input.facts().concat();
            let (a, b) = bytes.split_at(self.1);
            input.finish(vec![a.to_vec(), b.to_vec()])
        }
    }
    let render = |n| {
        let (rule, card) = recipe(1, 10);
        let mirror = DisclosureMirror::register(vec![(Box::new(Split(rule, n)), card)]).unwrap();
        let mut e = mirror
            .begin(
                &owner,
                &sealed,
                EpisodeSpec {
                    purpose: Purpose::Discovery,
                    ..episode_spec(1)
                },
                &clock,
            )
            .unwrap();
        let p = e.commit(e.prefix(), 10, &base).unwrap();
        e.render(operator(1), window(10), p).unwrap()
    };
    let left = render(1);
    let right = render(2);
    assert_eq!(left.payload(), b"abc");
    assert_eq!(left.payload(), right.payload());
    assert_eq!(left.manifest(), right.manifest());
    assert_ne!(left.digest(), right.digest());
    left.validate().unwrap();
    right.validate().unwrap();
    eprintln!(
        "Clock, order, key, instant, schema, scope, read set, bytes and row boundaries are bound."
    );
}

#[test]
fn other_arm_prefix_fails() {
    let mirror = register(vec![recipe(1, 10)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let (second, same_digest) = draw(&mirror);
    assert_eq!(sealed.commitment(), same_digest.commitment());
    let clock = Counter::default();
    assert!(matches!(
        mirror.begin(&second, &sealed, episode_spec(1), &clock),
        Err(RenderError::OutOfScope)
    ));
    let mut a = mirror
        .begin(&owner, &sealed, episode_spec(1), &clock)
        .unwrap();
    let mut b = mirror
        .begin(&owner, &sealed, episode_spec(2), &clock)
        .unwrap();
    assert_eq!(a.commit(b.prefix(), 10, &[]), Err(RenderError::OutOfScope));
    let left = a.commit(a.prefix(), 10, &[row(1, b"fast")]).unwrap();
    let right = b.commit(b.prefix(), 10, &[row(1, b"late")]).unwrap();
    assert_ne!(left, right);
    assert_eq!(
        a.render(operator(1), window(10), right),
        Err(RenderError::OutOfScope)
    );
    let real = a.render(operator(1), window(10), left).unwrap();
    let to = owner.grant(person(1), actor());
    assert_eq!(
        b.deliver(&real, &to, Tick::new(13), None),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(a.deliver(&real, &to, Tick::new(13), None).unwrap(), b"fast");
    assert!(matches!(
        mirror.resume(&owner, &sealed, episode_spec(1), b.pause().unwrap(), &clock),
        Err(RenderError::OutOfScope)
    ));
    eprintln!(
        "Same world, two arms. Foreign evaluator, substituted prefix, delivery and changed-arm restart refused."
    );
}

fn value(key: u8, n: i64) -> FactDelta {
    FactDelta {
        change: Change::Insert(Contribution::Value {
            group: d(80),
            value: n,
        }),
        ..row(key, &[])
    }
}

#[test]
fn batch_incremental_parity() {
    let (rule, mut card) = recipe(1, 10);
    card.reduction = Reduction::GroupTotals;
    card.releases.push(recipe(1, 20).1.releases.remove(0));
    let mirror = register(vec![(rule, card)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let spec = EpisodeSpec {
        purpose: Purpose::Discovery,
        ..episode_spec(1)
    };
    let mut e = mirror.begin(&owner, &sealed, spec, &clock).unwrap();
    let start = e.prefix();
    let mut outside = value(4, 400);
    outside.scope = d(55);
    let first = e
        .commit(start, 7, &[value(1, 7), value(2, 11), value(3, 4), outside])
        .unwrap();
    assert_eq!(e.commit(first, 11, &[]), Err(RenderError::OutOfScope));
    let cut = e.commit(first, 10, &[]).unwrap();
    assert_eq!(e.profile().unwrap().operators[&operator(1)].reports, 0);
    assert_eq!(e.commit(cut, 11, &[]), Err(RenderError::OutOfScope));
    let original = e.render(operator(1), window(10), cut).unwrap();
    let before = e.profile().unwrap();
    let mut resumed = mirror
        .resume(&owner, &sealed, spec, e.pause().unwrap(), &clock)
        .unwrap();
    let correction = FactDelta {
        change: Change::Correct(Contribution::Value {
            group: d(80),
            value: 9,
        }),
        ..value(1, 7)
    };
    let cancel = FactDelta {
        change: Change::Cancel,
        ..value(3, 4)
    };
    let missing = FactDelta {
        change: Change::Cancel,
        ..value(5, 15)
    };
    assert_eq!(
        resumed.commit(cut, 20, &[correction.clone(), missing]),
        Err(RenderError::OutOfScope)
    );
    let end = resumed.commit(cut, 20, &[correction, cancel]).unwrap();
    assert_eq!(
        resumed.render(operator(1), window(20), cut),
        Err(RenderError::OutOfScope)
    );
    let restated = resumed.render(operator(1), window(20), end).unwrap();
    let batch = |active: &[i64]| {
        serde_json::to_vec(&GroupTotal {
            group: d(80),
            count: active.len() as u64,
            sum: active.iter().copied().map(i128::from).sum(),
        })
        .unwrap()
    };
    assert_eq!(original.payload(), batch(&[7, 11, 4]));
    assert_eq!(restated.payload(), batch(&[9, 11]));
    assert_ne!(original.digest(), restated.digest());
    assert_eq!(resumed.next_release(), None);
    let after = resumed.profile().unwrap();
    assert_eq!(after.operators[&operator(1)].reports, 2);
    assert!(after.mirror_core_ns > before.mirror_core_ns);
    eprintln!(
        "Restatement after move-only restart matches batch totals, 22/3 then 20/2. Prior release frozen and out-of-scope 400 excluded."
    );
}

fn attempt(
    rule: DisclosureRule,
    card: OperatorCard,
    purpose: Purpose,
) -> Result<RenderedBatch, RenderError> {
    let mirror = register(vec![(rule, card)])?;
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let mut episode = mirror.begin(
        &owner,
        &sealed,
        EpisodeSpec {
            purpose,
            ..episode_spec(1)
        },
        &clock,
    )?;
    let prefix = episode.commit(episode.prefix(), 10, &[row(1, b"A,12\n")])?;
    episode.render(operator(1), window(10), prefix)
}

#[test]
fn unverified_semantics_discovery_only() {
    let (rule, mut card) = recipe(1, 10);
    card.unverified.insert("masking".into());
    let discovery = attempt(rule.clone(), card.clone(), Purpose::Discovery).unwrap();
    assert_eq!(discovery.payload(), b"A,12\n");
    assert_eq!(discovery.manifest().purpose, Purpose::Discovery);
    assert!(discovery.manifest().unverified.contains("masking"));
    assert_eq!(
        attempt(rule.clone(), card.clone(), Purpose::Qualification),
        Err(RenderError::UnverifiedSemantics {
            field: "masking".into()
        })
    );
    card.unverified.clear();
    let good = attempt(rule.clone(), card.clone(), Purpose::Qualification).unwrap();
    assert_eq!(good.payload(), discovery.payload());
    assert_ne!(good.digest(), discovery.digest());
    let mut wrong = card.clone();
    wrong.parity.as_mut().unwrap().expected = vec![b"B,15\n".to_vec()];
    for missing in [None, wrong.parity] {
        card.parity = missing;
        assert_eq!(
            attempt(rule.clone(), card.clone(), Purpose::Qualification),
            Err(RenderError::UnverifiedSemantics {
                field: "independent parity".into()
            })
        );
    }
    eprintln!(
        "Mask disclosure is labelled, missing and incorrect filing controls cannot qualify, independent known answer matched."
    );
}

#[test]
fn unpinned_and_out_of_scope() {
    let (mut rule, card) = recipe(1, 10);
    rule.source_instructions = SnapshotId(Sha256([0; 32]));
    assert!(matches!(
        register(vec![(rule, card)]),
        Err(RenderError::UnpinnedRule)
    ));
    let mirror = register(vec![recipe(1, 10)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let mut e = mirror
        .begin(&owner, &sealed, episode_spec(1), &clock)
        .unwrap();
    let edge = FactDelta {
        observed_ms: 9,
        ..row(2, b"edge")
    };
    let cut = e.commit(e.prefix(), 10, &[edge]).unwrap();
    let wrong = ReportWindow {
        start_ms: 1,
        ..window(10)
    };
    assert_eq!(
        e.render(operator(1), wrong, cut),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(
        e.render(operator(2), window(10), cut),
        Err(RenderError::UnpinnedRule)
    );
    assert_eq!(
        e.render(operator(1), window(10), cut).unwrap().payload(),
        b"edge"
    );
    assert_eq!(
        e.render(operator(1), window(10), cut),
        Err(RenderError::OutOfScope)
    );
    eprintln!("Unpinned and unregistered refused. Sole registered interval rendered at most once.");
}

#[test]
fn joint_check_flags_permutation() {
    let check = JointCheck {
        report_key: schema(),
        outcome_key: SchemaId::new("connection.miss", 1).unwrap(),
        cluster_key: SchemaId::new("terminal.day", 1).unwrap(),
        support: ReportSupport::NamedTerminal,
        decision_ms: 15,
        outcome_cut_ms: 21,
        missingness: Missingness::CompletePairs,
        statistic: Statistic::MissRateDifference,
        high_dwell_ms: 60_000,
        recovery_cost: 3,
        missed_cost: 5,
    };
    let (rule, mut card) = recipe(1, 10);
    card.product = Product::Decision(check);
    let mut too_late = card.clone();
    too_late.releases[0].delivered_ms = 16;
    assert!(matches!(
        register(vec![(rule.clone(), too_late)]),
        Err(RenderError::UnpinnedRule)
    ));
    let mirror = register(vec![(rule, card)]).unwrap();
    let Product::Decision(registered) = &mirror.card(operator(1)).unwrap().product else {
        panic!("diagnostic missing")
    };
    let mut reports = Vec::new();
    let mut outcomes = Vec::new();
    for c in 1..=2 {
        for n in 0..6 {
            let key = JoinKey {
                cluster: d(c),
                case: d(n + 10),
            };
            let high = n % 2 == 1;
            reports.push(DecisionReport {
                key,
                eligible: n != 4,
                delivered_ms: 13,
                dwell_ms: (n != 5).then_some(if high { 120_000 } else { 45_000 }),
            });
            outcomes.push(Outcome {
                key,
                released_ms: 20,
                missed: Some(high),
            });
        }
    }
    outcomes.reverse();
    let result = registered.challenge(&reports, &outcomes).unwrap();
    assert_eq!((result.enrolled, result.complete), (12, 8));
    assert!(result.flagged && result.decision_changed);
    assert_eq!(result.changed_cases.len(), 8);
    assert_eq!(
        result.observed.high,
        Cohort {
            cases: 4,
            missed: 4,
            recover: true
        }
    );
    assert_eq!(result.permuted.high, result.observed.low);
    assert_eq!(result.permuted.low, result.observed.high);
    assert_eq!(
        result.assignments.values().collect::<BTreeSet<_>>().len(),
        reports.len()
    );
    for r in &reports {
        let source = result.assignments[&r.key];
        assert_eq!(source.cluster, r.key.cluster);
        if r.dwell_ms.is_none() || !r.eligible {
            assert_eq!(source, r.key);
        }
    }
    let wire = serde_json::to_value(&result).expect("joint diagnostic must be exportable");
    let pairs = wire["assignments"].as_array().unwrap();
    assert_eq!(pairs.len(), reports.len());
    for (pair, (target, source)) in pairs.iter().zip(&result.assignments) {
        assert_eq!(pair, &serde_json::json!([target, source]));
    }
    reports.reverse();
    assert_eq!(registered.challenge(&reports, &outcomes).unwrap(), result);
    let mut clocks = outcomes.clone();
    clocks[1].released_ms = 15;
    assert_eq!(
        registered.challenge(&reports, &clocks),
        Err(RenderError::OutOfScope)
    );
    outcomes[0].key = outcomes[1].key;
    assert_eq!(
        registered.challenge(&reports, &outcomes),
        Err(RenderError::OutOfScope)
    );
    eprintln!(
        "Across two clusters 4/4 vs 0/4 became 0/4 vs 4/4. All eight choices changed, two ineligible and two missing stayed fixed."
    );
}

#[test]
fn budget_exceeded_refuses() {
    let mirror = register(vec![recipe(1, 10)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let mut reference = mirror
        .begin(&owner, &sealed, episode_spec(1), &clock)
        .unwrap();
    reference.commit(reference.prefix(), 10, &[]).unwrap();
    let charge = reference.profile().unwrap().mirror_core_ns;
    let bounded = EpisodeSpec {
        mirror_budget_ns: charge,
        ..episode_spec(1)
    };
    let mut e = mirror.begin(&owner, &sealed, bounded, &clock).unwrap();
    let cut = e.commit(e.prefix(), 10, &[]).unwrap();
    assert_eq!(e.profile().unwrap().mirror_core_ns, charge);
    for _ in 0..2 {
        assert_eq!(
            e.render(operator(1), window(10), cut),
            Err(RenderError::Budget)
        );
    }
    let failed = e.profile().unwrap();
    assert_eq!(failed.operators[&operator(1)].reports, 0);
    assert!(failed.operators[&operator(1)].materialization_ns > 0);
    assert!(failed.budget_exhausted && !failed.within_limit().unwrap());
    assert!(matches!(
        mirror.resume(&owner, &sealed, bounded, e.pause().unwrap(), &clock),
        Err(RenderError::Budget)
    ));
    eprintln!(
        "Failed materialization charged with no issued payload. A restart cannot reset the cap."
    );
}

#[test]
fn disclosure_names_operator() {
    let (rule, card) = recipe(1, 10);
    let good = attempt(rule, card, Purpose::Qualification).unwrap();
    good.validate().unwrap();
    let mut wire = serde_json::to_value(good.rule()).unwrap();
    assert_eq!(
        serde_json::from_value::<DisclosureRule>(wire.clone())
            .unwrap()
            .operator,
        operator(1)
    );
    wire.as_object_mut().unwrap().remove("operator").unwrap();
    assert!(
        serde_json::from_value::<DisclosureRule>(wire)
            .unwrap_err()
            .to_string()
            .contains("operator")
    );
    let (mut rule, card) = recipe(1, 10);
    rule.operator = operator(0);
    assert_eq!(
        attempt(rule, card, Purpose::Discovery),
        Err(RenderError::UnpinnedRule)
    );
    eprintln!(
        "Operator identity required both when decoding a batch contract and when registering the operator."
    );
}

#[test]
fn public_delayed_oracle_and_frozen_evidence() {
    let (rule, mut public) = recipe(1, 10);
    public.releases[0].recipient = Audience::Public {
        mirror: d(65),
        published: Tick::new(12),
    };
    public.coverage = PrefixCoverage::Exogenous(EvidenceCutId::from_digest(d(1)));
    public.precomputed.insert(10, vec![b"public\n".to_vec()]);
    let (mut delayed, mut channel) = recipe(2, 15);
    delayed.release_and_revision = ReleaseRuleId::from_digest(d(91));
    delayed.audience = AccessClass::Actor(person(2).id);
    channel.releases[0].recipient = Audience::Actor {
        principal: person(2),
        desk: DeskId::Treasury,
    };
    let (mut oracle, mut private) = recipe(3, 10);
    oracle.audience = AccessClass::EvaluationOnly;
    private.releases[0].recipient = Audience::EvaluationOnly;
    let mut mismatch = public.clone();
    mismatch.coverage = PrefixCoverage::Exogenous(EvidenceCutId::from_digest(d(2)));
    let wrong = register(vec![(rule.clone(), mismatch)]).unwrap();
    let (owner, sealed) = draw(&wrong);
    let clock = Counter::default();
    assert!(matches!(
        wrong.begin(&owner, &sealed, episode_spec(1), &clock),
        Err(RenderError::OutOfScope)
    ));
    let mirror = register(vec![(rule, public), (delayed, channel), (oracle, private)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let actor1 = owner.grant(person(1), actor());
    let actor2 = owner.grant(person(2), actor());
    let judge = owner.grant(person(3), Role::PrivilegedOracle);
    let mut e = mirror
        .begin(&owner, &sealed, episode_spec(1), &clock)
        .unwrap();
    let cut = e.commit(e.prefix(), 10, &[row(1, b"early")]).unwrap();
    let open = e.render(operator(1), window(10), cut).unwrap();
    let exact = e.render(operator(3), window(10), cut).unwrap();
    assert_eq!(
        open.manifest().committed_prefix,
        exact.manifest().committed_prefix
    );
    assert_eq!(
        e.deliver(&open, &actor1, Tick::new(12), None),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(
        e.deliver(&open, &actor1, Tick::new(13), None).unwrap(),
        b"public\n"
    );
    assert_eq!(
        e.deliver(&exact, &actor1, Tick::new(99), None),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(
        e.deliver(&exact, &judge, Tick::new(13), None).unwrap(),
        b"early"
    );
    let corrected = FactDelta {
        change: Change::Correct(Contribution::Row(b"corrected".to_vec())),
        ..row(1, &[])
    };
    let next = e.commit(cut, 15, &[corrected]).unwrap();
    let later = e.render(operator(2), window(15), next).unwrap();
    assert_eq!(
        e.deliver(&later, &actor2, Tick::new(17), None),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(
        e.deliver(&later, &actor1, Tick::new(19), None),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(
        e.deliver(&later, &actor2, Tick::new(18), None).unwrap(),
        b"corrected"
    );
    assert_eq!(open.payload(), b"public\n");
    assert_eq!(e.profile().unwrap().operators[&operator(1)].events, 0);
    eprintln!(
        "Evidence cut, delayed actor, publication clock, privileged oracle and recipient scope checked on a shared world."
    );
}

#[test]
fn mask_audit_joins_releases_tariff_dates_and_read_sets() {
    let (mut rule, mut card) = recipe(1, 10);
    rule.sampling_and_masking = Some(DisclosureTransformId::from_digest(d(81)));
    card.releases.push(recipe(1, 20).1.releases.remove(0));
    card.reads = Taint::new(
        BTreeSet::from([AttributionId::new(d(1))]),
        false,
        BTreeSet::new(),
    );
    let mirror = register(vec![(rule, card)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let mut e = mirror
        .begin(&owner, &sealed, episode_spec(1), &clock)
        .unwrap();
    let mut f = row(1, b"masked");
    f.reads = Taint::new(
        BTreeSet::from([AttributionId::new(d(2))]),
        true,
        BTreeSet::new(),
    );
    let private = Taint::new(
        BTreeSet::new(),
        false,
        BTreeSet::from([PrivateScope::Internal("SRC-US-041".parse().unwrap())]),
    );
    let skip = FactDelta {
        scope: d(99),
        reads: private.clone(),
        ..row(2, b"hidden")
    };
    let first = e.commit(e.prefix(), 10, &[f, skip]).unwrap();
    let a = e.render(operator(1), window(10), first).unwrap();
    let second = e.commit(first, 20, &[]).unwrap();
    let b = e.render(operator(1), window(20), second).unwrap();
    assert!(a.manifest().reads.share_alike());
    assert!(a.manifest().reads.private().is_empty());
    assert_eq!(a.manifest().reads.attribution().len(), 2);
    let subject = owner.grant(person(1), actor());
    assert_eq!(
        e.deliver(&a, &subject, Tick::new(30), None),
        Err(RenderError::OutOfScope)
    );
    let candidates = |a, b| MaskObservation {
        row: Digest::hash(b"masked"),
        stable_id: Some(d(61)),
        tariff_key: Some(d(62)),
        candidates: BTreeSet::from([d(a), d(b)]),
    };
    let mut tariffs = vec![DatedTariff {
        key: d(62),
        start_ms: 0,
        end_ms: 21,
        candidates: BTreeSet::from([d(1), d(2), d(3)]),
    }];
    let prior = [candidates(1, 2)];
    let linked = [candidates(2, 3)];
    let mut views = [
        ReviewView {
            batch: &a,
            masks: &prior,
            share_alike_approval: Some(a.digest()),
        },
        ReviewView {
            batch: &b,
            masks: &linked,
            share_alike_approval: Some(a.digest()),
        },
    ];
    assert!(matches!(
        DistributionReview::audit(&views, &tariffs, 2),
        Err(RenderError::OutOfScope)
    ));
    views[1].share_alike_approval = Some(b.digest());
    assert!(
        matches!(DistributionReview::audit(&views,&tariffs,2),Err(RenderError::UnverifiedSemantics { field }) if field=="mask linkage")
    );
    let first_only = DistributionReview::audit(&views[..1], &tariffs, 2).unwrap();
    let second_only = DistributionReview::audit(&views[1..], &tariffs, 2).unwrap();
    assert!(
        e.deliver(&a, &subject, Tick::new(12), Some(&first_only))
            .is_err()
    );
    assert_eq!(
        e.deliver(&a, &subject, Tick::new(13), Some(&first_only))
            .unwrap(),
        b"masked"
    );
    // A restart or a fresh grant cannot erase a previous disclosure.
    let snapshot = e.pause().unwrap();
    let mut e = mirror
        .resume(&owner, &sealed, episode_spec(1), snapshot, &clock)
        .unwrap();
    let reissued = owner.grant(person(1), actor());
    let incomplete = Err(RenderError::UnverifiedSemantics {
        field: "joint mask review".into(),
    });
    assert_eq!(
        e.deliver(&b, &reissued, Tick::new(30), Some(&second_only)),
        incomplete
    );
    // Auditing a different candidate set for the already received row
    // would also incorrectly make the singleton join look safe.
    views[0].masks = &linked;
    let swapped = DistributionReview::audit(&views, &tariffs, 2).unwrap();
    assert_eq!(
        e.deliver(&b, &reissued, Tick::new(30), Some(&swapped)),
        incomplete
    );
    views[0].masks = &prior;
    views[1].masks = &prior;
    let approved = DistributionReview::audit(&views, &tariffs, 2).unwrap();
    assert_eq!(
        e.deliver(&b, &reissued, Tick::new(30), Some(&approved))
            .unwrap(),
        b"masked"
    );
    assert_eq!(
        e.deliver(&a, &subject, Tick::new(30), Some(&approved))
            .unwrap(),
        b"masked"
    );
    tariffs[0].end_ms = 20;
    assert!(DistributionReview::audit(&views, &tariffs, 2).is_err());
    let (open, mut public) = recipe(1, 10);
    public.releases[0].recipient = Audience::Public {
        mirror: d(66),
        published: Tick::new(12),
    };
    public.reads = private;
    assert_eq!(
        attempt(open, public, Purpose::Discovery),
        Err(RenderError::OutOfScope)
    );
    eprintln!(
        "Both releases were 2-anonymous in isolation. Stable-ID join reduced to one, tariff expiry and replayed approval refused. Read-set attribution retained."
    );
}

#[test]
fn frame_metering_scales_with_operators_and_failed_frames_are_atomic() {
    let (second, mut second_card) = recipe(2, 10);
    second_card.reduction = Reduction::GroupTotals;
    second_card.scope = d(91);
    let mirror = register(vec![recipe(1, 10), (second, second_card)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let clock = Counter::default();
    let initial = episode_spec(1);
    let mut e = mirror.begin(&owner, &sealed, initial, &clock).unwrap();
    let first = e.prefix();
    let bad = FactDelta {
        scope: d(91),
        ..row(3, b"not a contribution")
    };
    assert_eq!(
        e.commit(first, 5, &[row(1, b"ok"), bad]),
        Err(RenderError::OutOfScope)
    );
    assert_eq!(e.prefix(), first);
    assert!(
        e.profile()
            .unwrap()
            .operators
            .values()
            .all(|c| c.events == 0)
    );
    let one = row(1, b"ok");
    assert!(e.commit(first, 5, &[one.clone(), one.clone()]).is_err());
    let start = clock.0.get();
    let through = e.commit(first, 5, &[one]).unwrap();
    let sparse = clock.0.get() - start;
    let dense: Vec<_> = (2..=200).map(|n| row(n, b"x")).collect();
    let start = clock.0.get();
    let cut = e.commit(through, 10, &dense).unwrap();
    assert_eq!(clock.0.get() - start, sparse);
    let batch = e.render(operator(1), window(10), cut).unwrap();
    assert_eq!(batch.rows().len(), 200);
    let mut profile = e.profile().unwrap();
    assert_eq!(profile.operators[&operator(1)].events, 200);
    assert_eq!(profile.operators[&operator(2)].events, 0);
    profile.episode_core_ns = 100;
    profile.mirror_core_ns = 30;
    assert!(profile.within_limit().unwrap());
    profile.mirror_core_ns = 31;
    assert!(!profile.within_limit().unwrap());
    profile.episode_core_ns = 0;
    assert_eq!(profile.mirror_share(), Err(RenderError::Budget));
    eprintln!(
        "Rejected frame left no partial update. 1 and 199 observations required the same {sparse} meter calls; 30% passes, 31% breaches, unknown denominator refused."
    );
}

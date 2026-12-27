#![cfg(test)]

//! All fixtures below are synthetic. No rule row is claimed to be operative.
use super::*;

pub(super) fn facts() {
    let r = round(activity());
    let train = key(2, 1);
    let job = JobId(17);
    let terminal = TerminalId(8);
    let cause = CauseRef(root());
    use ActivityKind::*;
    for kind in [
        Operating { train },
        YardOrLocalWork { job },
        Securement { train },
        AwaitingTransport {
            purpose: TransportPurpose::Other,
        },
        Deadhead {
            to: terminal,
            purpose: TransportPurpose::ToAssignment,
        },
        Deadhead {
            to: terminal,
            purpose: TransportPurpose::TowardFinalRelease,
        },
        AwaitingRelief { train },
        AdministrativeHandover,
        OtherMandatoryService { cause },
        InterimRelease,
        AwaitingAccommodation,
        Rest {
            at: terminal,
            accommodation: true,
        },
    ] {
        round(kind);
        round(ActivityRecord {
            activity: kind,
            ..r
        });
    }
    let outbound = Deadhead {
        to: terminal,
        purpose: TransportPurpose::ToAssignment,
    };
    let returning = Deadhead {
        to: terminal,
        purpose: TransportPurpose::TowardFinalRelease,
    };
    assert_ne!(
        outbound.canonical_bytes().unwrap(),
        returning.canonical_bytes().unwrap()
    );

    let caller = round(CrewContact {
        employee: r.employee,
        carrier: r.carrier,
        at: event(46, 1),
        initiator: ContactInitiator::Employee,
        channel: 2,
        purpose: 7,
        related_contact: None,
        evidence: None,
    });
    let callback = round(CrewContact {
        at: event(46, 2),
        initiator: ContactInitiator::Carrier,
        related_contact: Some(caller.at),
        evidence: Some(evidence()),
        ..caller
    });
    let open = round(OpenActivity {
        facts: ActivityRecord {
            from: r.to,
            to: Tick::new(47),
            activity: Securement { train },
            ..r
        },
        opened_by: event(42, 2),
    });
    let through = event(47, 3);
    let journal = round(ActivityJournal {
        employee: r.employee,
        closed: vec![r],
        contacts: vec![caller, callback],
        open: Some(open),
        through,
    });
    let view = journal.as_view();
    let encoded = view.canonical_bytes().unwrap();
    assert_eq!(
        ActivityJournal::from_canonical_bytes(&encoded)
            .unwrap()
            .as_view(),
        view
    );
    assert_eq!(view.open.unwrap().facts.to, through.t);
    assert_eq!(view.open.unwrap().facts.release, None);
    let delivered = round(DeliveredTimekeeping {
        recipient: PrincipalId::new(3),
        as_of: through.t,
        reported: vec![r],
        contacts: vec![caller],
        calls: Vec::new(),
    });
    let legacy = serde_json::to_value(&delivered).unwrap();
    assert!(legacy.get("calls").is_none());
    assert_eq!(
        serde_json::from_value::<DeliveredTimekeeping>(legacy).unwrap(),
        delivered
    );
    assert_eq!(view.contacts, [caller, callback]);
    assert_eq!(delivered.contacts, [caller]);
    assert!(!delivered.contacts.contains(&callback));

    let clause = ClauseId(21);
    for e in [
        ActivityEvent::Opened {
            facts: open.facts,
            key: open.opened_by,
        },
        ActivityEvent::Closed {
            to: r.to,
            key: event(42, 1),
        },
        ActivityEvent::Contacted(callback),
        ActivityEvent::Due {
            clause,
            key: through,
        },
    ] {
        round(e);
    }
    let employee = r.employee;
    let action = ActionId(5);
    for e in [
        DutyEvent::CallDelivered { action },
        DutyEvent::ReportForDuty { employee, action },
        DutyEvent::ActivityChange { employee },
        DutyEvent::Release {
            employee,
            kind: ReleaseKind::Accommodation,
        },
        DutyEvent::Due { employee, clause },
    ] {
        round(e);
    }
    for release in [
        ReleaseKind::Interim,
        ReleaseKind::Final,
        ReleaseKind::Accommodation,
    ] {
        round(ActivityRecord {
            release: Some(release),
            ..r
        });
    }

    use DutyClass::*;
    for class in [
        OnDuty(OnDutyKind::Train),
        OnDuty(OnDutyKind::DeadheadTo),
        OnDuty(OnDutyKind::OtherService),
        OnDuty(OnDutyKind::InterimRestCounted),
        Limbo(LimboKind::AwaitingDeadhead),
        Limbo(LimboKind::DeadheadFrom),
        InterimRest {
            qualifying: Some(HosExceptionId(6)),
        },
        OffDuty {
            at: terminal,
            home: true,
        },
        AdditionalRest { cause: clause },
    ] {
        round(class);
    }
    let first = round(DutyInterval {
        employee,
        class: OnDuty(OnDutyKind::Train),
        from: r.from,
        to: r.to,
        train: Some(train),
        cause: Some(cause),
    });
    let last = DutyInterval {
        from: first.to,
        to: through.t,
        ..first
    };
    round(DutyLog::new(employee, vec![first, last]).unwrap());
    for t in [41, 43] {
        let bad = DutyInterval {
            from: Tick::new(t),
            ..last
        };
        assert!(DutyLog::new(employee, vec![first, bad]).is_err());
        let payload = json!({"employee":employee,"intervals":[first,bad]});
        assert!(serde_json::from_value::<DutyLog>(payload).is_err());
    }
    let a = round(planned(8, 2));
    round(AssignmentScope {
        assignment: a.assignment,
        jurisdictions: vec![Jurisdiction::Us, Jurisdiction::Ca],
        interval: (r.from, r.to),
    });
    round(
        DutyHistory::evidenced(CrewPlanRef(root()), r.from, vec![(clause, Tick::new(16))]).unwrap(),
    );
    round(DutyHistory::missing(vec![clause], None).unwrap());
    round(a.history[0].1.clone());
    let mut noncanonical = r.canonical_bytes().unwrap();
    noncanonical.push(b' ');
    assert!(ActivityRecord::from_canonical_bytes(&noncanonical).is_err());
    eprintln!(
        "truth retained both keyed contacts, recipient saw one, contiguous interval and canonical bytes enforced"
    );
}

pub(super) fn rules() {
    let anchor = SourceRef {
        url: "https://example.invalid/crew-fixture".into(),
        retrieved: CivilDate::new(2026, 1, 1).unwrap(),
        digest: root(),
    };
    let clause = ClauseId(3);
    let variant = ScenarioVariantRef(root());
    let zone = round(CalendarZone::Fixed(TzRef(root())));
    let rest = round(RestAdjust {
        excess_over: Tick::new(12),
        until_local: 480,
        zone: CalendarZone::DutyStart,
    });
    let extra = Tick::new(4);
    let cap = Tick::new(20);
    let counts = round(CountSet {
        on_duty: true,
        limbo: false,
        other_mandatory: true,
        scope: CountScope::PerEmployeeAllCarriers,
    });
    let window = round(WindowBasis::AnchoredDays {
        prior_days: 6,
        include_current_duty: true,
        anchor: DayAnchor::CumulativeDutyStart,
        survives_reset: true,
    });
    round(WindowBasis::ElapsedTicks(cap));
    round(DayAnchor::LocalMidnight { tz: TzRef(root()) });
    let covers = round(QuietSet {
        statutory: true,
        interim: false,
        additional: true,
    });
    let seventh = round(SeventhDayRule {
        sixth_ended_away: true,
        rest: cap,
        at_home: true,
    });
    let mitigation = round(FatigueMitigationSet {
        plan: evidence(),
        measures: vec![1, 4],
    });
    use ExceptionKind::*;
    use HosRule::*;
    let rules = vec![
        MaxConsecutiveOnDuty { limit: cap },
        MinOffDutyInPrior24h { min: extra },
        MonthlyCap {
            cap,
            counts: CountSet {
                scope: CountScope::PerEmployeeCarrier,
                ..counts
            },
        },
        ConsecutiveDays {
            days: 6,
            rest: cap,
            at_home: true,
            seventh_day: Some(seventh),
        },
        LimboMonthlyCap {
            cap,
            counts: LimboCount::FraTourElapsed12h,
            exceptions: vec![
                WreckOrReliefTrain,
                Casualty,
                Accident,
                TrackObstruction,
                ActOfGod,
                Derailment,
                MajorEquipmentFailure,
                UnknownUnforeseeable,
            ],
        },
        ExcessRest { threshold: cap },
        InterimRest {
            designated_min: extra,
            away_counts_on_duty: true,
            qualifying: vec![Casualty],
        },
        QuietPeriod { covers },
        EmergencyExtension {
            extra,
            per: cap,
            applies_to: CrewRoleSet(2),
        },
        RollingCap {
            cap,
            window,
            counts,
        },
        RestByLocation {
            home: cap,
            away_accommodation: extra,
            remote_home_accommodation: extra,
            undisturbed: extra,
            starts_at: RestStart::WhenAccommodationAvailable,
        },
        ResetBreak {
            min: cap,
            nights: 2,
            night_len: extra,
            night_window: (1320, 480),
            within_days: 7,
        },
        AdminExtension {
            max: extra,
            activity: ActivitySet(64),
        },
        EndOfDutyTransport {
            counts: ActivitySet(24),
            trigger_excess: extra,
            rest: rest.clone(),
        },
        EmergencyDutyExtension {
            extra,
            cause: CaEmergencySituation,
            rest,
        },
        FurtherSafetyExtension {
            cause: CaSafetyRisk,
            rest_of: clause,
            mitigation,
        },
        ExtensionReport {
            within: 3,
            from: ReportAnchor::EmergencyEnd,
            calendar: BusinessCalendarRef(root()),
        },
        NightFitness {
            scheduled_over: cap,
            end_window: (1, 360),
            sleep_24h: extra,
            sleep_48h: cap,
            kss_max: 7,
        },
        NightMitigation {
            window: (1, 360),
            min_measures: 1,
            kss_trigger: 7,
            min_if_triggered: 2,
        },
        Opaque {
            text_ref: anchor.clone(),
        },
    ];
    assert_eq!(rules.len(), 20);
    let clauses = rules
        .into_iter()
        .enumerate()
        .map(|(i, rule)| {
            round(HosClause {
                id: ClauseId(u32::try_from(i).unwrap()),
                rule: round(rule),
                rows: vec![LawVersionId::new_checked(9)],
                status: RuleStatus::Hypothesis,
            })
        })
        .collect();
    round(HosRegime {
        id: RegimeId("fixture".into()),
        scope: RegimeScope::Synthetic {
            shaped_on: Some(Jurisdiction::Us),
            variant,
        },
        version: 3,
        clauses,
        calendar: CalendarRule { zone },
    });
    round(RegimeScope::Law(Jurisdiction::Mx));
    round(RuleStatus::Fact { anchor });
    round(RuleStatus::Open(OpenRef("OPEN-CREW-1".into())));
    let source = ExoEventId::try_from(EventKey {
        phase: Phase::Exogenous,
        ..event(3, 1)
    })
    .unwrap();
    let end = ExoEventId::try_from(EventKey {
        phase: Phase::Exogenous,
        ..event(8, 2)
    })
    .unwrap();
    round(HosException {
        kind: Casualty,
        source,
        crews: CrewSelector::CrewOf { train: key(2, 1) },
        window: (source.key().t, end.key().t),
        ended_by: Some(end),
    });
    round(CrewSelector::Employees(vec![employee()]));
    assert!(ExoEventId::try_from(event(3, 1)).is_err());
    assert!(serde_json::from_value::<ExoEventId>(json!(event(3, 1))).is_err());
    round(ReportAnchor::MonthEnd);
    round(ReportAnchor::QuarterEnd);
    round(RestStart::AtRelease);
    round(ViolationDisposition::Violation);
    round(ViolationDisposition::ExcusedBy(HosExceptionId(3)));
    round(ReportCategory(3));
    round(FilingPath::FormF6180_3);
    round(FilingPath::ElectronicRecordkeeping);
    use CaNonEmergencyCause::*;
    for c in [
        CrewShortage,
        BrokenDrawbar,
        LocomotiveMalfunction,
        EquipmentFailure,
        BrokenRail,
        HotBox,
        Switching,
        DoublingHill,
        MeetingTrains,
        TrainLength,
    ] {
        round(c);
    }
    let default = round(serde_json::from_value::<Variants>(json!({"scenario":[]})).unwrap());
    assert_eq!(default.limbo, LimboCount::FraTourElapsed12h);
    round(Variants {
        limbo: LimboCount::LiteralOnDuty12h,
        scenario: vec![variant],
    });
    eprintln!(
        "20 pinned rule shapes including opaque text, ID-52 and exogenous-only exception sources"
    );
}

pub(super) fn people() {
    let d = round(district());
    let knots = vec![14; QUANTILE_KNOTS].into_boxed_slice();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let digest = IntQuantileTable::content_digest(&knots, law).unwrap();
    let call = round(CallRule {
        lead: IntQuantileTable::new(knots, law, digest).unwrap(),
        rest_option: Some(Tick::new(50)),
        deadhead: DeadheadRule::VanTable(vec![(d.home, d.away[0], Tick::new(9))]),
        quiet: QuietRef(root()),
    });
    let mut corrupt = json!(call);
    corrupt["lead"][2][0] = json!(13);
    assert!(
        serde_json::from_value::<CallRule>(corrupt).is_err(),
        "changed knot with stale digest"
    );
    round(DeadheadRule::OnTrain);
    let id = board_id();
    let board = round(Board {
        id,
        kind: BoardKind::Pool {
            turn: TurnRule::FirstInFirstOut,
            runs: vec![(d.home, d.away[0])],
        },
        district: d.id,
        order: vec![employee(), key(8, 8)],
        call,
    });
    round(BoardKind::Extra { protects: vec![id] });
    round(BoardKind::Assignment {
        job: JobRef {
            id: JobId(17),
            version: 2,
        },
    });
    round(BoardKind::Relief {
        zone: d.territory.clone(),
    });
    round(TurnRule::Declared(ScenarioVariantRef(root())));
    use CertKind::*;
    for cert in [
        Engineer49Cfr240,
        Conductor49Cfr242,
        CaLocomotiveEngineer,
        CaConductor,
        CaTransferHostler,
        CaYardForeman,
        CaYardPerson,
        CaRemoteControlLocomotiveOperator,
        CaRailTrafficController,
        Synthetic(6),
    ] {
        round(cert);
    }
    let cert = round(Certification {
        kind: Synthetic(6),
        jurisdiction: Jurisdiction::Us,
        instrument: LawVersionId::new_checked(3),
        issued: Tick::new(-9),
        valid: (Tick::new(-9), Tick::new(100)),
        carried_forward: false,
        evidence: evidence(),
    });
    let first = round(Employee {
        id: employee(),
        crafts: CraftSet(1),
        certs: vec![cert],
        territory_quals: vec![(d.territory[0], Tick::new(88))],
        home: d.home,
        seniority: 7,
        mark_off: StreamId::new(19),
    });
    let second = Employee {
        id: key(8, 8),
        seniority: 8,
        ..first.clone()
    };
    round(LastPerformed {
        employee: first.id,
        kind: cert.kind,
        at: Tick::new(-1),
        evidence: evidence(),
    });
    round(CrewConsist {
        members: smallvec::smallvec![first.id, second.id],
        size_rule: CrewSizeRuleId(2),
    });
    let details = round(RosterDetails {
        boards: vec![board],
        employees: vec![second, first],
    });
    sealed(details);
}

// Independently serialize the generator's Row<T> and Employee field order.
fn sealed(mut details: RosterDetails) {
    #[derive(serde::Serialize)]
    struct Row<T> {
        schema_version: u16,
        key: EntityKey,
        value: T,
    }
    #[derive(serde::Serialize)]
    struct Availability {
        board: EntityKey,
        available_at: Tick,
    }

    let board = board_id().0;
    let ids = [employee(), key(8, 8)];
    let b = serde_json::to_vec(&(
        "frr.gen.boards/v1",
        (
            1,
            [Row {
                schema_version: 1,
                key: board,
                value: ids,
            }],
        ),
    ))
    .unwrap();
    let employees = |owner| {
        serde_json::to_vec(&(
            "frr.gen.employees/v1",
            (
                1,
                [
                    Row {
                        schema_version: 1,
                        key: ids[0],
                        value: Availability {
                            board: owner,
                            available_at: Tick::new(39),
                        },
                    },
                    Row {
                        schema_version: 1,
                        key: ids[1],
                        value: Availability {
                            board,
                            available_at: Tick::new(42),
                        },
                    },
                ],
            ),
        ))
        .unwrap()
    };
    let e = employees(board);
    let pin = |v: &RosterDetails| v.canonical_bytes().unwrap();
    let input = pin(&details);
    let boards = (Digest::hash(&b), b.as_slice());
    let people = (Digest::hash(&e), e.as_slice());
    let roster = (CrewPlanRef(Digest::hash(&input)), input.as_slice());
    let decoded = ScenarioRoster::decode(boards, people, roster).unwrap();
    assert_eq!(decoded.details, details);
    assert_eq!(decoded.available_at[&ids[0]], Tick::new(39));
    assert_eq!(decoded.available_at[&ids[1]], Tick::new(42));
    use RosterDecodeError::{BoardOrder, Digest as WrongDigest, Membership};
    assert_eq!(
        ScenarioRoster::decode((root(), &b), people, roster),
        Err(WrongDigest("frr.gen.boards/v1"))
    );
    assert_eq!(
        ScenarioRoster::decode(boards, (root(), &e), roster),
        Err(WrongDigest("frr.gen.employees/v1"))
    );
    assert_eq!(
        ScenarioRoster::decode(boards, people, (CrewPlanRef(root()), &input)),
        Err(WrongDigest("crew roster"))
    );
    let wrong = employees(key(1, 5));
    assert_eq!(
        ScenarioRoster::decode(boards, (frr_core::Digest::hash(&wrong), &wrong), roster),
        Err(Membership(ids[0]))
    );
    details.boards[0].order.reverse();
    let reversed = pin(&details);
    assert_eq!(
        ScenarioRoster::decode(
            boards,
            people,
            (CrewPlanRef(frr_core::Digest::hash(&reversed)), &reversed)
        ),
        Err(BoardOrder(board_id()))
    );
    eprintln!(
        "two D4 roots and independent roster checked: digest, board order and membership mutations refused"
    );
}

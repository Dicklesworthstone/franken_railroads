pub mod support;
use RegInspectionOutcome::*;
use SearchValidity::*;
use frr_core::{
    quantity::Mm,
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        ZoneRules, ZoneRulesId,
    },
};
use frr_degrade::{AxleBasis, AxleGroup, CrossingWitnessRef, PassageId, TrackSlotRef};
use frr_mow::{inspection::*, *};
use frr_regime::us::rail::{CLAUSES, RailRules};
use support::*;

const DAY: i64 = 86_400_000;
const LIMIT: i128 = 27_215_542_200;
const BAD: SearchValidity = Invalid {
    reason: SearchLimitation::Contamination,
};
const EXTENT: u64 = 5 * MILE;
fn date(y: i32, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}

struct Environment {
    rules: RailRules,
    calendar: OperatingCalendar,
    zone: PinnedZoneRules,
}
impl Environment {
    fn new() -> Self {
        let id = ZoneRulesId::new("Synthetic/UTC").unwrap();
        let zone = ZoneRules::new(
            id.clone(),
            date(2000, 1, 1).start_of_day().unwrap(),
            date(2050, 1, 1).start_of_day().unwrap(),
            0,
            vec![],
        )
        .unwrap();
        let zone = PinnedZoneRules::new(hash(88), vec![zone]).unwrap();
        let calendar = OperatingCalendar::new(
            id,
            zone.revision(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
            LocalResolution::EarlierOccurrence,
        );
        Self {
            rules: RailRules::load().unwrap(),
            zone,
            calendar,
        }
    }
    fn clock(&self) -> InspectionClock<'_> {
        InspectionClock {
            epoch: ScenarioEpoch::new(
                date(2027, 1, 1).start_of_day().unwrap(),
                self.calendar.digest(),
            ),
            calendar: &self.calendar,
            rules: &self.zone,
        }
    }
    fn tick(&self, d: CivilDate) -> Tick {
        self.clock()
            .epoch
            .tick_at(d.start_of_day().unwrap())
            .unwrap()
    }
    fn facts(&self, class: u8) -> TrackEvidence {
        TrackEvidence {
            network: network(),
            mapping: MappingVersionId(1),
            designation: Some(InspectionDesignationRef(hash(2))),
            track_class: Some(class),
            applicable: Some(true),
            passengers: Some(false),
            hazmat_route: Some(false),
            waiver: Some(Waiver::NoneDocumented(evidence(3))),
            valid: TickInterval::new(t(0), t(3660 * DAY)).unwrap(),
            basis: evidence(1),
            as_of: self.rules.retrieved(),
        }
    }
    fn bind(
        &self,
        facts: TrackEvidence,
        opening: &[OpeningSpan],
    ) -> Result<InspectionMachine<'_>, RegInspectionOutcome> {
        InspectionMachine::bind(
            &self.rules,
            self.clock(),
            facts,
            ReportingWindowRef(hash(8)),
            ev(0),
            opening,
        )
    }
    fn main(&self, class: u8) -> InspectionMachine<'_> {
        self.bind(self.facts(class), &[opening()]).unwrap()
    }
}

fn history() -> SearchHistory {
    SearchHistory {
        inspection: InspectionId(1),
        tested_at: t(0),
        gross_kg: 0,
        evidence: evidence(1),
    }
}
fn opening() -> OpeningSpan {
    OpeningSpan {
        span: span(0, EXTENT),
        search: Some(history()),
        plug: None,
    }
}
fn passage(ms: i64, kg: i128, area: SpanRef) -> PassageDelta {
    PassageDelta {
        at: ev(ms),
        passage: PassageId(ms.unsigned_abs()),
        witness: CrossingWitnessRef(hash(ms.unsigned_abs())),
        slot: TrackSlotRef {
            network: network(),
            link: area.link(),
            track: area.track(),
        },
        coverage: area,
        crossing_mass_kg: kg,
        axle_basis: AxleBasis(vec![AxleGroup {
            count: 1,
            kg_per_axle: kg,
        }]),
        mapping: MappingVersionId(1),
    }
}
fn search(ms: i64, areas: &[(SpanRef, SearchValidity)]) -> InspectionEvent {
    InspectionEvent {
        id: InspectionId(100 + ms.unsigned_abs()),
        target: InspectionTarget::Designation(InspectionDesignationRef(hash(2))),
        method: InspectionMethod::UltrasonicContinuous,
        actual_tick: t(ms),
        delivered_at: None,
        applicable_mapping: Some(MappingVersionId(1)),
        coverage: areas
            .iter()
            .map(|&(span, validity)| SearchCoverage { span, validity })
            .collect(),
        qualified_operator_record: Some(evidence(7)),
        instrument: ObservationModelRef(hash(7)),
        reports: vec![],
        evidence: vec![evidence(8)],
    }
}

#[test]
fn pinned_rows_hold_their_own_bytes_and_dates() {
    let env = Environment::new();
    let r = &env.rules;
    let text = include_bytes!("../../frr-regime/fixtures/authority/213.237.txt");
    assert_eq!(r.digest(), ContentHash::hash(text));
    assert_eq!(r.rows().laws().count(), 9);
    for c in CLAUSES {
        let row = r.rows().law(c.id()).unwrap();
        let cite = r.citation(c);
        let source = r.clauses().source(&cite).unwrap();
        assert_eq!(row.sources[0].digest, r.digest());
        assert!(row.sources[0].url.ends_with("/49/213.237"));
        assert_eq!(row.sources[0].retrieved, date(2027, 1, 1));
        let bytes = &text[source.start as usize..source.end as usize];
        assert_eq!(
            ContentHash::hash(bytes),
            r.clauses().pinned(&cite).unwrap().text_digest
        );
        eprintln!("{:?} at {}..{}", c, source.start, source.end);
    }
    assert!(!r.operating(date(2026, 11, 26), r.retrieved()));
    assert!(!r.operating(date(2027, 1, 2), date(2026, 12, 31).start_of_day().unwrap()));
    assert!(r.operating(date(2027, 1, 2), r.retrieved()));
}

#[test]
fn clock_370_days_or_30_mgt_first() {
    let env = Environment::new();
    assert_eq!(THIRTY_MGT_KG, 30_000_000_i128 * 90_718_474 / 100_000);
    assert_eq!(THIRTY_MGT_KG, LIMIT);
    for class in [3, 4, 5] {
        let mut f = env.facts(class);
        f.passengers = Some(class == 3);
        let mut m = env.bind(f, &[opening()]).unwrap();
        assert_eq!(m.next_due(), Some(t(370 * DAY)));
        assert_eq!(
            m.passage(&passage(1, LIMIT - 1, opening().span)),
            Ok(InForce)
        );
        assert_eq!(m.intervals()[0].remaining_kg(), 1);
        let id = m.intervals()[0].obligation;
        assert_eq!(
            m.passage(&passage(2, 1, opening().span)),
            Ok(Violation {
                obligation: id,
                event: ev(2)
            })
        );
        assert_eq!(
            m.terminal().unwrap().end,
            WorldEnd::Violation {
                obligation: id,
                event: ev(2)
            }
        );
        assert_eq!(
            m.passage(&passage(3, 1, opening().span)),
            Err(MowRefusal::Terminal)
        );
        eprintln!("Class {class}, at 30 million short tons, earlier than the metric boundary");
    }
    let mut f = env.facts(3);
    f.hazmat_route = Some(true);
    assert_eq!(
        env.bind(f, &[opening()]).unwrap().next_due(),
        Some(t(370 * DAY))
    );
}

#[test]
fn other_class3_longer_branch() {
    let env = Environment::new();
    let mut light = env.main(3);
    let ceiling = env.tick(date(2032, 1, 1));
    assert_eq!(light.next_due(), Some(ceiling));
    assert_eq!(
        light.passage(&passage(600 * DAY, 200, opening().span)),
        Ok(InForce)
    );
    assert_eq!(light.next_due(), Some(ceiling));
    assert!(matches!(light.due(ev(ceiling.get())), Ok(Violation { .. })));
    let mut heavy = env.main(3);
    assert_eq!(
        heavy.passage(&passage(2, LIMIT, opening().span)),
        Ok(InForce)
    );
    assert_eq!(heavy.next_due(), Some(env.tick(date(2028, 7, 1))));
    let mut late = env.main(3);
    assert!(matches!(
        late.passage(&passage(700 * DAY, LIMIT, opening().span)),
        Ok(Violation { .. })
    ));
    let earlier = env
        .clock()
        .deadline(env.tick(date(2027, 12, 31)), Branch::Longer)
        .unwrap();
    assert_eq!(earlier.calendar, env.tick(date(2029, 1, 1)));
    let leap = env
        .clock()
        .deadline(env.tick(date(2028, 2, 29)), Branch::Longer)
        .unwrap();
    assert_eq!(leap.ceiling, Some(env.tick(date(2033, 2, 28))));
    let short = env
        .clock()
        .deadline(env.tick(date(2027, 8, 31)), Branch::Longer)
        .unwrap();
    assert_eq!(short.calendar, env.tick(date(2029, 1, 1)));
    eprintln!(
        "light five years, heavy calendar side, late mass crossing, calendar year and leap day"
    );
}

#[test]
fn plug_rail_class2_until_compliant() {
    let env = Environment::new();
    let mut seed = opening();
    seed.plug = Some(PlugRail {
        installation: InstallationId::new_checked(22),
        tested: None,
    });
    let mut m = env.bind(env.facts(3), &[seed]).unwrap();
    assert!(m.intervals()[0].class_two());
    assert!(m.state().spans[0].temporary_constraint.is_some());
    m.inspect(ev(2), &search(2, &[(seed.span, Valid)])).unwrap();
    assert!(!m.intervals()[0].class_two());
    let previous = SearchHistory {
        gross_kg: LIMIT - 1,
        ..history()
    };
    seed.plug.as_mut().unwrap().tested = Some(previous);
    let mut transferred = env.bind(env.facts(4), &[seed]).unwrap();
    transferred.passage(&passage(1, 1, seed.span)).unwrap();
    assert!(!transferred.intervals()[0].class_two());
    transferred.passage(&passage(2, 1, seed.span)).unwrap();
    assert!(transferred.intervals()[0].class_two());
    assert_eq!(transferred.intervals()[0].gross_kg, 2);
    eprintln!(
        "untested plug and transferred history greater than 30 MGT constrain speed independently"
    );
}

#[test]
fn designation_change_needs_fra_evidence() {
    let env = Environment::new();
    let mut m = env.main(4);
    let old = m.designation();
    let mut change = DesignationChange {
        prior: old,
        proposed: InspectionDesignationRef(hash(99)),
        approval: None,
        effective: Some((t(10), evidence(5))),
        notice_to_fra: Some(evidence(6)),
        notice_to_employees: Some(evidence(7)),
    };
    let unknown = Ok(InsufficientEvidence {
        requirement: RequirementRef::Designation,
    });
    assert_eq!(m.designate(ev(11), change), unknown);
    assert_eq!(m.designation(), old);
    change.approval = Some((t(4), evidence(4)));
    assert_eq!(m.designate(ev(9), change), unknown);
    assert_eq!(
        m.designate(
            ev(10),
            DesignationChange {
                notice_to_employees: None,
                ..change
            }
        ),
        unknown
    );
    assert_eq!(m.designation(), old);
    assert_eq!(m.designate(ev(10), change), Ok(InForce));
    assert_eq!(m.designation(), change.proposed);
    assert_eq!(m.next_due(), Some(t(370 * DAY)));
    eprintln!(
        "prior designation until approval, effective instant and notices, no reset of prior clock"
    );
}

#[test]
fn invalid_search_opens_h_for_exact_length() {
    let env = Environment::new();
    let mut m = env.main(4);
    m.passage(&passage(1, 40, opening().span)).unwrap();
    let gap = span(MILE, 3 * MILE);
    let event = search(
        10,
        &[
            (span(0, MILE), Valid),
            (gap, BAD),
            (span(3 * MILE, 4 * MILE), NotSearched),
        ],
    );
    let results = m.inspect(ev(10), &event).unwrap();
    let [ResponseDue { obligation, due }] = results[..] else {
        panic!("{results:?}")
    };
    let bad = m.intervals().iter().find(|s| s.invalid.is_some()).unwrap();
    assert_eq!(bad.span, gap);
    assert_eq!(bad.span.length().get(), 2 * MILE);
    assert_eq!(bad.gross_kg, 40);
    assert_eq!(due.calendar, t(370 * DAY));
    assert_eq!(m.state().open_responses.len(), 1);
    assert_eq!(m.intervals()[0].gross_kg, 0);
    assert_eq!(
        m.intervals().last().unwrap().history.unwrap().inspection,
        InspectionId(1)
    );
    let before = m.state();
    let cap = Response {
        obligation,
        span: gap,
        remedy: Remedy::SpeedCap { mm_per_s: 11_176 },
        basis: evidence(10),
    };
    assert_eq!(
        m.respond(
            ev(11),
            Response {
                span: opening().span,
                ..cap
            }
        ),
        Err(MowRefusal::WrongClearance)
    );
    assert_eq!(
        m.respond(
            ev(11),
            Response {
                remedy: Remedy::SpeedCap { mm_per_s: 11_177 },
                ..cap
            }
        ),
        Err(MowRefusal::WrongClearance)
    );
    assert_eq!(m.state(), before);
    assert_eq!(
        m.respond(ev(11), cap),
        Ok(Discharged {
            obligation,
            basis: cap.basis
        })
    );
    assert!(m.state().open_responses.is_empty());
    let held = m.intervals().iter().find(|s| s.span == gap).unwrap();
    assert_eq!(held.due, due);
    assert_eq!(held.gross_kg, 40);
    assert_eq!(held.cap, Some((11_176, evidence(10))));
    assert!(!m.receipts()[0].lifts_cap());
    m.inspect(ev(14), &search(14, &[(gap, Valid)])).unwrap();
    assert!(m.receipts().last().unwrap().lifts_cap());
    assert_eq!(
        m.intervals()
            .iter()
            .find(|s| s.span == gap)
            .unwrap()
            .gross_kg,
        0
    );
    eprintln!(
        "exact 2 mi, cap keeps prior date and mass, valid search closes continuing restriction"
    );
}

#[test]
fn a_passage_splits_clocks_without_multiplying_or_discharging_obligations() {
    let env = Environment::new();
    let mut m = env.main(4);
    let r = m
        .inspect(ev(1), &search(1, &[(opening().span, BAD)]))
        .unwrap();
    let [ResponseDue { obligation, due }] = r[..] else {
        panic!("{r:?}")
    };
    let middle = span(MILE, 2 * MILE);
    let original = m.intervals().to_vec();
    assert_eq!(
        m.inspect(ev(2), &search(2, &[(middle, SearchValidity::NotSearched)]))
            .unwrap(),
        [InForce]
    );
    assert_eq!(m.intervals(), original);
    m.passage(&passage(3, 72, middle)).unwrap();
    assert_eq!(m.intervals().len(), 3);
    assert_eq!(m.state().open_responses.len(), 1);
    assert_eq!(m.inspect(ev(4), &search(4, &[(middle, Valid)])).unwrap(), r);
    let cap = Response {
        obligation,
        span: span(0, MILE),
        remedy: Remedy::SpeedCap { mm_per_s: 11_176 },
        basis: evidence(9),
    };
    assert_eq!(m.respond(ev(5), cap), Ok(ResponseDue { obligation, due }));
    assert_eq!(m.state().open_responses.len(), 1);
    let rest = span(2 * MILE, EXTENT);
    assert_eq!(
        m.respond(ev(6), Response { span: rest, ..cap }),
        Ok(Discharged {
            obligation,
            basis: cap.basis
        })
    );
    assert!(m.state().open_responses.is_empty());
    assert_eq!(
        m.receipts().iter().map(|r| r.span()).collect::<Vec<_>>(),
        [middle, cap.span, rest]
    );
    assert_eq!(
        m.intervals()
            .iter()
            .map(|p| p.cap.is_some())
            .collect::<Vec<_>>(),
        [true, false, true]
    );
    eprintln!(
        "one invalid length, three clocks after passage, exact receipts for a valid middle and two caps"
    );
}

#[test]
fn partial_cap_and_replacement_preserve_uncovered_clock() {
    let env = Environment::new();
    let mut m = env.main(4);
    let r = m
        .inspect(ev(4), &search(4, &[(opening().span, BAD)]))
        .unwrap();
    let ResponseDue { obligation, .. } = r[0] else {
        panic!()
    };
    let cap = Response {
        obligation,
        span: span(0, MILE),
        remedy: Remedy::SpeedCap { mm_per_s: 11_176 },
        basis: evidence(10),
    };
    m.respond(ev(5), cap).unwrap();
    assert_eq!(m.state().open_responses.len(), 1);
    let rail = InstallationId::new_checked(32);
    m.respond(
        ev(6),
        Response {
            span: span(MILE, EXTENT),
            remedy: Remedy::Replace { installation: rail },
            ..cap
        },
    )
    .unwrap();
    assert!(m.state().open_responses.is_empty());
    assert_eq!(m.next_due(), Some(t(370 * DAY + 6)));
    assert_eq!(m.intervals()[1].replacement.unwrap().0, rail);
    assert_eq!(m.intervals()[1].history, None);
    assert!(m.intervals()[0].cap.is_some());
    assert_eq!(m.intervals()[0].due.calendar, t(370 * DAY));
    eprintln!("replacement is distinct from a performed inspection");
}

#[test]
fn due_event_without_traffic() {
    let env = Environment::new();
    let mut m = env.main(5);
    let deadline = 370 * DAY;
    let id = m.intervals()[0].obligation;
    assert_eq!(m.due(ev(deadline - 1)), Err(MowRefusal::MissingDueEvent));
    assert_eq!(
        m.truncate(ev(deadline + 1)),
        Err(MowRefusal::MissingDueEvent)
    );
    assert_eq!(
        m.inspect(ev(deadline), &search(deadline, &[(opening().span, Valid)])),
        Err(MowRefusal::MissingDueEvent)
    );
    assert_eq!(
        m.due(ev(deadline)),
        Ok(Violation {
            obligation: id,
            event: ev(deadline)
        })
    );
    assert_eq!(m.terminal().unwrap().state.evaluated_through, ev(deadline));
    eprintln!("no passage or report needed to fire obligation {id:?}");
}

#[test]
fn unknown_predicate_insufficient() {
    let env = Environment::new();
    let f = env.facts(3);
    for (input, expected) in [
        (
            TrackEvidence {
                track_class: None,
                ..f
            },
            RequirementRef::Class,
        ),
        (
            TrackEvidence {
                applicable: None,
                ..f
            },
            RequirementRef::Applicability,
        ),
        (
            TrackEvidence {
                passengers: None,
                ..f
            },
            RequirementRef::Service,
        ),
        (
            TrackEvidence {
                designation: None,
                ..f
            },
            RequirementRef::Designation,
        ),
        (TrackEvidence { waiver: None, ..f }, RequirementRef::Waiver),
        (
            TrackEvidence {
                waiver: Some(Waiver::Other(evidence(3))),
                ..f
            },
            RequirementRef::Waiver,
        ),
        (
            TrackEvidence {
                as_of: date(2026, 12, 1).start_of_day().unwrap(),
                ..f
            },
            RequirementRef::PinnedRule,
        ),
    ] {
        let result = env.bind(input, &[opening()]).unwrap_err();
        eprintln!("{expected:?} => {result:?}");
        assert_eq!(
            result,
            InsufficientEvidence {
                requirement: expected
            }
        );
    }
    let mut m = env.main(3);
    let prior = m.state();
    let mut unqualified = search(5, &[(opening().span, Valid)]);
    unqualified.qualified_operator_record = None;
    assert_eq!(
        m.inspect(ev(5), &unqualified).unwrap(),
        [InsufficientEvidence {
            requirement: RequirementRef::QualifiedOperator
        }]
    );
    assert_eq!(m.state(), prior);
}

#[test]
fn truncation_keeps_open_obligations() {
    let env = Environment::new();
    let mut m = env.main(4);
    let areas = [(span(0, MILE), BAD), (span(2 * MILE, EXTENT), BAD)];
    m.inspect(ev(1), &search(1, &areas)).unwrap();
    let receipt = m.truncate(ev(1000)).unwrap();
    assert_eq!(receipt.end, WorldEnd::Truncated);
    let pending = receipt.state.open_responses;
    assert_eq!(pending.len(), 2);
    assert_ne!(pending[0].obligation, pending[1].obligation);
    assert!(pending.iter().all(|p| p.due.calendar == t(370 * DAY)));
    assert_eq!(m.due(ev(370 * DAY)), Err(MowRefusal::Terminal));
    eprintln!("terminal carries {pending:?}");
}

#[test]
fn passage_mass_is_conserved_even_across_a_seam() {
    let env = Environment::new();
    let circle = |a, b| {
        SpanRef::circular(
            link(),
            Mm::new(a),
            Mm::new(b),
            Mm::new(10_000),
            frr_net_schema::TrackSlot::Main(1),
        )
        .unwrap()
    };
    let mut m = env
        .bind(
            env.facts(4),
            &[OpeningSpan {
                span: circle(0, 10_000),
                ..opening()
            }],
        )
        .unwrap();
    let p = passage(1, 6000, circle(8500, 1000));
    m.passage(&p).unwrap();
    assert_eq!(
        m.intervals()
            .iter()
            .map(|s| s.gross_kg * i128::from(s.span.length().get()))
            .sum::<i128>(),
        15_000_000
    );
    let state = m.state();
    let mut repeated = p.clone();
    repeated.at = ev(2);
    assert_eq!(m.passage(&repeated), Err(MowRefusal::DuplicateIdentity));
    let mut broken = passage(2, 9, circle(0, 500));
    broken.crossing_mass_kg = 10;
    assert_eq!(m.passage(&broken), Err(MowRefusal::InvalidQuantity));
    assert_eq!(m.passage(&p), Err(MowRefusal::NonForward));
    assert_eq!(m.state(), state);
    eprintln!("6,000 kg across 2,500 mm, checked replay, inconsistent axle mass and ordering");
}

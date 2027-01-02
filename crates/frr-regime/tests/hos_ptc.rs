//! BD-0088. Frozen government text, synthetic operating facts and cut.
//! No test grants an approval to any actual railway.
#[path = "support/hos_ptc.rs"]
mod support;

use frr_claim::{TimeBound, ValidWindow};
use frr_core::{Digest, quantity::Mm, time::CivilDate};
use frr_net_schema::{
    AnchorId, Enforcement, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    PtcEvidence, SpanRef, TrackSlot, Tri,
};
use frr_regime::{
    us::{
        UsRule::*,
        ptc::{Approval, Findings, Service, Train, Verdict},
        spec::{Authority, Fixture, Scenario},
        *,
    },
    *,
};
use std::{collections::BTreeSet, path::Path};

fn book() -> UsBook {
    UsBook::load().unwrap()
}

fn specimens(book: &UsBook) -> Vec<Fixture> {
    let (cases, digest) = support::specs(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"),
        book,
    )
    .unwrap();
    eprintln!(
        "{} fixture inputs and one expected answer each, BLAKE3 {digest}",
        cases.len()
    );
    cases
}

#[test]
fn us_hos_rows_fact() {
    let b = book();
    let (_, cut) = support::cut(&b, &[]);
    let reg = b.archive(cut, true).open().unwrap();
    let blobs = UsBook::blobs();
    let mut digests = BTreeSet::new();
    let expected = [
        "US-A1", "US-A2", "US-A3", "US-A4", "US-B", "US-C1", "US-C2", "US-C3", "US-C4", "US-D",
        "US-E",
    ];
    assert_eq!(HOS.map(UsRule::code), expected);
    for row in HOS {
        let law = reg.rows().law(row.id()).unwrap();
        assert_eq!(law.instrument, LegalInstrumentKind::Statute);
        assert_eq!(law.jurisdiction, Jurisdiction::Us);
        let view = reg.show(row.id(), |h| blobs.get(&h).cloned()).unwrap();
        let p = view.us_rule.unwrap();
        assert_eq!(p.source, "SRC-US-091");
        assert_eq!(p.label, Standing::Fact);
        assert_eq!(p.read_on, Some(CivilDate::new(2026, 11, 27).unwrap()));
        assert_eq!(p.retrieved, CivilDate::new(2027, 1, 1).unwrap());
        assert_ne!(p.text, p.response);
        assert_eq!(p.clause, row.code());
        let source = b.clauses().source(&row.citation()).unwrap();
        assert!(digests.insert(source.entry.text_digest));
        assert_eq!(p.snapshot, source.entry.snapshot);
        let held = &blobs[&source.blob][source.start as usize..source.end as usize];
        assert_eq!(Digest::hash(held), source.entry.text_digest);
        eprintln!(
            "{} {:?} reading {:?}, held {}..{} in {:?}",
            row.code(),
            row.id(),
            p.read_on,
            source.start,
            source.end,
            p.snapshot
        );
    }
    assert_eq!(digests.len(), 11);
}

#[test]
fn fra_interpretation_separate() {
    let b = book();
    let law = b.rows().law(Interpretation.id()).unwrap();
    assert_eq!(law.instrument, LegalInstrumentKind::Interpretation);
    assert_eq!(law.citation, "77 FR 12408");
    assert_eq!(Interpretation.start(), CivilDate::new(2012, 5, 29).unwrap());
    assert!(!b.operating(
        Interpretation,
        Interpretation.start().checked_add_days(-1).unwrap()
    ));
    assert!(b.operating(Interpretation, Interpretation.start()));
    for rule in [A3, A4, B, C1, C4] {
        assert_ne!(rule.id(), law.id);
        assert!(rule.rows().contains(&law.id));
        assert_ne!(b.rows().law(rule.id()).unwrap().sources, law.sources);
    }
    let reporting = b.rows().law(ExcessReport.id()).unwrap();
    assert_eq!(reporting.citation, "49 CFR 228.19");
    assert!(C3.rows().contains(&reporting.id));
    eprintln!(
        "independent interpretation, reporting rule and statute loaded at {} distinct keys",
        b.rows().laws().count()
    );
}

#[test]
fn id52_default_reading() {
    let b = book();
    let reading = limbo_readings();
    assert_eq!(reading.default, "77 FR 12408 §V.D.1");
    assert_eq!(reading.sensitivity, "49 USC 21103(c)(1) literal");
    let src = b.clauses().source(&Interpretation.citation()).unwrap();
    let text = UsBook::blobs();
    let normalized = std::str::from_utf8(&text[&src.blob])
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(normalized.contains("more than 12 hours after the beginning of the duty tour, minus any time spent in statutory interim periods of release"));
    eprintln!(
        "US-C1 default {}, sensitivity {}",
        reading.default, reading.sensitivity
    );
}

#[test]
fn hosclause_rows_resolve() {
    let b = book();
    for rule in HOS {
        assert!(b.operating(rule, capture_day()));
        for key in rule.rows() {
            assert!(b.rows().law(key).is_some());
            assert!(
                b.clauses()
                    .source(&UsRule::from_id(key).unwrap().citation())
                    .is_some()
            );
        }
    }
    for case in specimens(&b) {
        assert!(case.cites().iter().all(|&id| b.rows().law(id).is_some()));
    }
}

#[test]
fn ca_mx_non_fact_refused() {
    for country in [Jurisdiction::Ca, Jurisdiction::Mx] {
        for standing in [Standing::Hypothesis, Standing::Open] {
            let err = support::foreign(&book(), country, standing).unwrap_err();
            eprintln!("{country:?} {standing:?} {err}");
            assert_eq!(
                err,
                RowLoadError::ForeignHosWithoutFact {
                    row: RowId::Law(A2.id()),
                    jurisdiction: country
                }
            );
        }
    }
}

#[test]
fn label_not_operation() {
    let b = book();
    let mut law = b.rows().law(A2.id()).unwrap().clone();
    let at = capture_day();
    assert!(in_effect(&law, Standing::Open, at));
    law.status = LawStatus::Expired { date: at };
    assert!(!in_effect(&law, Standing::Fact, at));
    assert!(in_effect(
        &law,
        Standing::Fact,
        at.checked_add_days(-1).unwrap()
    ));
    eprintln!("US-A2 expiration defeats FACT at the exact day boundary");
}

#[test]
fn fixture_specs_well_formed() {
    let b = book();
    let cases = specimens(&b);
    let names = cases.iter().map(Fixture::name).collect::<BTreeSet<_>>();
    let expected = [
        "hos-12h-continuation",
        "hos-monthly-276",
        "hos-limbo-id52",
        "hos-limbo-literal-defect",
        "hos-c4-additional-rest",
        "hos-emergency-sourced",
        "ptc-c2-thresholds",
        "ptc-d2-exception",
        "ptc-d2-no-approval",
        "ptc-absent-evidence",
        "ptc-scope-mismatch",
        "ptc-s21-continuation",
    ];
    assert_eq!(names, BTreeSet::from(expected));
    for mut case in cases {
        case.validate(&b).unwrap();
        match &mut case {
            Fixture::Hours { cites, .. } | Fixture::Signal { cites, .. } => cites.push(cites[0]),
        }
        assert_eq!(case.validate(&b), Err(spec::Invalid::Citation));
    }
    let text = include_str!("../fixtures/hos_us/hos-12h-continuation.toml");
    let missing = text.split_once("expected").unwrap().0;
    assert!(toml::from_str::<Fixture>(missing).is_err());
    assert!(toml::from_str::<Fixture>(&format!("{text}\nexpected = {{}}")).is_err());
}

#[test]
fn a_version_key_cannot_launder_changed_text_or_status() {
    let b = book();
    let (_, key) = support::cut(&b, &[]);
    let mut a = b.archive(key, true);
    let blobs = UsBook::blobs();
    a.laws.iter_mut().find(|l| l.id == A2.id()).unwrap().status = LawStatus::Expired {
        date: capture_day(),
    };
    let cab = a.open().unwrap();
    assert!(
        cab.show(A2.id(), |h| blobs.get(&h).cloned())
            .unwrap()
            .us_rule
            .is_none()
    );
    assert!(matches!(
        cab.show(A2.id(), |_| Some(vec![1])),
        Err(RegisterReadError::UnreadableSnapshot)
    ));
    eprintln!("altered status has no seed stamp, altered bytes refused");
}

fn span(seed: u64) -> SpanRef {
    let birth = LinkBirthKey::generated(
        Block.citation().snapshot,
        AnchorId::new(1),
        AnchorId::new(2),
        seed,
        Mm::ZERO,
        Mm::new(1000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(Digest::hash(&seed.to_be_bytes())),
    };
    SpanRef::linear(link, Mm::new(100), Mm::new(900), TrackSlot::Main(1)).unwrap()
}

fn scope(row: UsRule, kind: Authority) -> ScopedRule {
    let end = capture_day().checked_add_days(1).unwrap();
    let window = ValidWindow::new(
        TimeBound::Exact(row.start().start_of_day().unwrap()),
        TimeBound::Exact(end.start_of_day().unwrap()),
    )
    .unwrap();
    ScopedRule {
        rule: row.citation(),
        authority: Some(InstrumentRef::new(Digest::hash(row.code().as_bytes()))),
        window,
        span: span(if kind == Authority::OtherTerritory {
            2
        } else {
            1
        }),
        operation: OperationScope {
            movement_kinds: if kind == Authority::OtherService {
                vec!["yard".into()]
            } else {
                vec!["freight".into(), "passenger".into()]
            },
            max_speed_kmh: Some(130),
            conditions: vec![],
        },
        conditions: vec![ConditionRef(Digest::hash(b"synthetic operating condition"))],
    }
}

fn truth(value: Option<bool>) -> Tri {
    match value {
        Some(true) => Tri::Yes,
        Some(false) => Tri::No,
        None => Tri::Unknown,
    }
}
fn approval(kind: Authority, rule: &ScopedRule) -> Approval<'_> {
    match kind {
        Authority::Absent => Approval::Absent,
        Authority::Unknown => Approval::Unknown,
        _ => Approval::Submitted(rule),
    }
}

fn cases(name: &str) -> Vec<Scenario> {
    specimens(&book())
        .into_iter()
        .find_map(|s| match s {
            Fixture::Signal {
                name: key,
                services,
                ..
            } if name == key => Some(services),
            _ => None,
        })
        .unwrap()
}

#[derive(Clone, Copy)]
enum Change {
    None,
    OmitAuthority,
    OtherRule,
    WrongPin,
    TooFast,
    MissingAnchor,
    NoProof,
}

fn evaluate(case: Scenario, at: CivilDate, change: Change) -> Findings {
    let b = book();
    let mut speed = scope(Block, case.at_speed);
    let mut cont = scope(Control, case.continuation);
    let mut extra = vec![Digest::hash(b"synthetic operating condition")];
    if !matches!(change, Change::OmitAuthority) {
        extra.extend([speed.authority.unwrap().0, cont.authority.unwrap().0]);
    }
    let (mut ev, cut) = support::cut(&b, &extra);
    match change {
        Change::OtherRule => cont.rule = Block.citation(),
        Change::NoProof => cont.authority = None,
        Change::TooFast => {
            speed.operation.max_speed_kmh = Some(80);
            cont.operation.max_speed_kmh = Some(128);
        }
        Change::MissingAnchor => ev = frr_claim::FixtureEvidence::new(),
        _ => {}
    }
    let mut service = Service {
        at,
        span: span(1),
        cut,
        train: case.train,
        authorized_mph: Some(case.mph),
        qualifying_block: truth(case.block),
        enforcement: Enforcement {
            ptc: PtcEvidence {
                installed: truth(case.installed),
                operational: truth(case.operational),
                approved_for: None,
            },
            cab_ats_atc: truth(case.cab_ats_atc),
        },
        subpart_i: truth(case.subpart_i),
        subject_speed: approval(case.at_speed, &speed),
        continuation: approval(case.continuation, &cont),
        observed_tracksignaled: case.observed_tracksignaled,
    };
    if let Approval::Submitted(rule) = service.subject_speed {
        let pin = b.clauses().assess(rule, service.operation().unwrap(), &ev);
        if !matches!(change, Change::WrongPin) {
            service.enforcement.ptc.approved_for = Some(pin.receipt_ref());
        }
    }
    let result = b.signals(&service, &ev);
    eprintln!(
        "{:?} {} mph block {:?}, control {:?}",
        service.train, case.mph, result.c2.verdict, result.d2.verdict
    );
    result
}

#[test]
fn ptc_c2_rows() {
    let when = CivilDate::new(2012, 1, 17).unwrap();
    assert_eq!(Block.start(), when);
    let samples = cases("ptc-c2-thresholds");
    for (i, (train, speed)) in [(Train::Freight, 50), (Train::Passenger, 60)]
        .into_iter()
        .enumerate()
    {
        let mut s = samples[i];
        assert_eq!((s.train, s.mph), (train, speed));
        assert_eq!(
            evaluate(s, when.checked_add_days(-1).unwrap(), Change::None)
                .c2
                .verdict,
            Verdict::OutsideWindow
        );
        assert_eq!(evaluate(s, when, Change::None).c2.verdict, Verdict::Flagged);
        s.mph -= 1;
        assert_eq!(
            evaluate(s, when, Change::None).c2.verdict,
            Verdict::BelowThreshold
        );
        assert_eq!(
            evaluate(samples[i + 2], when, Change::None).c2.verdict,
            Verdict::Satisfied
        );
    }
    assert_eq!(
        evaluate(samples[2], when, Change::WrongPin).c2.verdict,
        Verdict::Unresolved
    );
    assert_eq!(
        evaluate(samples[2], when, Change::TooFast).c2.verdict,
        Verdict::Flagged,
        "50 mph exceeds 80 km/h"
    );
    let mut unknown = samples[0];
    unknown.train = Train::Unknown;
    assert_eq!(
        evaluate(unknown, when, Change::None).c2.verdict,
        Verdict::Unresolved
    );
}

#[test]
fn ptc_d2_exception_row() {
    let when = CivilDate::new(2015, 12, 31).unwrap();
    assert_eq!(Control.start(), when);
    let mut s = cases("ptc-d2-exception")[0];
    assert_eq!(s.mph, 80);
    assert_eq!(
        evaluate(s, when.checked_add_days(-1).unwrap(), Change::None)
            .d2
            .verdict,
        Verdict::OutsideWindow
    );
    let result = evaluate(s, when, Change::None);
    assert_eq!(result.d2.verdict, Verdict::Satisfied);
    let receipt = result.d2.approval.unwrap();
    assert_eq!(
        receipt.authority,
        scope(Control, Authority::InScope).authority
    );
    assert!(receipt.authority.is_some());
    assert!(matches!(receipt.verdict, Applicability::Applies { .. }));
    s.mph = 79;
    assert_eq!(
        evaluate(s, when, Change::None).d2.verdict,
        Verdict::BelowThreshold
    );
}

#[test]
fn ptc_observed_field_not_verdict() {
    let mut s = cases("ptc-absent-evidence")[1];
    assert_eq!(s.observed_tracksignaled, Some(true));
    for field in [Some(true), Some(false), None] {
        s.observed_tracksignaled = field;
        let answer = evaluate(s, capture_day(), Change::None);
        assert_eq!(answer.observed_tracksignaled, field);
        assert_eq!(
            (answer.c2.verdict, answer.d2.verdict),
            (Verdict::Unresolved, Verdict::Unresolved)
        );
    }
}

#[test]
fn approval_is_not_reusable_for_another_service_or_rule() {
    let s = cases("ptc-d2-exception")[0];
    for change in [
        Change::NoProof,
        Change::OtherRule,
        Change::OmitAuthority,
        Change::MissingAnchor,
    ] {
        assert_eq!(
            evaluate(s, capture_day(), change).d2.verdict,
            Verdict::Unresolved
        );
    }
    let too_fast = evaluate(s, capture_day(), Change::TooFast);
    assert_eq!(
        too_fast.d2.verdict,
        Verdict::Flagged,
        "80 mph exceeds 128 km/h"
    );
    for s in cases("ptc-scope-mismatch") {
        let finding = evaluate(s, capture_day(), Change::None);
        assert_eq!(
            finding.d2.approval.unwrap().verdict,
            Applicability::OutsideScope
        );
        assert_eq!(finding.d2.verdict, Verdict::Flagged);
    }
    let mut direct = cases("ptc-d2-no-approval")[0];
    direct.installed = Some(true);
    direct.operational = Some(true);
    direct.subpart_i = Some(true);
    direct.block = Some(false);
    let answer = evaluate(direct, capture_day(), Change::None);
    assert_eq!(
        (answer.c2.verdict, answer.d2.verdict),
        (Verdict::Flagged, Verdict::Satisfied)
    );
    direct.operational = Some(false);
    assert_eq!(
        evaluate(direct, capture_day(), Change::None).d2.verdict,
        Verdict::Flagged
    );
}

#[test]
fn all_signal_fixture_answers_match() {
    let mut seen = 0;
    for case in specimens(&book()) {
        if let Fixture::Signal {
            name,
            services,
            expected,
            ..
        } = case
        {
            for (i, s) in services.into_iter().enumerate() {
                let findings = evaluate(s, capture_day(), Change::None);
                assert_eq!(
                    (findings.c2.verdict, findings.d2.verdict),
                    (expected.c2[i], expected.d2[i]),
                    "{name} {i}"
                );
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 12);
}

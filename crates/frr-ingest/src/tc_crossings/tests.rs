//! The three numeric triples are independent transcriptions from the
//! English release. All identifiers, names, addresses and private tokens
//! here are invented. Full-source evidence comes only from the offline run.
use super::*;
use crate::{CommittedSnapshots, ParserRegistry, query::Session};
use frr_core::{
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    time::{CivilDate, UtcMillis},
};
use frr_src::{
    DecisionRef, DenyList, RegistrationContext, Registry, Role,
    cut::{Audience, AvailabilityEvidence},
    taint::{AgentSession, Capability, Principal, Readable},
};

const ROOT: &str = "d5920179b41b2d8e80af7b9499bfda03ea01e506b80be095051f9b49b3ea65f9";
const IDS: &str = "d06a240f822970be3b578db8475661e1d2fb9b8a2697e200b0361f4905aee30c";
use super::controls::{HIDDEN, sample};

fn bodies(s: &str) -> [Vec<u8>; 5] {
    [
        s.as_bytes().to_vec(),
        b"test package".to_vec(),
        b"test preamble".to_vec(),
        b"test dictionary".to_vec(),
        b"test terms".to_vec(),
    ]
}
fn capture(s: &str) -> Capture {
    Capture::from_verified(
        bodies(s),
        source::FIRST,
        source::FIRST,
        IDS.parse().unwrap(),
        ROOT.parse().unwrap(),
    )
}
fn policy() -> RegistrationContext {
    RegistrationContext {
        deny: DenyList::default(),
        lic9_operating_tag: false,
        od06_exposure: false,
        decision: DecisionRef {
            by: "unit control".into(),
            on: CivilDate::new(2026, 12, 31).unwrap(),
        },
    }
}
fn read(c: Capture, reg: &mut Registry) -> Result<Crossings, ParseRefusal> {
    admit(
        c,
        reg,
        Intake {
            policy: &policy(),
            plan: &role_plan(),
            committed: UtcMillis::new(source::FIRST.get() + 1000),
        },
    )
}
fn principal() -> Principal {
    let input = Readable::Source(source::id());
    Principal::AgentSession(AgentSession {
        capabilities: vec![Capability {
            name: "test".into(),
            opens: vec![input.clone()],
        }],
        used: vec![input],
    })
}
fn session(capabilities: &Principal) -> Session<'_> {
    let grant = ContentHash::hash(b"test TC reader");
    Session {
        actor: PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: grant,
        },
        capabilities,
        grant,
    }
}

fn refused<T>(result: Result<T, ParseRefusal>, expected: &str) {
    let Err(e) = result else {
        panic!("control unexpectedly accepted")
    };
    assert_eq!(e.code.raw(), 275);
    assert_eq!(e.row, None);
    assert_eq!(e.detail, expected);
    assert!(!format!("{e:?}").contains(HIDDEN));
    eprintln!(
        "expected RC-275 {expected}, observed RC-{} {}",
        e.code.raw(),
        e.detail
    );
}

#[test]
fn tc_documented_table() {
    let input = sample();
    let p = decode(input.as_bytes()).unwrap();
    assert_eq!(p.table.digest.0.to_string(), ROOT, "independent point root");
    assert_eq!(p.counts.physical_lines, 4);
    assert_eq!(p.counts.logical_records, 3);
    assert_eq!(p.counts.shared_address, 2);
    assert_eq!(p.counts.valid_counts, 2);
    assert_eq!(p.counts.explicit_zero, 1);
    assert_eq!(p.counts.unknown, 1);
    let rows = &p.table.rows;
    assert_eq!(rows[0].tc_number, "101");
    for (row, raw, expected) in [
        (
            &rows[0],
            "F",
            Value::Reported(CrossingJurisdiction::Federal),
        ),
        (
            &rows[1],
            "P",
            Value::Reported(CrossingJurisdiction::Provincial),
        ),
        (&rows[2], "-", Value::Unknown),
    ] {
        assert_eq!(row.jurisdiction.raw, raw);
        assert_eq!(
            row.jurisdiction.value, expected,
            "C11 for {}",
            row.tc_number
        );
    }
    assert_eq!(rows[0].subdivision.raw, "Example, A");
    assert_eq!(
        rows[0].trains_daily.value,
        Value::Reported(DailyMovements(Rational::ZERO))
    );
    assert_eq!(rows[1].trains_daily.value, Value::Unknown);
    assert_eq!(rows[1].trains_daily.raw, "-");
    assert_eq!(rows[2].subdivision.raw, "Example \"B\"");
    assert_eq!(
        rows[2].mile.value,
        Value::Reported(SubdivisionMiles(Rational::new(1001, 1000).unwrap()))
    );
    assert_eq!(
        rows[2].trains_daily.value,
        Value::Reported(DailyMovements(Rational::new(793, 50).unwrap()))
    );
    assert_eq!(
        rows[2].train_max_mph.value,
        Value::Reported(EstimatedMaxMph(50))
    );
    assert_eq!(rows[2].tracks.value, Value::Reported(Tracks(1)));
    let blank = decode(input.replace(",15.86,", ",,").as_bytes()).unwrap();
    assert_eq!(blank.counts.blank, 1);
    assert_eq!(blank.counts.explicit_zero, 1);
    assert_eq!(blank.table.rows[2].trains_daily.value, Value::Blank);
    assert_ne!(blank.table.digest, p.table.digest);
    for mutation in [
        input.replace("Trains Daily,", ""),
        input.replace("Mile,Subdivision", "Subdivision,Mile"),
        input.replace("Train Max Speed (mph)", "Train Speed (km/h)"),
    ] {
        refused(decode(mutation.as_bytes()), "crossing schema");
    }
    refused(
        decode(input.replace(",Public,F,", ",Public,Q,").as_bytes()),
        "invalid crossing field",
    );
    refused(
        decode(input.replace(",102,", ",101,").as_bytes()),
        "duplicate crossing identifier",
    );
    eprintln!(
        "tc_documented_table expected 3 points and 1 zero, observed {:?}",
        p.counts
    );
}

impl BlobStore for Capture {
    fn read(&self, r: &BlobRef) -> Option<Vec<u8>> {
        self.inputs
            .iter()
            .find(|b| BlobRef::for_bytes(b) == *r)
            .cloned()
    }
}

#[test]
fn tc_available_by() {
    let data = sample();
    let c = capture(&data);
    let mut store = CommittedSnapshots::default();
    let id = store.commit(c.snapshot.clone(), &c).unwrap();
    let mut parsers = ParserRegistry::default();
    let mut parser = c.parser();
    let first = parser.registration();
    parsers.register(first.clone(), parser.clone()).unwrap();
    let before = parsers.interpret(&store, id, &first).unwrap();
    parser.version = ParserVersion(ContentHash::hash(b"test parser upgrade"));
    let next = parser.registration();
    parsers.register(next.clone(), parser).unwrap();
    let after = parsers.interpret(&store, id, &next).unwrap();
    assert_eq!(before.snapshot, after.snapshot);
    assert_eq!(before.canonical, after.canonical);
    assert_ne!(before.id(), after.id());
    assert_eq!(parsers.interpretations().len(), 2);
    let m = c.snapshot.manifest();
    assert_eq!(m.data_period.from, CivilDate::new(2022, 12, 5).unwrap());
    assert_eq!(m.published, None);
    let mut archive = read(c, &mut Registry::default()).unwrap();
    assert_eq!(archive.witness().snapshot, id);
    assert_eq!(archive.witness().audience, Audience::Public);
    assert_eq!(
        archive.witness().evidence,
        AvailabilityEvidence::OwnRetrieval {
            retrieved_at: source::FIRST
        }
    );
    let who = principal();
    for instant in [
        1_681_000_000_000,
        1_733_702_400_000,
        1_777_500_000_000,
        source::FIRST.get() - 1,
    ] {
        let Err(e) = archive.as_of(session(&who), UtcMillis::new(instant)) else {
            panic!("early admission")
        };
        assert_eq!(e.code().unwrap().raw(), 250, "unrelated cut failure");
    }
    let answer = archive.as_of(session(&who), source::FIRST).unwrap().answer;
    assert!(answer.cut.roles().is_some());
    assert_eq!(answer.table.digest, before.canonical);
    assert!(answer.record.first_known_at() > source::FIRST);
    assert_eq!(
        answer.record.first_known_at(),
        UtcMillis::new(source::FIRST.get() + 1000),
        "the store commit stamps the record independently of public retrieval"
    );
    assert_eq!(answer.record.committed_at(), answer.cut.as_of().anchor());
    assert_eq!(answer.cut.as_of().cutoff(), source::FIRST);
    assert!(answer.cut.reconstructed_first_known());
    assert_eq!(archive.access_log().records().len(), 1);
    refused(
        Capture::bind(
            bodies(&data),
            UtcMillis::new(source::FIRST.get() - 1),
            source::FIRST,
        ),
        "crossing retrieval chronology",
    );
    refused(
        Capture::bind(bodies(&data), source::FIRST, source::FIRST),
        "unrecognized crossing release or supporting document",
    );
    eprintln!(
        "tc_available_by observed RC-250 through retrieval minus 1 ms and an eligible witnessed cut at retrieval, two interpretations"
    );
}

#[test]
fn tc_restricted_field() {
    let input = sample();
    let changed = input
        .replace(HIDDEN, "\"INVALID,SECRET\"")
        .replace("OTHER-HIDDEN-123", "CHANGED-HIDDEN");
    let mut lines: Vec<_> = changed.lines().collect();
    lines[1..].reverse();
    let shuffled = lines.join("\n");
    let mut a = read(capture(&input), &mut Registry::default()).unwrap();
    let mut b = read(capture(&shuffled), &mut Registry::default()).unwrap();
    assert_ne!(a.witness().snapshot, b.witness().snapshot);
    assert_ne!(a.admission(), b.admission());
    assert_eq!(a.accounting(), b.accounting());
    assert_eq!(a.interpretation().canonical, b.interpretation().canonical);
    let who = principal();
    let output = |c: &mut Crossings| {
        let result = c.as_of(session(&who), source::FIRST).unwrap();
        let encoded = serde_json::to_string(&result.answer.table.rows).unwrap();
        let cut = result.answer.cut;
        let traces = format!(
            "{encoded} {cut:?} {:?} {:?}",
            c.accounting(),
            c.access_log()
        );
        for marker in [
            HIDDEN,
            "SECRET",
            "Rank",
            "HIDDEN",
            "Location",
            "source_row",
            "Latitude",
        ] {
            assert!(!traces.contains(marker), "unapproved field escaped");
        }
        encoded
    };
    assert_eq!(output(&mut a), output(&mut b));
    refused(
        decode(changed.replace(",15.86,", ",INVALID,").as_bytes()),
        "invalid crossing field",
    );
    refused(
        decode(input.replace(HIDDEN, "BAD\"QUOTE").as_bytes()),
        "crossing record structure",
    );
    eprintln!(
        "tc_restricted_field expected identical permitted output, order and digest, observed equality and no disallowed tokens"
    );
}

#[test]
fn tc_atomic_admission() {
    let input = sample();
    let mut reg = Registry::default();
    let mut invalid = role_plan();
    invalid.assignments[0].role = Role::Validate;
    refused(
        admit(
            capture(&input),
            &mut reg,
            Intake {
                policy: &policy(),
                plan: &invalid,
                committed: source::FIRST,
            },
        ),
        "crossing calibration scope",
    );
    invalid = role_plan();
    invalid.assignments[0].slice.years.push(2023);
    refused(
        admit(
            capture(&input),
            &mut reg,
            Intake {
                policy: &policy(),
                plan: &invalid,
                committed: source::FIRST,
            },
        ),
        "crossing calibration scope",
    );
    let mut blocked = policy();
    blocked.od06_exposure = true;
    refused(
        admit(
            capture(&input),
            &mut reg,
            Intake {
                policy: &blocked,
                plan: &role_plan(),
                committed: source::FIRST,
            },
        ),
        "crossing source registration",
    );
    let mut denied = policy();
    denied.deny.rules.push(frr_src::DenyRule {
        class: frr_src::DenyClass::PortalScrape,
        endpoint_prefixes: vec![
            "https://opencanada.blob.core.windows.net/opengovprod/resources/a53fda5b-".into(),
        ],
        was: vec![],
        bases: vec![frr_src::RefusalBasis::Proprietary {
            holder: "test policy only".into(),
            terms: None,
        }],
        unresolved_legal: false,
        owner_default: None,
        legal_review: None,
    });
    let Err(e) = admit(
        capture(&input),
        &mut reg,
        Intake {
            policy: &denied,
            plan: &role_plan(),
            committed: source::FIRST,
        },
    ) else {
        panic!("terminal URL exclusion ignored")
    };
    assert_eq!(e.code.raw(), 210);
    assert_eq!(e.row, None);
    assert_eq!(reg, Registry::default());
    let mut changed = capture(&input);
    changed.terms = Snapshot::seal({
        let mut m = changed.terms.manifest().clone();
        m.published = Some(m.data_period.to);
        m
    });
    refused(read(changed, &mut reg), "crossing terms binding");
    for (text, cause) in [
        (input.replace(",50,", ",65536,"), "invalid crossing field"),
        (input.replace(",15.86,", ",-1,"), "invalid crossing field"),
        (
            input.replace(",102,", ",103,"),
            "duplicate crossing identifier",
        ),
        (input.replace("TC Number", "Other"), "crossing schema"),
        (
            input.replace(",15.86,", ",50,"),
            "interpretation does not match pinned excerpt",
        ),
    ] {
        refused(read(capture(&text), &mut reg), cause);
        assert_eq!(reg, Registry::default(), "failed candidate published");
    }
    let mut first = read(capture(&input), &mut reg).unwrap();
    let prior = reg.clone();
    let mut second = read(capture(&input), &mut reg).unwrap();
    assert_eq!(reg, prior);
    assert_eq!(first.admission(), second.admission());
    let registered = reg.latest(&source::id()).unwrap();
    assert_eq!(registered.status, frr_src::SourceStatus::Active);
    assert_eq!(registered.roles(&reg.roles)[0].3, Role::Calibrate);
    assert!(
        registered
            .contract
            .granularity
            .iter()
            .all(|g| g.support == "TC crossing point within one release")
    );
    let who = principal();
    let a = first.as_of(session(&who), source::FIRST).unwrap();
    let b = second.as_of(session(&who), source::FIRST).unwrap();
    assert_eq!(a.answer.id, b.answer.id);
    assert_eq!(a.answer.table.digest, b.answer.table.digest);
    assert!(a.answer.table.rows[0].shared_address);
    assert_eq!(a.answer.table.rows.len(), 3);
    eprintln!(
        "tc_atomic_admission expected no partial registration and one repeatable point cut, observed one registry version and equal cut IDs"
    );
}

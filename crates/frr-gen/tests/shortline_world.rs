//! BD-0082.1. The synthetic local must be usable through a real scorer grant.
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    money::Currency,
    refusal::{self, RcFamily, RetryClass},
    service::AssignmentPurpose,
};
use frr_gen::{
    LinkKind,
    generated::{
        GeneratedTables, GenerationReport, ShortlineCards, generate_world,
        shortline::ShortlineSetup,
    },
    world::{Evaluator, OperatingSetup, Role, WorldError},
};
use frr_yard::{BlockToTrackPlanRef, FixtureYard, YardId};
use std::collections::BTreeSet;

const CARD: &str = include_str!("../cards/shortline-v1.toml");
const YARD: &str = include_str!("../../../fixtures/yard/fx-flat-1.toml");

fn checked(source: &str, yard: &str) -> Result<ShortlineCards, WorldError> {
    ShortlineCards::checked(
        source,
        include_str!("../cards/davis-sl1-v1.toml"),
        include_str!("../cards/tedb-sl1-v1.toml"),
        include_str!("../cards/profile-sl1-v1.toml"),
        yard,
    )
}

fn visit(
    inspect: impl FnOnce(&GeneratedTables, &ShortlineSetup, &OperatingSetup, &GenerationReport),
) {
    let mut store = Evaluator::default();
    let built = generate_world(&mut store, "gen:shortline/v1", 42).unwrap();
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"Shortline enclosed scorer"),
        },
        Role::Scorer,
    );
    let answer = store.open(&scorer, &built.sealed).unwrap();
    let tables = answer.generated.unwrap();
    let setup = tables.shortline_setup(answer.operating).unwrap();
    assert_eq!(built.report.table_digests.len(), 19);
    assert_eq!(
        answer.operating.resources,
        built.report.table_digests["resources"]
    );
    assert_eq!(setup.card, Digest::hash(CARD.as_bytes()));
    inspect(tables, setup, answer.operating, &built.report);
}

#[test]
fn yard_spec_digest_pinned() {
    let pin = Digest::hash(YARD.as_bytes());
    let other = YARD.replacen("600000", "600001", 1);
    let valid = FixtureYard::parse(
        &other,
        YardId::new(1),
        BlockToTrackPlanRef { id: 1, version: 1 },
    )
    .unwrap();
    assert_ne!(pin, valid.digest);
    let rewritten = CARD.replace(&pin.to_string(), &valid.digest.to_string());
    assert_ne!(rewritten, CARD);
    for (name, source, yard) in [
        ("substitution", CARD, other.as_str()),
        ("pin", rewritten.as_str(), YARD),
        ("repinned substitute", rewritten.as_str(), other.as_str()),
    ] {
        let Err(error) = checked(source, yard) else {
            panic!("accepted {name}")
        };
        assert_eq!(error, WorldError::CardBindingMismatch { card: "fx-flat-1" });
        let row = error.refusal_code().and_then(refusal::row).unwrap();
        assert_eq!(row.code.raw(), 540);
        assert_eq!(row.exit.unwrap().0, 8);
        assert_eq!(row.retry, RetryClass::Never);
        assert_eq!(row.family, RcFamily::Integrity);
    }
    visit(|t, setup, operating, report| {
        assert_eq!(report.yard_digest, pin);
        assert_eq!(t.yard, pin);
        assert_eq!(setup.yard().digest, pin);
        assert_eq!(setup.yard().jobs_by_shift, [1; 3]);
        assert_eq!(setup.tracks.len(), 12);
        assert_eq!(
            setup
                .tracks
                .iter()
                .map(|t| t.key)
                .collect::<BTreeSet<_>>()
                .len(),
            12
        );
        let (yard, opening) = setup.open_yard().unwrap();
        assert_eq!(opening.cars.len(), 12);
        assert!(
            opening
                .schedule
                .iter()
                .any(|(at, _, _, event)| at.get() == 900_000
                    && matches!(event, frr_yard::YardEvent::InspectDone { .. }))
        );
        assert_eq!(setup.open_yard().unwrap(), (yard.clone(), opening));
        assert_eq!(
            yard.tracks
                .iter()
                .filter(|row| !row.cars.is_empty())
                .count(),
            1
        );
        for track in &setup.tracks {
            let row = yard
                .tracks
                .iter()
                .find(|r| r.track == track.value.track)
                .unwrap();
            assert_eq!(row.cars, track.value.cars);
            assert_eq!(row.used_mm, track.value.lengths_mm.iter().sum::<u64>());
            if !row.cars.is_empty() {
                assert_eq!(row.cars, setup.lead.consist[1..]);
                assert_eq!(row.used_mm, 216_000);
            }
            let spec = setup
                .yard()
                .spec
                .tracks()
                .find(|s| s.id == row.track)
                .unwrap();
            assert_eq!(
                (track.value.unit, track.value.clear_mm),
                (spec.unit, spec.clear_mm)
            );
        }
        let train = &t.schedules[0];
        assert_eq!(setup.lead.train, train.key);
        assert_eq!(setup.lead.consist, train.value.vehicles);
        assert!(
            t.resources
                .iter()
                .any(|r| r.key == setup.lead.resource && r.value.occupied_by == Some(train.key))
        );
        let foreign = OperatingSetup {
            resources: report.table_digests["yard"],
            consists_and_schedule: operating.consists_and_schedule,
            epoch: operating.epoch,
        };
        assert!(t.shortline_setup(&foreign).is_err());
        eprintln!(
            "Shortline card {} yard {pin}, twelve resources, one occupied lead, RC-540 on substitute. World {}",
            report.world_card_digest, report.world_commitment
        );
    });
}

#[test]
fn twelve_customers_one_interchange() {
    visit(|t, _, _, _| {
        let spine: u64 = t
            .network
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Main)
            .map(|l| l.length.get())
            .sum();
        assert_eq!(spine, 60 * 1_609_344);
        assert_eq!(t.network.customers.len(), 12);
        assert_eq!(t.orders.len(), 12);
        assert_eq!(
            t.sites
                .iter()
                .filter(|s| s.value.role == "interchange")
                .count(),
            1
        );
        assert_eq!(
            t.firms
                .iter()
                .filter(|f| f.value.kind == "scripted partner")
                .count(),
            1
        );
        assert_eq!(t.assets.len(), t.network.links.len());
        for site in &t.network.customers {
            let customer = t
                .sites
                .iter()
                .find(|s| s.value.anchor == site.to_bytes() && s.value.role == "customer")
                .unwrap();
            assert!(t.orders.iter().any(|o| o.value.destination == customer.key));
        }
        eprintln!(
            "60 spine miles, one scripted partner, twelve facility orders and {} maintainable links",
            t.assets.len()
        );
    });
}

#[test]
fn block_windows_present() {
    visit(|t, setup, _, _| {
        assert_eq!(setup.blocks.len(), 2);
        let mut all = BTreeSet::new();
        for b in &setup.blocks {
            assert_eq!(b.classify.block, b.assemble.block);
            assert_eq!(b.classify.purpose, AssignmentPurpose::Classify);
            assert_eq!(b.assemble.purpose, AssignmentPurpose::Assemble);
            assert!(
                b.classify.to() <= b.assemble.from()
                    && b.assemble.to() <= t.schedules[0].value.ready
            );
            assert!(b.cars.iter().all(|c| all.insert(*c)));
            assert_eq!(b.length_mm, 108_000);
            for a in [&b.classify, &b.assemble] {
                assert!((a.from()..a.to()).contains(&a.cutoff().unwrap()));
                assert!(setup.yard().spec.tracks().any(|s| s.id == a.track
                    && s.clear_mm >= b.length_mm
                    && s.access.contains(&(a.access, a.lead))));
            }
        }
        assert_eq!(all, t.orders.iter().map(|o| o.value.car).collect());
        eprintln!(
            "Both six-car blocks have feasible dated classification, assembly, lead and cutoff rows"
        );
    });
}

#[test]
fn zone_observes_dst() {
    visit(|_, setup, operating, _| {
        let cal = &setup.calendar;
        assert_eq!(cal.operating.zone_rules().as_str(), "America/Chicago");
        assert_eq!(cal.operating.rule_revision(), cal.rules.revision());
        assert_eq!(operating.epoch.calendar_rules(), cal.operating.digest());
        assert_ne!(operating.epoch.calendar_rules(), cal.rules.revision());
        let origin = cal
            .rules
            .local_at(operating.epoch.origin(), &cal.operating)
            .unwrap();
        assert_eq!(origin.time().millis_since_midnight(), 0);
        let rules = cal.rules.rules_for(&cal.operating).unwrap();
        for year in origin.date().year()..origin.date().year() + 3 {
            let mut days = Vec::new();
            for change in rules.transitions() {
                let date = cal
                    .rules
                    .local_at(change.at, &cal.operating)
                    .unwrap()
                    .date();
                if date.year() != year {
                    continue;
                }
                let (start, end) = cal.rules.operating_interval(date, &cal.operating).unwrap();
                assert_eq!(date.days_since_unix_epoch().rem_euclid(7), 3);
                assert!(match date.month() {
                    3 => (8..=14).contains(&date.day()),
                    11 => date.day() <= 7,
                    _ => false,
                });
                days.push((date.month(), end.checked_sub(start).unwrap()));
            }
            assert_eq!(days, [(3, 23 * 3_600_000), (11, 25 * 3_600_000)], "{year}");
            eprintln!("Year {year} with pinned elapsed operating days {days:?}");
        }
    });
}

#[test]
fn tariff_cites_demurrage_instrument() {
    let book = include_str!("../../../scenarios/shortline-1/instrument_book.toml");
    let rates: toml::Value = toml::from_str(book).unwrap();
    visit(|_, setup, _, _| {
        assert_eq!(setup.instrument_book, Digest::hash(book.as_bytes()));
        assert_eq!(
            rates["demurrage"]["id"].as_integer(),
            Some(i64::from(setup.demurrage.id.get()))
        );
        assert_eq!(
            rates["demurrage"]["version"].as_integer(),
            Some(i64::from(setup.demurrage.version))
        );
        assert!(
            checked(
                &CARD.replace("demurrage_rule = [1, 1]", "demurrage_rule = [1, 2]"),
                YARD
            )
            .is_err()
        );
        assert!(checked(&format!("{CARD}\nfree_hours = 72\n"), YARD).is_err());
        eprintln!(
            "Bound D7 demurrage {:?} in {} without a private clock law",
            setup.demurrage, setup.instrument_book
        );
    });
}

#[test]
fn fx_card_single_currency_no_series() {
    let cards = ShortlineCards::load().unwrap();
    assert!(cards.fx().series.is_empty());
    visit(|t, setup, _, report| {
        assert_eq!(setup.currency, Currency::Usd);
        assert_eq!(&t.fx, cards.fx());
        let first = setup
            .calendar
            .rules
            .local_at(setup.epoch.origin(), &setup.calendar.operating)
            .unwrap()
            .date();
        assert_eq!(
            cards.fx().validate(first, 1, &[]).unwrap(),
            report.fx_path_digest
        );
        assert!(cards.fx().validate(first, 0, &[]).is_err());
        assert_eq!(cards.digest(), setup.card);
        eprintln!(
            "Explicit empty USD-only FX path {} for world card {}",
            report.fx_path_digest, report.world_card_digest
        );
    });
}

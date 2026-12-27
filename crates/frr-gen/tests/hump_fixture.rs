//! BD-0082.4. Test the evaluator's materialized yard, not a stand-alone spec.
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    refusal::{self, RcFamily},
    time::Tick,
};
use frr_gen::{
    generated::{
        GeneratedWorld, generate_world,
        hump::{HumpCard, ID},
    },
    world::{Denied, Evaluator, Role, WorldError},
};
use frr_yard::{
    BlockToTrackPlanRef, EvidenceColour, FixtureYard, ServerRole, SortSpec, YardDataBasis, YardId,
    YardKind, YardObs,
};
use std::collections::BTreeSet;

const YARD: &str = include_str!("../../../fixtures/yard/fx-hump-1.toml");
const CARD: &str = include_str!("../cards/hump-fixture-v1.toml");
const DAY: i64 = 86_400_000;

fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Human,
        registry_head: Digest::hash(b"hump fixture scorer"),
    }
}

fn build(seed: u64, volume: u16) -> (Evaluator, GeneratedWorld) {
    let mut store = Evaluator::default();
    let world = HumpCard::load(Some(volume))
        .unwrap()
        .generate(&mut store, seed)
        .unwrap();
    (store, world)
}

#[test]
fn hump_spec_digest_pinned() {
    let pin = Digest::hash(YARD.as_bytes());
    let report = HumpCard::load(None).unwrap().report();
    assert_eq!(report.fx_hump_1_digest, pin);
    let substituted = YARD.replacen("3500000", "3499999", 1);
    let different = FixtureYard::parse(
        &substituted,
        YardId::new(2),
        BlockToTrackPlanRef { id: 2, version: 1 },
    )
    .unwrap();
    assert_ne!(
        different.digest, pin,
        "the substitute must itself be a valid different yard"
    );
    let removed = YARD
        .lines()
        .find(|l| l.contains("role = \"Bowl\""))
        .unwrap();
    let missing = YARD.replacen(removed, "", 1);
    assert_eq!(missing.matches("role = \"Bowl\"").count(), 31);
    let repinned = CARD.replace(pin.to_string().as_str(), &different.digest.to_string());
    assert_ne!(CARD, repinned);
    for (name, card, yard) in [
        ("valid substitution", CARD, substituted.as_str()),
        ("one bowl missing", CARD, missing.as_str()),
        ("wrong citation", repinned.as_str(), YARD),
        (
            "self-consistent replacement",
            repinned.as_str(),
            substituted.as_str(),
        ),
    ] {
        let Err(err) = HumpCard::checked(card, yard, None) else {
            panic!("accepted {name} in place of {pin}");
        };
        assert_eq!(err, WorldError::CardBindingMismatch { card: "fx-hump-1" });
        let row = err.refusal_code().and_then(refusal::row).unwrap();
        assert_eq!(row.code.raw(), 540);
        assert_eq!(row.family, RcFamily::Integrity);
        assert_eq!(row.exit.unwrap().0, 8);
        eprintln!("{name} refused against {pin} with RC-540, exit 8");
    }
}

#[test]
fn hump_parameters_match() {
    let mut store = Evaluator::default();
    let world = generate_world(&mut store, ID, 42).unwrap();
    let scorer = store.grant(principal(), Role::Scorer);
    let key = store.open(&scorer, &world.sealed).unwrap();
    let setup = key.generated.unwrap().hump_setup(key.operating).unwrap();
    let (state, _) = setup.load().unwrap();
    let spec = state.layout();
    assert_eq!(spec, &setup.fixture().spec);
    assert_eq!(setup.fixture().name, "fx-hump-1");
    assert_eq!(setup.fixture().digest, world.report.yard_digest);
    assert_eq!(world.report.card, ID);
    assert_eq!(world.report.hump.unwrap().basis, "Synthetic");
    assert_eq!(spec.kind, YardKind::Hump);
    assert_eq!(spec.basis, YardDataBasis::Synthetic);
    assert_eq!(spec.colour, EvidenceColour::Unrated);
    assert_eq!(
        (spec.receiving.len(), spec.bowl.len(), spec.departure.len()),
        (8, 32, 6)
    );
    let SortSpec::Hump {
        per_car,
        push_engines: 2,
        trim_leads: 2,
    } = &spec.sort
    else {
        panic!("missing push or trim capacity");
    };
    assert_eq!(per_car.sample(0).unwrap(), 12_000);
    assert_eq!(per_car.sample(1 << 31).unwrap(), 18_000);
    assert_eq!(per_car.values().last(), Some(&24_000));
    assert_eq!(spec.leads.len(), 3);
    let leads: Vec<_> = spec
        .leads
        .iter()
        .filter(|l| {
            spec.receiving
                .iter()
                .chain(&spec.bowl)
                .all(|t| l.serves.contains(&t.id))
        })
        .collect();
    assert_eq!(leads.len(), 1);
    assert_eq!(
        setup.shift_starts(),
        [Tick::ZERO, Tick::new(28_800_000), Tick::new(57_600_000)]
    );
    assert_eq!(setup.fixture().jobs_by_shift, [3; 3]);
    for (role, count, lo, hi) in [
        (ServerRole::InboundInspect, 3, 900_000, 1_800_000),
        (ServerRole::AirTest, 2, 600_000, 1_200_000),
        (ServerRole::Trim, 2, 240_000, 480_000),
    ] {
        let pool = spec.servers.iter().find(|p| p.role == role).unwrap();
        assert_eq!(pool.count_by_shift, [count; 3]);
        assert_eq!(pool.service.values().first(), Some(&lo));
        assert_eq!(pool.service.values().last(), Some(&hi));
    }
    eprintln!(
        "HUMP_WORLD seed=42 world={} yard={} card={} 8/32/6 tracks, one shared lead, three staffed shifts",
        world.report.world_commitment,
        world.report.yard_digest,
        world.report.hump.unwrap().card_digest
    );
}

#[test]
fn hump_volume_variants() {
    let (mut cards, mut worlds, mut schedules) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for (volume, expected) in [
        (600, 36),
        (650, 39),
        (700, 42),
        (750, 45),
        (800, 48),
        (850, 51),
        (900, 54),
        (950, 57),
    ] {
        let (store, world) = build(42, volume);
        let scorer = store.grant(principal(), Role::Scorer);
        let key = store.open(&scorer, &world.sealed).unwrap();
        let setup = key.generated.unwrap().hump_setup(key.operating).unwrap();
        let report = world.report.hump.unwrap();
        assert_eq!(report.load_per_mille, volume);
        assert!(cards.insert(report.card_digest));
        assert!(worlds.insert(world.report.world_commitment));
        assert!(schedules.insert(world.report.table_digests["yard_schedule"]));
        assert_eq!(setup.arrivals().len(), expected);
        assert_eq!(setup.departures().len(), expected);
        assert_eq!(usize::from(report.arrivals_per_day), expected);
        let n = i64::from(report.arrivals_per_day);
        assert_eq!(n * 80 * 18_000 * 1000, DAY * i64::from(volume));
        let mut vehicles = BTreeSet::new();
        let mut runs = BTreeSet::new();
        let mut tracks = BTreeSet::new();
        let mut book = |train: &frr_yard::Inbound| {
            assert_eq!(train.cars.len(), 80);
            assert!(vehicles.insert(train.consist.train));
            for &car in &train.cars {
                assert!(vehicles.insert(car));
            }
        };
        book(&setup.opening().inbound);
        assert!(runs.insert(setup.opening().inbound.run));
        let date = key.operating.epoch.origin().get().div_euclid(DAY);
        for ((a, d), i) in setup.arrivals().iter().zip(setup.departures()).zip(0..n) {
            book(&a.inbound);
            assert_eq!(a.lengths_mm, [18_000; 80]);
            assert_eq!(a.at.get(), (2 * i + 1) * DAY / (2 * n));
            assert_eq!(d.due.get(), (i + 1) * DAY / n - 1);
            assert!(a.at < d.due && d.due.get() < DAY);
            assert!(
                setup
                    .fixture()
                    .spec
                    .departure
                    .iter()
                    .any(|t| t.id == d.track)
            );
            tracks.insert(d.track);
            for run in [a.inbound.run, d.run] {
                assert_eq!(i64::from(run.date.get()), date);
                assert!(runs.insert(run));
            }
        }
        assert_eq!(tracks.len(), 6);
        eprintln!(
            "load={volume}/1000 trains/day={n} world={} card={}",
            world.report.world_commitment, report.card_digest
        );
    }
    assert_eq!(HumpCard::load(None).unwrap().report().load_per_mille, 800);
    for bad in [0, 599, 625, 951, 1000, u16::MAX] {
        assert!(
            HumpCard::load(Some(bad)).is_err(),
            "unregistered load {bad}"
        );
    }
}

#[test]
fn hump_operating_setup_rows() {
    let (mut store, world) = build(42, 800);
    let other = generate_world(&mut store, ID, 43).unwrap();
    let mini = generate_world(&mut store, "shortline-mini/v1", 42).unwrap();
    assert_eq!(
        world.report,
        generate_world(&mut Evaluator::default(), "hump-fixture/v1", 42)
            .unwrap()
            .report
    );
    assert_ne!(world.report.world_commitment, other.report.world_commitment);
    assert_eq!(world.report.lineage, mini.report.lineage);
    assert_ne!(world.report.yard_digest, mini.report.yard_digest);
    assert_eq!(mini.report.table_digests.len(), 19);
    assert!(mini.report.hump.is_none());
    assert!(matches!(
        store.open(&store.grant(principal(), Role::Reader), &world.sealed),
        Err(Denied::Access)
    ));
    let scorer = store.grant(principal(), Role::Scorer);
    let key = store.open(&scorer, &world.sealed).unwrap();
    let tables = key.generated.unwrap();
    let alt = store.open(&scorer, &other.sealed).unwrap();
    let flat = store.open(&scorer, &mini.sealed).unwrap();
    assert!(tables.hump_setup(alt.operating).is_err());
    assert!(flat.generated.unwrap().hump_setup(key.operating).is_err());
    assert_eq!(
        key.operating.resources,
        world.report.table_digests["resources"]
    );
    for name in ["yard_rules", "yard_opening", "yard_schedule"] {
        assert!(world.report.table_digests.contains_key(name));
        assert!(!mini.report.table_digests.contains_key(name));
    }
    assert_ne!(
        world.report.table_digests["yard_opening"],
        other.report.table_digests["yard_opening"]
    );
    assert_eq!(
        world.report.table_digests["yard_rules"],
        other.report.table_digests["yard_rules"]
    );
    let rows = tables.hump_setup(key.operating).unwrap();
    let opening = rows.opening();
    let (state, output) = rows.load().unwrap();
    let (mut fork, repeated) = rows.load().unwrap();
    assert_eq!(state, fork);
    assert_eq!(output, repeated);
    let track = state
        .tracks
        .iter()
        .find(|t| t.track == opening.track)
        .unwrap();
    assert_eq!(track.track.get(), 1);
    assert_eq!(track.cars, opening.inbound.cars);
    assert_eq!(track.used_mm, 1_440_000);
    assert!(track.reserved_by.is_none());
    assert_eq!(
        state.tracks.iter().filter(|t| !t.cars.is_empty()).count(),
        1
    );
    let [
        YardObs::InspectionScheduled {
            train,
            draw,
            start,
            finish,
            ..
        },
    ] = &output.obs[..]
    else {
        panic!("carry-in must dispatch a real inspection without issuing a grant");
    };
    assert_eq!(*train, opening.inbound.consist.train);
    assert_eq!(*start, Tick::ZERO);
    assert!((900_000..=1_800_000).contains(&finish.get()));
    assert_eq!(draw.entity, *train);
    assert_eq!(draw.world, tables.network.seed);
    assert_eq!(draw.ordinal, 0);
    assert_eq!(state.visit_ordinals[train], 1);
    // An unrelated arrival on one fork can enter the ordinary approach
    // without creating a second occupied track or redrawing carry-in.
    fork.offer(rows.arrivals()[0].inbound.clone()).unwrap();
    assert_ne!(fork, state);
    assert_eq!(fork.tracks, state.tracks);
    assert_eq!(fork.visit_ordinals, state.visit_ordinals);
    assert_eq!(rows.load().unwrap(), (state, output));
    check_initializers();
    eprintln!(
        "sealed resources={} opening={} carry-in=80, visit 0 replayed, independent approach and foreign setup rejected",
        key.operating.resources, world.report.table_digests["yard_opening"]
    );
}

// Match syntax, including a constructor used as a function value. A comment,
// a type annotation or a call to the yard's setup decoder is harmless.
fn check_initializers() {
    use syn::visit::Visit;

    #[derive(Default)]
    struct Initializers {
        names: BTreeSet<String>,
        found: bool,
    }
    impl Initializers {
        fn named(&self, id: &syn::Ident) -> bool {
            self.names.contains(id.to_string().trim_start_matches("r#"))
        }
    }
    impl<'ast> Visit<'ast> for Initializers {
        fn visit_use_rename(&mut self, item: &'ast syn::UseRename) {
            if self.named(&item.ident) {
                self.names.insert(item.rename.to_string());
            }
        }
        fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
            if let syn::Type::Path(ty) = &*item.ty
                && ty
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| self.named(&s.ident))
            {
                self.names.insert(item.ident.to_string());
            }
        }
        fn visit_expr_struct(&mut self, expr: &'ast syn::ExprStruct) {
            self.found |= expr
                .path
                .segments
                .last()
                .is_some_and(|s| self.named(&s.ident));
            syn::visit::visit_expr_struct(self, expr);
        }
        fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
            let mut path = expr.path.segments.iter().rev();
            if path
                .next()
                .is_some_and(|s| s.ident == "new" || s.ident == "default")
            {
                self.found |= path.next().is_some_and(|s| self.named(&s.ident));
                if let Some(q) = &expr.qself
                    && let syn::Type::Path(ty) = &*q.ty
                {
                    self.found |= ty
                        .path
                        .segments
                        .last()
                        .is_some_and(|s| self.named(&s.ident));
                }
            }
        }
    }
    let direct = |code: &str| {
        let ast = syn::parse_file(code).unwrap();
        let mut scan = Initializers::default();
        scan.names.insert("YardState".into());
        loop {
            let before = scan.names.len();
            scan.visit_file(&ast);
            if before == scan.names.len() {
                break scan.found;
            }
        }
    };
    for code in [
        "fn bad() { let _ = frr_yard::YardState { tracks, ..base }; }",
        "fn bad() { YardState::new(a, b, c, d); }",
        "use frr_yard::YardState as Y; fn bad() { let ctor = Y::new; }",
        "type S = frr_yard::YardState; fn bad() { <S>::new(a,b,c,d); }",
    ] {
        assert!(direct(code), "missed direct state initializer {code}");
    }
    assert!(!direct(
        "fn load() -> YardState { /* YardState::new */ decode() }"
    ));
    for file in [
        include_str!("../src/generated.rs"),
        include_str!("../src/generated/hump.rs"),
        include_str!("../src/generated/shortline.rs"),
        include_str!("../src/generated/hump/rows.rs"),
        include_str!("../src/generated/layers.rs"),
        include_str!("../src/generated/tables.rs"),
    ] {
        assert!(
            !direct(file),
            "a generated record bypassed the operating table"
        );
    }
}
